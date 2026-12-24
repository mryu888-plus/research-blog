//! Headless blog workspace: catalog, articles, figures, ZEN styling, atomic
//! saves with conflict detection, and external file change polling.

use crate::index::{list_article_figures, parse_article, WorkspaceIndex};
use crate::models::{
    ArticleSummary, CatalogTree, CompletionItem, DocumentAnalysis, DocumentPayload, FigureInfo,
    GroupNode, HoverInfo, JumpTarget, ReferenceInput, ResumeDocument, ResumeExportResult,
    ResumeWorkspaceInfo, SaveResult, SeriesNode, SiteCheckReport, SiteReferenceItem, ToolsReport,
    TypstCompileResult, WorkspaceChanges, WorkspaceInfo, ZenPayload, ZenStyleModel,
    ZenStylePreview, ZoteroAnnotation, ZoteroItem, ZoteroLibraryPayload, ZoteroStatus,
};
use crate::{references_store, resume, site_ops, style, typst_ops};
use anyhow::{anyhow, bail, Result};
use blog_site::editor_server::collections::{
    self, catalog_revision, read_catalog, safe_path, Expected,
};
use blog_site::editor_server::js::JsValue;
use blog_site::{init, paths, site, zen};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

type FileStamp = (u128, u64);

#[derive(Default, PartialEq, Eq)]
struct FileSnapshot {
    articles: BTreeMap<String, FileStamp>,
    catalog: Option<FileStamp>,
    references: Option<FileStamp>,
    config: Option<FileStamp>,
    zen: Option<FileStamp>,
}

fn file_stamp(path: &Path) -> Option<FileStamp> {
    let meta = fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    Some((mtime, meta.len()))
}

fn modified_ms(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64)
}

pub fn content_revision(text: &str) -> String {
    hex::encode(Sha256::digest(text.as_bytes()))
}

fn scan_snapshot(root: &Path, site_dir: &Path, content_root: &Path) -> FileSnapshot {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, FileStamp>) {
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
                walk(base, &path, out);
            } else if meta.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("typ"))
            {
                if let Ok(rel) = path.strip_prefix(base) {
                    let key = rel.to_string_lossy().replace('\\', "/");
                    if let Some(stamp) = file_stamp(&path) {
                        out.insert(key, stamp);
                    }
                }
            }
        }
    }
    let mut articles = BTreeMap::new();
    walk(content_root, content_root, &mut articles);
    FileSnapshot {
        articles,
        catalog: file_stamp(&site_dir.join("data").join("collections.json")),
        references: file_stamp(&site_dir.join("data").join("references.json")),
        config: file_stamp(&site_dir.join("config.toml")),
        zen: file_stamp(&root.join("ZEN.md")),
    }
}

fn atomic_write(file: &Path, text: &str) -> Result<()> {
    let parent = file
        .parent()
        .ok_or_else(|| anyhow!("无效的文件路径：{}", file.display()))?;
    fs::create_dir_all(parent)?;
    let mut random = [0u8; 8];
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    for (i, b) in random.iter_mut().enumerate() {
        *b = ((stamp >> ((i % 8) * 8)) & 0xff) as u8 ^ (std::process::id() as u8);
    }
    let temp = parent.join(format!(
        ".{}.{}.tmp",
        file.file_name().and_then(|n| n.to_str()).unwrap_or("draft"),
        hex::encode(random)
    ));
    let write_res = (|| -> Result<()> {
        fs::write(&temp, text)?;
        fs::rename(&temp, file)?;
        Ok(())
    })();
    if write_res.is_err() && temp.exists() {
        let _ = fs::remove_file(&temp);
    }
    write_res
}

pub struct Workspace {
    root: PathBuf,
    site_dir: PathBuf,
    content_root: PathBuf,
    index: WorkspaceIndex,
    snapshot: FileSnapshot,
}

impl Workspace {
    pub fn open(root: &Path) -> Result<Self> {
        let root = paths::absolute(root)?;
        let site_dir = root.join("site");
        if !site_dir.join("config.toml").is_file() {
            bail!(
                "{} 里没有 site/config.toml，请打开 Research Blog 博客根目录。",
                root.display()
            );
        }
        let content_root = site_dir.join("content");
        if !content_root.is_dir() {
            bail!("{} 里缺少 site/content 目录。", root.display());
        }
        let index = WorkspaceIndex::scan(&site_dir);
        let snapshot = scan_snapshot(&root, &site_dir, &content_root);
        Ok(Self {
            root,
            site_dir,
            content_root,
            index,
            snapshot,
        })
    }

    pub fn init_new(dest: &Path, name: &str, author: &str, url: &str) -> Result<Self> {
        init::initialize(dest, name, url, author, false)?;
        Self::open(dest)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn site_dir(&self) -> &Path {
        &self.site_dir
    }

    pub fn content_root(&self) -> &Path {
        &self.content_root
    }

    pub fn info(&self) -> Result<WorkspaceInfo> {
        let config = site::read_config(&self.site_dir)?;
        let name = config
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("研究手记")
            .to_string();
        let base_url = config
            .get("base_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let author = config
            .get("extra")
            .and_then(|v| v.as_table())
            .and_then(|e| e.get("author"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let is_source_repo = self
            .root
            .join("crates")
            .join("blogctl")
            .join("Cargo.toml")
            .is_file();
        Ok(WorkspaceInfo {
            root: self.root.to_string_lossy().into_owned(),
            content_root: self.content_root.to_string_lossy().into_owned(),
            name,
            author,
            base_url,
            is_source_repo,
        })
    }

    pub fn rescan(&mut self) {
        self.index.rescan();
        self.snapshot = scan_snapshot(&self.root, &self.site_dir, &self.content_root);
    }

    pub fn catalog_tree(&self) -> Result<CatalogTree> {
        let data = read_catalog(&self.content_root)?;
        let revision = catalog_revision(&data);
        let mut all_articles = self.index.post_summaries();
        all_articles.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.title.cmp(&b.title)));
        let by_key: HashMap<String, ArticleSummary> = all_articles
            .iter()
            .cloned()
            .map(|a| (a.key.clone(), a))
            .collect();

        let mut assigned = HashSet::new();
        let mut series_nodes = Vec::new();
        let raw_series = data
            .prop("series")
            .and_then(JsValue::as_array)
            .cloned()
            .unwrap_or_default();

        for series in raw_series {
            let sid = series
                .prop("id")
                .and_then(JsValue::as_str)
                .unwrap_or_default()
                .to_string();
            let title = series
                .prop("title")
                .and_then(JsValue::as_str)
                .unwrap_or_default()
                .to_string();
            let description = series
                .prop("description")
                .and_then(JsValue::as_str)
                .unwrap_or_default()
                .to_string();
            let mut series_articles = Vec::new();
            for key_val in series
                .prop("articles")
                .and_then(JsValue::as_array)
                .into_iter()
                .flatten()
            {
                if let Some(key) = key_val.as_str() {
                    if let Some(summary) = by_key.get(key) {
                        assigned.insert(key.to_string());
                        series_articles.push(summary.clone());
                    }
                }
            }
            let mut group_nodes = Vec::new();
            for group in series
                .prop("groups")
                .and_then(JsValue::as_array)
                .into_iter()
                .flatten()
            {
                let gid = group
                    .prop("id")
                    .and_then(JsValue::as_str)
                    .unwrap_or_default()
                    .to_string();
                let gtitle = group
                    .prop("title")
                    .and_then(JsValue::as_str)
                    .unwrap_or_default()
                    .to_string();
                let gdesc = group
                    .prop("description")
                    .and_then(JsValue::as_str)
                    .unwrap_or_default()
                    .to_string();
                let mut group_articles = Vec::new();
                for key_val in group
                    .prop("articles")
                    .and_then(JsValue::as_array)
                    .into_iter()
                    .flatten()
                {
                    if let Some(key) = key_val.as_str() {
                        if let Some(summary) = by_key.get(key) {
                            assigned.insert(key.to_string());
                            group_articles.push(summary.clone());
                        }
                    }
                }
                group_nodes.push(GroupNode {
                    id: gid,
                    series_id: sid.clone(),
                    title: gtitle,
                    description: gdesc,
                    articles: group_articles,
                });
            }
            series_nodes.push(SeriesNode {
                id: sid,
                title,
                description,
                articles: series_articles,
                groups: group_nodes,
            });
        }

        let unassigned = all_articles
            .iter()
            .filter(|a| !assigned.contains(&a.key))
            .cloned()
            .collect();

        Ok(CatalogTree {
            revision,
            series: series_nodes,
            unassigned,
            all_articles,
        })
    }

    pub fn create_series(&mut self, title: &str, description: &str) -> Result<String> {
        let created = collections::create_series(&self.content_root, title, description)?;
        self.snapshot = scan_snapshot(&self.root, &self.site_dir, &self.content_root);
        Ok(created
            .prop("id")
            .and_then(JsValue::as_str)
            .unwrap_or_default()
            .to_string())
    }

    pub fn create_group(
        &mut self,
        series_id: &str,
        title: &str,
        description: &str,
    ) -> Result<String> {
        let created = collections::create_group(&self.content_root, series_id, title, description)?;
        self.snapshot = scan_snapshot(&self.root, &self.site_dir, &self.content_root);
        Ok(created
            .prop("id")
            .and_then(JsValue::as_str)
            .unwrap_or_default()
            .to_string())
    }

    pub fn rename_container(
        &mut self,
        target_id: &str,
        title: &str,
        description: Option<&str>,
    ) -> Result<()> {
        collections::rename_container(&self.content_root, target_id, title, description)?;
        self.snapshot = scan_snapshot(&self.root, &self.site_dir, &self.content_root);
        Ok(())
    }

    pub fn create_article(&mut self, title: &str, target_id: Option<&str>) -> Result<String> {
        let created = collections::create_article(&self.content_root, title, target_id)?;
        self.rescan();
        Ok(created.key)
    }

    pub fn assign_article(
        &mut self,
        key: &str,
        target_id: Option<&str>,
        before_key: Option<Option<&str>>,
        expected_revision: Option<&str>,
    ) -> Result<()> {
        let expected_val = expected_revision.map(|r| JsValue::String(r.to_string()));
        let expected = match expected_val.as_ref() {
            Some(v) => Expected::Revision(v),
            None => Expected::Any,
        };
        collections::assign_article(&self.content_root, key, target_id, before_key, expected)?;
        self.snapshot = scan_snapshot(&self.root, &self.site_dir, &self.content_root);
        Ok(())
    }

    pub fn move_article(&mut self, key: &str, delta: i64) -> Result<()> {
        collections::move_article(&self.content_root, key, delta)?;
        self.snapshot = scan_snapshot(&self.root, &self.site_dir, &self.content_root);
        Ok(())
    }

    fn resolve_document_path(&self, key: &str) -> Result<(PathBuf, &'static str)> {
        if key == "ZEN.md" {
            let file = safe_path(&self.root, &["ZEN.md"])?;
            return Ok((file, "markdown"));
        }
        let file = safe_path(&self.content_root, &[key])?;
        let language = match file.extension().and_then(|e| e.to_str()) {
            Some(ext) if ext.eq_ignore_ascii_case("md") => "markdown",
            Some(ext) if ext.eq_ignore_ascii_case("typ") => "typst",
            Some(ext) if ext.eq_ignore_ascii_case("toml") => "toml",
            _ => bail!("仅支持编辑 Markdown、Typst 或 ZEN.md 文件。"),
        };
        Ok((file, language))
    }

    pub fn read_document(&mut self, key: &str) -> Result<DocumentPayload> {
        let (file, language) = self.resolve_document_path(key)?;
        if !file.is_file() {
            bail!("文件不存在：{key}");
        }
        let bytes = fs::read(&file)?;
        let content = String::from_utf8_lossy(&bytes).into_owned();
        let revision = content_revision(&content);
        let mtime = modified_ms(&file);

        if language == "markdown" && key != "ZEN.md" {
            self.index
                .update_article(key, file.clone(), &content, mtime);
            let parsed = parse_article(key, file.clone(), &content, mtime);
            let figures = list_article_figures(&file, &self.content_root);
            let diagnostics = self.index.diagnostics_for(&parsed);
            let backlinks = self.index.backlinks_for(key);
            let citations = self.index.citations_for(&parsed);
            Ok(DocumentPayload {
                key: key.to_string(),
                path: file.to_string_lossy().into_owned(),
                language: language.into(),
                content,
                revision,
                modified_ms: mtime,
                title: parsed.title,
                draft: parsed.draft,
                url_path: parsed.url_path,
                figures,
                headings: parsed.headings,
                diagnostics,
                backlinks,
                citations,
            })
        } else {
            Ok(DocumentPayload {
                key: key.to_string(),
                path: file.to_string_lossy().into_owned(),
                language: language.into(),
                content,
                revision,
                modified_ms: mtime,
                title: key.to_string(),
                draft: false,
                url_path: String::new(),
                figures: Vec::new(),
                headings: Vec::new(),
                diagnostics: Vec::new(),
                backlinks: Vec::new(),
                citations: Vec::new(),
            })
        }
    }

    pub fn save_document(
        &mut self,
        key: &str,
        content: &str,
        expected_revision: Option<&str>,
        force: bool,
    ) -> Result<SaveResult> {
        let (file, language) = self.resolve_document_path(key)?;
        if !force {
            if let Some(expected) = expected_revision {
                if file.is_file() {
                    let disk_bytes = fs::read(&file)?;
                    let disk = String::from_utf8_lossy(&disk_bytes).into_owned();
                    let disk_rev = content_revision(&disk);
                    if disk_rev != expected {
                        return Ok(SaveResult {
                            key: key.to_string(),
                            revision: disk_rev,
                            modified_ms: modified_ms(&file),
                            conflict: true,
                            disk_content: Some(disk),
                        });
                    }
                }
            }
        }
        atomic_write(&file, content)?;
        let rev = content_revision(content);
        let mtime = modified_ms(&file);
        if key == "ZEN.md" {
            let _ = zen::sync(&self.root, false);
        } else if language == "markdown" {
            self.index.update_article(key, file, content, mtime);
        }
        self.snapshot = scan_snapshot(&self.root, &self.site_dir, &self.content_root);
        Ok(SaveResult {
            key: key.to_string(),
            revision: rev,
            modified_ms: mtime,
            conflict: false,
            disk_content: None,
        })
    }

    pub fn analyze_live(&self, key: &str, content: &str) -> Result<DocumentAnalysis> {
        if key == "ZEN.md" {
            return Ok(DocumentAnalysis {
                key: key.to_string(),
                title: "ZEN.md".into(),
                draft: false,
                url_path: String::new(),
                headings: Vec::new(),
                diagnostics: Vec::new(),
                backlinks: Vec::new(),
                citations: Vec::new(),
            });
        }
        let (file, language) = self.resolve_document_path(key)?;
        if language != "markdown" {
            return Ok(DocumentAnalysis {
                key: key.to_string(),
                title: key.to_string(),
                draft: false,
                url_path: String::new(),
                headings: Vec::new(),
                diagnostics: Vec::new(),
                backlinks: Vec::new(),
                citations: Vec::new(),
            });
        }
        Ok(self.index.analyze_live(key, file, content))
    }

    pub fn completions(
        &self,
        key: &str,
        content: &str,
        cursor_utf16: usize,
    ) -> Result<Vec<CompletionItem>> {
        if key == "ZEN.md" {
            return Ok(Vec::new());
        }
        let (file, language) = self.resolve_document_path(key)?;
        if language != "markdown" {
            return Ok(Vec::new());
        }
        Ok(self.index.completions(key, file, content, cursor_utf16))
    }

    pub fn hover(
        &self,
        key: &str,
        content: &str,
        cursor_utf16: usize,
    ) -> Result<Option<HoverInfo>> {
        if key == "ZEN.md" {
            return Ok(None);
        }
        let (file, language) = self.resolve_document_path(key)?;
        if language != "markdown" {
            return Ok(None);
        }
        Ok(self.index.hover(key, file, content, cursor_utf16))
    }

    pub fn definition(
        &self,
        key: &str,
        content: &str,
        cursor_utf16: usize,
    ) -> Result<Option<JumpTarget>> {
        if key == "ZEN.md" {
            return Ok(None);
        }
        let (file, language) = self.resolve_document_path(key)?;
        if language != "markdown" {
            return Ok(None);
        }
        Ok(self.index.definition(key, file, content, cursor_utf16))
    }

    pub fn zen_css(&self) -> ZenPayload {
        match zen::studio_css(&self.root) {
            Ok(css) => ZenPayload { css, error: None },
            Err(error) => {
                let fallback = fs::read_to_string(self.site_dir.join("static").join("zen.css"))
                    .unwrap_or_default();
                ZenPayload {
                    css: fallback,
                    error: Some(format!("{error:#}")),
                }
            }
        }
    }

    pub fn poll_changes(&mut self) -> WorkspaceChanges {
        let next = scan_snapshot(&self.root, &self.site_dir, &self.content_root);
        let mut articles_changed = Vec::new();
        for (key, stamp) in &next.articles {
            if self.snapshot.articles.get(key) != Some(stamp) {
                articles_changed.push(key.clone());
            }
        }
        for key in self.snapshot.articles.keys() {
            if !next.articles.contains_key(key) {
                articles_changed.push(key.clone());
            }
        }
        articles_changed.sort();
        let catalog_changed = next.catalog != self.snapshot.catalog;
        let zen_changed = next.zen != self.snapshot.zen;
        let references_changed = next.references != self.snapshot.references;
        let config_changed = next.config != self.snapshot.config;

        let changes = WorkspaceChanges {
            articles_changed,
            catalog_changed,
            zen_changed,
            references_changed,
            config_changed,
        };
        if !changes.is_empty() {
            if !changes.articles_changed.is_empty()
                || changes.references_changed
                || changes.config_changed
            {
                self.index.rescan();
            }
            self.snapshot = next;
        }
        changes
    }

    pub fn create_figure(&mut self, article_key: &str, figure_id: &str) -> Result<FigureInfo> {
        let info = typst_ops::create_article_figure(
            &self.root,
            &self.content_root,
            article_key,
            figure_id,
        )?;
        self.rescan();
        Ok(info)
    }

    pub fn compile_figure_svg(&self, typ_key: &str) -> Result<TypstCompileResult> {
        typst_ops::compile_figure_svg(&self.root, &self.content_root, typ_key)
    }

    pub fn tools_report(&self) -> Result<ToolsReport> {
        site_ops::tools_report(&self.root)
    }

    pub fn run_site_build(&self) -> Result<u64> {
        site_ops::run_site_build(&self.root)
    }

    pub fn run_site_check(&self) -> SiteCheckReport {
        site_ops::run_site_check(&self.root)
    }

    pub fn list_site_references(&self) -> Result<Vec<SiteReferenceItem>> {
        references_store::list_site_references(&self.site_dir, &self.index)
    }

    pub fn upsert_site_reference(&mut self, input: &ReferenceInput) -> Result<String> {
        let key = references_store::upsert_site_reference(&self.site_dir, input)?;
        self.rescan();
        Ok(key)
    }

    pub fn delete_site_reference(&mut self, citekey: &str) -> Result<bool> {
        let removed = references_store::delete_site_reference(&self.site_dir, citekey)?;
        if removed {
            self.rescan();
        }
        Ok(removed)
    }

    pub fn zotero_status(&self, port: u16) -> ZoteroStatus {
        references_store::zotero_status(port)
    }

    pub fn zotero_fetch_library(
        &self,
        port: u16,
        library_path: &str,
        query: &str,
    ) -> Result<ZoteroLibraryPayload> {
        references_store::zotero_fetch_library(&self.site_dir, port, library_path, query)
    }

    pub fn zotero_fetch_annotations(
        &self,
        port: u16,
        library_path: &str,
        item_key: &str,
    ) -> Result<Vec<ZoteroAnnotation>> {
        references_store::zotero_fetch_annotations(port, library_path, item_key)
    }

    pub fn zotero_export_item(&mut self, item: &ZoteroItem) -> Result<String> {
        let key = references_store::zotero_export_item(&self.site_dir, item)?;
        self.rescan();
        Ok(key)
    }

    pub fn zotero_create_reading_note(
        &mut self,
        item: &ZoteroItem,
        annotations: &[ZoteroAnnotation],
        target_id: Option<&str>,
    ) -> Result<String> {
        let key = references_store::create_reading_note_from_reference(
            &self.content_root,
            &self.site_dir,
            item,
            annotations,
            target_id,
        )?;
        self.rescan();
        Ok(key)
    }

    pub fn resume_info(&self) -> Result<ResumeWorkspaceInfo> {
        resume::resume_info(&self.root)
    }

    pub fn read_resume(&self, name: &str) -> Result<ResumeDocument> {
        resume::read_resume(&self.root, name)
    }

    pub fn save_resume(
        &self,
        name: &str,
        content: &str,
        expected_revision: Option<&str>,
        force: bool,
    ) -> Result<SaveResult> {
        resume::save_resume(&self.root, name, content, expected_revision, force)
    }

    pub fn compile_resume_svg(
        &self,
        name: &str,
        include_private: bool,
    ) -> Result<TypstCompileResult> {
        resume::compile_resume_svg(&self.root, name, include_private)
    }

    pub fn export_resume_pdf(
        &self,
        name: &str,
        include_private: bool,
    ) -> Result<ResumeExportResult> {
        resume::export_resume_pdf(&self.root, name, include_private)
    }

    pub fn read_zen_model(&self) -> Result<ZenStyleModel> {
        style::read_zen_model(&self.root)
    }

    pub fn preview_zen_model(&self, model: &ZenStyleModel) -> ZenStylePreview {
        style::preview_zen_model(&self.root, model)
    }

    pub fn save_zen_model(&mut self, model: &ZenStyleModel) -> Result<ZenStylePreview> {
        let preview = style::save_zen_model(&self.root, model)?;
        self.snapshot = scan_snapshot(&self.root, &self.site_dir, &self.content_root);
        Ok(preview)
    }
}
