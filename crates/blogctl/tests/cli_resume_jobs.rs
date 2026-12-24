//! 命令行集成测试：`blogctl resume` 与 `blogctl jobs` 子命令。

use blog_site::tools::{locate, run_version, Environment, Source, TYPST_VERSION};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let name = format!(
            "blogctl-{prefix}-{}-{nanos}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        TempDir(std::path::absolute(path).unwrap())
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn locate_typst(site_root: &Path) -> Option<PathBuf> {
    let env = Environment::current();
    let check = |candidate: Option<(PathBuf, Source)>| match candidate {
        Some((path, Source::Env | Source::Tools | Source::Cache)) => Some(path),
        Some((path, Source::Path)) if run_version(&path).as_deref() == Some(TYPST_VERSION) => {
            Some(path)
        }
        _ => None,
    };
    check(locate("typst", site_root, &env)).or_else(|| check(locate("typst", &repo_root(), &env)))
}

fn run_blogctl(args: &[&str], typst: Option<&Path>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_blogctl"));
    cmd.args(args);
    if let Some(typst_bin) = typst {
        cmd.env("TYPST", typst_bin);
    }
    cmd.output().expect("failed to execute blogctl")
}

fn assert_ok(output: &Output, context: &str) -> String {
    assert!(
        output.status.success(),
        "{context} failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

const DEMO_CV_TYP: &str = r#"// 演示简历数据（仅用于 CLI 集成测试，不含真实个人信息或学术结论）。
#import "layout.typ": render-resume

#let profile = (
  schema_version: 1,
  display_name: "测试研究者（演示数据）",
  english_name: "Demo Candidate",
  intro: "用于命令行集成测试的演示个人简介。",
  current_research: "演示课题：纯文本技术博客与多版本简历构建流程。",
  research_interests: "Rust 命令行工具、Typst 排版、静态网站验证（演示数据）。",
  github: "https://github.com/mryu888-plus/research-blog",
  email: "demo@example.org",
  location: "演示城市",
  tagline: "Rust · Typst · Markdown（演示数据）",
  education: (
    (
      degree: "计算机科学硕士（演示数据）",
      school: "示例大学",
      date: "2024.09 - 2027.06",
      detail: "演示教育背景条目。",
    ),
  ),
  experiences: (
    (
      kind: "internship",
      org: "示例工具团队（演示数据）",
      role: "研发实习（演示条目）",
      date: "2026.06 - 2026.09",
      venue: "工程工具",
      status: "演示",
      paper_title: "纯文本静态博客与简历同源构建（演示项目）",
      bullets: (
        "使用 Rust 与 Typst 构建命令行工具与可复现 PDF 简历流水线。",
        "校验 Markdown 双链、数学公式保护与本地书目引用。",
      ),
      web_title: "博客与简历构建（演示）",
      summary: "演示实习经历摘要。",
    ),
  ),
  honors: (
    (year: "2026", title: "开源工具演示条目"),
  ),
)

#let skills = (
  (label: "编程与排版", items: "Rust、Typst、Markdown、Zola"),
)

#let header-links = (
  (label: "GitHub", url: "https://github.com/mryu888-plus/research-blog"),
)

#metadata(profile) <profile>
#render-resume(
  profile,
  skills: skills,
  phone: sys.inputs.at("phone", default: ""),
  wechat: sys.inputs.at("wechat", default: ""),
  links: header-links,
)
"#;

const DEMO_POST_MD: &str = r#"+++
title = "Rust 与 Typst 静态博客构建笔记（演示数据）"
date = 2026-10-01
description = "演示文章：用于测试岗位关键词匹配与证据提取。"
draft = false

[taxonomies]
tags = ["rust", "typst"]
+++

本文为功能演示数据，记录如何用 Rust 编写命令行工具、调用 Typst 编译单页 PDF，并检查 Markdown 静态网站链接。
"#;

#[test]
fn cli_resume_and_jobs_end_to_end() {
    let temp = TempDir::new("resume-jobs");
    let site_dir = temp.path().join("demo-site");
    let site_str = site_dir.to_str().unwrap();

    // 1. Initialize a fresh site via `blogctl init`.
    let init_out = run_blogctl(
        &[
            "init",
            site_str,
            "--name",
            "演示站点",
            "--author",
            "Researcher",
            "--url",
            "https://example.invalid/notes/",
        ],
        None,
    );
    assert_ok(&init_out, "blogctl init");

    let typst_bin = locate_typst(&site_dir);

    // Ensure profile/layout.typ, profile/cv.typ, and a published demo post exist.
    let profile_dir = site_dir.join("profile");
    fs::create_dir_all(&profile_dir).unwrap();
    if !profile_dir.join("layout.typ").is_file() {
        fs::copy(
            repo_root().join("profile/layout.typ"),
            profile_dir.join("layout.typ"),
        )
        .unwrap();
    }
    if !profile_dir.join("cv.typ").is_file() {
        fs::write(profile_dir.join("cv.typ"), DEMO_CV_TYP).unwrap();
    }

    let post_dir = site_dir.join("site/content/posts/rust-typst-demo");
    fs::create_dir_all(&post_dir).unwrap();
    fs::write(post_dir.join("index.md"), DEMO_POST_MD).unwrap();

    // 2. Test `blogctl resume --list` (plain and JSON).
    let list_plain = assert_ok(
        &run_blogctl(
            &["--root", site_str, "resume", "--list"],
            typst_bin.as_deref(),
        ),
        "blogctl resume --list",
    );
    assert!(list_plain.lines().any(|line| line.trim() == "cv.typ"));
    assert!(!list_plain.lines().any(|line| line.trim() == "layout.typ"));

    let list_json_out = assert_ok(
        &run_blogctl(
            &["--root", site_str, "resume", "--list", "--json"],
            typst_bin.as_deref(),
        ),
        "blogctl resume --list --json",
    );
    let variants: Vec<String> = serde_json::from_str(&list_json_out).unwrap();
    assert_eq!(variants.first().map(String::as_str), Some("cv.typ"));

    // 3. Test `blogctl jobs match` without --file or --text fails with clear Chinese error.
    let missing_input = run_blogctl(&["--root", site_str, "jobs", "match"], typst_bin.as_deref());
    assert!(!missing_input.status.success());
    let missing_err = String::from_utf8_lossy(&missing_input.stderr);
    assert!(
        missing_err.contains("--file") && missing_err.contains("--text"),
        "unexpected stderr: {missing_err}"
    );

    // 4. Test `blogctl jobs match --text "..." --scaffold target-a --json`.
    let match_out = assert_ok(
        &run_blogctl(
            &[
                "--root",
                site_str,
                "jobs",
                "match",
                "--text",
                "负责 Rust 命令行工具、Typst 排版与 Markdown 静态网站构建\n- 熟悉 Kubernetes 生产集群调度",
                "--title",
                "Rust 工具工程师（演示）",
                "--scaffold",
                "target-a",
                "--json",
            ],
            typst_bin.as_deref(),
        ),
        "blogctl jobs match --scaffold target-a --json",
    );
    let match_val: Value = serde_json::from_str(&match_out).unwrap();
    assert!(match_val["report"]["overall_score"].as_u64().unwrap_or(0) > 0);
    assert!(!match_val["report"]["matched_keywords"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(!match_val["report"]["article_hits"]
        .as_array()
        .unwrap()
        .is_empty());
    let scaffolded_path = PathBuf::from(match_val["scaffolded_path"].as_str().unwrap());
    assert!(scaffolded_path.is_file(), "missing {scaffolded_path:?}");
    assert_eq!(
        scaffolded_path.file_name().and_then(|n| n.to_str()),
        Some("cv.target-a.typ")
    );

    // Confirm `resume --list --json` now includes `cv.target-a.typ`.
    let list_after: Vec<String> = serde_json::from_str(&assert_ok(
        &run_blogctl(
            &["--root", site_str, "resume", "--list", "--json"],
            typst_bin.as_deref(),
        ),
        "blogctl resume --list --json after scaffold",
    ))
    .unwrap();
    assert!(list_after.iter().any(|v| v == "cv.target-a.typ"));

    // 5. Test `blogctl jobs recommend --from-file <sample.json> --json`.
    let sample_jobs_path = temp.path().join("sample-jobs.json");
    let sample_jobs = serde_json::json!([
        {
            "id": "demoorg-engineer-1",
            "source": "demo-feed",
            "company": "DemoOrg",
            "title": "Engineer",
            "location": "Remote",
            "url": "https://jobs.example.invalid/demoorg/engineer",
            "description": "Rust Typst Markdown 命令行工具与静态网站构建（演示职位）",
            "updated_at": "2026-10-01"
        },
        {
            "id": "otherorg-writer-2",
            "source": "demo-feed",
            "company": "OtherDemoOrg",
            "title": "Technical Writer",
            "location": "Remote",
            "url": "https://jobs.example.invalid/otherorg/writer",
            "description": "Markdown 技术文档与写作工作流维护（演示职位）",
            "updated_at": "2026-10-02"
        }
    ]);
    fs::write(
        &sample_jobs_path,
        serde_json::to_string_pretty(&sample_jobs).unwrap(),
    )
    .unwrap();

    let rec_first_out = assert_ok(
        &run_blogctl(
            &[
                "--root",
                site_str,
                "jobs",
                "recommend",
                "--from-file",
                sample_jobs_path.to_str().unwrap(),
                "--json",
            ],
            typst_bin.as_deref(),
        ),
        "blogctl jobs recommend --from-file --json",
    );
    let rec_first: Value = serde_json::from_str(&rec_first_out).unwrap();
    assert_eq!(rec_first["total_fetched"].as_u64(), Some(2));
    assert_eq!(rec_first["skipped_applied"].as_u64(), Some(0));
    assert_eq!(rec_first["ranked"].as_array().map(Vec::len), Some(2));
    let digest_path = PathBuf::from(rec_first["digest_path"].as_str().unwrap());
    assert!(digest_path.is_file(), "digest file should be written");

    // 6. Test `blogctl jobs track` and verify subsequent `recommend` skips applied job (`skipped_applied == 1`).
    let track_out = assert_ok(
        &run_blogctl(
            &[
                "--root",
                site_str,
                "jobs",
                "track",
                "--company",
                "DemoOrg",
                "--title",
                "Engineer",
                "--url",
                "https://jobs.example.invalid/demoorg/engineer",
                "--variant",
                "cv.target-a.typ",
                "--notes",
                "演示投递记录",
            ],
            typst_bin.as_deref(),
        ),
        "blogctl jobs track",
    );
    assert!(track_out.contains("applied.jsonl"), "{track_out}");

    let rec_second_out = assert_ok(
        &run_blogctl(
            &[
                "--root",
                site_str,
                "jobs",
                "recommend",
                "--from-file",
                sample_jobs_path.to_str().unwrap(),
                "--no-save",
                "--json",
            ],
            typst_bin.as_deref(),
        ),
        "blogctl jobs recommend after track",
    );
    let rec_second: Value = serde_json::from_str(&rec_second_out).unwrap();
    assert_eq!(rec_second["skipped_applied"].as_u64(), Some(1));
    assert_eq!(rec_second["ranked"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        rec_second["ranked"][0]["posting"]["company"].as_str(),
        Some("OtherDemoOrg")
    );
    assert!(rec_second["digest_path"].is_null());

    // 7. Test `blogctl jobs history --json` and plain text output.
    let history_json_out = assert_ok(
        &run_blogctl(
            &["--root", site_str, "jobs", "history", "--json"],
            typst_bin.as_deref(),
        ),
        "blogctl jobs history --json",
    );
    let history: Value = serde_json::from_str(&history_json_out).unwrap();
    let records = history.as_array().unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["company"].as_str(), Some("DemoOrg"));
    assert_eq!(records[0]["title"].as_str(), Some("Engineer"));
    assert_eq!(records[0]["variant"].as_str(), Some("cv.target-a.typ"));
    assert_eq!(records[0]["status"].as_str(), Some("applied"));

    let history_plain = assert_ok(
        &run_blogctl(
            &["--root", site_str, "jobs", "history"],
            typst_bin.as_deref(),
        ),
        "blogctl jobs history",
    );
    assert!(history_plain.contains("DemoOrg") && history_plain.contains("Engineer"));

    // 8. If Typst is locatable, test `blogctl resume --variant target-a --max-pages 1`
    // and primary `blogctl resume --public-only --max-pages 1 --json` (even with profile_enabled = false).
    if typst_bin.is_some() {
        let variant_plain = assert_ok(
            &run_blogctl(
                &[
                    "--root",
                    site_str,
                    "resume",
                    "--variant",
                    "target-a",
                    "--max-pages",
                    "1",
                ],
                typst_bin.as_deref(),
            ),
            "blogctl resume --variant target-a --max-pages 1",
        );
        assert!(variant_plain.contains("页数：1 页"), "{variant_plain}");

        let variant_json_out = assert_ok(
            &run_blogctl(
                &[
                    "--root",
                    site_str,
                    "resume",
                    "--variant",
                    "target-a",
                    "--max-pages",
                    "1",
                    "--json",
                ],
                typst_bin.as_deref(),
            ),
            "blogctl resume --variant target-a --max-pages 1 --json",
        );
        let variant_summary: Value = serde_json::from_str(&variant_json_out).unwrap();
        assert_eq!(variant_summary["pages"].as_u64(), Some(1));
        assert_eq!(variant_summary["synced_about"].as_bool(), Some(false));
        let variant_pdf = PathBuf::from(variant_summary["output_pdf"].as_str().unwrap());
        assert!(variant_pdf.is_file(), "missing {variant_pdf:?}");

        let primary_json_out = assert_ok(
            &run_blogctl(
                &[
                    "--root",
                    site_str,
                    "resume",
                    "--public-only",
                    "--max-pages",
                    "1",
                    "--json",
                ],
                typst_bin.as_deref(),
            ),
            "blogctl resume --public-only --max-pages 1 --json",
        );
        let primary_summary: Value = serde_json::from_str(&primary_json_out).unwrap();
        assert_eq!(primary_summary["variant"].as_str(), Some("cv.typ"));
        assert_eq!(primary_summary["pages"].as_u64(), Some(1));
        assert_eq!(primary_summary["synced_about"].as_bool(), Some(false));
        let primary_pdf = PathBuf::from(primary_summary["output_pdf"].as_str().unwrap());
        assert!(primary_pdf.is_file(), "missing {primary_pdf:?}");
        assert!(!site_dir.join("site/static/resume.pdf").exists());
    }
}
