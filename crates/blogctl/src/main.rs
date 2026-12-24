//! blogctl：Research Blog 的命令行工具。构建、预览、检查和新建站点都在这里。

use anyhow::{bail, Result};
use blog_site::{article, builder, check, init, preview, profile, tools, zen, zotero};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[cfg(feature = "agent")]
mod agent;
mod jobs_cmd;

#[derive(Parser)]
#[command(
    name = "blogctl",
    version,
    about = "Research Blog：构建、预览和检查研究博客"
)]
struct Cli {
    /// 博客目录（含 site/config.toml）。默认从当前目录向上查找。
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 新建一个博客目录
    Init {
        /// 新目录；必须不存在或为空
        destination: PathBuf,
        /// 网站标题
        #[arg(long)]
        name: String,
        /// 公开网站根地址，支持子路径
        #[arg(long)]
        url: String,
        /// 公开显示的作者名称
        #[arg(long, default_value = "Researcher")]
        author: String,
        /// 只检查路径并列出摘要，不写文件
        #[arg(long)]
        dry_run: bool,
    },
    /// 新建一篇草稿
    New {
        /// 文章标题，支持中文、空格和标点
        title: String,
    },
    /// 构建公开网站到 site/public/
    Build {
        /// 临时换一个网站地址
        #[arg(long)]
        base_url: Option<String>,
        /// 不重新编译 Typst 图形
        #[arg(long)]
        skip_figures: bool,
    },
    /// 构建并检查公开网站
    Check {
        /// 临时换一个网站地址
        #[arg(long)]
        base_url: Option<String>,
    },
    /// 只检查已经构建好的网站
    Validate {
        /// 含 config.toml 的网站目录，默认 site/
        #[arg(long)]
        site: Option<PathBuf>,
        /// 构建输出目录，默认 SITE/public
        #[arg(long)]
        output: Option<PathBuf>,
        /// 构建时用的网站地址，默认读 config.toml
        #[arg(long)]
        base_url: Option<String>,
    },
    /// 实时预览，含草稿
    Preview {
        /// 不自动打开浏览器
        #[arg(long)]
        no_open: bool,
    },
    /// 从 profile/ 编译简历 PDF，并在启用时更新个人介绍
    Resume {
        /// 不注入 contact.local.json 中的私人联系方式
        #[arg(long)]
        public_only: bool,
        /// 编译指定简历变体，如 en 或 profile/cv.en.typ；省略时编译 profile/cv.typ
        #[arg(long, value_name = "NAME")]
        variant: Option<String>,
        /// 列出 profile/ 下可用的简历源文件
        #[arg(long)]
        list: bool,
        /// 检查渲染页数上限，例如 --max-pages 1
        #[arg(long, value_name = "N")]
        max_pages: Option<usize>,
        /// 输出 JSON 摘要
        #[arg(long)]
        json: bool,
    },
    /// 岗位匹配、公开职位筛选与投递记录
    #[command(subcommand)]
    Jobs(jobs_cmd::JobsCommand),
    /// 从 ZEN.md 同步样式参数
    Zen {
        /// 只检查，不写文件
        #[arg(long)]
        check: bool,
    },
    /// 检查并下载 Zola 和 Typst
    Tools {
        /// 只报告，不下载
        #[arg(long)]
        check: bool,
        /// 即使版本正确也重新下载
        #[arg(long)]
        force: bool,
        /// 在标准输出打印 JSON 摘要
        #[arg(long)]
        json: bool,
        /// 加在下载地址前面的镜像前缀，也可以用环境变量 RESEARCH_BLOG_DOWNLOAD_PREFIX
        #[arg(long)]
        proxy_prefix: Option<String>,
    },
    /// 项目私有的 Zotero 客户端（只在 Windows 上下载和启动）
    Zotero {
        /// setup 下载并校验，start 启动或复用，status 查看本机 Zotero
        #[arg(value_parser = ["setup", "start", "status"])]
        action: String,
        /// Zotero 本地 API 端口
        #[arg(long, default_value_t = 23119)]
        port: u32,
        /// 单独的测试配置目录，须在 .tools/ 里
        #[arg(long)]
        profile: Option<PathBuf>,
        /// 启动后打开的 zotero:// 链接
        #[arg(long)]
        uri: Option<String>,
        /// 隐藏 Zotero 窗口
        #[arg(long)]
        hidden: bool,
    },
    /// 文章助手：建索引、开本地问答服务
    #[cfg(feature = "agent")]
    #[command(subcommand)]
    Agent(agent::AgentCommand),
}

/// The nearest directory at or above the current one that holds site/config.toml.
fn find_root(explicit: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(root) = explicit {
        if !root.join("site").join("config.toml").is_file() {
            bail!("{} 里没有 site/config.toml，不是博客目录。", root.display());
        }
        return Ok(std::path::absolute(root)?);
    }
    let current = std::env::current_dir()?;
    for directory in current.ancestors() {
        if directory.join("site").join("config.toml").is_file() {
            return Ok(directory.to_path_buf());
        }
    }
    bail!("当前目录和上级目录里都没有 site/config.toml。请进入博客目录，或者用 --root 指定。")
}

fn check_site(
    root: &Path,
    site: Option<PathBuf>,
    output: Option<PathBuf>,
    base_url: Option<&str>,
) -> Result<()> {
    let site = site.unwrap_or_else(|| root.join("site"));
    let summary = check::validate_site(&site, output.as_deref(), base_url)?;
    println!(
        "PASS: {} pages, {} local links/anchors, {} searchable article(s), feed, sitemap and static-only output",
        summary.pages, summary.links, summary.articles
    );
    Ok(())
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Init {
            destination,
            name,
            url,
            author,
            dry_run,
        } => {
            let summary = init::initialize(&destination, &name, &url, &author, dry_run)?;
            println!("{}", serde_json::to_string_pretty(&summary.to_json())?);
            if !dry_run {
                println!(
                    "下一步：cd {}，然后运行 blogctl preview。",
                    summary.destination.display()
                );
            }
        }
        Commands::Tools {
            check,
            force,
            json,
            proxy_prefix,
        } => {
            let root = find_root(cli.root).unwrap_or(std::env::current_dir()?);
            let prefix =
                proxy_prefix.or_else(|| std::env::var("RESEARCH_BLOG_DOWNLOAD_PREFIX").ok());
            if !tools::run_setup(&root, check, force, json, prefix.as_deref())? {
                std::process::exit(1);
            }
        }
        Commands::New { title } => {
            let root = find_root(cli.root)?;
            let today = chrono::Local::now().format("%Y-%m-%d").to_string();
            let article =
                article::create_article(&title, &root.join("site/content/posts"), &today)?;
            println!("已创建草稿：{}", article.display());
        }
        Commands::Build {
            base_url,
            skip_figures,
        } => {
            let root = find_root(cli.root)?;
            builder::build(
                &root,
                &builder::BuildOptions {
                    base_url: base_url.as_deref(),
                    skip_figures,
                },
            )?;
        }
        Commands::Check { base_url } => {
            let root = find_root(cli.root)?;
            builder::build(
                &root,
                &builder::BuildOptions {
                    base_url: base_url.as_deref(),
                    skip_figures: false,
                },
            )?;
            check_site(&root, None, None, base_url.as_deref())?;
        }
        Commands::Validate {
            site,
            output,
            base_url,
        } => {
            let root = match &site {
                Some(_) => cli.root.unwrap_or_default(),
                None => find_root(cli.root)?,
            };
            check_site(&root, site, output, base_url.as_deref())?;
        }
        Commands::Preview { no_open } => {
            let root = find_root(cli.root)?;
            preview::preview(&root, !no_open)?;
        }
        Commands::Resume {
            public_only,
            variant,
            list,
            max_pages,
            json,
        } => {
            let root = find_root(cli.root)?;
            if list {
                let variants = profile::list_variants(&root)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&variants)?);
                } else if variants.is_empty() {
                    println!("profile/ 下没有简历源文件。");
                } else {
                    for name in variants {
                        println!("{name}");
                    }
                }
            } else {
                let summary =
                    profile::build_variant(&root, variant.as_deref(), !public_only, max_pages)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&summary)?);
                } else {
                    println!("简历源文件：{}", summary.source.display());
                    println!("输出 PDF：{}", summary.output_pdf.display());
                    if let Some(public_pdf) = summary
                        .public_pdf
                        .as_ref()
                        .filter(|path| *path != &summary.output_pdf)
                    {
                        println!("公开简历：{}", public_pdf.display());
                    }
                    println!("页数：{} 页", summary.pages);
                    if summary.synced_about {
                        println!(
                            "已更新 /about/ 数据与网站简历：{}",
                            root.join("site/static/resume.pdf").display()
                        );
                    } else if summary.variant == "cv.typ" {
                        println!(
                            "注：site/config.toml 中 extra.profile_enabled = false，仅生成 output/pdf/。"
                        );
                    }
                }
            }
        }
        Commands::Jobs(command) => {
            let root = find_root(cli.root)?;
            jobs_cmd::run(&root, command)?;
        }
        Commands::Zen { check } => {
            let root = find_root(cli.root)?;
            let changed = zen::sync(&root, check)?;
            if changed.is_empty() {
                println!("ZEN: all consumers are current.");
            } else {
                println!("ZEN: synced {} files.", changed.len());
            }
        }
        Commands::Zotero {
            action,
            port,
            profile,
            uri,
            hidden,
        } => {
            zotero::check_port(port)?;
            let root = find_root(cli.root)?;
            println!(
                "{}",
                zotero::run(
                    &root,
                    &action,
                    port,
                    profile.as_deref(),
                    uri.as_deref(),
                    hidden
                )?
            );
        }
        #[cfg(feature = "agent")]
        Commands::Agent(command) => {
            let root = find_root(cli.root)?;
            agent::run(&root, command)?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("错误：{error:#}");
            ExitCode::FAILURE
        }
    }
}
