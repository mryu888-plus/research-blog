//! Typst figure creation and on-demand SVG compilation for Studio.

use crate::models::{FigureInfo, TypstCompileResult};
use anyhow::{bail, Result};
use blog_site::builder::{typst_figure, ScratchDir};
use blog_site::editor_server::collections::safe_path;
use blog_site::{lifetime, tools};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Instant;

const FALLBACK_DIAGRAM_TEMPLATE: &str = r##"// ZEN 图形模板
#set page(width: auto, height: auto, margin: 20pt, fill: rgb("#f8f7f4"))
#set text(font: ("Arial", "Microsoft YaHei"), size: 10pt, fill: rgb("#242427"))

#let ink = rgb("#242427")
#let muted = rgb("#666670")
#let border = rgb("#deddd8")
#let accent = rgb("#9d4941")

#box(stroke: 0.6pt + border, inset: 14pt, radius: 3pt)[
  #text(weight: "semibold")[示意图标题]
  #v(6pt)
  #text(fill: muted)[在这里编写 Typst 图形代码，保存后右侧自动更新 SVG。]
]
"##;

fn valid_figure_id(id: &str) -> Result<String> {
    let trimmed = id.trim();
    if trimmed.is_empty()
        || trimmed.len() > 80
        || trimmed == "."
        || trimmed == ".."
        || trimmed.chars().any(|c| {
            matches!(
                c,
                '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*' | ' ' | '\t'
            ) || (c as u32) < 0x20
        })
    {
        bail!(
            "图形 ID 不能为空，也不能包含空格或路径符号（建议使用英文短横线，如 flow-diagram）。"
        );
    }
    Ok(trimmed.to_string())
}

fn load_diagram_template(root: &Path) -> String {
    let candidate = root
        .join("design")
        .join("visual-system")
        .join("typst")
        .join("blog-diagram.typ");
    fs::read_to_string(candidate).unwrap_or_else(|_| FALLBACK_DIAGRAM_TEMPLATE.to_string())
}

/// Create `posts/<slug>/figures/<id>.typ` beside an article and compile its initial SVG.
pub fn create_article_figure(
    root: &Path,
    content_root: &Path,
    article_key: &str,
    figure_id: &str,
) -> Result<FigureInfo> {
    let id = valid_figure_id(figure_id)?;
    let article_file = safe_path(content_root, &[article_key])?;
    let Some(article_dir) = article_file.parent() else {
        bail!("无效的文章路径：{article_key}");
    };
    if !article_file.is_file() {
        bail!("文章不存在：{article_key}");
    }
    let figures_dir = article_dir.join("figures");
    fs::create_dir_all(&figures_dir)?;
    let typ_file = safe_path(&figures_dir, &[&format!("{id}.typ")])?;
    if typ_file.exists() {
        bail!("图形源文件 figures/{id}.typ 已存在。");
    }
    let template = load_diagram_template(root);
    fs::write(&typ_file, template)?;

    let svg_file = article_dir.join(format!("{id}.svg"));
    let mut svg_exists = false;
    if let Ok(typst) = tools::tool_path("typst", root) {
        let mut cmd = typst_figure(&typst, root, &typ_file, &svg_file, false);
        lifetime::hide_console_window(&mut cmd);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if cmd.status().is_ok_and(|s| s.success()) && svg_file.is_file() {
            svg_exists = true;
        }
    }

    let typ_key = typ_file
        .strip_prefix(content_root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| format!("figures/{id}.typ"));
    Ok(FigureInfo {
        id,
        typ_key,
        svg_exists,
    })
}

/// Compile a Typst figure under `site/content/.../figures/<id>.typ`, updating its
/// sibling `<id>.svg` on success and returning the SVG markup for instant Studio preview.
pub fn compile_figure_svg(
    root: &Path,
    content_root: &Path,
    typ_key: &str,
) -> Result<TypstCompileResult> {
    let started = Instant::now();
    let typ_file = safe_path(content_root, &[typ_key])?;
    if !typ_file.is_file() {
        bail!("图形源文件不存在：{typ_key}");
    }
    let typst = match tools::tool_path("typst", root) {
        Ok(path) => path,
        Err(error) => {
            return Ok(TypstCompileResult {
                ok: false,
                svgs: Vec::new(),
                duration_ms: started.elapsed().as_millis() as u64,
                error: Some(format!("{error:#}")),
            });
        }
    };

    let scratch = ScratchDir::new(&root.join(".tools"), "studio-fig-")?;
    let temp_svg = scratch.path().join("page-{p}.svg");
    let mut cmd = typst_figure(&typst, root, &typ_file, &temp_svg, false);
    lifetime::hide_console_window(&mut cmd);
    cmd.stdin(Stdio::null());
    let output = cmd.output()?;
    let duration_ms = started.elapsed().as_millis() as u64;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Ok(TypstCompileResult {
            ok: false,
            svgs: Vec::new(),
            duration_ms,
            error: Some(if stderr.is_empty() {
                "Typst 编译失败。".into()
            } else {
                stderr
            }),
        });
    }

    let mut page_files: Vec<(usize, PathBuf)> = fs::read_dir(scratch.path())?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            let num: usize = name
                .strip_prefix("page-")?
                .strip_suffix(".svg")?
                .parse()
                .ok()?;
            Some((num, path))
        })
        .collect();
    page_files.sort_by_key(|(n, _)| *n);

    let mut svgs = Vec::with_capacity(page_files.len());
    for (_, page) in &page_files {
        svgs.push(fs::read_to_string(page)?);
    }

    // Also update the sibling `<id>.svg` beside the article when single-page figure succeeds.
    if let (Some(first_svg), Some(figures_dir), Some(stem)) = (
        svgs.first(),
        typ_file.parent(),
        typ_file.file_stem().and_then(|s| s.to_str()),
    ) {
        if figures_dir.file_name().is_some_and(|n| n == "figures") {
            if let Some(article_dir) = figures_dir.parent() {
                let target_svg = article_dir.join(format!("{stem}.svg"));
                let _ = fs::write(target_svg, first_svg);
            }
        }
    }

    Ok(TypstCompileResult {
        ok: true,
        svgs,
        duration_ms,
        error: None,
    })
}
