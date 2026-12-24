//! Local evidence-backed job matching, tailored resume scaffolding, public job
//! feed ranking and application tracking.
//!
//! Matching uses only verified local evidence from `site/content/posts/**/index.md`
//! and `profile/cv.typ` (falling back to `site/data/profile.json`), flagging
//! uncovered requirements rather than fabricating experience.

use crate::markdown::markdown_body;
use crate::references::{parse_frontmatter, read_utf8_sig, truthy};
use anyhow::{anyhow, bail, Context, Result};
use chrono::{DateTime, Local};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperienceHit {
    pub org: String,
    pub role: String,
    pub title: String,
    pub kind: String,
    pub score: u32,
    pub matched_terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleHit {
    pub slug: String,
    pub title: String,
    pub draft: bool,
    pub tags: Vec<String>,
    pub score: u32,
    pub matched_terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobMatchReport {
    pub jd_title: String,
    pub overall_score: u32,
    pub matched_keywords: Vec<String>,
    pub unmatched_requirements: Vec<String>,
    pub experience_hits: Vec<ExperienceHit>,
    pub article_hits: Vec<ArticleHit>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct JobPosting {
    pub id: String,
    pub source: String,
    pub company: String,
    pub title: String,
    pub location: String,
    pub url: String,
    pub description: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankedJob {
    pub posting: JobPosting,
    pub score: u32,
    pub matched_keywords: Vec<String>,
    pub top_experience: Option<String>,
    pub top_article: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RecommendOptions {
    pub config_path: Option<PathBuf>,
    pub from_file: Option<PathBuf>,
    pub top: usize,
    pub include_drafts: bool,
    pub write_digest: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendReport {
    pub total_fetched: usize,
    pub skipped_applied: usize,
    pub ranked: Vec<RankedJob>,
    pub digest_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ApplicationRecord {
    pub date: String,
    pub company: String,
    pub title: String,
    pub url: String,
    pub variant: String,
    pub status: String,
    pub notes: String,
}

// ---------------------------------------------------------------------------
// Evidence Corpus
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct IndexedText {
    raw_lower: String,
    ascii_tokens: HashSet<String>,
}

impl IndexedText {
    fn from_text(text: &str) -> Self {
        Self {
            raw_lower: text.to_lowercase(),
            ascii_tokens: extract_ascii_tokens_set(text),
        }
    }

    fn matches(&self, keyword: &str) -> bool {
        if keyword.is_empty() {
            return false;
        }
        if keyword.is_ascii() {
            let lower = keyword.to_ascii_lowercase();
            if self.ascii_tokens.contains(&lower) {
                return true;
            }
            if lower.contains([' ', '-', '/', '.']) {
                return contains_ascii_phrase(&self.raw_lower, &lower);
            }
            false
        } else {
            self.raw_lower.contains(&keyword.to_lowercase())
        }
    }
}

#[derive(Debug, Clone)]
struct CorpusExperience {
    org: String,
    role: String,
    title: String,
    kind: String,
    header_idx: IndexedText,
    body_idx: IndexedText,
}

#[derive(Debug, Clone)]
struct CorpusArticle {
    slug: String,
    title: String,
    draft: bool,
    tags: Vec<String>,
    title_idx: IndexedText,
    tags_idx: IndexedText,
    desc_idx: IndexedText,
    body_idx: IndexedText,
}

#[derive(Debug, Clone, Default)]
struct EvidenceCorpus {
    profile_scalars: Vec<IndexedText>,
    experiences: Vec<CorpusExperience>,
    articles: Vec<CorpusArticle>,
}

impl EvidenceCorpus {
    fn matches_anywhere(&self, keyword: &str) -> bool {
        self.profile_scalars.iter().any(|s| s.matches(keyword))
            || self
                .experiences
                .iter()
                .any(|e| e.header_idx.matches(keyword) || e.body_idx.matches(keyword))
            || self.articles.iter().any(|a| {
                a.title_idx.matches(keyword)
                    || a.tags_idx.matches(keyword)
                    || a.desc_idx.matches(keyword)
                    || a.body_idx.matches(keyword)
            })
    }
}

fn load_corpus(root: &Path, include_drafts: bool) -> Result<EvidenceCorpus> {
    let mut corpus = EvidenceCorpus::default();
    let (profile_val, extra_skills) = load_profile_readonly(root);

    for skill_text in extra_skills {
        if !skill_text.trim().is_empty() {
            corpus
                .profile_scalars
                .push(IndexedText::from_text(&skill_text));
        }
    }

    if let Some(obj) = profile_val.as_object() {
        for field in [
            "tagline",
            "research_interests",
            "current_research",
            "intro",
            "display_name",
            "english_name",
        ] {
            if let Some(val) = obj.get(field).and_then(Value::as_str) {
                if !val.trim().is_empty() {
                    corpus.profile_scalars.push(IndexedText::from_text(val));
                }
            }
        }
        if let Some(edu) = obj.get("education").and_then(Value::as_array) {
            for item in edu {
                let text = [
                    item.get("degree").and_then(Value::as_str).unwrap_or(""),
                    item.get("school").and_then(Value::as_str).unwrap_or(""),
                    item.get("detail").and_then(Value::as_str).unwrap_or(""),
                ]
                .join(" ");
                if !text.trim().is_empty() {
                    corpus.profile_scalars.push(IndexedText::from_text(&text));
                }
            }
        }
        if let Some(honors) = obj.get("honors").and_then(Value::as_array) {
            for item in honors {
                if let Some(title) = item.get("title").and_then(Value::as_str) {
                    if !title.trim().is_empty() {
                        corpus.profile_scalars.push(IndexedText::from_text(title));
                    }
                }
            }
        }
        if let Some(exps) = obj.get("experiences").and_then(Value::as_array) {
            for item in exps {
                let org = str_field(item, "org");
                let role = str_field(item, "role");
                let kind = str_field(item, "kind");
                let paper_title = str_field(item, "paper_title");
                let web_title = str_field(item, "web_title");
                let venue = str_field(item, "venue");
                let summary = str_field(item, "summary");
                let bullets: Vec<&str> = item
                    .get("bullets")
                    .and_then(Value::as_array)
                    .map(|arr| arr.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();

                let title = if !paper_title.is_empty() {
                    paper_title.clone()
                } else if !web_title.is_empty() {
                    web_title.clone()
                } else {
                    role.clone()
                };

                let header_text = format!("{org} {role} {paper_title} {web_title} {venue}");
                let body_text = format!("{summary}\n{}", bullets.join("\n"));

                corpus.experiences.push(CorpusExperience {
                    org,
                    role,
                    title,
                    kind,
                    header_idx: IndexedText::from_text(&header_text),
                    body_idx: IndexedText::from_text(&body_text),
                });
            }
        }
    }

    corpus.articles = load_articles(root, include_drafts)?;
    Ok(corpus)
}

fn str_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Evaluate `profile/cv.typ` in a read-only Typst invocation, falling back
/// gracefully to `site/data/profile.json` or an empty profile.
fn load_profile_readonly(root: &Path) -> (Value, Vec<String>) {
    let mut extra_skills = Vec::new();
    let cv_path = root.join("profile").join("cv.typ");

    if cv_path.is_file() {
        if let Ok(raw_cv) = read_utf8_sig(&cv_path) {
            extra_skills.extend(extract_typst_skills_fallback(&raw_cv));
        }
        if let Some((profile, skills)) = eval_cv_with_typst(root, &cv_path) {
            if !skills.is_empty() {
                extra_skills = skills;
            }
            return (profile, extra_skills);
        }
    }

    let profile_json = root.join("site").join("data").join("profile.json");
    if profile_json.is_file() {
        if let Ok(raw) = read_utf8_sig(&profile_json) {
            if let Ok(parsed) = serde_json::from_str::<Value>(&raw) {
                return (parsed, extra_skills);
            }
        }
    }

    (Value::Null, extra_skills)
}

fn eval_cv_with_typst(root: &Path, cv_path: &Path) -> Option<(Value, Vec<String>)> {
    let root_abs = std::path::absolute(root).ok()?;
    let cv_abs = std::path::absolute(cv_path).ok()?;
    let profile_dir = cv_abs.parent()?;
    let typst = crate::tools::tool_path("typst", &root_abs).ok()?;

    let eval_args: Vec<OsString> = vec![
        "eval".into(),
        "query(<profile>).map(it => it.value)".into(),
        "--in".into(),
        cv_abs.clone().into(),
        "--root".into(),
        profile_dir.into(),
    ];
    let output = Command::new(&typst).args(&eval_args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    let mut arr = serde_json::from_str::<Vec<Value>>(&stdout).ok()?;
    if arr.is_empty() {
        return None;
    }
    let profile = arr.remove(0);

    let mut skills = Vec::new();
    let skills_args: Vec<OsString> = vec![
        "eval".into(),
        "import \"cv.typ\": skills; skills".into(),
        "--root".into(),
        profile_dir.into(),
    ];
    if let Ok(sk_out) = Command::new(&typst).args(&skills_args).output() {
        if sk_out.status.success() {
            if let Ok(sk_json) = serde_json::from_slice::<Value>(&sk_out.stdout) {
                if let Some(items) = sk_json.as_array() {
                    for entry in items {
                        let label = str_field(entry, "label");
                        let text = str_field(entry, "items");
                        let combined = format!("{label} {text}");
                        if !combined.trim().is_empty() {
                            skills.push(combined);
                        }
                    }
                }
            }
        }
    }

    Some((profile, skills))
}

static QUOTED_TYPST_STR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""((?:[^"\\]|\\.)*)""#).unwrap());

/// Fallback extractor for `#let skills = (...)` string literals when Typst is unavailable.
fn extract_typst_skills_fallback(cv_source: &str) -> Vec<String> {
    let Some(start) = cv_source.find("#let skills") else {
        return Vec::new();
    };
    let tail = &cv_source[start..];
    let end = tail[11..]
        .find("\n#")
        .map_or(tail.len(), |offset| 11 + offset);
    let block = &tail[..end];
    QUOTED_TYPST_STR
        .captures_iter(block)
        .map(|cap| cap[1].to_string())
        .filter(|s| !s.trim().is_empty())
        .collect()
}

fn load_articles(root: &Path, include_drafts: bool) -> Result<Vec<CorpusArticle>> {
    let posts_dir = root.join("site").join("content").join("posts");
    if !posts_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut index_files = Vec::new();
    collect_index_markdown(&posts_dir, &mut index_files)?;
    index_files.sort();

    let mut articles = Vec::new();
    for path in index_files {
        let raw = read_utf8_sig(&path)?;
        let (meta, _) = parse_frontmatter(&raw)?;
        let draft = truthy(meta.get("draft"));
        if draft && !include_drafts {
            continue;
        }

        let dir_slug = path
            .parent()
            .and_then(|p| p.strip_prefix(&posts_dir).ok())
            .map(|rel| {
                rel.components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .unwrap_or_default();
        if dir_slug.is_empty() {
            continue;
        }

        let slug = meta
            .get("slug")
            .and_then(toml::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&dir_slug)
            .to_string();

        let title = meta
            .get("title")
            .and_then(toml::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&slug)
            .to_string();

        let description = meta
            .get("description")
            .and_then(toml::Value::as_str)
            .unwrap_or("")
            .to_string();

        let mut tags = Vec::new();
        if let Some(arr) = meta
            .get("taxonomies")
            .and_then(toml::Value::as_table)
            .and_then(|t| t.get("tags"))
            .and_then(toml::Value::as_array)
            .or_else(|| meta.get("tags").and_then(toml::Value::as_array))
        {
            for item in arr {
                if let Some(tag) = item.as_str() {
                    let trimmed = tag.trim();
                    if !trimmed.is_empty() {
                        tags.push(trimmed.to_string());
                    }
                }
            }
        }

        let body = markdown_body(&raw);
        let title_and_slug = format!("{title} {slug}");
        let tags_joined = tags.join(" ");

        articles.push(CorpusArticle {
            slug,
            title,
            draft,
            tags,
            title_idx: IndexedText::from_text(&title_and_slug),
            tags_idx: IndexedText::from_text(&tags_joined),
            desc_idx: IndexedText::from_text(&description),
            body_idx: IndexedText::from_text(body),
        });
    }
    Ok(articles)
}

fn collect_index_markdown(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let path = entry.path();
        if file_type.is_dir() {
            collect_index_markdown(&path, out)?;
        } else if file_type.is_file() && entry.file_name() == "index.md" {
            out.push(path);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Bilingual Keyword Extraction & Requirement Gap Analysis
// ---------------------------------------------------------------------------

static ASCII_TOKEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)[a-z][a-z0-9]*(?:\+\+|#)|[a-z][a-z0-9+#.\-/]*[a-z0-9+#]|[a-z]{2,}").unwrap()
});

static CJK_RUN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u4e00-\u9fff]{2,}").unwrap());

static BULLET_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:[-*•·▪▸>]|\d{1,2}[.、)）]|\(\d{1,2}\)|（\d{1,2}）|[一二三四五六七八九十]+[、.])\s*")
        .unwrap()
});

const ENGLISH_STOPWORDS: &[&str] = &[
    "a",
    "able",
    "about",
    "above",
    "across",
    "after",
    "all",
    "also",
    "am",
    "among",
    "an",
    "and",
    "any",
    "apply",
    "are",
    "around",
    "as",
    "at",
    "ability",
    "background",
    "bachelor",
    "bachelors",
    "based",
    "be",
    "because",
    "been",
    "before",
    "being",
    "best",
    "between",
    "bonus",
    "both",
    "bring",
    "build",
    "building",
    "built",
    "but",
    "by",
    "can",
    "candidate",
    "candidates",
    "care",
    "clear",
    "closely",
    "collaborate",
    "collaboration",
    "comfortable",
    "communication",
    "company",
    "complex",
    "computer",
    "contribute",
    "core",
    "create",
    "creating",
    "cross",
    "culture",
    "current",
    "daily",
    "day",
    "deep",
    "degree",
    "deliver",
    "delivering",
    "demonstrated",
    "department",
    "description",
    "desired",
    "detail",
    "detailed",
    "develop",
    "developer",
    "developing",
    "development",
    "different",
    "diverse",
    "do",
    "does",
    "doing",
    "drive",
    "driving",
    "duties",
    "each",
    "effective",
    "either",
    "end",
    "engineer",
    "engineering",
    "engineers",
    "english",
    "ensure",
    "environment",
    "equal",
    "equivalent",
    "etc",
    "every",
    "excellent",
    "excited",
    "existing",
    "experience",
    "experienced",
    "expertise",
    "familiar",
    "familiarity",
    "fast",
    "field",
    "first",
    "fluent",
    "focus",
    "focused",
    "following",
    "for",
    "from",
    "full",
    "functional",
    "future",
    "get",
    "global",
    "good",
    "great",
    "grow",
    "growing",
    "growth",
    "hands",
    "hands-on",
    "have",
    "having",
    "help",
    "helping",
    "here",
    "high",
    "highly",
    "hiring",
    "how",
    "http",
    "https",
    "ideal",
    "ideally",
    "impact",
    "implement",
    "implementing",
    "improve",
    "improving",
    "in",
    "include",
    "including",
    "independent",
    "independently",
    "industry",
    "information",
    "innovation",
    "innovative",
    "interest",
    "intern",
    "internship",
    "into",
    "is",
    "it",
    "its",
    "job",
    "join",
    "joining",
    "junior",
    "just",
    "keep",
    "key",
    "kind",
    "know",
    "knowledge",
    "large",
    "lead",
    "leading",
    "learn",
    "learning",
    "least",
    "level",
    "life",
    "like",
    "location",
    "looking",
    "maintain",
    "maintaining",
    "make",
    "making",
    "manage",
    "management",
    "manager",
    "many",
    "master",
    "masters",
    "may",
    "member",
    "members",
    "minimum",
    "mission",
    "modern",
    "month",
    "months",
    "more",
    "most",
    "motivated",
    "multiple",
    "must",
    "need",
    "needed",
    "needs",
    "new",
    "nice",
    "nice-to-have",
    "no",
    "non",
    "not",
    "now",
    "of",
    "offer",
    "office",
    "on",
    "one",
    "only",
    "open",
    "opportunity",
    "or",
    "organization",
    "other",
    "others",
    "our",
    "out",
    "over",
    "own",
    "ownership",
    "paced",
    "part",
    "partner",
    "passion",
    "passionate",
    "people",
    "per",
    "phd",
    "place",
    "plan",
    "planning",
    "plus",
    "position",
    "practical",
    "prefer",
    "preferred",
    "prior",
    "problem",
    "problems",
    "process",
    "product",
    "production",
    "products",
    "professional",
    "proficiency",
    "proficient",
    "program",
    "project",
    "projects",
    "proven",
    "provide",
    "qualification",
    "qualifications",
    "quality",
    "quickly",
    "real",
    "related",
    "relevant",
    "reliable",
    "remote",
    "require",
    "required",
    "requirement",
    "requirements",
    "research",
    "researcher",
    "responsibilities",
    "responsibility",
    "responsible",
    "results",
    "right",
    "role",
    "roles",
    "salary",
    "same",
    "scale",
    "science",
    "seeking",
    "self",
    "senior",
    "set",
    "several",
    "share",
    "ship",
    "shipping",
    "should",
    "similar",
    "skill",
    "skills",
    "small",
    "so",
    "software",
    "solid",
    "solution",
    "solutions",
    "solve",
    "solving",
    "some",
    "someone",
    "staff",
    "stakeholders",
    "standard",
    "standards",
    "start",
    "startup",
    "status",
    "strong",
    "student",
    "success",
    "successful",
    "such",
    "support",
    "supporting",
    "system",
    "systems",
    "take",
    "team",
    "teams",
    "tech",
    "technical",
    "technologies",
    "technology",
    "than",
    "that",
    "the",
    "their",
    "them",
    "then",
    "there",
    "these",
    "they",
    "things",
    "think",
    "thinking",
    "this",
    "those",
    "through",
    "time",
    "title",
    "to",
    "together",
    "tool",
    "tools",
    "top",
    "track",
    "turn",
    "type",
    "under",
    "understand",
    "understanding",
    "university",
    "up",
    "us",
    "use",
    "used",
    "user",
    "users",
    "using",
    "value",
    "various",
    "very",
    "want",
    "way",
    "we",
    "well",
    "what",
    "when",
    "where",
    "which",
    "while",
    "who",
    "will",
    "with",
    "within",
    "without",
    "work",
    "working",
    "world",
    "would",
    "write",
    "writing",
    "written",
    "www",
    "year",
    "years",
    "you",
    "your",
];

static STOPWORDS_SET: LazyLock<HashSet<&'static str>> =
    LazyLock::new(|| ENGLISH_STOPWORDS.iter().copied().collect());

/// Single-character Chinese grammatical particles / conjunctions used to segment runs.
const CJK_SPLIT_CHARS: &[char] = &[
    '的', '了', '和', '与', '及', '或', '等', '在', '对', '为', '以', '从', '到', '有', '无', '是',
    '并', '且', '但', '而', '将', '把', '被', '给', '向', '于', '由', '按', '含', '及', '或', '之',
];

/// Boilerplate Chinese JD phrases that are not domain skills.
const CJK_STOP_PHRASES: &[&str] = &[
    "岗位职责",
    "任职要求",
    "职位描述",
    "岗位要求",
    "任职资格",
    "工作内容",
    "加分项",
    "优先考虑",
    "工作经验",
    "项目经验",
    "相关经验",
    "本科及以上",
    "硕士及以上",
    "计算机相关专业",
    "相关专业",
    "团队合作",
    "沟通能力",
    "学习能力",
    "责任心",
    "自驱力",
    "抗压能力",
    "解决问题",
    "熟悉",
    "精通",
    "掌握",
    "了解",
    "具备",
    "具有",
    "负责",
    "参与",
    "协助",
    "完成",
    "进行",
    "支持",
    "推进",
    "使用",
    "利用",
    "通过",
    "基于",
    "面向",
    "围绕",
    "关于",
    "相关",
    "以上",
    "以下",
    "优先",
    "加分",
    "经验",
    "经历",
    "能力",
    "要求",
    "职责",
    "岗位",
    "职位",
    "工作",
    "团队",
    "沟通",
    "协作",
    "合作",
    "良好",
    "优秀",
    "扎实",
    "深入",
    "深刻",
    "一定",
    "较强",
    "熟练",
    "独立",
    "日常",
    "能够",
    "可以",
    "需要",
    "必须",
    "至少",
    "本科",
    "硕士",
    "博士",
    "学历",
    "专业",
    "背景",
    "年限",
    "不限",
    "全职",
    "实习",
    "经验者",
    "大规模",
    "高可用",
    "可扩展",
    "跨平台",
];

/// Generic trailing action nouns/verbs peeled from long Chinese domain compounds
/// so e.g. `命令行工具开发` also yields `命令行工具`.
const CJK_TRAILING_VERBS: &[&str] = &[
    "工作流",
    "流水线",
    "开发",
    "构建",
    "建设",
    "设计",
    "实现",
    "优化",
    "调优",
    "运维",
    "部署",
    "测试",
    "维护",
    "管理",
    "整理",
    "流程",
    "实践",
    "应用",
    "审计",
    "落地",
];

fn normalize_ascii_token(raw: &str) -> Option<String> {
    let trimmed = raw.trim_matches(|c: char| matches!(c, '.' | '-' | '/'));
    if trimmed.len() < 2 {
        return None;
    }
    if trimmed.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if STOPWORDS_SET.contains(lower.as_str()) {
        return None;
    }
    // Skip URL-like domains or pure version strings like v1.2
    if lower.ends_with(".com") || lower.ends_with(".org") || lower.ends_with(".io") {
        return None;
    }
    Some(lower)
}

fn extract_ascii_tokens_set(text: &str) -> HashSet<String> {
    let mut set = HashSet::new();
    for m in ASCII_TOKEN_RE.find_iter(text) {
        let raw = m.as_str();
        let trimmed = raw.trim_matches(|c: char| matches!(c, '.' | '-' | '/'));
        if trimmed.len() >= 2 {
            let lower = trimmed.to_ascii_lowercase();
            set.insert(lower.clone());
            // Also index sub-parts of slash/hyphen compounds like `CI/CD` or `rust-analyzer`
            for part in trimmed.split(['/', '-']) {
                if part.len() >= 2 {
                    set.insert(part.to_ascii_lowercase());
                }
            }
        }
    }
    set
}

fn contains_ascii_phrase(haystack_lower: &str, needle_lower: &str) -> bool {
    let mut start = 0;
    while let Some(pos) = haystack_lower[start..].find(needle_lower) {
        let abs = start + pos;
        let end = abs + needle_lower.len();
        let before_ok = abs == 0
            || !haystack_lower[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric());
        let after_ok = end == haystack_lower.len()
            || !haystack_lower[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

/// Extract ordered, deduplicated bilingual domain keywords from JD text.
fn extract_keywords(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut push = |term: String| {
        if !term.is_empty() && seen.insert(term.clone()) {
            out.push(term);
        }
    };

    // Walk lines in order so keywords appear in natural JD reading order.
    for line in text.lines() {
        for m in ASCII_TOKEN_RE.find_iter(line) {
            if let Some(tok) = normalize_ascii_token(m.as_str()) {
                push(tok);
            }
        }
        for m in CJK_RUN_RE.find_iter(line) {
            for term in extract_cjk_terms_from_run(m.as_str()) {
                push(term);
            }
        }
    }
    out
}

fn extract_cjk_terms_from_run(run: &str) -> Vec<String> {
    let mut segments: Vec<String> = run
        .split(|c| CJK_SPLIT_CHARS.contains(&c))
        .filter(|s| s.chars().count() >= 2)
        .map(str::to_string)
        .collect();

    // Split/strip known boilerplate JD phrases.
    for stop in CJK_STOP_PHRASES {
        let mut next = Vec::new();
        for seg in segments {
            if seg == *stop {
                continue;
            }
            for piece in seg.split(stop) {
                if piece.chars().count() >= 2 {
                    next.push(piece.to_string());
                }
            }
        }
        segments = next;
    }

    let mut terms = Vec::new();
    for seg in segments {
        let char_len = seg.chars().count();
        if char_len < 2 {
            continue;
        }
        // Check if peeling a generic trailing verb reveals a core domain noun phrase.
        let mut peeled = None;
        if char_len >= 4 {
            for suffix in CJK_TRAILING_VERBS {
                if let Some(stem) = seg.strip_suffix(suffix) {
                    if stem.chars().count() >= 2 && !CJK_STOP_PHRASES.contains(&stem) {
                        peeled = Some(stem.to_string());
                        break;
                    }
                }
            }
        }
        if let Some(stem) = peeled {
            terms.push(stem);
        } else if char_len <= 10 {
            terms.push(seg);
        } else {
            // Very long unsegmented clause: keep first 6 chars only if non-boilerplate.
            let head: String = seg.chars().take(6).collect();
            terms.push(head);
        }
    }
    terms
}

fn infer_jd_title(jd_text: &str, explicit: Option<&str>) -> String {
    if let Some(title) = explicit.map(str::trim).filter(|t| !t.is_empty()) {
        return title.to_string();
    }
    for line in jd_text.lines() {
        let cleaned = line.trim().trim_start_matches('#').trim();
        if cleaned.is_empty() {
            continue;
        }
        let stripped = BULLET_PREFIX_RE.replace(cleaned, "");
        let candidate = stripped.trim();
        if candidate.is_empty() {
            continue;
        }
        let chars: Vec<char> = candidate.chars().collect();
        if chars.len() <= 48 {
            return candidate.to_string();
        }
        let prefix: String = chars.into_iter().take(48).collect();
        return format!("{prefix}…");
    }
    "未命名岗位".to_string()
}

fn is_section_header_line(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.starts_with('#') {
        return true;
    }
    if (trimmed.ends_with(':') || trimmed.ends_with('：')) && trimmed.chars().count() <= 24 {
        return true;
    }
    matches!(
        trimmed.to_lowercase().as_str(),
        "requirements"
            | "qualifications"
            | "responsibilities"
            | "about the role"
            | "what you'll do"
            | "what we look for"
            | "preferred qualifications"
            | "minimum qualifications"
            | "岗位职责"
            | "任职要求"
            | "职位要求"
            | "职位描述"
            | "岗位要求"
            | "加分项"
    )
}

fn extract_unmatched_requirements(
    jd_text: &str,
    has_explicit_title: bool,
    corpus: &EvidenceCorpus,
) -> Vec<String> {
    let non_empty_lines: Vec<&str> = jd_text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let multi_line = non_empty_lines.len() > 1;

    let mut unmatched = Vec::new();
    let mut seen = HashSet::new();

    for (idx, &raw_line) in non_empty_lines.iter().enumerate() {
        if is_section_header_line(raw_line) {
            continue;
        }
        // When no explicit title was provided on a multi-line JD, skip line 0 if it looks
        // like a standalone job title rather than a bullet requirement.
        if !has_explicit_title
            && multi_line
            && idx == 0
            && !BULLET_PREFIX_RE.is_match(raw_line)
            && raw_line.chars().count() <= 50
        {
            continue;
        }

        let cleaned = BULLET_PREFIX_RE.replace(raw_line, "").trim().to_string();
        if cleaned.is_empty() {
            continue;
        }
        let line_keywords = extract_keywords(&cleaned);
        if line_keywords.is_empty() {
            continue;
        }
        let any_hit = line_keywords.iter().any(|kw| corpus.matches_anywhere(kw));
        if !any_hit && seen.insert(cleaned.clone()) {
            unmatched.push(cleaned);
            if unmatched.len() >= 8 {
                break;
            }
        }
    }
    unmatched
}

// ---------------------------------------------------------------------------
// Public API: match_job & format_match_markdown
// ---------------------------------------------------------------------------

pub fn match_job(
    root: &Path,
    jd_text: &str,
    jd_title: Option<&str>,
    include_drafts: bool,
) -> Result<JobMatchReport> {
    let corpus = load_corpus(root, include_drafts)?;
    Ok(match_job_with_corpus(&corpus, jd_text, jd_title))
}

fn match_job_with_corpus(
    corpus: &EvidenceCorpus,
    jd_text: &str,
    jd_title: Option<&str>,
) -> JobMatchReport {
    let has_explicit_title = jd_title.is_some_and(|t| !t.trim().is_empty());
    let resolved_title = infer_jd_title(jd_text, jd_title);
    let jd_keywords = extract_keywords(jd_text);

    let matched_keywords: Vec<String> = jd_keywords
        .iter()
        .filter(|kw| corpus.matches_anywhere(kw))
        .cloned()
        .collect();

    let mut experience_hits = Vec::new();
    for exp in &corpus.experiences {
        let mut score = 0u32;
        let mut matched_terms = Vec::new();
        for kw in &jd_keywords {
            let in_header = exp.header_idx.matches(kw);
            let in_body = exp.body_idx.matches(kw);
            if in_header || in_body {
                score += if in_header && in_body {
                    11
                } else if in_header {
                    8
                } else {
                    5
                };
                matched_terms.push(kw.clone());
            }
        }
        if score > 0 {
            experience_hits.push(ExperienceHit {
                org: exp.org.clone(),
                role: exp.role.clone(),
                title: exp.title.clone(),
                kind: exp.kind.clone(),
                score,
                matched_terms,
            });
        }
    }
    experience_hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.matched_terms.len().cmp(&a.matched_terms.len()))
            .then_with(|| a.title.cmp(&b.title))
    });

    let mut article_hits = Vec::new();
    for art in &corpus.articles {
        let mut score = 0u32;
        let mut matched_terms = Vec::new();
        for kw in &jd_keywords {
            let mut kw_pts = 0u32;
            if art.title_idx.matches(kw) {
                kw_pts += 10;
            }
            if art.tags_idx.matches(kw) {
                kw_pts += 8;
            }
            if art.desc_idx.matches(kw) {
                kw_pts += 4;
            }
            if art.body_idx.matches(kw) {
                kw_pts += 3;
            }
            if kw_pts > 0 {
                score += kw_pts;
                matched_terms.push(kw.clone());
            }
        }
        if score > 0 {
            article_hits.push(ArticleHit {
                slug: art.slug.clone(),
                title: art.title.clone(),
                draft: art.draft,
                tags: art.tags.clone(),
                score,
                matched_terms,
            });
        }
    }
    article_hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.draft.cmp(&b.draft))
            .then_with(|| a.slug.cmp(&b.slug))
    });

    let overall_score = if jd_keywords.is_empty() || matched_keywords.is_empty() {
        0
    } else {
        let coverage = matched_keywords.len() as f64 / jd_keywords.len() as f64;
        let base = (coverage * 75.0).round() as u32;
        let exp_depth: u32 = experience_hits.iter().take(2).map(|h| h.score).sum();
        let art_depth: u32 = article_hits.iter().take(2).map(|h| h.score).sum();
        let bonus = (exp_depth + art_depth).min(25);
        (base + bonus).clamp(1, 100)
    };

    let unmatched_requirements =
        extract_unmatched_requirements(jd_text, has_explicit_title, corpus);

    JobMatchReport {
        jd_title: resolved_title,
        overall_score,
        matched_keywords,
        unmatched_requirements,
        experience_hits,
        article_hits,
    }
}

pub fn format_match_markdown(report: &JobMatchReport) -> String {
    let mut out = String::new();
    out.push_str(&format!("# 岗位匹配报告：{}\n\n", report.jd_title));

    out.push_str("## 匹配得分\n\n");
    out.push_str(&format!("- 综合得分：{} / 100\n\n", report.overall_score));

    out.push_str("## 匹配关键词\n\n");
    if report.matched_keywords.is_empty() {
        out.push_str("无匹配关键词。\n\n");
    } else {
        out.push_str(&format!("- {}\n\n", report.matched_keywords.join("、")));
    }

    out.push_str("## 支撑经历\n\n");
    if report.experience_hits.is_empty() {
        out.push_str("暂无匹配的简历经历。\n\n");
    } else {
        for hit in &report.experience_hits {
            out.push_str(&format!(
                "- **{} · {}**（{}，得分 {}）：{}\n",
                hit.org,
                hit.role,
                hit.title,
                hit.score,
                hit.matched_terms.join("、")
            ));
        }
        out.push('\n');
    }

    out.push_str("## 关联博客文章\n\n");
    if report.article_hits.is_empty() {
        out.push_str("暂无匹配的博客文章。\n\n");
    } else {
        for hit in &report.article_hits {
            let draft_note = if hit.draft { "，草稿" } else { "" };
            out.push_str(&format!(
                "- **{}**（`{}`{}，得分 {}）：{}\n",
                hit.title,
                hit.slug,
                draft_note,
                hit.score,
                hit.matched_terms.join("、")
            ));
        }
        out.push('\n');
    }

    out.push_str("## 待补充/未覆盖要求\n\n");
    if report.unmatched_requirements.is_empty() {
        out.push_str("未检出明显空白项，请结合原岗位描述人工复核。\n");
    } else {
        for gap in &report.unmatched_requirements {
            out.push_str(&format!("- {gap}\n"));
        }
    }

    out
}

// ---------------------------------------------------------------------------
// Public API: Tailored Resume Variant Scaffolder
// ---------------------------------------------------------------------------

static VALID_SLUG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[a-zA-Z0-9._-]+\z").unwrap());

fn normalize_variant_stem(target_slug: &str) -> Result<String> {
    if target_slug.is_empty() || !VALID_SLUG_RE.is_match(target_slug) || target_slug.contains("..")
    {
        bail!(
            "无效的简历变体名称 '{}'：仅允许字母、数字、点、下划线和连字符，且不能包含 '..'。",
            target_slug
        );
    }
    let lower = target_slug.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "cv" | "cv.typ" | "layout" | "layout.typ" | "."
    ) {
        bail!("简历变体名称不能使用保留文件名 '{}'。", target_slug);
    }
    let without_ext = target_slug.strip_suffix(".typ").unwrap_or(target_slug);
    let stem = without_ext.strip_prefix("cv.").unwrap_or(without_ext);
    let stem_lower = stem.to_ascii_lowercase();
    if stem.is_empty()
        || stem.starts_with('.')
        || stem.ends_with('.')
        || matches!(stem_lower.as_str(), "cv" | "layout")
    {
        bail!("无效的简历变体名称 '{}'。", target_slug);
    }
    Ok(stem.to_string())
}

fn clean_comment_line(text: &str) -> String {
    text.replace(['\r', '\n'], " ").trim().to_string()
}

pub fn scaffold_variant(
    root: &Path,
    target_slug: &str,
    jd_title: Option<&str>,
    report: Option<&JobMatchReport>,
) -> Result<PathBuf> {
    let stem = normalize_variant_stem(target_slug)?;
    let profile_dir = root.join("profile");
    let base_cv = profile_dir.join("cv.typ");
    if !base_cv.is_file() {
        bail!("缺少主简历文件：{}", base_cv.display());
    }
    let target_path = profile_dir.join(format!("cv.{stem}.typ"));
    if target_path.exists() {
        bail!("目标简历变体已存在：{}", target_path.display());
    }

    let cv_source = read_utf8_sig(&base_cv)?;
    let has_skills = cv_source.contains("skills");
    let has_links = cv_source.contains("header-links");

    let resolved_title = jd_title
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .or_else(|| report.map(|r| r.jd_title.as_str()))
        .unwrap_or(&stem);

    let mut content = String::new();
    content.push_str(&format!("// 针对岗位生成的本地简历变体：cv.{stem}.typ\n"));
    content.push_str(&format!(
        "// 目标岗位：{}\n",
        clean_comment_line(resolved_title)
    ));
    content.push_str(&format!(
        "// 编译命令：blogctl resume --variant {stem} --max-pages 1\n"
    ));

    if let Some(rep) = report {
        content.push_str(&format!("// 匹配得分：{} / 100\n", rep.overall_score));
        if !rep.matched_keywords.is_empty() {
            content.push_str(&format!(
                "// 匹配关键词：{}\n",
                clean_comment_line(&rep.matched_keywords.join("、"))
            ));
        }
        if !rep.experience_hits.is_empty() {
            content.push_str("// 优先突出的支撑经历：\n");
            for exp in rep.experience_hits.iter().take(4) {
                content.push_str(&format!(
                    "//   - {} · {}（{}，匹配：{}）\n",
                    clean_comment_line(&exp.org),
                    clean_comment_line(&exp.role),
                    clean_comment_line(&exp.title),
                    clean_comment_line(&exp.matched_terms.join("、"))
                ));
            }
        }
        if !rep.article_hits.is_empty() {
            content.push_str("// 关联技术文章证据：\n");
            for art in rep.article_hits.iter().take(4) {
                content.push_str(&format!(
                    "//   - {}（slug: {}，匹配：{}）\n",
                    clean_comment_line(&art.title),
                    clean_comment_line(&art.slug),
                    clean_comment_line(&art.matched_terms.join("、"))
                ));
            }
        }
        if !rep.unmatched_requirements.is_empty() {
            content.push_str("// 待人工核对的未覆盖要求（勿编造未验证经历）：\n");
            for gap in &rep.unmatched_requirements {
                content.push_str(&format!("//   - {}\n", clean_comment_line(gap)));
            }
        }
    }

    content.push_str("#import \"layout.typ\": render-resume\n");
    if has_skills && has_links {
        content.push_str("#import \"cv.typ\": profile, skills, header-links\n");
    } else {
        let mut imports = vec!["profile"];
        if has_skills {
            imports.push("skills");
        }
        if has_links {
            imports.push("header-links");
        }
        content.push_str(&format!("#import \"cv.typ\": {}\n", imports.join(", ")));
        if !has_skills {
            content.push_str("#let skills = ()\n");
        }
        if !has_links {
            content.push_str("#let header-links = ()\n");
        }
    }

    content.push_str(
        "\n// 如需针对该岗位微调摘要或经历顺序，可在下方基于 profile 构造副本后再传入 render-resume。\n",
    );
    content.push_str("#metadata(profile) <profile>\n");
    content.push_str(
        "#render-resume(profile, skills: skills, phone: sys.inputs.at(\"phone\", default: \"\"), wechat: sys.inputs.at(\"wechat\", default: \"\"), links: header-links)\n",
    );

    fs::write(&target_path, content)?;
    Ok(target_path)
}

// ---------------------------------------------------------------------------
// Public Job Feeds: Config, Fetchers, Parsers & Ranking
// ---------------------------------------------------------------------------

const fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Default, Deserialize)]
struct JobsConfig {
    #[serde(default)]
    focus_keywords: Vec<String>,
    #[serde(default)]
    exclude_keywords: Vec<String>,
    #[serde(default)]
    locations: Vec<String>,
    #[serde(default)]
    sources: Vec<JobSourceConfig>,
}

#[derive(Debug, Clone, Deserialize)]
struct JobSourceConfig {
    #[serde(default = "default_true")]
    enabled: bool,
    #[serde(default)]
    name: String,
    kind: String,
    #[serde(default)]
    board: Option<String>,
    #[serde(default)]
    company: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    path: Option<String>,
}

fn load_jobs_config(root: &Path, options: &RecommendOptions) -> Result<JobsConfig> {
    if let Some(explicit) = &options.config_path {
        let resolved = resolve_input_path(root, explicit);
        if !resolved.is_file() {
            bail!("找不到职位配置文件：{}", resolved.display());
        }
        let raw = read_utf8_sig(&resolved)?;
        return toml::from_str::<JobsConfig>(&raw)
            .with_context(|| format!("解析职位配置失败：{}", resolved.display()));
    }

    for candidate in [
        "profile/jobs.local.toml",
        "profile/jobs.toml",
        "profile/jobs.example.toml",
    ] {
        let path = root.join(candidate);
        if path.is_file() {
            let raw = read_utf8_sig(&path)?;
            return toml::from_str::<JobsConfig>(&raw)
                .with_context(|| format!("解析职位配置失败：{}", path.display()));
        }
    }

    if options.from_file.is_some() {
        return Ok(JobsConfig::default());
    }

    bail!(
        "未找到职位配置文件（profile/jobs.local.toml、profile/jobs.toml 或 profile/jobs.example.toml），也未指定 --from-file。"
    )
}

fn resolve_input_path(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() || path.is_file() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

fn http_get_text(url: &str) -> Result<String> {
    let agent = ureq::AgentBuilder::new()
        .try_proxy_from_env(true)
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(30))
        .user_agent("research-blog-jobs/0.1")
        .build();
    let response = agent
        .get(url)
        .call()
        .with_context(|| format!("拉取公开职位源失败：{url}"))?;
    response
        .into_string()
        .with_context(|| format!("读取职位源响应失败：{url}"))
}

fn fetch_source(root: &Path, src: &JobSourceConfig) -> Result<Vec<JobPosting>> {
    let kind = src.kind.trim().to_ascii_lowercase();
    let source_label = if src.name.trim().is_empty() {
        kind.clone()
    } else {
        src.name.trim().to_string()
    };

    match kind.as_str() {
        "greenhouse" => {
            let board = src
                .board
                .as_deref()
                .or(src.company.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow!("Greenhouse 职位源 '{}' 缺少 board 字段", source_label))?;
            let url =
                format!("https://boards-api.greenhouse.io/v1/boards/{board}/jobs?content=true");
            let body = http_get_text(&url)?;
            let default_company = if src.name.trim().is_empty() {
                board
            } else {
                src.name.trim()
            };
            parse_greenhouse_json(&body, &source_label, default_company)
        }
        "lever" => {
            let company = src
                .company
                .as_deref()
                .or(src.board.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow!("Lever 职位源 '{}' 缺少 company 字段", source_label))?;
            let url = format!("https://api.lever.co/v0/postings/{company}?mode=json");
            let body = http_get_text(&url)?;
            let default_company = if src.name.trim().is_empty() {
                company
            } else {
                src.name.trim()
            };
            parse_lever_json(&body, &source_label, default_company)
        }
        "rss" => {
            let url = src
                .url
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow!("RSS 职位源 '{}' 缺少 url 字段", source_label))?;
            let body = http_get_text(url)?;
            parse_rss_xml(&body, &source_label)
        }
        "json_file" => {
            let raw_path = src
                .path
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow!("json_file 职位源 '{}' 缺少 path 字段", source_label))?;
            let path = if Path::new(raw_path).is_absolute() {
                PathBuf::from(raw_path)
            } else {
                root.join(raw_path)
            };
            let body = read_utf8_sig(&path)
                .with_context(|| format!("读取本地职位 JSON 失败：{}", path.display()))?;
            parse_jobs_json(&body, &source_label)
        }
        other => bail!(
            "不支持的职位源类型 '{}'（支持 greenhouse、lever、rss、json_file）",
            other
        ),
    }
}

fn value_as_string(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

static HTML_BLOCK_TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)<\s*(?:br\s*/?|/p|/div|/li|/tr|/h[1-6]|li(?:\s[^>]*)?)\s*>").unwrap()
});
static HTML_ANY_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static NUMERIC_ENTITY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&#(?:x([0-9a-fA-F]{1,6})|(\d{1,7}));").unwrap());

fn unescape_html_entities(input: &str) -> String {
    let named = input
        .replace("&lt;", "<")
        .replace("&LT;", "<")
        .replace("&gt;", ">")
        .replace("&GT;", ">")
        .replace("&quot;", "\"")
        .replace("&QUOT;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&NBSP;", " ")
        .replace("&ndash;", "–")
        .replace("&mdash;", "—");
    let numeric = NUMERIC_ENTITY_RE.replace_all(&named, |caps: &regex::Captures| {
        let code = caps
            .get(1)
            .and_then(|m| u32::from_str_radix(m.as_str(), 16).ok())
            .or_else(|| caps.get(2).and_then(|m| m.as_str().parse::<u32>().ok()));
        code.and_then(char::from_u32)
            .map_or_else(String::new, |c| c.to_string())
    });
    numeric.replace("&amp;", "&").replace("&AMP;", "&")
}

/// Strip HTML entities and tags (including double-encoded Greenhouse HTML) while
/// preserving line breaks between list items and paragraphs.
fn clean_html_to_text(html: &str) -> String {
    if html.trim().is_empty() {
        return String::new();
    }
    // First pass unescapes `&lt;li&gt;` in double-encoded Greenhouse payloads.
    let unescaped_once = unescape_html_entities(html);
    let with_breaks = HTML_BLOCK_TAG_RE.replace_all(&unescaped_once, "\n");
    let without_tags = HTML_ANY_TAG_RE.replace_all(&with_breaks, " ");
    let plain = unescape_html_entities(&without_tags);

    let mut lines = Vec::new();
    for raw_line in plain.lines() {
        let collapsed = raw_line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !collapsed.is_empty() {
            lines.push(collapsed);
        }
    }
    lines.join("\n")
}

fn parse_greenhouse_json(
    body: &str,
    source_name: &str,
    default_company: &str,
) -> Result<Vec<JobPosting>> {
    let parsed: Value = serde_json::from_str(body).context("解析 Greenhouse JSON 失败")?;
    let jobs = parsed
        .get("jobs")
        .and_then(Value::as_array)
        .or_else(|| parsed.as_array())
        .ok_or_else(|| anyhow!("Greenhouse 响应缺少 jobs 数组"))?;

    let mut out = Vec::new();
    for item in jobs {
        let id = value_as_string(item.get("id"));
        let title = value_as_string(item.get("title"));
        if title.is_empty() && id.is_empty() {
            continue;
        }
        let company = {
            let explicit = value_as_string(item.get("company_name"));
            if explicit.is_empty() {
                default_company.to_string()
            } else {
                explicit
            }
        };
        let location = item
            .get("location")
            .and_then(|loc| {
                loc.get("name")
                    .and_then(Value::as_str)
                    .or_else(|| loc.as_str())
            })
            .unwrap_or("")
            .trim()
            .to_string();
        let url = {
            let abs = value_as_string(item.get("absolute_url"));
            if abs.is_empty() {
                value_as_string(item.get("url"))
            } else {
                abs
            }
        };
        let raw_content = item
            .get("content")
            .and_then(Value::as_str)
            .or_else(|| item.get("description").and_then(Value::as_str))
            .unwrap_or("");
        let description = clean_html_to_text(raw_content);
        let updated_at = value_as_string(item.get("updated_at"));

        out.push(JobPosting {
            id: if id.is_empty() { url.clone() } else { id },
            source: source_name.to_string(),
            company,
            title,
            location,
            url,
            description,
            updated_at,
        });
    }
    Ok(out)
}

fn format_timestamp_value(v: Option<&Value>) -> String {
    match v {
        Some(Value::Number(n)) => {
            if let Some(raw) = n.as_i64() {
                let dt = if raw > 10_000_000_000 {
                    DateTime::from_timestamp_millis(raw)
                } else {
                    DateTime::from_timestamp(raw, 0)
                };
                if let Some(dt) = dt {
                    return dt.format("%Y-%m-%d").to_string();
                }
                return raw.to_string();
            }
            n.to_string()
        }
        Some(Value::String(s)) => s.trim().to_string(),
        _ => String::new(),
    }
}

fn parse_lever_json(
    body: &str,
    source_name: &str,
    default_company: &str,
) -> Result<Vec<JobPosting>> {
    let parsed: Value = serde_json::from_str(body).context("解析 Lever JSON 失败")?;
    let items = parsed
        .as_array()
        .or_else(|| parsed.get("postings").and_then(Value::as_array))
        .ok_or_else(|| anyhow!("Lever 响应应为职位数组"))?;

    let mut out = Vec::new();
    for item in items {
        let id = value_as_string(item.get("id"));
        let title = {
            let text = value_as_string(item.get("text"));
            if text.is_empty() {
                value_as_string(item.get("title"))
            } else {
                text
            }
        };
        if title.is_empty() && id.is_empty() {
            continue;
        }
        let location = item
            .get("categories")
            .and_then(|c| c.get("location"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let url = {
            let hosted = value_as_string(item.get("hostedUrl"));
            if hosted.is_empty() {
                value_as_string(item.get("url"))
            } else {
                hosted
            }
        };

        let mut desc_parts = Vec::new();
        if let Some(plain) = item
            .get("descriptionPlain")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            desc_parts.push(plain.to_string());
        } else if let Some(html) = item.get("description").and_then(Value::as_str) {
            let cleaned = clean_html_to_text(html);
            if !cleaned.is_empty() {
                desc_parts.push(cleaned);
            }
        }
        if let Some(lists) = item.get("lists").and_then(Value::as_array) {
            for section in lists {
                let heading = value_as_string(section.get("text"));
                let content = section
                    .get("content")
                    .and_then(Value::as_str)
                    .map(clean_html_to_text)
                    .unwrap_or_default();
                if !heading.is_empty() {
                    desc_parts.push(heading);
                }
                if !content.is_empty() {
                    desc_parts.push(content);
                }
            }
        }
        let description = desc_parts.join("\n");
        let updated_at = format_timestamp_value(item.get("createdAt"));

        out.push(JobPosting {
            id: if id.is_empty() { url.clone() } else { id },
            source: source_name.to_string(),
            company: default_company.to_string(),
            title,
            location,
            url,
            description,
            updated_at,
        });
    }
    Ok(out)
}

static RSS_ITEM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<item(?:\s[^>]*)?>(.*?)</item>").unwrap());
static ATOM_ENTRY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<entry(?:\s[^>]*)?>(.*?)</entry>").unwrap());
static ATOM_LINK_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<link\b([^>]*)/?>").unwrap());
static HREF_ATTR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\bhref\s*=\s*["']([^"']+)["']"#).unwrap());
static REL_ATTR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\brel\s*=\s*["']([^"']+)["']"#).unwrap());
static CDATA_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<!\[CDATA\[(.*?)\]\]>").unwrap());

fn strip_cdata(raw: &str) -> String {
    CDATA_RE
        .replace_all(raw.trim(), |caps: &regex::Captures| caps[1].to_string())
        .trim()
        .to_string()
}

fn extract_xml_tag(block: &str, tag_names: &[&str]) -> Option<String> {
    for name in tag_names {
        let pattern = format!(
            r"(?is)<{tag}(?:\s[^>]*)?>(.*?)</{tag}\s*>",
            tag = regex::escape(name)
        );
        if let Ok(re) = Regex::new(&pattern) {
            if let Some(caps) = re.captures(block) {
                let inner = strip_cdata(&caps[1]);
                if !inner.is_empty() {
                    return Some(inner);
                }
            }
        }
    }
    None
}

fn extract_rss_or_atom_link(block: &str) -> String {
    // Prefer Atom `<link ... href="..." />` with rel="alternate" or no rel,
    // or RSS `<link>https://...</link>`.
    let mut fallback_href = None;
    for caps in ATOM_LINK_TAG_RE.captures_iter(block) {
        let attrs = &caps[1];
        if let Some(href_cap) = HREF_ATTR_RE.captures(attrs) {
            let href = unescape_html_entities(href_cap[1].trim());
            let rel = REL_ATTR_RE
                .captures(attrs)
                .map(|c| c[1].to_ascii_lowercase());
            if rel.as_deref().is_none_or(|r| r == "alternate") {
                return href;
            }
            if fallback_href.is_none() {
                fallback_href = Some(href);
            }
        }
    }
    if let Some(text_link) = extract_xml_tag(block, &["link"]) {
        return unescape_html_entities(&text_link);
    }
    fallback_href.unwrap_or_default()
}

fn parse_rss_xml(xml: &str, source_name: &str) -> Result<Vec<JobPosting>> {
    let blocks: Vec<&str> = if RSS_ITEM_RE.is_match(xml) {
        RSS_ITEM_RE
            .captures_iter(xml)
            .filter_map(|c| c.get(1).map(|m| m.as_str()))
            .collect()
    } else {
        ATOM_ENTRY_RE
            .captures_iter(xml)
            .filter_map(|c| c.get(1).map(|m| m.as_str()))
            .collect()
    };

    let mut out = Vec::new();
    for block in blocks {
        let raw_title = extract_xml_tag(block, &["title"]).unwrap_or_default();
        let title = clean_html_to_text(&raw_title);
        let url = extract_rss_or_atom_link(block);
        let id = extract_xml_tag(block, &["guid", "id"])
            .map(|s| unescape_html_entities(&s))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| url.clone());
        let raw_desc = extract_xml_tag(
            block,
            &["content:encoded", "content", "description", "summary"],
        )
        .unwrap_or_default();
        let description = clean_html_to_text(&raw_desc);
        let updated_at = extract_xml_tag(block, &["pubDate", "updated", "published", "dc:date"])
            .map(|s| unescape_html_entities(&s))
            .unwrap_or_default();
        let company = extract_xml_tag(block, &["company", "dc:creator", "name"])
            .map(|s| clean_html_to_text(&s))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| source_name.to_string());
        let location = extract_xml_tag(block, &["location", "job:location"])
            .map(|s| clean_html_to_text(&s))
            .unwrap_or_default();

        if title.is_empty() && id.is_empty() && url.is_empty() {
            continue;
        }

        out.push(JobPosting {
            id,
            source: source_name.to_string(),
            company,
            title,
            location,
            url,
            description,
            updated_at,
        });
    }
    Ok(out)
}

fn parse_jobs_json(text: &str, default_source: &str) -> Result<Vec<JobPosting>> {
    let value: Value = serde_json::from_str(text).context("解析职位 JSON 文件失败")?;
    let arr = value
        .as_array()
        .or_else(|| value.get("jobs").and_then(Value::as_array))
        .or_else(|| value.get("postings").and_then(Value::as_array))
        .ok_or_else(|| anyhow!("职位 JSON 须为数组或包含 jobs 数组的字典"))?;

    let mut out = Vec::new();
    for entry in arr {
        let mut posting: JobPosting = match serde_json::from_value(entry.clone()) {
            Ok(p) => p,
            Err(_) => {
                // Tolerate numeric `id` in hand-crafted JSON fixtures.
                JobPosting {
                    id: value_as_string(entry.get("id")),
                    source: value_as_string(entry.get("source")),
                    company: value_as_string(entry.get("company")),
                    title: value_as_string(entry.get("title")),
                    location: value_as_string(entry.get("location")),
                    url: value_as_string(entry.get("url")),
                    description: value_as_string(entry.get("description")),
                    updated_at: value_as_string(entry.get("updated_at")),
                }
            }
        };
        if posting.source.trim().is_empty() {
            posting.source = default_source.to_string();
        }
        if posting.id.trim().is_empty() {
            posting.id = if !posting.url.trim().is_empty() {
                posting.url.trim().to_string()
            } else {
                format!("{}:{}", posting.company.trim(), posting.title.trim())
            };
        }
        out.push(posting);
    }
    Ok(out)
}

fn normalize_url_key(s: &str) -> String {
    s.trim().trim_end_matches('/').to_ascii_lowercase()
}

fn is_already_applied(posting: &JobPosting, ledger: &[ApplicationRecord]) -> bool {
    let post_id = posting.id.trim();
    let post_url = normalize_url_key(&posting.url);
    let post_company = posting.company.trim().to_lowercase();
    let post_title = posting.title.trim().to_lowercase();

    ledger.iter().any(|rec| {
        let rec_url_raw = rec.url.trim();
        if !rec_url_raw.is_empty() {
            let rec_url = normalize_url_key(rec_url_raw);
            if (!post_url.is_empty() && post_url == rec_url)
                || (!post_id.is_empty() && post_id.eq_ignore_ascii_case(rec_url_raw))
            {
                return true;
            }
        }
        let rec_company = rec.company.trim().to_lowercase();
        let rec_title = rec.title.trim().to_lowercase();
        !rec_company.is_empty()
            && !rec_title.is_empty()
            && rec_company == post_company
            && rec_title == post_title
    })
}

fn text_matches_filter_term(haystack: &IndexedText, term: &str) -> bool {
    let trimmed = term.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.is_ascii() && trimmed.len() <= 3 {
        haystack.matches(trimmed)
    } else {
        haystack.raw_lower.contains(&trimmed.to_lowercase())
    }
}

pub fn recommend_jobs(root: &Path, options: &RecommendOptions) -> Result<RecommendReport> {
    let config = load_jobs_config(root, options)?;
    let mut fetched = Vec::new();

    for source in config.sources.iter().filter(|s| s.enabled) {
        fetched.extend(fetch_source(root, source)?);
    }

    if let Some(file_path) = &options.from_file {
        let resolved = resolve_input_path(root, file_path);
        let raw = read_utf8_sig(&resolved)
            .with_context(|| format!("读取职位文件失败：{}", resolved.display()))?;
        fetched.extend(parse_jobs_json(&raw, "from_file")?);
    }

    let total_fetched = fetched.len();
    let applied_records = list_applications(root)?;
    let corpus = load_corpus(root, options.include_drafts)?;

    let active_excludes: Vec<&str> = config
        .exclude_keywords
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let active_locations: Vec<String> = config
        .locations
        .iter()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    let active_focus: Vec<&str> = config
        .focus_keywords
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    let mut skipped_applied = 0usize;
    let mut ranked = Vec::new();

    for posting in fetched {
        if is_already_applied(&posting, &applied_records) {
            skipped_applied += 1;
            continue;
        }

        let full_text = format!(
            "{} {} {}\n{}",
            posting.company, posting.title, posting.location, posting.description
        );
        let full_idx = IndexedText::from_text(&full_text);

        if active_excludes
            .iter()
            .any(|term| text_matches_filter_term(&full_idx, term))
        {
            continue;
        }

        if !active_locations.is_empty() {
            let loc_lower = posting.location.to_lowercase();
            let title_lower = posting.title.to_lowercase();
            let loc_ok = active_locations.iter().any(|wanted| {
                loc_lower.contains(wanted)
                    || (loc_lower.trim().is_empty() && title_lower.contains(wanted))
            });
            if !loc_ok {
                continue;
            }
        }

        let jd_input = format!("{}\n{}", posting.title, posting.description);
        let match_rep = match_job_with_corpus(&corpus, &jd_input, Some(posting.title.as_str()));

        let title_idx = IndexedText::from_text(&posting.title);
        let desc_idx = IndexedText::from_text(&posting.description);

        let mut focus_bonus = 0u32;
        let mut matched_keywords = match_rep.matched_keywords;
        for &fk in &active_focus {
            let in_title = text_matches_filter_term(&title_idx, fk);
            let in_desc = text_matches_filter_term(&desc_idx, fk);
            if in_title || in_desc {
                focus_bonus += if in_title { 8 } else { 4 };
                let normalized = if fk.is_ascii() {
                    fk.to_ascii_lowercase()
                } else {
                    fk.to_string()
                };
                if !matched_keywords
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(&normalized))
                {
                    matched_keywords.push(normalized);
                }
            }
        }

        let score = (match_rep.overall_score + focus_bonus.min(25)).min(100);
        let top_experience = match_rep
            .experience_hits
            .first()
            .map(|e| format!("{} · {}（{}）", e.org, e.role, e.title));
        let top_article = match_rep.article_hits.first().map(|a| a.title.clone());

        ranked.push(RankedJob {
            posting,
            score,
            matched_keywords,
            top_experience,
            top_article,
        });
    }

    ranked.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.matched_keywords.len().cmp(&a.matched_keywords.len()))
            .then_with(|| a.posting.company.cmp(&b.posting.company))
            .then_with(|| a.posting.title.cmp(&b.posting.title))
    });

    let limit = if options.top == 0 { 20 } else { options.top };
    ranked.truncate(limit);

    let mut report = RecommendReport {
        total_fetched,
        skipped_applied,
        ranked,
        digest_path: None,
    };

    if options.write_digest {
        let today = Local::now().format("%Y-%m-%d").to_string();
        let out_dir = root.join("output").join("jobs");
        fs::create_dir_all(&out_dir)?;
        let digest_file = out_dir.join(format!("picks-{today}.md"));
        report.digest_path = Some(digest_file.clone());
        let markdown = format_recommend_markdown(&report);
        fs::write(&digest_file, markdown)?;
    }

    Ok(report)
}

pub fn format_recommend_markdown(report: &RecommendReport) -> String {
    let mut out = String::new();
    out.push_str("# 公开职位筛选摘要\n\n");
    out.push_str(&format!("- 抓取职位总数：{}\n", report.total_fetched));
    out.push_str(&format!("- 已投递跳过数：{}\n", report.skipped_applied));
    out.push_str(&format!("- 展示候选数：{}\n", report.ranked.len()));
    if let Some(path) = &report.digest_path {
        out.push_str(&format!("- 摘要文件：{}\n", path.display()));
    }
    out.push('\n');

    if report.ranked.is_empty() {
        out.push_str("暂无符合筛选条件的职位。\n");
        return out;
    }

    out.push_str("## 候选职位列表\n\n");
    for (idx, item) in report.ranked.iter().enumerate() {
        let p = &item.posting;
        out.push_str(&format!(
            "### {}. [{} 分] {} — {}\n\n",
            idx + 1,
            item.score,
            p.company,
            p.title
        ));
        let mut meta = Vec::new();
        if !p.location.is_empty() {
            meta.push(format!("地点：{}", p.location));
        }
        if !p.source.is_empty() {
            meta.push(format!("来源：{}", p.source));
        }
        if !p.updated_at.is_empty() {
            meta.push(format!("更新：{}", p.updated_at));
        }
        if !meta.is_empty() {
            out.push_str(&format!("- {}\n", meta.join(" · ")));
        }
        if !p.url.is_empty() {
            out.push_str(&format!("- 链接：{}\n", p.url));
        }
        if !item.matched_keywords.is_empty() {
            out.push_str(&format!(
                "- 匹配关键词：{}\n",
                item.matched_keywords.join("、")
            ));
        }
        if let Some(exp) = &item.top_experience {
            out.push_str(&format!("- 关联经历：{exp}\n"));
        }
        if let Some(art) = &item.top_article {
            out.push_str(&format!("- 关联文章：{art}\n"));
        }
        out.push('\n');
    }
    out
}

// ---------------------------------------------------------------------------
// Public API: Application Ledger (output/jobs/applied.jsonl)
// ---------------------------------------------------------------------------

fn ledger_file_path(root: &Path) -> PathBuf {
    root.join("output").join("jobs").join("applied.jsonl")
}

pub fn record_application(root: &Path, record: &ApplicationRecord) -> Result<PathBuf> {
    if record.company.trim().is_empty() || record.title.trim().is_empty() {
        bail!("投递记录至少需要填写公司名称（company）与岗位名称（title）。");
    }
    let path = ledger_file_path(root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let line = serde_json::to_string(record)?;
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    writeln!(file, "{line}")?;
    Ok(path)
}

pub fn list_applications(root: &Path) -> Result<Vec<ApplicationRecord>> {
    let path = ledger_file_path(root);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = read_utf8_sig(&path)?;
    let mut records = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let rec: ApplicationRecord = serde_json::from_str(trimmed)
            .with_context(|| format!("{}:{}: 解析投递记录失败", path.display(), idx + 1))?;
        records.push(rec);
    }
    Ok(records)
}

// ---------------------------------------------------------------------------
// Offline Unit Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestDir(PathBuf);

    impl TestDir {
        fn new(label: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("blog-jobs-test-{label}-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn seed_demo_site(root: &Path) {
        fs::create_dir_all(root.join("site/data")).unwrap();
        fs::create_dir_all(root.join("site/content/posts/rust-typst")).unwrap();
        fs::create_dir_all(root.join("site/content/posts/draft-compiler")).unwrap();

        let profile_json = serde_json::json!({
            "schema_version": 1,
            "display_name": "测试作者",
            "english_name": "Demo Author",
            "intro": "围绕技术写作与静态网站工具链整理笔记。",
            "current_research": "纯文本知识管理与结构化排版",
            "research_interests": "Rust、Typst、静态分析、命令行工具",
            "github": "https://github.com/example/demo",
            "email": "demo@example.org",
            "location": "演示城市",
            "tagline": "Rust 工具 · Typst 排版 · 技术写作",
            "education": [
                {
                    "degree": "计算机科学硕士（演示）",
                    "school": "示例大学",
                    "date": "2024 - 2027",
                    "detail": "编译原理与程序分析方向"
                }
            ],
            "experiences": [
                {
                    "kind": "internship",
                    "org": "示例开源实验室",
                    "role": "系统研发实习生",
                    "date": "2026.06 - 2026.09",
                    "venue": "工程工具",
                    "status": "演示",
                    "paper_title": "基于 Rust 与 Typst 的文档构建流水线",
                    "web_title": "文档构建流水线",
                    "summary": "维护 Markdown 公式保护与单页简历校验。",
                    "bullets": [
                        "使用 Rust 实现命令行工具 blogctl，支持 Markdown 公式保护与书目引用整理。",
                        "集成 Typst 矢量图与结构化简历元数据校验。"
                    ]
                }
            ],
            "honors": []
        });
        fs::write(
            root.join("site/data/profile.json"),
            serde_json::to_string_pretty(&profile_json).unwrap(),
        )
        .unwrap();

        fs::write(
            root.join("site/content/posts/rust-typst/index.md"),
            "+++\ntitle = \"Rust 与 Typst 技术写作流水线\"\ndate = 2026-03-01\ndescription = \"介绍静态网站构建与公式保护\"\ndraft = false\n[taxonomies]\ntags = [\"rust\", \"typst\", \"writing\"]\n+++\n\n本文记录如何用 Rust 编写静态网站命令行工具，并结合 KaTeX 与 Typst 输出矢量图。\n",
        )
        .unwrap();

        fs::write(
            root.join("site/content/posts/draft-compiler/index.md"),
            "+++\ntitle = \"LLVM 编译器后端草稿\"\ndate = 2026-03-02\ndraft = true\n[taxonomies]\ntags = [\"llvm\", \"compiler\"]\n+++\n\n这是一篇关于 LLVM IR 与寄存器分配的草稿笔记。\n",
        )
        .unwrap();
    }

    #[test]
    fn bilingual_matching_scores_evidence_and_flags_honest_gaps() {
        let tmp = TestDir::new("match");
        seed_demo_site(tmp.path());

        let jd = "\
Developer Tools Engineer
任职要求：
- 熟悉 Rust 与命令行工具开发，理解静态网站构建流程
- 掌握 Markdown、KaTeX、Typst 等技术写作与结构化排版工具
- 精通 Kubernetes、Terraform 与多云容器集群运维
- Experience with Solidity smart contracts and EVM security auditing
";
        let report = match_job(tmp.path(), jd, None, false).unwrap();
        assert_eq!(report.jd_title, "Developer Tools Engineer");
        assert!(report.overall_score >= 40 && report.overall_score <= 100);
        assert!(report.matched_keywords.contains(&"rust".to_string()));
        assert!(report.matched_keywords.contains(&"typst".to_string()));
        assert!(report.matched_keywords.contains(&"markdown".to_string()));
        assert!(report.matched_keywords.contains(&"技术写作".to_string()));
        assert!(!report.experience_hits.is_empty());
        assert_eq!(report.article_hits.len(), 1);
        assert_eq!(report.article_hits[0].slug, "rust-typst");

        // Uncovered Kubernetes/Terraform and Solidity/EVM bullets must be flagged.
        assert_eq!(report.unmatched_requirements.len(), 2);
        assert!(report.unmatched_requirements[0].contains("Kubernetes"));
        assert!(report.unmatched_requirements[1].contains("Solidity"));

        // Draft posts are excluded by default and included when requested.
        let with_drafts = match_job(
            tmp.path(),
            "LLVM register allocation",
            Some("Compiler Role"),
            true,
        )
        .unwrap();
        assert_eq!(with_drafts.article_hits.len(), 1);
        assert!(with_drafts.article_hits[0].draft);
        assert_eq!(with_drafts.article_hits[0].slug, "draft-compiler");

        let md = format_match_markdown(&report);
        assert!(md.contains("## 匹配得分"));
        assert!(md.contains("## 匹配关键词"));
        assert!(md.contains("## 支撑经历"));
        assert!(md.contains("## 关联博客文章"));
        assert!(md.contains("## 待补充/未覆盖要求"));
    }

    #[test]
    fn scaffold_variant_validates_slug_and_writes_typst_file() {
        let tmp = TestDir::new("scaffold");
        seed_demo_site(tmp.path());
        fs::create_dir_all(tmp.path().join("profile")).unwrap();
        fs::write(
            tmp.path().join("profile/cv.typ"),
            "#import \"layout.typ\": render-resume\n#let profile = ()\n#let skills = ()\n#let header-links = ()\n",
        )
        .unwrap();

        for bad in [
            "",
            "cv",
            "cv.typ",
            "layout",
            "layout.typ",
            "cv.cv.typ",
            "cv.layout",
            "../escape",
            "a/b",
            "a\\b",
            "bad slug",
        ] {
            assert!(
                scaffold_variant(tmp.path(), bad, None, None).is_err(),
                "slug '{bad}' should be rejected"
            );
        }

        let rep = match_job(
            tmp.path(),
            "- 熟悉 Rust 与 Typst\n- 熟悉 Kubernetes 容器编排",
            Some("工具链工程师"),
            false,
        )
        .unwrap();

        let created = scaffold_variant(
            tmp.path(),
            "cv.toolchains-2026.typ",
            Some("工具链工程师"),
            Some(&rep),
        )
        .unwrap();
        assert_eq!(
            created,
            tmp.path().join("profile").join("cv.toolchains-2026.typ")
        );
        let text = fs::read_to_string(&created).unwrap();
        assert!(text.contains("// 目标岗位：工具链工程师"));
        assert!(text.contains("Kubernetes"));
        assert!(text.contains("#import \"layout.typ\": render-resume"));
        assert!(text.contains("#import \"cv.typ\": profile, skills, header-links"));
        assert!(text.contains(
            "#render-resume(profile, skills: skills, phone: sys.inputs.at(\"phone\", default: \"\"), wechat: sys.inputs.at(\"wechat\", default: \"\"), links: header-links)"
        ));

        // Refuses to overwrite an existing variant.
        assert!(scaffold_variant(tmp.path(), "toolchains-2026", None, None).is_err());
    }

    #[test]
    fn parses_greenhouse_lever_and_rss_atom_payloads_offline() {
        let gh_payload = r#"{
            "jobs": [
                {
                    "id": 4099123,
                    "title": "Rust Infrastructure Engineer",
                    "updated_at": "2026-10-15T12:00:00Z",
                    "location": { "name": "Remote - Global" },
                    "absolute_url": "https://boards.greenhouse.io/demo/jobs/4099123",
                    "content": "&lt;p&gt;Build developer tools in &lt;strong&gt;Rust&lt;/strong&gt; &amp;amp; Typst.&lt;/p&gt;&lt;ul&gt;&lt;li&gt;Experience with Markdown pipelines&lt;/li&gt;&lt;/ul&gt;"
                }
            ]
        }"#;
        let gh_jobs = parse_greenhouse_json(gh_payload, "DemoGH", "DemoCorp").unwrap();
        assert_eq!(gh_jobs.len(), 1);
        assert_eq!(gh_jobs[0].id, "4099123");
        assert_eq!(gh_jobs[0].company, "DemoCorp");
        assert_eq!(gh_jobs[0].location, "Remote - Global");
        assert!(gh_jobs[0]
            .description
            .contains("Build developer tools in Rust & Typst."));
        assert!(gh_jobs[0]
            .description
            .contains("Experience with Markdown pipelines"));

        let lever_payload = r#"[
            {
                "id": "lev-88",
                "text": "Technical Writer & Tooling Engineer",
                "createdAt": 1760000000000,
                "hostedUrl": "https://jobs.lever.co/demoorg/lev-88",
                "categories": { "location": "Beijing / Remote" },
                "descriptionPlain": "Own our plain-text publishing workflow.",
                "lists": [
                    {
                        "text": "Requirements",
                        "content": "<li>Rust and Typst</li><li>GitHub Actions</li>"
                    }
                ]
            }
        ]"#;
        let lever_jobs = parse_lever_json(lever_payload, "DemoLever", "DemoOrg").unwrap();
        assert_eq!(lever_jobs.len(), 1);
        assert_eq!(lever_jobs[0].id, "lev-88");
        assert_eq!(lever_jobs[0].title, "Technical Writer & Tooling Engineer");
        assert_eq!(lever_jobs[0].location, "Beijing / Remote");
        assert!(lever_jobs[0].description.contains("Rust and Typst"));
        assert!(!lever_jobs[0].updated_at.is_empty());

        let rss_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <rss version="2.0"><channel>
          <item>
            <title><![CDATA[Compiler Engineer (Rust)]]></title>
            <link>https://example.org/jobs/rss-1</link>
            <guid>rss-guid-1</guid>
            <pubDate>Mon, 12 Oct 2026 08:00:00 GMT</pubDate>
            <description><![CDATA[<p>Work on <b>Rust</b> static analysis &amp; Markdown docs.</p>]]></description>
          </item>
        </channel></rss>"#;
        let rss_jobs = parse_rss_xml(rss_xml, "ExampleRSS").unwrap();
        assert_eq!(rss_jobs.len(), 1);
        assert_eq!(rss_jobs[0].id, "rss-guid-1");
        assert_eq!(rss_jobs[0].url, "https://example.org/jobs/rss-1");
        assert_eq!(rss_jobs[0].title, "Compiler Engineer (Rust)");
        assert!(rss_jobs[0]
            .description
            .contains("Rust static analysis & Markdown docs."));

        let atom_xml = r#"<?xml version="1.0" encoding="utf-8"?>
        <feed xmlns="http://www.w3.org/2005/Atom">
          <entry>
            <title>Documentation Systems Engineer</title>
            <id>urn:uuid:atom-42</id>
            <link rel="self" href="https://example.org/feed/atom-42"/>
            <link rel="alternate" href="https://example.org/careers/atom-42"/>
            <updated>2026-10-18T00:00:00Z</updated>
            <summary type="html">&lt;p&gt;Typst &amp;amp; Zola static sites.&lt;/p&gt;</summary>
          </entry>
        </feed>"#;
        let atom_jobs = parse_rss_xml(atom_xml, "ExampleAtom").unwrap();
        assert_eq!(atom_jobs.len(), 1);
        assert_eq!(atom_jobs[0].url, "https://example.org/careers/atom-42");
        assert!(atom_jobs[0]
            .description
            .contains("Typst & Zola static sites."));
    }

    #[test]
    fn recommend_ranks_from_file_filters_and_skips_applied_ledger() {
        let tmp = TestDir::new("recommend");
        seed_demo_site(tmp.path());
        fs::create_dir_all(tmp.path().join("profile")).unwrap();

        fs::write(
            tmp.path().join("profile/jobs.local.toml"),
            r#"
focus_keywords = ["Rust", "Typst"]
exclude_keywords = ["外包"]
locations = ["Remote", "北京"]

[[sources]]
enabled = false
name = "Disabled Network Source"
kind = "greenhouse"
board = "unused"
"#,
        )
        .unwrap();

        let feed_path = tmp.path().join("sample-jobs.json");
        let postings = serde_json::json!([
            {
                "id": "job-rust-1",
                "company": "ToolingLab",
                "title": "Rust & Typst Engineer",
                "location": "Remote",
                "url": "https://example.org/jobs/1",
                "description": "Build Markdown, KaTeX, and Typst publishing tools in Rust."
            },
            {
                "id": "job-java-2",
                "company": "EnterpriseCo",
                "title": "Backend Developer",
                "location": "北京",
                "url": "https://example.org/jobs/2",
                "description": "Spring Boot and Oracle database maintenance."
            },
            {
                "id": "job-excluded-3",
                "company": "OutsourceVendor",
                "title": "Rust 外包驻场开发",
                "location": "北京",
                "url": "https://example.org/jobs/3",
                "description": "Rust 与命令行开发"
            },
            {
                "id": "job-loc-4",
                "company": "OnsiteOnly",
                "title": "Rust Engineer",
                "location": "London Onsite",
                "url": "https://example.org/jobs/4",
                "description": "Rust and Typst"
            }
        ]);
        fs::write(&feed_path, serde_json::to_string_pretty(&postings).unwrap()).unwrap();

        let opts = RecommendOptions {
            config_path: None,
            from_file: Some(feed_path.clone()),
            top: 10,
            include_drafts: false,
            write_digest: true,
        };
        let first = recommend_jobs(tmp.path(), &opts).unwrap();
        assert_eq!(first.total_fetched, 4);
        assert_eq!(first.skipped_applied, 0);
        // job-excluded-3 filtered by exclude_keywords; job-loc-4 filtered by locations.
        assert_eq!(first.ranked.len(), 2);
        assert_eq!(first.ranked[0].posting.id, "job-rust-1");
        assert!(first.ranked[0].score > first.ranked[1].score);
        assert!(first.ranked[0].top_experience.is_some());
        assert!(first.ranked[0].top_article.is_some());
        let digest = first.digest_path.as_ref().unwrap();
        assert!(digest.is_file());

        // Record an application and verify subsequent recommend skips it.
        let ledger = record_application(
            tmp.path(),
            &ApplicationRecord {
                date: "2026-10-20".into(),
                company: "ToolingLab".into(),
                title: "Rust & Typst Engineer".into(),
                url: String::new(),
                variant: "cv.toolchains.typ".into(),
                status: "applied".into(),
                notes: "官网投递".into(),
            },
        )
        .unwrap();
        assert!(ledger.is_file());
        let history = list_applications(tmp.path()).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].company, "ToolingLab");

        let second = recommend_jobs(
            tmp.path(),
            &RecommendOptions {
                write_digest: false,
                ..opts
            },
        )
        .unwrap();
        assert_eq!(second.skipped_applied, 1);
        assert_eq!(second.ranked.len(), 1);
        assert_eq!(second.ranked[0].posting.id, "job-java-2");
    }
}
