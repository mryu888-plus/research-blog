//! Serializable data structures shared by the headless workbench core and
//! desktop/web clients.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceInfo {
    pub root: String,
    pub content_root: String,
    pub name: String,
    pub author: String,
    pub base_url: String,
    pub is_source_repo: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleSummary {
    pub key: String,
    pub slug: String,
    pub url_path: String,
    pub title: String,
    pub date: String,
    pub description: String,
    pub draft: bool,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub figure_count: usize,
    pub modified_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupNode {
    pub id: String,
    pub series_id: String,
    pub title: String,
    pub description: String,
    pub articles: Vec<ArticleSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesNode {
    pub id: String,
    pub title: String,
    pub description: String,
    pub articles: Vec<ArticleSummary>,
    pub groups: Vec<GroupNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTree {
    pub revision: String,
    pub series: Vec<SeriesNode>,
    pub unassigned: Vec<ArticleSummary>,
    pub all_articles: Vec<ArticleSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeadingInfo {
    pub title: String,
    pub id: String,
    pub explicit: bool,
    pub level: u8,
    pub line: usize,
    /// UTF-16 code unit offset (matches JavaScript / CodeMirror 6 offsets).
    pub from: usize,
    /// UTF-16 code unit offset (matches JavaScript / CodeMirror 6 offsets).
    pub to: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    /// UTF-16 start offset.
    pub from: usize,
    /// UTF-16 end offset.
    pub to: usize,
    pub line: usize,
    pub severity: DiagnosticSeverity,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FigureInfo {
    pub id: String,
    /// Relative key under `site/content/`, e.g. `posts/foo/figures/bar.typ`.
    pub typ_key: String,
    pub svg_exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CitationEntry {
    pub citekey: String,
    pub title: String,
    pub authors: String,
    pub year: String,
    pub container_title: String,
    pub doi: String,
    pub url: String,
    pub source_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CitationUsage {
    pub citekey: String,
    pub from: usize,
    pub to: usize,
    pub line: usize,
    pub resolved: bool,
    pub entry: Option<CitationEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BacklinkInfo {
    pub source_key: String,
    pub source_title: String,
    pub source_draft: bool,
    pub line: usize,
    pub excerpt: String,
    pub target_heading: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentPayload {
    pub key: String,
    pub path: String,
    pub language: String,
    pub content: String,
    pub revision: String,
    pub modified_ms: u64,
    pub title: String,
    pub draft: bool,
    pub url_path: String,
    pub figures: Vec<FigureInfo>,
    pub headings: Vec<HeadingInfo>,
    pub diagnostics: Vec<Diagnostic>,
    pub backlinks: Vec<BacklinkInfo>,
    pub citations: Vec<CitationUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentAnalysis {
    pub key: String,
    pub title: String,
    pub draft: bool,
    pub url_path: String,
    pub headings: Vec<HeadingInfo>,
    pub diagnostics: Vec<Diagnostic>,
    pub backlinks: Vec<BacklinkInfo>,
    pub citations: Vec<CitationUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    pub key: String,
    pub revision: String,
    pub modified_ms: u64,
    pub conflict: bool,
    pub disk_content: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CompletionKind {
    Article,
    Heading,
    Citation,
    Tag,
    Figure,
    Frontmatter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletionItem {
    pub label: String,
    pub detail: String,
    pub apply: String,
    /// UTF-16 replacement start offset.
    pub from: usize,
    /// UTF-16 replacement end offset.
    pub to: usize,
    pub kind: CompletionKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoverInfo {
    pub from: usize,
    pub to: usize,
    pub title: String,
    pub subtitle: String,
    pub body: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpTarget {
    /// Content-relative key (article `.md` or figure `.typ`).
    pub key: String,
    pub line: usize,
    pub from: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZenPayload {
    pub css: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewStatus {
    pub running: bool,
    pub url: Option<String>,
    pub port: Option<u16>,
    pub last_error: Option<String>,
    pub last_synced_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceChanges {
    pub articles_changed: Vec<String>,
    pub catalog_changed: bool,
    pub zen_changed: bool,
    pub references_changed: bool,
    pub config_changed: bool,
}

impl WorkspaceChanges {
    pub fn is_empty(&self) -> bool {
        self.articles_changed.is_empty()
            && !self.catalog_changed
            && !self.zen_changed
            && !self.references_changed
            && !self.config_changed
    }
}

/* =========================================================================
 * Stage 2 & 3 DTOs: Typst SVG, Site Check/Tools, References/Zotero, Resume, Style
 * ========================================================================= */

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypstCompileResult {
    pub ok: bool,
    pub svgs: Vec<String>,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolItem {
    pub name: String,
    pub required: String,
    pub found: Option<String>,
    pub source: String,
    pub path: Option<String>,
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsReport {
    pub tools: Vec<ToolItem>,
    pub cjk_font: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteCheckReport {
    pub ok: bool,
    pub pages: usize,
    pub links: usize,
    pub articles: usize,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CitationSiteRef {
    pub article_key: String,
    pub article_title: String,
    pub draft: bool,
    pub lines: Vec<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteReferenceItem {
    pub citekey: String,
    pub title: String,
    pub authors: String,
    pub year: String,
    pub container_title: String,
    pub doi: String,
    pub url: String,
    pub item_type: String,
    pub publisher: String,
    pub volume: String,
    pub issue: String,
    pub page: String,
    pub cited_by: Vec<CitationSiteRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceInput {
    pub citekey: String,
    pub title: String,
    pub authors: String,
    pub year: String,
    pub container_title: String,
    pub doi: String,
    pub url: String,
    pub item_type: String,
    pub publisher: String,
    pub volume: String,
    pub issue: String,
    pub page: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroStatus {
    pub running: bool,
    pub api_enabled: bool,
    pub port: u16,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroCollection {
    pub key: String,
    pub name: String,
    pub parent_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroAnnotation {
    pub key: String,
    pub parent_key: String,
    pub text: String,
    pub comment: String,
    pub page_label: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroItem {
    pub key: String,
    pub citekey: String,
    pub title: String,
    pub authors: String,
    pub year: String,
    pub item_type: String,
    pub container_title: String,
    pub doi: String,
    pub url: String,
    pub publisher: String,
    pub volume: String,
    pub issue: String,
    pub page: String,
    pub tags: Vec<String>,
    pub collections: Vec<String>,
    pub abstract_note: String,
    pub exported: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroLibraryPayload {
    pub collections: Vec<ZoteroCollection>,
    pub items: Vec<ZoteroItem>,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeFileInfo {
    pub name: String,
    pub path: String,
    pub is_primary: bool,
    pub modified_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeWorkspaceInfo {
    pub enabled_in_config: bool,
    pub has_profile_dir: bool,
    pub has_local_contact: bool,
    pub files: Vec<ResumeFileInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeDocument {
    pub name: String,
    pub path: String,
    pub content: String,
    pub revision: String,
    pub modified_ms: u64,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeExportResult {
    pub pdf_path: String,
    pub synced_about_page: bool,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZenPaletteInput {
    pub background: String,
    pub surface: String,
    pub raised: String,
    pub border: String,
    pub edge: String,
    pub ink: String,
    pub secondary: String,
    pub muted: String,
    pub accent: String,
    pub accent_muted: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZenStyleModel {
    pub name: String,
    pub version: String,
    pub page_width: f64,
    pub reading_width: f64,
    pub article_width: f64,
    pub body_line_height: f64,
    pub article_line_height: f64,
    pub radius_small: f64,
    pub radius_medium: f64,
    pub radius_large: f64,
    pub feedback_ms: f64,
    pub figure_fine_pt: f64,
    pub figure_strong_pt: f64,
    pub figure_label_pt: f64,
    pub figure_margin_pt: f64,
    pub graphite: ZenPaletteInput,
    pub paper: ZenPaletteInput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContrastCheck {
    pub label: String,
    pub ratio: f64,
    pub pass_aa: bool,
    pub pass_aaa: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZenStylePreview {
    pub css: String,
    pub error: Option<String>,
    pub graphite_contrasts: Vec<ContrastCheck>,
    pub paper_contrasts: Vec<ContrastCheck>,
}
