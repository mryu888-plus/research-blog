//! Site tools inspection, full static build, and validation checks for Studio.

use crate::models::{SiteCheckReport, ToolItem, ToolsReport};
use anyhow::Result;
use blog_site::builder::{build, BuildOptions};
use blog_site::check::validate_site;
use blog_site::tools::{cjk_font_present, tool_status, Environment, Source};
use std::path::Path;
use std::time::Instant;

fn source_label(source: Option<Source>) -> &'static str {
    match source {
        Some(Source::Env) => "环境变量",
        Some(Source::Tools) => "仓库 .tools",
        Some(Source::Cache) => "用户缓存",
        Some(Source::Path) => "系统 PATH",
        None => "未找到",
    }
}

pub fn tools_report(root: &Path) -> Result<ToolsReport> {
    let env = Environment::current();
    let mut tools = Vec::new();
    for name in ["zola", "typst"] {
        let status = tool_status(name, root, &env)?;
        tools.push(ToolItem {
            name: status.tool,
            required: status.required,
            found: status.found,
            source: source_label(status.source).into(),
            path: status.path.map(|p| p.to_string_lossy().into_owned()),
            ok: status.ok,
        });
    }
    Ok(ToolsReport {
        tools,
        cjk_font: cjk_font_present(),
    })
}

pub fn run_site_build(root: &Path) -> Result<u64> {
    let started = Instant::now();
    build(
        root,
        &BuildOptions {
            base_url: None,
            skip_figures: false,
        },
    )?;
    Ok(started.elapsed().as_millis() as u64)
}

pub fn run_site_check(root: &Path) -> SiteCheckReport {
    let started = Instant::now();
    let build_res = build(
        root,
        &BuildOptions {
            base_url: None,
            skip_figures: false,
        },
    );
    if let Err(error) = build_res {
        return SiteCheckReport {
            ok: false,
            pages: 0,
            links: 0,
            articles: 0,
            duration_ms: started.elapsed().as_millis() as u64,
            error: Some(format!("{error:#}")),
        };
    }
    let site_dir = root.join("site");
    let public_dir = site_dir.join("public");
    match validate_site(&site_dir, Some(&public_dir), None) {
        Ok(summary) => SiteCheckReport {
            ok: true,
            pages: summary.pages,
            links: summary.links,
            articles: summary.articles,
            duration_ms: started.elapsed().as_millis() as u64,
            error: None,
        },
        Err(error) => SiteCheckReport {
            ok: false,
            pages: 0,
            links: 0,
            articles: 0,
            duration_ms: started.elapsed().as_millis() as u64,
            error: Some(format!("{error:#}")),
        },
    }
}
