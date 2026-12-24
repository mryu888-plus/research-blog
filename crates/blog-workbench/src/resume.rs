//! Multi-variant resume (`profile/*.typ`) workspace, SVG live preview, and PDF export.
//!
//! Privacy boundary:
//! - Public compilation NEVER reads `profile/contact.local.json`.
//! - Local private compilation injects `phone` only when explicitly requested by the user
//!   and only writes to `output/pdf/` (git-ignored) or an ephemeral `.tools/` scratch SVG.

use crate::models::{
    ResumeDocument, ResumeExportResult, ResumeFileInfo, ResumeWorkspaceInfo, SaveResult,
    TypstCompileResult,
};
use crate::workspace::content_revision;
use anyhow::{anyhow, bail, Result};
use blog_site::builder::ScratchDir;
use blog_site::editor_server::collections::safe_path;
use blog_site::{lifetime, profile, site, tools};
use serde_json::Value;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, UNIX_EPOCH};

fn modified_ms(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64)
}

fn valid_resume_name(name: &str) -> Result<String> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || !trimmed.ends_with(".typ")
        || trimmed.contains(['/', '\\', ':', '\0'])
        || trimmed == ".typ"
    {
        bail!("简历文件名必须是 profile/ 下的 .typ 文件。");
    }
    Ok(trimmed.to_string())
}

pub fn resume_info(root: &Path) -> Result<ResumeWorkspaceInfo> {
    let site_dir = root.join("site");
    let enabled_in_config = site::read_config(&site_dir)
        .and_then(|c| site::profile_enabled(&c))
        .unwrap_or(false);
    let profile_dir = root.join("profile");
    let has_profile_dir = profile_dir.is_dir();
    let has_local_contact = profile_dir.join("contact.local.json").is_file();

    let mut files = Vec::new();
    if has_profile_dir {
        for entry in fs::read_dir(&profile_dir)?.flatten() {
            let path = entry.path();
            if !path.is_file()
                || !path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("typ"))
            {
                continue;
            }
            let Some(name) = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(str::to_string)
            else {
                continue;
            };
            if name.eq_ignore_ascii_case("layout.typ") {
                continue;
            }
            let is_primary = name == "cv.typ";
            files.push(ResumeFileInfo {
                name,
                path: path.to_string_lossy().into_owned(),
                is_primary,
                modified_ms: modified_ms(&path),
            });
        }
        files.sort_by(|a, b| {
            b.is_primary
                .cmp(&a.is_primary)
                .then_with(|| a.name.cmp(&b.name))
        });
    }

    Ok(ResumeWorkspaceInfo {
        enabled_in_config,
        has_profile_dir,
        has_local_contact,
        files,
    })
}

pub fn read_resume(root: &Path, name: &str) -> Result<ResumeDocument> {
    let name = valid_resume_name(name)?;
    let profile_dir = root.join("profile");
    let file = safe_path(&profile_dir, &[&name])?;
    if !file.is_file() {
        bail!("找不到简历源文件：profile/{name}");
    }
    let content = String::from_utf8_lossy(&fs::read(&file)?).into_owned();
    let revision = content_revision(&content);
    Ok(ResumeDocument {
        is_primary: name == "cv.typ",
        name,
        path: file.to_string_lossy().into_owned(),
        content,
        revision,
        modified_ms: modified_ms(&file),
    })
}

pub fn save_resume(
    root: &Path,
    name: &str,
    content: &str,
    expected_revision: Option<&str>,
    force: bool,
) -> Result<SaveResult> {
    let name = valid_resume_name(name)?;
    let profile_dir = root.join("profile");
    let file = safe_path(&profile_dir, &[&name])?;
    if !force {
        if let Some(expected) = expected_revision {
            if file.is_file() {
                let disk = String::from_utf8_lossy(&fs::read(&file)?).into_owned();
                let disk_rev = content_revision(&disk);
                if disk_rev != expected {
                    return Ok(SaveResult {
                        key: format!("profile/{name}"),
                        revision: disk_rev,
                        modified_ms: modified_ms(&file),
                        conflict: true,
                        disk_content: Some(disk),
                    });
                }
            }
        }
    }
    let temp = profile_dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let write_res = (|| -> Result<()> {
        fs::write(&temp, content)?;
        fs::rename(&temp, &file)?;
        Ok(())
    })();
    if temp.exists() {
        let _ = fs::remove_file(&temp);
    }
    write_res?;
    Ok(SaveResult {
        key: format!("profile/{name}"),
        revision: content_revision(content),
        modified_ms: modified_ms(&file),
        conflict: false,
        disk_content: None,
    })
}

fn resume_font_args(typst: &Path, profile_dir: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["--font-path".into(), profile_dir.into()];
    let mut cmd = Command::new(typst);
    cmd.arg("fonts").args(&args).stdin(Stdio::null());
    lifetime::hide_console_window(&mut cmd);
    let Ok(output) = cmd.output() else {
        return args;
    };
    if !output.status.success() {
        return args;
    }
    let listing = String::from_utf8_lossy(&output.stdout);
    let available: Vec<&str> = listing.lines().collect();
    for (input, candidates) in [
        (
            "body-font",
            [
                "Noto Sans CJK SC",
                "Source Han Sans SC",
                "Microsoft YaHei",
                "DengXian",
            ],
        ),
        (
            "serif-font",
            [
                "Noto Serif CJK SC",
                "Source Han Serif SC",
                "SimSun",
                "Microsoft YaHei",
            ],
        ),
    ] {
        if let Some(selected) = candidates.iter().find(|font| available.contains(font)) {
            args.push("--input".into());
            args.push(format!("{input}={selected}").into());
        }
    }
    args
}

#[derive(Default)]
struct LocalContact {
    phone: Option<String>,
    wechat: Option<String>,
}

fn read_local_contact(profile_dir: &Path) -> Result<LocalContact> {
    let local_contact = profile_dir.join("contact.local.json");
    if !local_contact.is_file() {
        return Ok(LocalContact::default());
    }
    let raw = fs::read_to_string(&local_contact)?;
    let value: Value = serde_json::from_str(raw.strip_prefix('\u{feff}').unwrap_or(&raw))
        .map_err(|e| anyhow!("contact.local.json 解析失败：{e}"))?;
    let field = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    Ok(LocalContact {
        phone: field("phone"),
        wechat: field("wechat"),
    })
}

pub fn compile_resume_svg(
    root: &Path,
    name: &str,
    include_private: bool,
) -> Result<TypstCompileResult> {
    let started = Instant::now();
    let name = valid_resume_name(name)?;
    let profile_dir = root.join("profile");
    let source = safe_path(&profile_dir, &[&name])?;
    if !source.is_file() {
        bail!("找不到简历源文件：profile/{name}");
    }
    let typst = match tools::tool_path("typst", root) {
        Ok(p) => p,
        Err(error) => {
            return Ok(TypstCompileResult {
                ok: false,
                svgs: Vec::new(),
                duration_ms: started.elapsed().as_millis() as u64,
                error: Some(format!("{error:#}")),
            });
        }
    };

    let scratch = ScratchDir::new(&root.join(".tools"), "studio-cv-")?;
    let out_pattern = scratch.path().join("page-{p}.svg");
    let mut cmd = Command::new(&typst);
    cmd.arg("compile")
        .arg("--root")
        .arg(&profile_dir)
        .args(resume_font_args(&typst, &profile_dir));
    if include_private {
        let contact = read_local_contact(&profile_dir)?;
        if let Some(phone) = contact.phone {
            cmd.arg("--input").arg(format!("phone={phone}"));
        }
        if let Some(wechat) = contact.wechat {
            cmd.arg("--input").arg(format!("wechat={wechat}"));
        }
    }
    cmd.arg(&source).arg(&out_pattern).stdin(Stdio::null());
    lifetime::hide_console_window(&mut cmd);

    let output = cmd.output()?;
    let duration_ms = started.elapsed().as_millis() as u64;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Ok(TypstCompileResult {
            ok: false,
            svgs: Vec::new(),
            duration_ms,
            error: Some(if stderr.is_empty() {
                "简历 Typst 编译失败。".into()
            } else {
                stderr
            }),
        });
    }

    let mut page_files: Vec<(usize, PathBuf)> = fs::read_dir(scratch.path())?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let fname = path.file_name()?.to_str()?;
            let page: usize = fname
                .strip_prefix("page-")?
                .strip_suffix(".svg")?
                .parse()
                .ok()?;
            Some((page, path))
        })
        .collect();
    page_files.sort_by_key(|(p, _)| *p);

    let mut svgs = Vec::with_capacity(page_files.len());
    for (_, path) in page_files {
        svgs.push(fs::read_to_string(path)?);
    }

    Ok(TypstCompileResult {
        ok: true,
        svgs,
        duration_ms,
        error: None,
    })
}

pub fn export_resume_pdf(
    root: &Path,
    name: &str,
    include_private: bool,
) -> Result<ResumeExportResult> {
    let started = Instant::now();
    let name = valid_resume_name(name)?;
    if name == "cv.typ" {
        profile::build_profile(root, include_private)?;
        let pdf_path = if include_private && root.join("profile/contact.local.json").is_file() {
            root.join("output/pdf/resume.pdf")
        } else {
            root.join("site/static/resume.pdf")
        };
        return Ok(ResumeExportResult {
            pdf_path: pdf_path.to_string_lossy().into_owned(),
            synced_about_page: true,
            duration_ms: started.elapsed().as_millis() as u64,
        });
    }

    let profile_dir = root.join("profile");
    let source = safe_path(&profile_dir, &[&name])?;
    if !source.is_file() {
        bail!("找不到简历源文件：profile/{name}");
    }
    let typst = tools::tool_path("typst", root)?;
    let out_dir = root.join("output").join("pdf");
    fs::create_dir_all(&out_dir)?;
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("resume");
    let pdf_path = out_dir.join(format!("{stem}.pdf"));
    let mut cmd = Command::new(&typst);
    cmd.arg("compile")
        .arg("--root")
        .arg(&profile_dir)
        .args(resume_font_args(&typst, &profile_dir));
    if include_private {
        let contact = read_local_contact(&profile_dir)?;
        if let Some(phone) = contact.phone {
            cmd.arg("--input").arg(format!("phone={phone}"));
        }
        if let Some(wechat) = contact.wechat {
            cmd.arg("--input").arg(format!("wechat={wechat}"));
        }
    }
    cmd.arg(&source).arg(&pdf_path).stdin(Stdio::null());
    lifetime::hide_console_window(&mut cmd);
    let output = cmd.output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        bail!("导出简历 PDF 失败：{stderr}");
    }
    Ok(ResumeExportResult {
        pdf_path: pdf_path.to_string_lossy().into_owned(),
        synced_about_page: false,
        duration_ms: started.elapsed().as_millis() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resume_info_excludes_layout_and_reads_wechat_contact() {
        let root =
            std::env::temp_dir().join(format!("workbench-resume-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let profile_dir = root.join("profile");
        fs::create_dir_all(&profile_dir).unwrap();
        for name in ["layout.typ", "cv.en.typ", "cv.typ"] {
            fs::write(profile_dir.join(name), "// demo\n").unwrap();
        }
        fs::write(
            profile_dir.join("contact.local.json"),
            "\u{feff}{\"phone\": \" +00 1234 \", \"wechat\": \" demo_wx \"}",
        )
        .unwrap();

        let info = resume_info(&root).unwrap();
        assert!(info.has_profile_dir);
        assert!(info.has_local_contact);
        let names: Vec<&str> = info.files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["cv.typ", "cv.en.typ"]);
        assert!(info.files[0].is_primary);
        assert!(!info.files[1].is_primary);

        let contact = read_local_contact(&profile_dir).unwrap();
        assert_eq!(contact.phone.as_deref(), Some("+00 1234"));
        assert_eq!(contact.wechat.as_deref(), Some("demo_wx"));

        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        if tools::locate("typst", &repo, &tools::Environment::current()).is_some() {
            fs::write(
                profile_dir.join("cv.en.typ"),
                "#set page(width: 200pt, height: 120pt)\nWX:#sys.inputs.at(\"wechat\", default: \"NONE\")\n",
            )
            .unwrap();
            let pub_svg = compile_resume_svg(&root, "cv.en.typ", false).unwrap();
            assert!(pub_svg.ok, "{:?}", pub_svg.error);
            let priv_svg = compile_resume_svg(&root, "cv.en.typ", true).unwrap();
            assert!(priv_svg.ok, "{:?}", priv_svg.error);
            assert_ne!(pub_svg.svgs[0], priv_svg.svgs[0]);

            let exported = export_resume_pdf(&root, "cv.en.typ", true).unwrap();
            assert!(!exported.synced_about_page);
            assert!(Path::new(&exported.pdf_path).is_file());
        }

        let _ = fs::remove_dir_all(&root);
    }
}
