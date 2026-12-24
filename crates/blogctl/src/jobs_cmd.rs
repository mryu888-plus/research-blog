//! `blogctl jobs`：岗位描述匹配、公开职位筛选与本地投递台账。

use anyhow::{bail, Context, Result};
use blog_site::jobs;
use clap::Subcommand;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Subcommand)]
pub enum JobsCommand {
    /// 对照博客文章与简历经历评估职位描述，可生成定制简历草稿
    Match {
        /// 从文件读取职位描述文本
        #[arg(long, value_name = "PATH")]
        file: Option<PathBuf>,
        /// 直接传入职位描述文本
        #[arg(long, value_name = "TEXT")]
        text: Option<String>,
        /// 目标岗位名称
        #[arg(long, value_name = "TITLE")]
        title: Option<String>,
        /// 将 draft = true 的草稿文章纳入匹配
        #[arg(long)]
        include_drafts: bool,
        /// 在 profile/ 下生成对应的简历变体草稿（如 target-a）
        #[arg(long, value_name = "SLUG")]
        scaffold: Option<String>,
        /// 输出 JSON 结果
        #[arg(long)]
        json: bool,
    },
    /// 拉取或读取公开职位源，按匹配度排序并跳过已投递岗位
    Recommend {
        /// 职位源配置文件路径
        #[arg(long, value_name = "PATH")]
        config: Option<PathBuf>,
        /// 从本地 JSON 文件读取职位列表
        #[arg(long, value_name = "PATH")]
        from_file: Option<PathBuf>,
        /// 保留前 N 条推荐结果
        #[arg(long, default_value_t = 20, value_name = "N")]
        top: usize,
        /// 将 draft = true 的草稿文章纳入匹配
        #[arg(long)]
        include_drafts: bool,
        /// 不写入 output/jobs/picks-YYYY-MM-DD.md 摘要文件
        #[arg(long)]
        no_save: bool,
        /// 输出 JSON 结果
        #[arg(long)]
        json: bool,
    },
    /// 记录一次职位投递到 output/jobs/applied.jsonl
    Track {
        /// 投递单位或团队名称
        #[arg(long, value_name = "ORG")]
        company: String,
        /// 投递岗位名称
        #[arg(long, value_name = "ROLE")]
        title: String,
        /// 岗位链接（用于后续筛选去重）
        #[arg(long, default_value = "", value_name = "URL")]
        url: String,
        /// 使用的简历文件名或变体名
        #[arg(long, default_value = "cv.typ", value_name = "NAME")]
        variant: String,
        /// 投递状态，例如 applied、interview、offer
        #[arg(long, default_value = "applied", value_name = "STATUS")]
        status: String,
        /// 补充备注
        #[arg(long, default_value = "", value_name = "TEXT")]
        notes: String,
        /// 投递日期（默认当天 YYYY-MM-DD）
        #[arg(long, value_name = "YYYY-MM-DD")]
        date: Option<String>,
    },
    /// 查看本地投递记录
    History {
        /// 输出 JSON 数组
        #[arg(long)]
        json: bool,
    },
}

pub fn run(root: &Path, command: JobsCommand) -> Result<()> {
    match command {
        JobsCommand::Match {
            file,
            text,
            title,
            include_drafts,
            scaffold,
            json,
        } => {
            let jd_text = match (file, text) {
                (Some(_), Some(_)) => {
                    bail!("--file 与 --text 不能同时指定，请只提供一种职位描述输入。");
                }
                (Some(path), None) => fs::read_to_string(&path)
                    .with_context(|| format!("无法读取职位描述文件：{}", path.display()))?,
                (None, Some(inline)) => inline,
                (None, None) => {
                    bail!("请通过 --file <路径> 或 --text <文本> 提供职位描述。");
                }
            };
            if jd_text.trim().is_empty() {
                bail!("职位描述内容不能为空。");
            }
            let report = jobs::match_job(root, &jd_text, title.as_deref(), include_drafts)?;
            let scaffolded_path = match scaffold.as_deref() {
                Some(slug) => Some(jobs::scaffold_variant(
                    root,
                    slug,
                    title.as_deref(),
                    Some(&report),
                )?),
                None => None,
            };
            if json {
                let payload = serde_json::json!({
                    "report": report,
                    "scaffolded_path": scaffolded_path,
                });
                println!("{}", serde_json::to_string_pretty(&payload)?);
            } else {
                let rendered = jobs::format_match_markdown(&report);
                print!("{rendered}");
                if !rendered.ends_with('\n') {
                    println!();
                }
                if let Some(path) = scaffolded_path {
                    println!("已生成简历变体草稿：{}", path.display());
                }
            }
        }
        JobsCommand::Recommend {
            config,
            from_file,
            top,
            include_drafts,
            no_save,
            json,
        } => {
            let options = jobs::RecommendOptions {
                config_path: config,
                from_file,
                top,
                include_drafts,
                write_digest: !no_save,
            };
            let report = jobs::recommend_jobs(root, &options)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                let rendered = jobs::format_recommend_markdown(&report);
                print!("{rendered}");
                if !rendered.ends_with('\n') {
                    println!();
                }
                if let Some(digest) = report
                    .digest_path
                    .as_ref()
                    .filter(|path| !rendered.contains(&path.display().to_string()))
                {
                    println!("筛选摘要已写入：{}", digest.display());
                }
            }
        }
        JobsCommand::Track {
            company,
            title,
            url,
            variant,
            status,
            notes,
            date,
        } => {
            let date = date.unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());
            let record = jobs::ApplicationRecord {
                date,
                company,
                title,
                url,
                variant,
                status,
                notes,
            };
            let ledger_path = jobs::record_application(root, &record)?;
            println!("已记录投递：{}", ledger_path.display());
        }
        JobsCommand::History { json } => {
            let records = jobs::list_applications(root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&records)?);
            } else if records.is_empty() {
                println!("暂无投递记录。");
            } else {
                for item in records {
                    let mut line = format!(
                        "{}\t{}\t{}\t[{}]\t{}",
                        item.date, item.company, item.title, item.status, item.variant
                    );
                    if !item.url.is_empty() {
                        let _ = write!(line, "\t{}", item.url);
                    }
                    if !item.notes.is_empty() {
                        let _ = write!(line, "\t({})", item.notes);
                    }
                    println!("{line}");
                }
            }
        }
    }
    Ok(())
}
