//! Headless desktop/web workbench core for Research Blog.
//!
//! Pure Rust with no GUI toolkit dependencies so it builds and tests cleanly in
//! standard Cargo workspaces and CI, while thin shells (such as Tauri 2) link
//! directly to it.

pub mod index;
pub mod models;
pub mod references_store;
pub mod resume;
pub mod session;
pub mod site_ops;
pub mod style;
pub mod typst_ops;
pub mod workspace;

pub use models::*;
pub use session::PreviewManager;
pub use workspace::Workspace;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_site() -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("blog-workbench-test-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn init_catalog_edit_conflict_and_poll() {
        let dir = temp_site();
        let mut ws = Workspace::init_new(
            &dir,
            "测试站点",
            "Researcher",
            "https://example.invalid/notes/",
        )
        .unwrap();

        let info = ws.info().unwrap();
        assert_eq!(info.name, "测试站点");
        assert!(!info.is_source_repo);

        // Create series, group, and article via blog-site collections.
        let sid = ws.create_series("基础数学", "线性代数与概率").unwrap();
        let gid = ws.create_group(&sid, "向量空间", "").unwrap();
        let key = ws.create_article("内积空间笔记", Some(&gid)).unwrap();
        assert_eq!(key, "posts/内积空间笔记/index.md");

        let tree = ws.catalog_tree().unwrap();
        let created_series = tree.series.iter().find(|s| s.id == sid).unwrap();
        assert_eq!(created_series.groups[0].articles.len(), 1);
        assert_eq!(created_series.groups[0].articles[0].key, key);

        // Read document and check revision + conflict protection.
        let doc = ws.read_document(&key).unwrap();
        assert!(doc.draft);
        assert_eq!(doc.title, "内积空间笔记");
        assert!(!doc.headings.is_empty());

        // Simulate an external agent modifying the file on disk.
        let disk_path = PathBuf::from(&doc.path);
        let agent_edit = format!("{}\n\n外部 Agent 补充了一段推导。\n", doc.content);
        fs::write(&disk_path, &agent_edit).unwrap();

        // Saving with stale revision must report conflict instead of clobbering.
        let save = ws
            .save_document(&key, "本地修改", Some(&doc.revision), false)
            .unwrap();
        assert!(save.conflict);
        assert_eq!(save.disk_content.as_deref(), Some(agent_edit.as_str()));

        // Polling detects the external change.
        let changes = ws.poll_changes();
        assert!(changes.articles_changed.contains(&key));

        // Force save succeeds and clears pending changes.
        let forced = ws
            .save_document(&key, &doc.content, Some(&doc.revision), true)
            .unwrap();
        assert!(!forced.conflict);
        assert!(ws.poll_changes().is_empty());

        let zen = ws.zen_css();
        assert!(zen.error.is_none());
        assert!(zen.css.contains("--surface-0:"));
        assert!(zen.css.contains("--editor-string:"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wikilink_citation_diagnostics_completions_hover_and_backlinks() {
        let dir = temp_site();
        let mut ws = Workspace::init_new(
            &dir,
            "知识图谱测试",
            "Researcher",
            "https://example.invalid/notes/",
        )
        .unwrap();

        let a_key = ws.create_article("目标笔记", None).unwrap();
        let b_key = ws.create_article("来源笔记", None).unwrap();

        // Write a bibliography entry.
        let refs_path = dir.join("site/data/references.json");
        fs::write(
            &refs_path,
            r#"{
  "version": 1,
  "items": [
    {
      "id": "shannon1948",
      "citekey": "shannon1948",
      "title": "A Mathematical Theory of Communication",
      "author": [{"family": "Shannon", "given": "Claude"}],
      "issued": {"date-parts": [[1948]]}
    }
  ]
}
"#,
        )
        .unwrap();

        // Save target article with a heading and alias.
        let a_text = "+++\ntitle = \"目标笔记\"\ndate = 2026-12-08\ndescription = \"信息熵基础\"\ndraft = false\n\n[taxonomies]\ntags = [\"info\"]\n\n[extra]\naliases = [\"熵笔记\"]\n+++\n\n## 核心定理\n\n正文。\n";
        ws.save_document(&a_key, a_text, None, true).unwrap();
        ws.rescan();

        // Analyze live content in source article with UTF-16 Chinese offsets.
        let b_text = "+++\ntitle = \"来源笔记\"\ndate = 2026-12-08\ndraft = false\n\n[taxonomies]\ntags = [\"info\", \"info\"]\n+++\n\n参见 [[目标笔记#核心定理]] 和 [[不存在的文章]]，以及 [@shannon1948] 和 [@missing2025]。\n\n代码里的 `[[不该报错]]` 和公式里的 $x[@nope]$ 不受影响。\n";
        ws.save_document(&b_key, b_text, None, true).unwrap();

        let analysis = ws.analyze_live(&b_key, b_text).unwrap();
        let codes: Vec<&str> = analysis
            .diagnostics
            .iter()
            .map(|d| d.code.as_str())
            .collect();
        assert!(codes.contains(&"tag-duplicate"), "codes={codes:?}");
        assert!(codes.contains(&"link-missing"), "codes={codes:?}");
        assert!(codes.contains(&"citation-missing"), "codes={codes:?}");
        // Must NOT flag masked inline code or math!
        assert_eq!(
            analysis
                .diagnostics
                .iter()
                .filter(|d| d.code == "link-missing")
                .count(),
            1
        );
        assert_eq!(
            analysis
                .diagnostics
                .iter()
                .filter(|d| d.code == "citation-missing")
                .count(),
            1
        );

        // Backlinks on target article include source article!
        let a_doc = ws.read_document(&a_key).unwrap();
        assert_eq!(a_doc.backlinks.len(), 1);
        assert_eq!(a_doc.backlinks[0].source_key, b_key);
        assert_eq!(a_doc.backlinks[0].target_heading, "核心定理");

        // Completions for wikilink, heading, and citation.
        let prefix =
            "+++\ntitle = \"来源笔记\"\ndate = 2026-12-08\ndraft = true\n+++\n\n参见 [[目标";
        let cursor_utf16: usize = prefix.encode_utf16().count();
        let items = ws.completions(&b_key, prefix, cursor_utf16).unwrap();
        assert!(items.iter().any(|i| i.label == "目标笔记"));
        assert!(items.iter().any(|i| i.label == "熵笔记"));

        let heading_prefix =
            "+++\ntitle = \"来源笔记\"\ndate = 2026-12-08\ndraft = true\n+++\n\n参见 [[目标笔记#核";
        let h_cursor: usize = heading_prefix.encode_utf16().count();
        let h_items = ws.completions(&b_key, heading_prefix, h_cursor).unwrap();
        assert!(h_items.iter().any(|i| i.label == "核心定理"));

        let cite_prefix =
            "+++\ntitle = \"来源笔记\"\ndate = 2026-12-08\ndraft = true\n+++\n\n参考 [@shan";
        let c_cursor: usize = cite_prefix.encode_utf16().count();
        let c_items = ws.completions(&b_key, cite_prefix, c_cursor).unwrap();
        assert!(c_items.iter().any(|i| i.label == "shannon1948"));

        // Hover and go-to-definition on wikilink.
        let link_pos = b_text.find("[[目标笔记#核心定理]]").unwrap() + 2;
        let link_utf16: usize = b_text[..link_pos].encode_utf16().count();
        let hover = ws.hover(&b_key, b_text, link_utf16).unwrap().unwrap();
        assert_eq!(hover.title, "目标笔记");
        let target = ws.definition(&b_key, b_text, link_utf16).unwrap().unwrap();
        assert_eq!(target.key, a_key);
        assert!(target.line > 1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn figures_move_rename_and_zen_document_roundtrip() {
        let dir = temp_site();
        let mut ws = Workspace::init_new(
            &dir,
            "图形与排序测试",
            "Researcher",
            "https://example.invalid/notes/",
        )
        .unwrap();

        let sid = ws.create_series("旧系列名", "").unwrap();
        ws.rename_container(&sid, "新系列名", Some("更新后的简介"))
            .unwrap();
        let k1 = ws.create_article("第一篇", Some(&sid)).unwrap();
        let k2 = ws.create_article("第二篇", Some(&sid)).unwrap();
        ws.move_article(&k2, -1).unwrap();

        let tree = ws.catalog_tree().unwrap();
        let series = tree.series.iter().find(|s| s.id == sid).unwrap();
        assert_eq!(series.title, "新系列名");
        assert_eq!(series.description, "更新后的简介");
        assert_eq!(series.articles[0].key, k2);
        assert_eq!(series.articles[1].key, k1);

        // Create a Typst figure under 第一篇 and verify completion, hover, and jump.
        let fig_file = dir.join("site/content/posts/第一篇/figures/flow.typ");
        fs::write(&fig_file, "// figure").unwrap();
        let prefix =
            "+++\ntitle = \"第一篇\"\ndate = 2026-12-08\ndraft = true\n+++\n\n{{ <fig id=\"fl";
        let cur: usize = prefix.encode_utf16().count();
        let comps = ws.completions(&k1, prefix, cur).unwrap();
        assert!(comps.iter().any(|c| c.label == "flow"));

        let full = "+++\ntitle = \"第一篇\"\ndate = 2026-12-08\ndraft = true\n+++\n\n{{ <fig id=\"flow\" caption=\"示意\" alt=\"示意\" /> }}\n";
        let fig_pos = full.find("flow").unwrap() + 1;
        let fig_utf16: usize = full[..fig_pos].encode_utf16().count();
        let hover = ws.hover(&k1, full, fig_utf16).unwrap().unwrap();
        assert_eq!(hover.title, "figures/flow.typ");
        let jump = ws.definition(&k1, full, fig_utf16).unwrap().unwrap();
        assert_eq!(jump.key, "posts/第一篇/figures/flow.typ");

        // Open and read ZEN.md directly as a studio document.
        let zen_doc = ws.read_document("ZEN.md").unwrap();
        assert_eq!(zen_doc.key, "ZEN.md");
        assert!(zen_doc.content.contains("zen:tokens"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn references_crud_style_roundtrip_and_resume_info() {
        let dir = temp_site();
        let mut ws = Workspace::init_new(
            &dir,
            "全工作台核心测试",
            "Researcher",
            "https://example.invalid/notes/",
        )
        .unwrap();

        // Upsert a reference and cite it from a newly created article.
        let citekey = ws
            .upsert_site_reference(&ReferenceInput {
                citekey: "vaswani2017".into(),
                title: "Attention Is All You Need".into(),
                authors: "Vaswani, Ashish; Shazeer, Noam".into(),
                year: "2017".into(),
                container_title: "NeurIPS".into(),
                doi: "10.48550/arXiv.1706.03762".into(),
                url: "https://arxiv.org/abs/1706.03762".into(),
                item_type: "paper-conference".into(),
                publisher: String::new(),
                volume: String::new(),
                issue: String::new(),
                page: String::new(),
            })
            .unwrap();
        assert_eq!(citekey, "vaswani2017");

        let art_key = ws.create_article("注意力机制笔记", None).unwrap();
        let body = "+++\ntitle = \"注意力机制笔记\"\ndate = 2026-12-08\ndraft = true\n+++\n\n见 [@vaswani2017]。\n";
        ws.save_document(&art_key, body, None, true).unwrap();

        let refs = ws.list_site_references().unwrap();
        let item = refs.iter().find(|r| r.citekey == "vaswani2017").unwrap();
        assert_eq!(item.cited_by.len(), 1);
        assert_eq!(item.cited_by[0].article_key, art_key);

        // Create a Typst figure from starter template.
        let fig = ws.create_figure(&art_key, "attn-map").unwrap();
        assert_eq!(fig.id, "attn-map");
        assert!(dir
            .join("site/content/posts/注意力机制笔记/figures/attn-map.typ")
            .is_file());

        // Style model read, preview contrast check, and save + zen sync roundtrip.
        let mut model = ws.read_zen_model().unwrap();
        model.paper.accent = "#2d5a88".into();
        let preview = ws.preview_zen_model(&model);
        assert!(preview.error.is_none());
        assert!(preview.css.contains("#2d5a88"));
        assert!(preview.paper_contrasts[0].pass_aaa);
        let saved = ws.save_zen_model(&model).unwrap();
        assert!(saved.error.is_none());
        assert_eq!(ws.read_zen_model().unwrap().paper.accent, "#2d5a88");

        // Resume workspace inspection on a fresh starter site (disabled in config, includes starter cv.typ).
        let resume_info = ws.resume_info().unwrap();
        assert!(!resume_info.enabled_in_config);
        assert!(resume_info.has_profile_dir);
        let resume_files: Vec<&str> = resume_info.files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(resume_files, vec!["cv.typ"]);

        // Clean up deletion test.
        assert!(ws.delete_site_reference("vaswani2017").unwrap());
        let _ = fs::remove_dir_all(&dir);
    }
}
