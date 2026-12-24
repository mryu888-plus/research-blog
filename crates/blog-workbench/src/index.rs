//! Pure-Rust workspace knowledge index: frontmatter, headings, wikilinks,
//! citations, figures, diagnostics, completions, hover and go-to-definition.
//!
//! Replaces the VS Code extension's `engine.cjs` and `reference-index.cjs`
//! while sharing `blog_site`'s Markdown scanner and bibliography validators.

use crate::models::{
    ArticleSummary, BacklinkInfo, CitationEntry, CitationUsage, CompletionItem, CompletionKind,
    Diagnostic, DiagnosticSeverity, DocumentAnalysis, FigureInfo, HeadingInfo, HoverInfo,
    JumpTarget,
};
use blog_site::markdown::{
    frontmatter, literal_inline, math_at, next_char_end, FrontmatterScan, Scanner,
};
use blog_site::references::{read_bibtex, validate_snapshot, Item};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;
use unicode_normalization::UnicodeNormalization;

static HEADING_ATX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {0,3}(#{1,6})(?:[ \t]+(.*))?$").unwrap());
static EXPLICIT_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\{#([^}\s]+)(?:\s+[^}]*)?\}\s*$").unwrap());
static FIGURE_SHORTCODE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{\s*<fig\b[\s\S]*?/>\s*\}\}").unwrap());
static FIGURE_ID_ATTR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\bid\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());
static CITATION_GROUP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\s*@[^\s@;,\[\]{}<>\x22\\]+[^\]\r\n]*\]").unwrap());
static CITATION_PART: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"@([^\s@;,\[\]{}<>\x22\\]+)").unwrap());
static TOML_TABLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*\[([^\]\n]+)\]\s*$").unwrap());
static TAG_STRING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""(?:[^"\\]|\\.)*"|'[^']*'"#).unwrap());
static CITATION_TRIGGER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\[@|;\s*@)([^\s@;,\[\]{}<>\x22\\]*)$").unwrap());
static WIKILINK_TRIGGER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\[([^\]\n|]*)$").unwrap());
static FIGURE_TRIGGER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\{\{\s*<fig\b[^\n]*\bid\s*=\s*"([^"\n]*)$"#).unwrap());
static TAG_ARRAY_OPEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\btags\s*=\s*\[([^\]]*)$").unwrap());

/// Fast UTF-8 byte <-> UTF-16 code unit and 1-based line mapping.
struct OffsetMap {
    /// Byte start of each 1-based line (index 0 = line 1).
    line_starts: Vec<usize>,
    /// Cumulative UTF-16 code units at each byte boundary would be large, so we
    /// store the cumulative UTF-16 offset at each line start and walk within a line.
    line_utf16: Vec<usize>,
}

impl OffsetMap {
    fn new(text: &str) -> Self {
        let mut line_starts = vec![0usize];
        let mut line_utf16 = vec![0usize];
        let mut utf16 = 0usize;
        for (idx, ch) in text.char_indices() {
            utf16 += ch.len_utf16();
            if ch == '\n' {
                line_starts.push(idx + 1);
                line_utf16.push(utf16);
            }
        }
        Self {
            line_starts,
            line_utf16,
        }
    }

    fn line_of_byte(&self, byte_idx: usize) -> usize {
        match self.line_starts.binary_search(&byte_idx) {
            Ok(i) => i + 1,
            Err(i) => i.max(1),
        }
    }

    fn byte_to_utf16(&self, text: &str, byte_idx: usize) -> usize {
        let clamped = byte_idx.min(text.len());
        let line_idx = self.line_of_byte(clamped) - 1;
        let line_start = self.line_starts[line_idx];
        let mut target = clamped;
        while target > line_start && !text.is_char_boundary(target) {
            target -= 1;
        }
        let extra: usize = text[line_start..target].chars().map(char::len_utf16).sum();
        self.line_utf16[line_idx] + extra
    }

    fn utf16_to_byte(&self, text: &str, utf16_idx: usize) -> usize {
        let line_idx = match self.line_utf16.binary_search(&utf16_idx) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let mut rem = utf16_idx.saturating_sub(self.line_utf16[line_idx]);
        let start = self.line_starts[line_idx];
        let end = self
            .line_starts
            .get(line_idx + 1)
            .copied()
            .unwrap_or(text.len());
        for (rel, ch) in text[start..end].char_indices() {
            if rem == 0 {
                return start + rel;
            }
            let w = ch.len_utf16();
            if rem < w {
                return start + rel;
            }
            rem -= w;
        }
        end
    }

    fn line_start_byte(&self, line_one_based: usize) -> usize {
        let idx = line_one_based.saturating_sub(1);
        self.line_starts
            .get(idx)
            .copied()
            .unwrap_or(*self.line_starts.last().unwrap_or(&0))
    }

    fn line_end_byte(&self, text: &str, line_one_based: usize) -> usize {
        let idx = line_one_based.saturating_sub(1);
        let raw_end = self.line_starts.get(idx + 1).copied().unwrap_or(text.len());
        text[..raw_end].trim_end_matches(['\r', '\n']).len()
    }
}

#[derive(Debug, Clone)]
pub struct WikiLinkSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub from: usize,
    pub to: usize,
    pub line: usize,
    pub target: String,
    pub heading: String,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct CitationSpan {
    pub citekey: String,
    pub from: usize,
    pub to: usize,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct FigureSpan {
    pub id: String,
    pub from: usize,
    pub to: usize,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct TagSpan {
    pub value: String,
    pub from: usize,
    pub to: usize,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct ParsedArticle {
    pub key: String,
    pub file: PathBuf,
    pub slug: String,
    pub url_path: String,
    pub title: String,
    pub date: String,
    pub description: String,
    pub draft: bool,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub is_post: bool,
    pub fm_end_byte: usize,
    pub body_start_byte: usize,
    pub title_line: usize,
    pub title_from: usize,
    pub headings: Vec<HeadingInfo>,
    pub wikilinks: Vec<WikiLinkSpan>,
    pub citations: Vec<CitationSpan>,
    pub figures: Vec<FigureSpan>,
    pub tag_spans: Vec<TagSpan>,
    pub parse_errors: Vec<Diagnostic>,
    pub figure_count: usize,
    pub modified_ms: u64,
    pub raw_text: String,
    pub visible_text: String,
}

fn name_key(value: &str) -> String {
    value.trim().nfc().collect::<String>().to_lowercase()
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| value.to_string())
}

fn path_key(value: &str) -> String {
    let decoded = percent_decode(value);
    let mut s = name_key(&decoded).replace('\\', "/");
    if let Some(rest) = s.strip_prefix("@/") {
        s = rest.to_string();
    } else if let Some(rest) = s.strip_prefix("./") {
        s = rest.to_string();
    }
    s.trim_matches('/').to_string()
}

/// Mask byte ranges in `out` with ASCII spaces, preserving `\r` and `\n` and
/// keeping exact UTF-8 byte lengths aligned with `source`.
fn mask_range(out: &mut [u8], start: usize, end: usize) {
    let end = end.min(out.len());
    for b in &mut out[start.min(end)..end] {
        if *b != b'\r' && *b != b'\n' {
            *b = b' ';
        }
    }
}

/// Compute two masked views of `text` (preserving exact byte positions):
/// 1. `body_no_code_math`: frontmatter, fenced/indented code, inline code, HTML and math masked (shortcodes kept so `{{ <fig ... /> }}` is visible).
/// 2. `visible`: additionally masks `{{ ... }}` / `{% ... %}` shortcodes and link destinations (for `[[wikilinks]]` and `[@citations]`).
fn mask_markdown(text: &str, body_start: usize) -> (String, String) {
    let mut no_code_math = text.as_bytes().to_vec();
    mask_range(&mut no_code_math, 0, body_start);

    let mut scanner = Scanner::new();
    let mut cursor = body_start;
    let mut shortcode_and_link_spans: Vec<(usize, usize)> = Vec::new();
    while cursor < text.len() {
        if let Some(end) = scanner.literal_line(text, cursor) {
            mask_range(&mut no_code_math, cursor, end);
            cursor = end;
            continue;
        }
        if let Some(span) = math_at(text, cursor) {
            let end = span.end + span.closing.len();
            mask_range(&mut no_code_math, cursor, end);
            cursor = end;
            continue;
        }
        if let Some(end) = literal_inline(text, cursor) {
            let rest = &text[cursor..];
            if rest.starts_with("{{") || rest.starts_with("{%") {
                shortcode_and_link_spans.push((cursor, end));
            } else {
                mask_range(&mut no_code_math, cursor, end);
            }
            cursor = end;
            continue;
        }
        cursor = next_char_end(text, cursor);
    }

    let mut visible = no_code_math.clone();
    for (s, e) in shortcode_and_link_spans {
        mask_range(&mut visible, s, e);
    }
    // Every masked byte became ASCII space (0x20), and every unmasked span is
    // untouched UTF-8 on char boundaries, so both vectors are guaranteed valid UTF-8.
    (
        String::from_utf8(no_code_math).unwrap_or_else(|_| text.to_string()),
        String::from_utf8(visible).unwrap_or_else(|_| text.to_string()),
    )
}

fn parse_wikilinks(visible: &str, text: &str, map: &OffsetMap) -> Vec<WikiLinkSpan> {
    let mut refs = Vec::new();
    let mut cursor = 0usize;
    let bytes = visible.as_bytes();
    while cursor < visible.len() {
        let Some(rel_start) = visible[cursor..].find("[[") else {
            break;
        };
        let start = cursor + rel_start;
        let Some(rel_close) = visible[start + 2..].find("]]") else {
            break;
        };
        let close = start + 2 + rel_close;
        cursor = close + 2;

        let mut backslashes = 0usize;
        let mut i = start;
        while i > 0 && bytes[i - 1] == b'\\' {
            backslashes += 1;
            i -= 1;
        }
        let inner = &visible[start + 2..close];
        if backslashes % 2 == 1
            || inner.contains(['[', ']', '\r', '\n'])
            || bytes.get(close + 2) == Some(&b']')
        {
            continue;
        }
        let (destination, alias) = match inner.split_once('|') {
            Some((dest, al)) => (dest.trim(), Some(al.trim())),
            None => (inner.trim(), None),
        };
        if matches!(alias, Some("")) || alias.is_some_and(|a| a.contains('|')) {
            continue;
        }
        let (target, heading, has_hash) = match destination.split_once('#') {
            Some((t, h)) => (t.trim(), h.trim(), true),
            None => (destination, "", false),
        };
        if (target.is_empty() && heading.is_empty()) || (has_hash && heading.is_empty()) {
            continue;
        }
        let label = match alias {
            Some(a) => a.to_string(),
            None if !target.is_empty() => destination.to_string(),
            None => heading.to_string(),
        };
        refs.push(WikiLinkSpan {
            start_byte: start,
            end_byte: cursor,
            from: map.byte_to_utf16(text, start),
            to: map.byte_to_utf16(text, cursor),
            line: map.line_of_byte(start),
            target: target.to_string(),
            heading: heading.to_string(),
            label,
        });
    }
    refs
}

fn extract_citations(visible: &str, text: &str, map: &OffsetMap) -> Vec<CitationSpan> {
    let mut out = Vec::new();
    let bytes = visible.as_bytes();
    for group in CITATION_GROUP.find_iter(visible) {
        // Avoid matching Markdown link syntax `[@foo](url)` or `[@foo][ref]`.
        if matches!(bytes.get(group.end()), Some(b'(' | b'[')) {
            continue;
        }
        let inner = &visible[group.start() + 1..group.end() - 1];
        let base = group.start() + 1;
        for part in inner.split(';') {
            let offset_in_inner = part.as_ptr() as usize - inner.as_ptr() as usize;
            if let Some(cap) = CITATION_PART.captures(part) {
                let key_match = cap.get(1).unwrap();
                let start = base + offset_in_inner + key_match.start();
                let end = base + offset_in_inner + key_match.end();
                out.push(CitationSpan {
                    citekey: key_match.as_str().to_string(),
                    from: map.byte_to_utf16(text, start),
                    to: map.byte_to_utf16(text, end),
                    line: map.line_of_byte(start),
                });
            }
        }
    }
    out
}

fn extract_figures(body_with_shortcodes: &str, text: &str, map: &OffsetMap) -> Vec<FigureSpan> {
    let mut out = Vec::new();
    for m in FIGURE_SHORTCODE.find_iter(body_with_shortcodes) {
        if let Some(cap) = FIGURE_ID_ATTR.captures(m.as_str()) {
            let Some(id_m) = cap.get(1).or_else(|| cap.get(2)) else {
                continue;
            };
            let start = m.start() + id_m.start();
            let end = m.start() + id_m.end();
            out.push(FigureSpan {
                id: id_m.as_str().to_string(),
                from: map.byte_to_utf16(text, start),
                to: map.byte_to_utf16(text, end),
                line: map.line_of_byte(start),
            });
        }
    }
    out
}

fn extract_headings(text: &str, body_start: usize, map: &OffsetMap) -> Vec<HeadingInfo> {
    let mut headings = Vec::new();
    let mut used_ids: HashSet<String> = HashSet::new();
    let mut scanner = Scanner::new();
    let mut cursor = body_start;
    while cursor < text.len() {
        let line_end = text[cursor..]
            .find('\n')
            .map_or(text.len(), |i| cursor + i + 1);
        if let Some(skip_end) = scanner.literal_line(text, cursor) {
            cursor = skip_end;
            continue;
        }
        let raw_line = text[cursor..line_end].trim_end_matches(['\r', '\n']);
        if let Some(cap) = HEADING_ATX.captures(raw_line) {
            let level = cap.get(1).unwrap().as_str().len() as u8;
            let content = cap.get(2).map_or("", |m| m.as_str()).trim();
            // Strip optional closing ATX hashes (`## Title ##`).
            let content = content.trim_end_matches('#').trim_end();
            let (title_part, explicit_id) = match EXPLICIT_ID.captures(content) {
                Some(id_cap) => {
                    let id = id_cap.get(1).unwrap().as_str().to_string();
                    let stripped = content[..id_cap.get(0).unwrap().start()].trim();
                    (stripped, Some(id))
                }
                None => (content, None),
            };
            let title = title_part.to_string();
            let ascii_anchor = if title.is_ascii() {
                let mut slug = String::new();
                let mut prev_dash = false;
                for ch in title.chars() {
                    if ch.is_ascii_alphanumeric() {
                        slug.push(ch.to_ascii_lowercase());
                        prev_dash = false;
                    } else if !prev_dash && !slug.is_empty() {
                        slug.push('-');
                        prev_dash = true;
                    }
                }
                slug.trim_matches('-').to_string()
            } else {
                String::new()
            };
            let explicit = explicit_id.is_some();
            let base_id = explicit_id
                .or_else(|| (!ascii_anchor.is_empty()).then_some(ascii_anchor))
                .unwrap_or_else(|| format!("__source_heading_{}", headings.len()));
            let mut id = base_id.clone();
            let mut dup = 0usize;
            while used_ids.contains(&id) {
                dup += 1;
                id = format!("{base_id}-{dup}");
            }
            used_ids.insert(id.clone());
            let trimmed_end = cursor + raw_line.len();
            headings.push(HeadingInfo {
                title,
                id,
                explicit,
                level,
                line: map.line_of_byte(cursor),
                from: map.byte_to_utf16(text, cursor),
                to: map.byte_to_utf16(text, trimmed_end),
            });
        }
        cursor = line_end;
    }
    headings
}

fn extract_tag_spans(text: &str, fm_end: usize, map: &OffsetMap) -> Vec<TagSpan> {
    let mut out = Vec::new();
    let header = &text[..fm_end.min(text.len())];
    let mut in_taxonomies = false;
    let mut tax_start = None;
    let mut tax_end = header.len();
    for cap in TOML_TABLE.captures_iter(header) {
        let name = cap.get(1).unwrap().as_str().trim();
        let m = cap.get(0).unwrap();
        if in_taxonomies {
            tax_end = m.start();
            break;
        }
        if name == "taxonomies" {
            in_taxonomies = true;
            tax_start = Some(m.end());
        }
    }
    let Some(section_start) = tax_start else {
        return out;
    };
    let section = &header[section_start..tax_end];
    let Some(tags_pos) = section.find("tags") else {
        return out;
    };
    let after_tags = &section[tags_pos + 4..];
    let Some(open_bracket) = after_tags.find('[') else {
        return out;
    };
    let array_body_start = section_start + tags_pos + 4 + open_bracket + 1;
    let Some(close_bracket) = text[array_body_start..tax_end].find(']') else {
        return out;
    };
    let array_body = &text[array_body_start..array_body_start + close_bracket];
    for m in TAG_STRING.find_iter(array_body) {
        let raw = m.as_str();
        let parsed = format!("v = {raw}")
            .parse::<toml::Table>()
            .ok()
            .and_then(|t| t.get("v").and_then(|v| v.as_str()).map(str::to_string));
        if let Some(value) = parsed {
            let start = array_body_start + m.start();
            let end = array_body_start + m.end();
            out.push(TagSpan {
                value,
                from: map.byte_to_utf16(text, start),
                to: map.byte_to_utf16(text, end),
                line: map.line_of_byte(start),
            });
        }
    }
    out
}

fn find_field_byte(text: &str, fm_end: usize, field: &str) -> usize {
    let header = &text[..fm_end.min(text.len())];
    let mut offset = 0usize;
    for line in header.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix(field) {
            if rest.trim_start().starts_with('=') {
                return offset;
            }
        }
        offset += line.len();
    }
    0
}

fn string_array(value: Option<&toml::Value>) -> Result<Vec<String>, ()> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let Some(arr) = value.as_array() else {
        return Err(());
    };
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let Some(s) = item.as_str() else {
            return Err(());
        };
        out.push(s.to_string());
    }
    Ok(out)
}

fn count_figures(file: &Path) -> usize {
    let Some(parent) = file.parent() else {
        return 0;
    };
    let figures_dir = parent.join("figures");
    fs::read_dir(figures_dir).map_or(0, |entries| {
        entries
            .flatten()
            .filter(|e| {
                e.path().is_file()
                    && e.path()
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("typ"))
            })
            .count()
    })
}

pub fn list_article_figures(file: &Path, content_root: &Path) -> Vec<FigureInfo> {
    let Some(parent) = file.parent() else {
        return Vec::new();
    };
    let figures_dir = parent.join("figures");
    let Ok(entries) = fs::read_dir(&figures_dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file()
            || !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("typ"))
        {
            continue;
        }
        let Some(id) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(str::to_string)
        else {
            continue;
        };
        let rel = path
            .strip_prefix(content_root)
            .ok()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let svg_exists = parent.join(format!("{id}.svg")).is_file();
        out.push(FigureInfo {
            id,
            typ_key: rel,
            svg_exists,
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

pub fn parse_article(key: &str, file: PathBuf, text: &str, modified_ms: u64) -> ParsedArticle {
    let map = OffsetMap::new(text);
    let is_post = key.starts_with("posts/")
        && Path::new(key)
            .file_name()
            .is_some_and(|name| name != "_index.md");
    let mut parse_errors = Vec::new();
    let mut metadata = toml::Table::new();
    let (fm_end_byte, body_start_byte, fm_body) = match frontmatter(text) {
        FrontmatterScan::Found(fm) => {
            let first_nl = text.find('\n').map_or(text.len(), |i| i + 1);
            let close_line_start = text[..fm.body_start.saturating_sub(1)]
                .rfind('\n')
                .map_or(first_nl, |i| i + 1);
            (close_line_start, fm.body_start, Some((first_nl, fm.raw)))
        }
        FrontmatterScan::Unclosed => {
            let first_end = text.find('\n').unwrap_or(text.len());
            parse_errors.push(Diagnostic {
                from: 0,
                to: map.byte_to_utf16(text, first_end),
                line: 1,
                severity: DiagnosticSeverity::Error,
                code: "frontmatter-unclosed".into(),
                message: "TOML frontmatter 缺少结束标记 +++。".into(),
            });
            (text.len(), text.len(), None)
        }
        FrontmatterScan::None => {
            if is_post {
                let first_end = text.find('\n').unwrap_or(text.len());
                parse_errors.push(Diagnostic {
                    from: 0,
                    to: map.byte_to_utf16(text, first_end),
                    line: 1,
                    severity: DiagnosticSeverity::Error,
                    code: "frontmatter-missing".into(),
                    message: "主题文章需要以 +++ 包围 TOML frontmatter。".into(),
                });
            }
            (0, 0, None)
        }
    };

    if let Some((fm_body_start, raw_fm)) = fm_body {
        let normalized = raw_fm.replace("\r\n", "\n");
        match normalized.parse::<toml::Table>() {
            Ok(table) => metadata = table,
            Err(error) => {
                let (err_start, err_end) = error
                    .span()
                    .map(|span| {
                        let s = (fm_body_start + span.start).min(text.len());
                        let e = (fm_body_start + span.end).max(s + 1).min(text.len());
                        (s, e)
                    })
                    .unwrap_or((fm_body_start, (fm_body_start + 1).min(text.len())));
                parse_errors.push(Diagnostic {
                    from: map.byte_to_utf16(text, err_start),
                    to: map.byte_to_utf16(text, err_end),
                    line: map.line_of_byte(err_start),
                    severity: DiagnosticSeverity::Error,
                    code: "toml-syntax".into(),
                    message: format!("TOML 格式错误：{}", error.message()),
                });
            }
        }
    }

    let fm_valid = parse_errors.is_empty();
    let mut push_field_error = |field: &str, message: &str| {
        let start = find_field_byte(text, fm_end_byte, field);
        let end = (start + field.len()).min(text.len());
        parse_errors.push(Diagnostic {
            from: map.byte_to_utf16(text, start),
            to: map.byte_to_utf16(text, end),
            line: map.line_of_byte(start),
            severity: DiagnosticSeverity::Error,
            code: "metadata-type".into(),
            message: message.into(),
        });
    };

    let title_valid = metadata
        .get("title")
        .and_then(|v| v.as_str())
        .is_some_and(|s| !s.trim().is_empty());
    let tags = match string_array(
        metadata
            .get("taxonomies")
            .and_then(|v| v.as_table())
            .and_then(|t| t.get("tags")),
    ) {
        Ok(list) => list,
        Err(()) => {
            if fm_valid && is_post {
                push_field_error("tags", "taxonomies.tags 必须是字符串数组。");
            }
            Vec::new()
        }
    };
    let aliases = match string_array(
        metadata
            .get("extra")
            .and_then(|v| v.as_table())
            .and_then(|t| t.get("aliases")),
    ) {
        Ok(list) => list,
        Err(()) => {
            if fm_valid && is_post {
                push_field_error("aliases", "extra.aliases 必须是字符串数组。");
            }
            Vec::new()
        }
    };

    if fm_valid && is_post {
        if !title_valid {
            push_field_error("title", "title 必须是非空字符串。");
        }
        if metadata.get("description").is_some_and(|v| !v.is_str()) {
            push_field_error("description", "description 必须是字符串。");
        }
        if metadata.get("draft").is_some_and(|v| !v.is_bool()) {
            push_field_error("draft", "draft 必须为 true 或 false。");
        }
    }

    let (body_no_code_math, visible_text) = mask_markdown(text, body_start_byte);
    let headings = extract_headings(text, body_start_byte, &map);
    let wikilinks = parse_wikilinks(&visible_text, text, &map);
    let citations = extract_citations(&visible_text, text, &map);
    let figures = extract_figures(&body_no_code_math, text, &map);
    let tag_spans = extract_tag_spans(text, fm_end_byte, &map);

    let file_name = file
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let default_slug = if file_name == "index.md" {
        file.parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or(key)
    } else {
        file.file_stem().and_then(|s| s.to_str()).unwrap_or(key)
    };
    let slug = metadata
        .get("slug")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| default_slug.to_string());
    let url_path = metadata
        .get("path")
        .and_then(|v| v.as_str())
        .map(|p| p.trim_matches('/').to_string())
        .unwrap_or_else(|| {
            key.trim_end_matches("/index.md")
                .trim_end_matches("/_index.md")
                .trim_end_matches(".md")
                .trim_matches('/')
                .to_string()
        });
    let title = metadata
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| default_slug.to_string());
    let date = match metadata.get("date") {
        Some(toml::Value::Datetime(d)) => d.to_string(),
        Some(toml::Value::String(s)) => s.clone(),
        _ => String::new(),
    };
    let description = metadata
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let draft = metadata.get("draft").and_then(|v| v.as_bool()) == Some(true);
    let title_byte = find_field_byte(text, fm_end_byte, "title");
    let title_line = map.line_of_byte(title_byte);
    let title_from = map.byte_to_utf16(text, title_byte);
    let figure_count = count_figures(&file);

    ParsedArticle {
        key: key.to_string(),
        file,
        slug,
        url_path,
        title,
        date,
        description,
        draft,
        tags,
        aliases,
        is_post,
        fm_end_byte,
        body_start_byte,
        title_line,
        title_from,
        headings,
        wikilinks,
        citations,
        figures,
        tag_spans,
        parse_errors,
        figure_count,
        modified_ms,
        raw_text: text.to_string(),
        visible_text,
    }
}

fn item_to_citation_entry(item: &Item, source_file: &Path) -> CitationEntry {
    let str_field = |k: &str| {
        item.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let authors = item
        .get("author")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    let obj = a.as_object()?;
                    if let Some(lit) = obj.get("literal").and_then(Value::as_str) {
                        if !lit.is_empty() {
                            return Some(lit.to_string());
                        }
                    }
                    let given = obj.get("given").and_then(Value::as_str).unwrap_or("");
                    let family = obj.get("family").and_then(Value::as_str).unwrap_or("");
                    let combined = [given, family]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");
                    (!combined.is_empty()).then_some(combined)
                })
                .collect::<Vec<_>>()
                .join("、")
        })
        .unwrap_or_default();
    let year = item
        .get("issued")
        .and_then(|i| i.get("date-parts"))
        .and_then(|p| p.get(0))
        .and_then(|d| d.get(0))
        .map(|v| match v {
            Value::Number(n) => n.to_string(),
            Value::String(s) => s.clone(),
            _ => String::new(),
        })
        .unwrap_or_default();
    CitationEntry {
        citekey: str_field("citekey"),
        title: str_field("title"),
        authors,
        year,
        container_title: str_field("container-title"),
        doi: str_field("DOI"),
        url: str_field("URL"),
        source_file: source_file.to_string_lossy().into_owned(),
    }
}

fn load_global_bibliography(site_dir: &Path) -> HashMap<String, CitationEntry> {
    let path = site_dir.join("data").join("references.json");
    let Ok(bytes) = fs::read(&path) else {
        return HashMap::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    let Ok(value) = serde_json::from_str::<Value>(text.strip_prefix('\u{feff}').unwrap_or(&text))
    else {
        return HashMap::new();
    };
    let Ok(items) = validate_snapshot(&value) else {
        return HashMap::new();
    };
    items
        .into_iter()
        .map(|(k, item)| (k, item_to_citation_entry(&item, &path)))
        .collect()
}

fn load_local_bibtex(article_file: &Path) -> HashMap<String, CitationEntry> {
    let Some(parent) = article_file.parent() else {
        return HashMap::new();
    };
    let path = parent.join("refs.bib");
    let Ok(bytes) = fs::read(&path) else {
        return HashMap::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    let Ok(items) = read_bibtex(&text, &path.to_string_lossy()) else {
        return HashMap::new();
    };
    items
        .into_iter()
        .map(|(k, item)| (k, item_to_citation_entry(&item, &path)))
        .collect()
}

fn load_tag_labels(site_dir: &Path) -> BTreeMap<String, String> {
    let Ok(text) = fs::read_to_string(site_dir.join("config.toml")) else {
        return BTreeMap::new();
    };
    let Ok(table) = text.parse::<toml::Table>() else {
        return BTreeMap::new();
    };
    let Some(labels) = table
        .get("extra")
        .and_then(|v| v.as_table())
        .and_then(|e| e.get("tag_labels"))
        .and_then(|v| v.as_table())
    else {
        return BTreeMap::new();
    };
    labels
        .iter()
        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkResolution {
    Resolved {
        target_key: String,
        heading: Option<HeadingInfo>,
    },
    Missing,
    Ambiguous,
    HeadingMissing {
        target_key: String,
    },
}

pub struct WorkspaceIndex {
    site_dir: PathBuf,
    content_root: PathBuf,
    articles: BTreeMap<String, ParsedArticle>,
    paths: HashMap<String, BTreeSet<String>>,
    names: HashMap<String, BTreeSet<String>>,
    tag_labels: BTreeMap<String, String>,
    bibliography: HashMap<String, CitationEntry>,
}

impl WorkspaceIndex {
    pub fn scan(site_dir: &Path) -> Self {
        let content_root = site_dir.join("content");
        let mut index = Self {
            site_dir: site_dir.to_path_buf(),
            content_root,
            articles: BTreeMap::new(),
            paths: HashMap::new(),
            names: HashMap::new(),
            tag_labels: BTreeMap::new(),
            bibliography: HashMap::new(),
        };
        index.rescan();
        index
    }

    pub fn rescan(&mut self) {
        self.tag_labels = load_tag_labels(&self.site_dir);
        self.bibliography = load_global_bibliography(&self.site_dir);
        self.articles.clear();
        let root = self.content_root.clone();
        self.walk_markdown(&root);
        self.rebuild_lookups();
    }

    fn walk_markdown(&mut self, dir: &Path) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                self.walk_markdown(&path);
            } else if meta.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            {
                let Ok(rel) = path.strip_prefix(&self.content_root) else {
                    continue;
                };
                let key = rel.to_string_lossy().replace('\\', "/");
                let Ok(bytes) = fs::read(&path) else {
                    continue;
                };
                let text = String::from_utf8_lossy(&bytes);
                let modified_ms = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_millis() as u64);
                let parsed = parse_article(&key, path, &text, modified_ms);
                self.articles.insert(key, parsed);
            }
        }
    }

    pub fn update_article(&mut self, key: &str, file: PathBuf, text: &str, modified_ms: u64) {
        let parsed = parse_article(key, file, text, modified_ms);
        self.articles.insert(key.to_string(), parsed);
        self.rebuild_lookups();
    }

    fn rebuild_lookups(&mut self) {
        self.paths.clear();
        self.names.clear();
        for (id, article) in &self.articles {
            if !article.is_post {
                continue;
            }
            let candidates = [
                id.as_str(),
                article.url_path.as_str(),
                article.slug.as_str(),
            ];
            for candidate in candidates {
                let pk = path_key(candidate);
                if pk.is_empty() {
                    continue;
                }
                self.paths.entry(pk.clone()).or_default().insert(id.clone());
                if let Some(stem) = pk.strip_suffix(".md") {
                    self.paths
                        .entry(stem.to_string())
                        .or_default()
                        .insert(id.clone());
                }
                let folder = pk
                    .trim_end_matches("/index.md")
                    .trim_end_matches("/_index.md")
                    .trim_end_matches("/index.html");
                if !folder.is_empty() {
                    self.paths
                        .entry(folder.to_string())
                        .or_default()
                        .insert(id.clone());
                    if let Some(last) = folder.rsplit('/').next() {
                        if !last.is_empty() {
                            self.paths
                                .entry(last.to_string())
                                .or_default()
                                .insert(id.clone());
                        }
                    }
                }
            }
            let tk = name_key(&article.title);
            if !tk.is_empty() {
                self.names.entry(tk).or_default().insert(id.clone());
            }
            for alias in &article.aliases {
                let ak = name_key(alias);
                if !ak.is_empty() {
                    self.names.entry(ak).or_default().insert(id.clone());
                }
            }
        }
    }

    pub fn get(&self, key: &str) -> Option<&ParsedArticle> {
        self.articles.get(key)
    }

    pub fn post_summaries(&self) -> Vec<ArticleSummary> {
        self.articles
            .values()
            .filter(|a| a.is_post)
            .map(|a| ArticleSummary {
                key: a.key.clone(),
                slug: a.slug.clone(),
                url_path: a.url_path.clone(),
                title: a.title.clone(),
                date: a.date.clone(),
                description: a.description.clone(),
                draft: a.draft,
                tags: a.tags.clone(),
                aliases: a.aliases.clone(),
                figure_count: a.figure_count,
                modified_ms: a.modified_ms,
            })
            .collect()
    }

    pub fn reference_entries_for(&self, article: &ParsedArticle) -> HashMap<String, CitationEntry> {
        let mut combined = load_local_bibtex(&article.file);
        for (k, v) in &self.bibliography {
            combined.insert(k.clone(), v.clone());
        }
        combined
    }

    pub fn resolve_link(
        &self,
        source: &ParsedArticle,
        target: &str,
        heading: &str,
    ) -> LinkResolution {
        let matches: Option<BTreeSet<String>> = if target.is_empty() {
            if !heading.is_empty() {
                let mut set = BTreeSet::new();
                set.insert(source.key.clone());
                Some(set)
            } else {
                None
            }
        } else {
            let mut found = None;
            if target.starts_with("./")
                || target.starts_with("../")
                || target.starts_with(".\\")
                || target.starts_with("..\\")
            {
                let mut parts: Vec<String> = source.key.split('/').map(str::to_string).collect();
                parts.pop();
                for part in target.replace('\\', "/").split('/') {
                    match part {
                        "" | "." => {}
                        ".." => {
                            parts.pop();
                        }
                        other => parts.push(other.to_string()),
                    }
                }
                found = self.paths.get(&path_key(&parts.join("/"))).cloned();
            }
            found
                .or_else(|| self.paths.get(&path_key(target)).cloned())
                .or_else(|| self.names.get(&name_key(target)).cloned())
        };

        let Some(matches) = matches else {
            return LinkResolution::Missing;
        };
        if matches.is_empty() {
            return LinkResolution::Missing;
        }
        if matches.len() > 1 {
            return LinkResolution::Ambiguous;
        }
        let target_key = matches.into_iter().next().unwrap();
        let target_article = if target_key == source.key {
            source
        } else {
            let Some(found) = self.articles.get(&target_key) else {
                return LinkResolution::Missing;
            };
            found
        };
        if heading.is_empty() {
            return LinkResolution::Resolved {
                target_key,
                heading: None,
            };
        }
        let needle = name_key(&percent_decode(heading));
        let found_heading = target_article
            .headings
            .iter()
            .find(|h| name_key(&percent_decode(&h.id)) == needle)
            .or_else(|| {
                target_article
                    .headings
                    .iter()
                    .find(|h| name_key(&h.title) == needle)
            })
            .cloned();
        match found_heading {
            Some(h) => LinkResolution::Resolved {
                target_key,
                heading: Some(h),
            },
            None => LinkResolution::HeadingMissing { target_key },
        }
    }

    fn figure_path(article: &ParsedArticle, id: &str) -> Option<PathBuf> {
        if id.is_empty()
            || id == "."
            || id == ".."
            || id
                .chars()
                .any(|c| c == '/' || c == '\\' || (c as u32) < 0x20)
        {
            return None;
        }
        Some(
            article
                .file
                .parent()?
                .join("figures")
                .join(format!("{id}.typ")),
        )
    }

    pub fn diagnostics_for(&self, article: &ParsedArticle) -> Vec<Diagnostic> {
        let mut out = article.parse_errors.clone();
        let mut seen_tags = HashSet::new();
        for tag in &article.tag_spans {
            if !seen_tags.insert(tag.value.clone()) {
                out.push(Diagnostic {
                    from: tag.from,
                    to: tag.to,
                    line: tag.line,
                    severity: DiagnosticSeverity::Warning,
                    code: "tag-duplicate".into(),
                    message: format!("标签「{}」重复。", tag.value),
                });
            }
        }
        for link in &article.wikilinks {
            match self.resolve_link(article, &link.target, &link.heading) {
                LinkResolution::Resolved { target_key, .. } => {
                    let target_draft = if target_key == article.key {
                        article.draft
                    } else {
                        self.articles.get(&target_key).is_some_and(|a| a.draft)
                    };
                    if !article.draft && target_draft {
                        out.push(Diagnostic {
                            from: link.from,
                            to: link.to,
                            line: link.line,
                            severity: DiagnosticSeverity::Warning,
                            code: "link-draft".into(),
                            message: "目标文章仍是草稿，公开网站不会包含此链接目标。".into(),
                        });
                    }
                }
                LinkResolution::Missing => out.push(Diagnostic {
                    from: link.from,
                    to: link.to,
                    line: link.line,
                    severity: DiagnosticSeverity::Warning,
                    code: "link-missing".into(),
                    message: format!("找不到文章「{}」。", link.target),
                }),
                LinkResolution::Ambiguous => out.push(Diagnostic {
                    from: link.from,
                    to: link.to,
                    line: link.line,
                    severity: DiagnosticSeverity::Warning,
                    code: "link-ambiguous".into(),
                    message: format!("「{}」匹配多篇文章，请使用内容路径区分。", link.target),
                }),
                LinkResolution::HeadingMissing { .. } => out.push(Diagnostic {
                    from: link.from,
                    to: link.to,
                    line: link.line,
                    severity: DiagnosticSeverity::Warning,
                    code: "link-heading-missing".into(),
                    message: format!("文章中找不到章节「{}」。", link.heading),
                }),
            }
        }
        for fig in &article.figures {
            let exists = Self::figure_path(article, &fig.id).is_some_and(|p| p.is_file());
            if !exists {
                out.push(Diagnostic {
                    from: fig.from,
                    to: fig.to,
                    line: fig.line,
                    severity: DiagnosticSeverity::Warning,
                    code: "figure-missing".into(),
                    message: format!("找不到图形源文件 figures/{}.typ。", fig.id),
                });
            }
        }
        let entries = self.reference_entries_for(article);
        for cite in &article.citations {
            if !entries.contains_key(&cite.citekey) {
                out.push(Diagnostic {
                    from: cite.from,
                    to: cite.to,
                    line: cite.line,
                    severity: DiagnosticSeverity::Warning,
                    code: "citation-missing".into(),
                    message: format!(
                        "找不到文献「{}」。请更新 site/data/references.json 或补充 refs.bib。",
                        cite.citekey
                    ),
                });
            }
        }
        out
    }

    pub fn backlinks_for(&self, target_key: &str) -> Vec<BacklinkInfo> {
        let mut out = Vec::new();
        for article in self.articles.values() {
            if !article.is_post || article.key == target_key {
                continue;
            }
            for link in &article.wikilinks {
                if let LinkResolution::Resolved {
                    target_key: resolved,
                    heading,
                } = self.resolve_link(article, &link.target, &link.heading)
                {
                    if resolved == target_key {
                        let line_text = article
                            .raw_text
                            .lines()
                            .nth(link.line.saturating_sub(1))
                            .unwrap_or("")
                            .trim()
                            .chars()
                            .take(120)
                            .collect();
                        out.push(BacklinkInfo {
                            source_key: article.key.clone(),
                            source_title: article.title.clone(),
                            source_draft: article.draft,
                            line: link.line,
                            excerpt: line_text,
                            target_heading: heading.map(|h| h.title).unwrap_or_default(),
                        });
                    }
                }
            }
        }
        out
    }

    pub fn citations_for(&self, article: &ParsedArticle) -> Vec<CitationUsage> {
        let entries = self.reference_entries_for(article);
        article
            .citations
            .iter()
            .map(|c| {
                let entry = entries.get(&c.citekey).cloned();
                CitationUsage {
                    citekey: c.citekey.clone(),
                    from: c.from,
                    to: c.to,
                    line: c.line,
                    resolved: entry.is_some(),
                    entry,
                }
            })
            .collect()
    }

    pub fn analyze_live(&self, key: &str, file: PathBuf, text: &str) -> DocumentAnalysis {
        let parsed = parse_article(key, file, text, 0);
        let diagnostics = self.diagnostics_for(&parsed);
        let backlinks = self.backlinks_for(key);
        let citations = self.citations_for(&parsed);
        DocumentAnalysis {
            key: key.to_string(),
            title: parsed.title,
            draft: parsed.draft,
            url_path: parsed.url_path,
            headings: parsed.headings,
            diagnostics,
            backlinks,
            citations,
        }
    }

    pub fn completions(
        &self,
        key: &str,
        file: PathBuf,
        text: &str,
        cursor_utf16: usize,
    ) -> Vec<CompletionItem> {
        let parsed = parse_article(key, file, text, 0);
        let map = OffsetMap::new(text);
        let offset = map.utf16_to_byte(text, cursor_utf16).min(text.len());
        let line = map.line_of_byte(offset);
        let line_start = map.line_start_byte(line);
        let line_end = map.line_end_byte(text, line);
        let before = &text[line_start..offset];

        // 1. Inside TOML frontmatter.
        if offset > 3 && offset <= parsed.fm_end_byte {
            let prior = &text[..line_start];
            let table = TOML_TABLE
                .captures_iter(prior)
                .last()
                .map(|c| c.get(1).unwrap().as_str().trim())
                .unwrap_or("");
            let fm_prefix = &text[..offset];
            if table == "taxonomies" {
                if let Some(cap) = TAG_ARRAY_OPEN.captures(fm_prefix) {
                    let array_prefix = cap.get(1).unwrap().as_str();
                    let quote_open = array_prefix.rfind('"').filter(|&i| {
                        array_prefix[i + 1..].chars().all(|c| c != '"' && c != '\n')
                            && array_prefix[..=i].matches('"').count() % 2 == 1
                    });
                    let mut used = HashSet::new();
                    for m in TAG_STRING.find_iter(array_prefix) {
                        if let Ok(t) = format!("v = {}", m.as_str()).parse::<toml::Table>() {
                            if let Some(s) = t.get("v").and_then(|v| v.as_str()) {
                                used.insert(s.to_string());
                            }
                        }
                    }
                    let mut all_tags: BTreeSet<String> = self.tag_labels.keys().cloned().collect();
                    for a in self.articles.values() {
                        for t in &a.tags {
                            all_tags.insert(t.clone());
                        }
                    }
                    let (replace_start_byte, replace_end_byte, inside_quote) =
                        if let Some(q_idx) = quote_open {
                            let abs_start = offset - (array_prefix.len() - q_idx - 1);
                            let tail = text[offset..]
                                .split(['"', ']', '\r', '\n'])
                                .next()
                                .unwrap_or("");
                            (abs_start, offset + tail.len(), true)
                        } else {
                            (offset, offset, false)
                        };
                    let has_closing =
                        inside_quote && text.as_bytes().get(replace_end_byte) == Some(&b'"');
                    let from = map.byte_to_utf16(text, replace_start_byte);
                    let to = map.byte_to_utf16(text, replace_end_byte);
                    return all_tags
                        .into_iter()
                        .filter(|t| !used.contains(t))
                        .map(|tag| {
                            let label_zh = self
                                .tag_labels
                                .get(&tag)
                                .cloned()
                                .unwrap_or_else(|| tag.clone());
                            let count = self
                                .articles
                                .values()
                                .filter(|a| a.tags.contains(&tag))
                                .count();
                            let escaped = serde_json::to_string(&tag)
                                .unwrap_or_else(|_| format!("\"{tag}\""));
                            let apply = if inside_quote {
                                let inner = &escaped[1..escaped.len() - 1];
                                if has_closing {
                                    inner.to_string()
                                } else {
                                    format!("{inner}\"")
                                }
                            } else {
                                escaped
                            };
                            CompletionItem {
                                label: tag,
                                detail: format!("{label_zh} · {count} 篇文章"),
                                apply,
                                from,
                                to,
                                kind: CompletionKind::Tag,
                            }
                        })
                        .collect();
                }
            }

            if before
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '\t' | '_' | '.'))
            {
                let word_len = before
                    .chars()
                    .rev()
                    .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'))
                    .count();
                let word_start = offset - word_len;
                let suffix = &text[offset..line_end];
                let has_eq = suffix.trim_start().starts_with('=');
                let today = chrono::Local::now().format("%Y-%m-%d").to_string();
                let fields: Vec<(&str, String)> = match table {
                    "" => vec![
                        ("title", "\"\"".into()),
                        ("date", today),
                        ("description", "\"\"".into()),
                        ("draft", "true".into()),
                        ("slug", "\"\"".into()),
                    ],
                    "taxonomies" => vec![("tags", "[]".into())],
                    "extra" => vec![("author", "\"\"".into()), ("aliases", "[]".into())],
                    _ => Vec::new(),
                };
                let from = map.byte_to_utf16(text, word_start);
                let to = map.byte_to_utf16(text, offset);
                return fields
                    .into_iter()
                    .map(|(name, default_val)| CompletionItem {
                        label: name.into(),
                        detail: "frontmatter 字段".into(),
                        apply: if has_eq {
                            name.into()
                        } else {
                            format!("{name} = {default_val}")
                        },
                        from,
                        to,
                        kind: CompletionKind::Frontmatter,
                    })
                    .collect();
            }
            return Vec::new();
        }

        // 2. Citations: `[@...` or `; @...`
        let active = &parsed.visible_text[line_start..offset];
        if let Some(cap) = CITATION_TRIGGER.captures(active) {
            let typed = cap.get(1).unwrap().as_str();
            let start_byte = offset - typed.len();
            let tail: String = text[offset..]
                .chars()
                .take_while(|c| !c.is_whitespace() && !"@;,[]{}<>\"\\".contains(*c))
                .collect();
            let end_byte = offset + tail.len();
            let after_tail = text[end_byte..].trim_start();
            let closing = if after_tail.starts_with([',', ';', ']']) {
                ""
            } else {
                "]"
            };
            let from = map.byte_to_utf16(text, start_byte);
            let to = map.byte_to_utf16(text, end_byte);
            let mut entries: Vec<CitationEntry> =
                self.reference_entries_for(&parsed).into_values().collect();
            entries.sort_by(|a, b| a.citekey.cmp(&b.citekey));
            return entries
                .into_iter()
                .map(|entry| {
                    let detail = [
                        entry.title.as_str(),
                        entry.authors.as_str(),
                        entry.year.as_str(),
                    ]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ");
                    CompletionItem {
                        apply: format!("{}{closing}", entry.citekey),
                        label: entry.citekey,
                        detail,
                        from,
                        to,
                        kind: CompletionKind::Citation,
                    }
                })
                .collect();
        }

        // 3. Wikilinks: `[[...` and `[[target#...`
        if let Some(cap) = WIKILINK_TRIGGER.captures(active) {
            let typed = cap.get(1).unwrap().as_str();
            let link_start = offset - typed.len();
            let remainder: String = text[offset..]
                .chars()
                .take_while(|c| !matches!(c, ']' | '|' | '\r' | '\n'))
                .collect();
            let replace_end = offset + remainder.len();
            let closing = if text[replace_end..].starts_with(['|', ']']) {
                ""
            } else {
                "]]"
            };
            if let Some(hash_idx) = typed.find('#') {
                let dest = typed[..hash_idx].trim();
                let target_article = if dest.is_empty() {
                    Some(&parsed)
                } else {
                    match self.resolve_link(&parsed, dest, "") {
                        LinkResolution::Resolved { target_key, .. } => {
                            self.articles.get(&target_key)
                        }
                        _ => None,
                    }
                };
                let Some(target_article) = target_article else {
                    return Vec::new();
                };
                let from = map.byte_to_utf16(text, link_start + hash_idx + 1);
                let to = map.byte_to_utf16(text, replace_end);
                return target_article
                    .headings
                    .iter()
                    .filter(|h| !h.title.is_empty() || h.explicit)
                    .map(|h| {
                        let label = if !h.title.is_empty() {
                            h.title.clone()
                        } else {
                            h.id.clone()
                        };
                        let insert = if h.explicit { &h.id } else { &h.title };
                        CompletionItem {
                            label,
                            detail: target_article.title.clone(),
                            apply: format!("{insert}{closing}"),
                            from,
                            to,
                            kind: CompletionKind::Heading,
                        }
                    })
                    .collect();
            }

            let from = map.byte_to_utf16(text, link_start);
            let to = map.byte_to_utf16(text, replace_end);
            let mut items = Vec::new();
            for article in self.articles.values().filter(|a| a.is_post) {
                let title_resolves = matches!(
                    self.resolve_link(&parsed, &article.title, ""),
                    LinkResolution::Resolved { ref target_key, .. } if target_key == &article.key
                );
                let primary =
                    if title_resolves && !article.title.contains(['#', '|', '[', ']', '\n']) {
                        article.title.clone()
                    } else {
                        article.key.clone()
                    };
                let mut names = vec![primary];
                for alias in &article.aliases {
                    if !alias.contains(['#', '|', '[', ']', '\n'])
                        && !names.contains(alias)
                        && matches!(
                            self.resolve_link(&parsed, alias, ""),
                            LinkResolution::Resolved { ref target_key, .. } if target_key == &article.key
                        )
                    {
                        names.push(alias.clone());
                    }
                }
                let draft_tag = if article.draft { " · 草稿" } else { "" };
                for name in names {
                    items.push(CompletionItem {
                        apply: format!("{name}{closing}"),
                        label: name,
                        detail: format!("{} · {}{draft_tag}", article.title, article.key),
                        from,
                        to,
                        kind: CompletionKind::Article,
                    });
                }
            }
            return items;
        }

        // 4. Figure shortcodes: `{{ <fig id="...`
        let line_raw = &text[line_start..offset];
        if let Some(cap) = FIGURE_TRIGGER.captures(line_raw) {
            let typed = cap.get(1).unwrap().as_str();
            let start_byte = offset - typed.len();
            let tail: String = text[offset..]
                .chars()
                .take_while(|c| !matches!(c, '"' | '\r' | '\n'))
                .collect();
            let end_byte = offset + tail.len();
            let from = map.byte_to_utf16(text, start_byte);
            let to = map.byte_to_utf16(text, end_byte);
            return list_article_figures(&parsed.file, &self.content_root)
                .into_iter()
                .map(|fig| CompletionItem {
                    apply: fig.id.clone(),
                    label: fig.id,
                    detail: if fig.svg_exists {
                        "Typst 图形（已生成 SVG）".into()
                    } else {
                        "Typst 图形".into()
                    },
                    from,
                    to,
                    kind: CompletionKind::Figure,
                })
                .collect();
        }

        Vec::new()
    }

    pub fn hover(
        &self,
        key: &str,
        file: PathBuf,
        text: &str,
        cursor_utf16: usize,
    ) -> Option<HoverInfo> {
        let parsed = parse_article(key, file, text, 0);
        if let Some(cite) = parsed
            .citations
            .iter()
            .find(|c| cursor_utf16 >= c.from && cursor_utf16 <= c.to)
        {
            if let Some(entry) = self.reference_entries_for(&parsed).get(&cite.citekey) {
                let subtitle = [
                    entry.authors.as_str(),
                    entry.year.as_str(),
                    entry.container_title.as_str(),
                ]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
                let body = if entry.doi.is_empty() {
                    format!("引用键：{}", entry.citekey)
                } else {
                    format!("DOI: {} · 引用键：{}", entry.doi, entry.citekey)
                };
                return Some(HoverInfo {
                    from: cite.from,
                    to: cite.to,
                    title: entry.title.clone(),
                    subtitle,
                    body,
                    kind: "citation".into(),
                });
            }
        }
        if let Some(link) = parsed
            .wikilinks
            .iter()
            .find(|l| cursor_utf16 >= l.from && cursor_utf16 <= l.to)
        {
            if let LinkResolution::Resolved {
                target_key,
                heading,
            } = self.resolve_link(&parsed, &link.target, &link.heading)
            {
                let target = if target_key == parsed.key {
                    &parsed
                } else {
                    self.articles.get(&target_key)?
                };
                let subtitle = match heading {
                    Some(h) => format!(
                        "{}{} · 章节：{}",
                        target.key,
                        if target.draft { " · 草稿" } else { "" },
                        h.title
                    ),
                    None => format!(
                        "{}{}",
                        target.key,
                        if target.draft { " · 草稿" } else { "" }
                    ),
                };
                return Some(HoverInfo {
                    from: link.from,
                    to: link.to,
                    title: target.title.clone(),
                    subtitle,
                    body: target.description.clone(),
                    kind: "wikilink".into(),
                });
            }
        }
        if let Some(fig) = parsed
            .figures
            .iter()
            .find(|f| cursor_utf16 >= f.from && cursor_utf16 <= f.to)
        {
            let exists = Self::figure_path(&parsed, &fig.id).is_some_and(|p| p.is_file());
            return Some(HoverInfo {
                from: fig.from,
                to: fig.to,
                title: format!("figures/{}.typ", fig.id),
                subtitle: if exists {
                    "Typst 图形源文件".into()
                } else {
                    "缺少图形源文件".into()
                },
                body: format!("构建后生成 {}.svg", fig.id),
                kind: "figure".into(),
            });
        }
        if let Some(tag) = parsed
            .tag_spans
            .iter()
            .find(|t| cursor_utf16 >= t.from && cursor_utf16 <= t.to)
        {
            let label = self
                .tag_labels
                .get(&tag.value)
                .map(|zh| format!("{}（{zh}）", tag.value))
                .unwrap_or_else(|| tag.value.clone());
            let titles: Vec<&str> = self
                .articles
                .values()
                .filter(|a| a.tags.contains(&tag.value))
                .map(|a| a.title.as_str())
                .collect();
            return Some(HoverInfo {
                from: tag.from,
                to: tag.to,
                title: label,
                subtitle: format!("{} 篇文章使用", titles.len()),
                body: titles.into_iter().take(8).collect::<Vec<_>>().join(" / "),
                kind: "tag".into(),
            });
        }
        None
    }

    pub fn definition(
        &self,
        key: &str,
        file: PathBuf,
        text: &str,
        cursor_utf16: usize,
    ) -> Option<JumpTarget> {
        let parsed = parse_article(key, file, text, 0);
        if let Some(link) = parsed
            .wikilinks
            .iter()
            .find(|l| cursor_utf16 >= l.from && cursor_utf16 <= l.to)
        {
            if let LinkResolution::Resolved {
                target_key,
                heading,
            } = self.resolve_link(&parsed, &link.target, &link.heading)
            {
                let target = if target_key == parsed.key {
                    &parsed
                } else {
                    self.articles.get(&target_key)?
                };
                let (line, from) = match heading {
                    Some(h) => (h.line, h.from),
                    None => (target.title_line, target.title_from),
                };
                return Some(JumpTarget {
                    key: target.key.clone(),
                    line,
                    from,
                });
            }
        }
        if let Some(fig) = parsed
            .figures
            .iter()
            .find(|f| cursor_utf16 >= f.from && cursor_utf16 <= f.to)
        {
            let path = Self::figure_path(&parsed, &fig.id)?;
            if path.is_file() {
                let rel = path
                    .strip_prefix(&self.content_root)
                    .ok()?
                    .to_string_lossy()
                    .replace('\\', "/");
                return Some(JumpTarget {
                    key: rel,
                    line: 1,
                    from: 0,
                });
            }
        }
        None
    }
}
