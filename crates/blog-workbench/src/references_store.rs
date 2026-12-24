//! Public bibliography (`site/data/references.json`) management and loopback-only
//! Zotero Local API integration (`http://127.0.0.1:23119/api/`).
//!
//! Security boundary:
//! - Only loopback HTTP (`127.0.0.1`) with zero redirects is ever contacted.
//! - Only the 13 allowlisted CSL public fields are ever written to `references.json`.
//! - Attachments, local file paths, Zotero DB paths, and raw annotations never enter `references.json`.

use crate::index::WorkspaceIndex;
use crate::models::{
    CitationSiteRef, ReferenceInput, SiteReferenceItem, ZoteroAnnotation, ZoteroCollection,
    ZoteroItem, ZoteroLibraryPayload, ZoteroStatus,
};
use anyhow::{anyhow, bail, Result};
use blog_site::editor_server::collections::{self, safe_path};
use blog_site::references::validate_snapshot;
use blog_site::zotero;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static CITEKEY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^[^\s@;,\[\]{}<>"\\]{1,200}$"#).unwrap());
static YEAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b([12][0-9]{3})\b").unwrap());
static EXTRA_CITEKEY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?im)^\s*(?:Citation Key|BibTeX Key)\s*:\s*(\S+)\s*$").unwrap());
static ZOTERO_KEY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[23456789ABCDEFGHIJKLMNPQRSTUVWXYZ]{8}$").unwrap());
static LIBRARY_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(users|groups)/(0|[1-9][0-9]*)$").unwrap());

fn zotero_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(2))
        .timeout_read(Duration::from_secs(6))
        .build()
}

fn validate_library_path(library_path: &str) -> Result<&str> {
    let trimmed = library_path.trim().trim_matches('/');
    if !LIBRARY_PATH_RE.is_match(trimmed) || trimmed == "groups/0" {
        bail!("文献库路径必须是 users/0 或 groups/<编号>。");
    }
    Ok(trimmed)
}

fn clean_text(raw: &str, max_chars: usize) -> String {
    raw.chars()
        .filter(|c| !((*c as u32) < 0x20 && !matches!(*c, '\n' | '\r' | '\t')))
        .take(max_chars)
        .collect::<String>()
        .trim()
        .to_string()
}

fn public_web_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return None;
    }
    if trimmed.contains('@')
        || lower.contains("://localhost")
        || lower.contains("://127.0.0.1")
        || lower.contains("://[::1]")
    {
        return None;
    }
    Some(trimmed.to_string())
}

fn parse_authors_input(raw: &str) -> Vec<Value> {
    raw.split([';', '；', '、', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|part| {
            if let Some((family, given)) = part.split_once(',') {
                let mut m = Map::new();
                m.insert("family".into(), Value::String(clean_text(family, 150)));
                let g = clean_text(given, 150);
                if !g.is_empty() {
                    m.insert("given".into(), Value::String(g));
                }
                Value::Object(m)
            } else {
                let mut m = Map::new();
                m.insert("literal".into(), Value::String(clean_text(part, 200)));
                Value::Object(m)
            }
        })
        .collect()
}

fn format_csl_authors(item: &Map<String, Value>) -> String {
    item.get("author")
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
                    let full = [given, family]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");
                    (!full.is_empty()).then_some(full)
                })
                .collect::<Vec<_>>()
                .join("、")
        })
        .unwrap_or_default()
}

fn format_csl_year(item: &Map<String, Value>) -> String {
    item.get("issued")
        .and_then(|i| i.get("date-parts"))
        .and_then(|p| p.get(0))
        .and_then(|d| d.get(0))
        .map(|v| match v {
            Value::Number(n) => n.to_string(),
            Value::String(s) => s.clone(),
            _ => String::new(),
        })
        .unwrap_or_default()
}

fn input_to_csl(input: &ReferenceInput) -> Result<Map<String, Value>> {
    let citekey = input.citekey.trim();
    if !CITEKEY_RE.is_match(citekey) {
        bail!("引用键无效：不能包含空格或 @ ; , [ ] 等符号。");
    }
    let title = clean_text(&input.title, 2000);
    if title.is_empty() {
        bail!("文献标题不能为空。");
    }
    let mut item = Map::new();
    item.insert("id".into(), Value::String(citekey.to_string()));
    item.insert("citekey".into(), Value::String(citekey.to_string()));
    item.insert("title".into(), Value::String(title));

    let authors = parse_authors_input(&input.authors);
    if !authors.is_empty() {
        item.insert("author".into(), Value::Array(authors));
    }
    if let Ok(year) = input.year.trim().parse::<i64>() {
        if (1000..=2999).contains(&year) {
            item.insert("issued".into(), json!({ "date-parts": [[year]] }));
        }
    }
    for (field, raw) in [
        ("type", input.item_type.as_str()),
        ("container-title", input.container_title.as_str()),
        ("DOI", input.doi.as_str()),
        ("volume", input.volume.as_str()),
        ("issue", input.issue.as_str()),
        ("page", input.page.as_str()),
        ("publisher", input.publisher.as_str()),
    ] {
        let cleaned = clean_text(raw, 1000);
        if !cleaned.is_empty() {
            item.insert(field.into(), Value::String(cleaned));
        }
    }
    if let Some(url) = public_web_url(&input.url) {
        item.insert("URL".into(), Value::String(url));
    }
    Ok(item)
}

fn load_snapshot_items(site_dir: &Path) -> Result<BTreeMap<String, Map<String, Value>>> {
    let file = safe_path(site_dir, &["data", "references.json"])?;
    if !file.is_file() {
        return Ok(BTreeMap::new());
    }
    let text = fs::read_to_string(&file)?;
    let parsed: Value = serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(&text))
        .map_err(|e| anyhow!("references.json 不是有效的 JSON：{e}"))?;
    let validated = validate_snapshot(&parsed)?;
    Ok(validated.into_iter().collect())
}

fn write_snapshot_items(
    site_dir: &Path,
    items: &BTreeMap<String, Map<String, Value>>,
) -> Result<()> {
    let file = safe_path(site_dir, &["data", "references.json"])?;
    let dir = file.parent().unwrap();
    fs::create_dir_all(dir)?;
    let lock = safe_path(dir, &["references.json.lock"])?;
    let handle = match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lock)
    {
        Ok(h) => h,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            bail!("另一个窗口正在写入 references.json，请稍后重试。")
        }
        Err(e) => return Err(e.into()),
    };
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let temp = safe_path(
        dir,
        &[&format!("references-{}-{stamp}.tmp", std::process::id())],
    )?;
    let write_res = (|| -> Result<()> {
        let list: Vec<Value> = items.values().cloned().map(Value::Object).collect();
        let snapshot = json!({
            "version": 1,
            "items": list,
        });
        validate_snapshot(&snapshot)?;
        let formatted = serde_json::to_string_pretty(&snapshot)? + "\n";
        fs::write(&temp, formatted)?;
        fs::rename(&temp, &file)?;
        Ok(())
    })();
    if temp.exists() {
        let _ = fs::remove_file(&temp);
    }
    drop(handle);
    let _ = fs::remove_file(&lock);
    write_res
}

pub fn list_site_references(
    site_dir: &Path,
    index: &WorkspaceIndex,
) -> Result<Vec<SiteReferenceItem>> {
    let items = load_snapshot_items(site_dir)?;

    // Build reverse map: citekey -> articles citing it.
    let mut cited_map: HashMap<String, Vec<CitationSiteRef>> = HashMap::new();
    for summary in index.post_summaries() {
        let Some(parsed) = index.get(&summary.key) else {
            continue;
        };
        let mut per_key_lines: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for cite in &parsed.citations {
            let lines = per_key_lines.entry(cite.citekey.clone()).or_default();
            if !lines.contains(&cite.line) {
                lines.push(cite.line);
            }
        }
        for (citekey, lines) in per_key_lines {
            cited_map.entry(citekey).or_default().push(CitationSiteRef {
                article_key: parsed.key.clone(),
                article_title: parsed.title.clone(),
                draft: parsed.draft,
                lines,
            });
        }
    }

    let get_str = |item: &Map<String, Value>, key: &str| {
        item.get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };

    let mut result: Vec<SiteReferenceItem> = items
        .into_iter()
        .map(|(citekey, item)| {
            let mut cited_by = cited_map.remove(&citekey).unwrap_or_default();
            cited_by.sort_by(|a, b| a.article_title.cmp(&b.article_title));
            SiteReferenceItem {
                title: get_str(&item, "title"),
                authors: format_csl_authors(&item),
                year: format_csl_year(&item),
                container_title: get_str(&item, "container-title"),
                doi: get_str(&item, "DOI"),
                url: get_str(&item, "URL"),
                item_type: get_str(&item, "type"),
                publisher: get_str(&item, "publisher"),
                volume: get_str(&item, "volume"),
                issue: get_str(&item, "issue"),
                page: get_str(&item, "page"),
                citekey,
                cited_by,
            }
        })
        .collect();
    result.sort_by(|a, b| a.citekey.cmp(&b.citekey));
    Ok(result)
}

pub fn upsert_site_reference(site_dir: &Path, input: &ReferenceInput) -> Result<String> {
    let mut items = load_snapshot_items(site_dir)?;
    let csl = input_to_csl(input)?;
    let key = csl["citekey"].as_str().unwrap().to_string();
    items.insert(key.clone(), csl);
    write_snapshot_items(site_dir, &items)?;
    Ok(key)
}

pub fn delete_site_reference(site_dir: &Path, citekey: &str) -> Result<bool> {
    let mut items = load_snapshot_items(site_dir)?;
    let removed = items.remove(citekey.trim()).is_some();
    if removed {
        write_snapshot_items(site_dir, &items)?;
    }
    Ok(removed)
}

pub fn zotero_status(port: u16) -> ZoteroStatus {
    let map = zotero::status(port);
    let running = map.get("running").and_then(Value::as_bool).unwrap_or(false);
    let api_enabled = map
        .get("apiEnabled")
        .or_else(|| map.get("localApiEnabled"))
        .or_else(|| map.get("api"))
        .and_then(Value::as_bool)
        .unwrap_or(running);
    // Double-check `/api/` response directly so status accurately reports API readiness.
    let api_ok = if running || api_enabled {
        let url = format!("http://127.0.0.1:{port}/api/users/0/collections?limit=1");
        matches!(
            zotero_agent().get(&url).call(),
            Ok(resp) if (200..300).contains(&resp.status())
        )
    } else {
        false
    };
    let message = if api_ok {
        format!("已连接本机 Zotero Local API (127.0.0.1:{port})")
    } else if running {
        "检测到 Zotero 正在运行，请在 Zotero 设置 → 高级 中开启「允许本机其他程序与 Zotero 通信」。"
            .into()
    } else {
        format!("未检测到本机 Zotero (127.0.0.1:{port})，请先启动 Zotero 并开启本地 API。")
    };
    ZoteroStatus {
        running: running || api_ok,
        api_enabled: api_ok,
        port,
        message,
    }
}

fn csl_type_for_zotero(item_type: &str) -> &'static str {
    match item_type {
        "journalArticle" => "article-journal",
        "conferencePaper" => "paper-conference",
        "book" => "book",
        "bookSection" => "chapter",
        "thesis" => "thesis",
        "report" => "report",
        "webpage" => "webpage",
        "preprint" => "article",
        "manuscript" => "manuscript",
        "newspaperArticle" => "article-newspaper",
        "magazineArticle" => "article-magazine",
        "patent" => "patent",
        "computerProgram" => "software",
        "dataset" => "dataset",
        "presentation" => "speech",
        "encyclopediaArticle" => "entry-encyclopedia",
        _ => "article",
    }
}

fn zotero_get_json(url: &str) -> Result<Value> {
    let response = zotero_agent()
        .get(url)
        .set("Zotero-API-Version", "3")
        .call()
        .map_err(|e| anyhow!("无法连接本机 Zotero API：{e}"))?;
    let body = response.into_string()?;
    serde_json::from_str(&body).map_err(|e| anyhow!("Zotero 返回内容无法解析：{e}"))
}

fn extract_zotero_citekey(key: &str, data: &Map<String, Value>) -> String {
    let extra = data.get("extra").and_then(Value::as_str).unwrap_or("");
    if let Some(cap) = EXTRA_CITEKEY_RE.captures(extra) {
        let candidate = cap[1].trim();
        if CITEKEY_RE.is_match(candidate) {
            return candidate.to_string();
        }
    }
    for field in ["citationKey", "citekey", "citation-key"] {
        if let Some(candidate) = data.get(field).and_then(Value::as_str) {
            let trimmed = candidate.trim();
            if CITEKEY_RE.is_match(trimmed) {
                return trimmed.to_string();
            }
        }
    }
    format!("zotero-{key}")
}

fn format_zotero_creators(data: &Map<String, Value>) -> String {
    data.get("creators")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter(|c| {
                    c.get("creatorType")
                        .and_then(Value::as_str)
                        .is_none_or(|t| matches!(t, "author" | "editor" | "inventor"))
                })
                .filter_map(|c| {
                    if let Some(name) = c.get("name").and_then(Value::as_str) {
                        let t = clean_text(name, 150);
                        if !t.is_empty() {
                            return Some(t);
                        }
                    }
                    let first = c.get("firstName").and_then(Value::as_str).unwrap_or("");
                    let last = c.get("lastName").and_then(Value::as_str).unwrap_or("");
                    let joined = [first, last]
                        .into_iter()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");
                    (!joined.is_empty()).then_some(joined)
                })
                .collect::<Vec<_>>()
                .join("、")
        })
        .unwrap_or_default()
}

pub fn zotero_fetch_library(
    site_dir: &Path,
    port: u16,
    library_path: &str,
    query: &str,
) -> Result<ZoteroLibraryPayload> {
    let lib = validate_library_path(library_path)?;
    let exported_keys: HashSet<String> = load_snapshot_items(site_dir)
        .unwrap_or_default()
        .into_keys()
        .collect();

    let col_url = format!("http://127.0.0.1:{port}/api/{lib}/collections?limit=100");
    let raw_cols = zotero_get_json(&col_url)?;
    let collections: Vec<ZoteroCollection> = raw_cols
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let data = entry.get("data").and_then(Value::as_object)?;
            let key = entry
                .get("key")
                .or_else(|| data.get("key"))
                .and_then(Value::as_str)?
                .to_string();
            let name = data
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("未命名分类")
                .to_string();
            let parent_key = data
                .get("parentCollection")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            Some(ZoteroCollection {
                key,
                name,
                parent_key,
            })
        })
        .collect();

    let mut items_url = format!(
        "http://127.0.0.1:{port}/api/{lib}/items/top?limit=100&sort=dateModified&direction=desc"
    );
    let q = query.trim();
    if !q.is_empty() {
        let encoded: String = q
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect();
        items_url.push_str(&format!("&q={encoded}"));
    }
    let raw_items = zotero_get_json(&items_url)?;
    let items: Vec<ZoteroItem> = raw_items
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let data = entry.get("data").and_then(Value::as_object)?;
            let item_type = data.get("itemType").and_then(Value::as_str).unwrap_or("");
            if matches!(item_type, "attachment" | "note" | "annotation") {
                return None;
            }
            let key = entry
                .get("key")
                .or_else(|| data.get("key"))
                .and_then(Value::as_str)?
                .to_string();
            let citekey = extract_zotero_citekey(&key, data);
            let title = clean_text(
                data.get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("无标题"),
                500,
            );
            let date_str = data.get("date").and_then(Value::as_str).unwrap_or("");
            let year = YEAR_RE
                .captures(date_str)
                .map(|c| c[1].to_string())
                .unwrap_or_default();
            let container_title = [
                "publicationTitle",
                "bookTitle",
                "proceedingsTitle",
                "websiteTitle",
            ]
            .into_iter()
            .find_map(|f| {
                data.get(f)
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or_default()
            .to_string();
            let tags = data
                .get("tags")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|t| {
                            t.get("tag")
                                .and_then(Value::as_str)
                                .or_else(|| t.as_str())
                                .map(str::to_string)
                        })
                        .collect()
                })
                .unwrap_or_default();
            let cols = data
                .get("collections")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|c| c.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let get = |f: &str| {
                data.get(f)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .to_string()
            };
            let exported = exported_keys.contains(&citekey);
            Some(ZoteroItem {
                key,
                citekey,
                title,
                authors: format_zotero_creators(data),
                year,
                item_type: csl_type_for_zotero(item_type).into(),
                container_title,
                doi: get("DOI"),
                url: public_web_url(&get("url")).unwrap_or_default(),
                publisher: get("publisher"),
                volume: get("volume"),
                issue: get("issue"),
                page: get("pages"),
                tags,
                collections: cols,
                abstract_note: clean_text(&get("abstractNote"), 2000),
                exported,
            })
        })
        .collect();

    let total = items.len();
    Ok(ZoteroLibraryPayload {
        collections,
        items,
        total,
    })
}

pub fn zotero_fetch_annotations(
    port: u16,
    library_path: &str,
    item_key: &str,
) -> Result<Vec<ZoteroAnnotation>> {
    let lib = validate_library_path(library_path)?;
    if !ZOTERO_KEY_RE.is_match(item_key) {
        bail!("无效的 Zotero 条目键。");
    }
    let children_url =
        format!("http://127.0.0.1:{port}/api/{lib}/items/{item_key}/children?limit=100");
    let children = zotero_get_json(&children_url)?;
    let mut annotations = Vec::new();

    for child in children.as_array().into_iter().flatten() {
        let Some(data) = child.get("data").and_then(Value::as_object) else {
            continue;
        };
        if data.get("itemType").and_then(Value::as_str) != Some("attachment") {
            continue;
        }
        let Some(att_key) = child
            .get("key")
            .or_else(|| data.get("key"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        if !ZOTERO_KEY_RE.is_match(att_key) {
            continue;
        }
        let ann_url =
            format!("http://127.0.0.1:{port}/api/{lib}/items/{att_key}/children?limit=100");
        let Ok(raw_anns) = zotero_get_json(&ann_url) else {
            continue;
        };
        for ann in raw_anns.as_array().into_iter().flatten() {
            let Some(ad) = ann.get("data").and_then(Value::as_object) else {
                continue;
            };
            if ad.get("itemType").and_then(Value::as_str) != Some("annotation") {
                continue;
            }
            let key = ann
                .get("key")
                .or_else(|| ad.get("key"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            annotations.push(ZoteroAnnotation {
                key,
                parent_key: att_key.to_string(),
                text: clean_text(
                    ad.get("annotationText")
                        .and_then(Value::as_str)
                        .unwrap_or(""),
                    2000,
                ),
                comment: clean_text(
                    ad.get("annotationComment")
                        .and_then(Value::as_str)
                        .unwrap_or(""),
                    2000,
                ),
                page_label: clean_text(
                    ad.get("annotationPageLabel")
                        .and_then(Value::as_str)
                        .unwrap_or(""),
                    40,
                ),
                color: clean_text(
                    ad.get("annotationColor")
                        .and_then(Value::as_str)
                        .unwrap_or(""),
                    20,
                ),
            });
        }
    }
    Ok(annotations)
}

pub fn zotero_export_item(site_dir: &Path, item: &ZoteroItem) -> Result<String> {
    let input = ReferenceInput {
        citekey: item.citekey.clone(),
        title: item.title.clone(),
        authors: item.authors.clone(),
        year: item.year.clone(),
        container_title: item.container_title.clone(),
        doi: item.doi.clone(),
        url: item.url.clone(),
        item_type: item.item_type.clone(),
        publisher: item.publisher.clone(),
        volume: item.volume.clone(),
        issue: item.issue.clone(),
        page: item.page.clone(),
    };
    upsert_site_reference(site_dir, &input)
}

pub fn create_reading_note_from_reference(
    content_root: &Path,
    site_dir: &Path,
    item: &ZoteroItem,
    annotations: &[ZoteroAnnotation],
    target_id: Option<&str>,
) -> Result<String> {
    // Export allowlisted metadata first so `[@citekey]` resolves immediately.
    let citekey = zotero_export_item(site_dir, item)?;
    let title = format!(
        "阅读笔记：{}",
        item.title.chars().take(60).collect::<String>()
    );
    let created = collections::create_article(content_root, &title, target_id)?;

    let mut body = String::new();
    let date = chrono::Local::now().format("%Y-%m-%d");
    let quoted_title = serde_json::to_string(&title)?.replace('+', "\\u002b");
    let desc_raw = [
        item.authors.as_str(),
        item.year.as_str(),
        item.container_title.as_str(),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    let quoted_desc = serde_json::to_string(&desc_raw)?.replace('+', "\\u002b");
    body.push_str(&format!(
        "+++\ntitle = {quoted_title}\ndate = {date}\ndescription = {quoted_desc}\ndraft = true\n\n[taxonomies]\ntags = [\"reading-notes\"]\n+++\n\n"
    ));
    body.push_str(&format!("## 文献概览\n\n- 原文：[@{citekey}]\n"));
    if !item.authors.is_empty() {
        body.push_str(&format!("- 作者：{}\n", item.authors));
    }
    if !item.year.is_empty() {
        body.push_str(&format!("- 年份：{}\n", item.year));
    }
    if !item.container_title.is_empty() {
        body.push_str(&format!("- 出处：{}\n", item.container_title));
    }
    if !item.abstract_note.is_empty() {
        body.push_str(&format!("\n## 摘要\n\n{}\n", item.abstract_note));
    }
    body.push_str("\n## 摘录与批注\n\n");
    if annotations.is_empty() {
        body.push_str("暂无 Zotero 批注，可在此直接记录核心论点与推导。\n");
    } else {
        for ann in annotations {
            let page_tag = if ann.page_label.is_empty() {
                String::new()
            } else {
                format!("（p. {}）", ann.page_label)
            };
            if !ann.text.is_empty() {
                body.push_str(&format!(
                    "> {}{page_tag}\n\n",
                    ann.text.replace('\n', "\n> ")
                ));
            }
            if !ann.comment.is_empty() {
                body.push_str(&format!("{}\n\n", ann.comment));
            }
        }
    }
    body.push_str("## 我的问题与思考\n\n");
    fs::write(&created.file, body)?;
    Ok(created.key)
}
