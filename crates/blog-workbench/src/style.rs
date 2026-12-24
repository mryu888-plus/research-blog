//! Structured visual editor & WCAG contrast checker for `ZEN.md`.
//!
//! Reads and patches ONLY the `zen:tokens` JSON block inside `ZEN.md`, preserving
//! all prose, `zen:prompts`, editor syntax colors, contrast overrides, and schema keys.

use crate::models::{ContrastCheck, ZenPaletteInput, ZenStyleModel, ZenStylePreview};
use anyhow::{anyhow, bail, Result};
use blog_site::zen;
use regex::Regex;
use serde_json::{Map, Value};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

static TOKENS_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(<!-- zen:tokens -->\s*```json\s*)([\s\S]*?)(\s*```\s*<!-- /zen:tokens -->)")
        .unwrap()
});

fn parse_hex_rgb(hex: &str) -> Option<(f64, f64, f64)> {
    let h = hex.trim().strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()? as f64 / 255.0;
    let g = u8::from_str_radix(&h[2..4], 16).ok()? as f64 / 255.0;
    let b = u8::from_str_radix(&h[4..6], 16).ok()? as f64 / 255.0;
    Some((r, g, b))
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(hex: &str) -> Option<f64> {
    let (r, g, b) = parse_hex_rgb(hex)?;
    Some(0.2126 * srgb_to_linear(r) + 0.7152 * srgb_to_linear(g) + 0.0722 * srgb_to_linear(b))
}

pub fn contrast_ratio(fg: &str, bg: &str) -> f64 {
    let (Some(l1), Some(l2)) = (relative_luminance(fg), relative_luminance(bg)) else {
        return 0.0;
    };
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    ((hi + 0.05) / (lo + 0.05) * 100.0).round() / 100.0
}

fn palette_contrasts(p: &ZenPaletteInput) -> Vec<ContrastCheck> {
    [
        ("主文字 / 背景", &p.ink, &p.background),
        ("次文字 / 背景", &p.secondary, &p.background),
        ("辅助字 / 背景", &p.muted, &p.background),
        ("强调色 / 背景", &p.accent, &p.background),
    ]
    .into_iter()
    .map(|(label, fg, bg)| {
        let ratio = contrast_ratio(fg, bg);
        ContrastCheck {
            label: label.into(),
            ratio,
            pass_aa: ratio >= 4.5,
            pass_aaa: ratio >= 7.0,
        }
    })
    .collect()
}

fn extract_tokens_json(markdown: &str) -> Result<Value> {
    let caps = TOKENS_BLOCK
        .captures(markdown)
        .ok_or_else(|| anyhow!("ZEN.md 中未找到 zen:tokens JSON 区块。"))?;
    let raw = &caps[2];
    serde_json::from_str(raw).map_err(|e| anyhow!("ZEN.md zen:tokens JSON 格式错误：{e}"))
}

fn str_at(v: &Value, path: &[&str]) -> String {
    let mut cur = v;
    for key in path {
        let Some(next) = cur.get(*key) else {
            return String::new();
        };
        cur = next;
    }
    cur.as_str().unwrap_or_default().to_string()
}

fn num_at(v: &Value, path: &[&str], fallback: f64) -> f64 {
    let mut cur = v;
    for key in path {
        let Some(next) = cur.get(*key) else {
            return fallback;
        };
        cur = next;
    }
    cur.as_f64().unwrap_or(fallback)
}

fn read_palette(v: &Value, name: &str) -> ZenPaletteInput {
    ZenPaletteInput {
        background: str_at(v, &["palettes", name, "background"]),
        surface: str_at(v, &["palettes", name, "surface"]),
        raised: str_at(v, &["palettes", name, "raised"]),
        border: str_at(v, &["palettes", name, "border"]),
        edge: str_at(v, &["palettes", name, "edge"]),
        ink: str_at(v, &["palettes", name, "ink"]),
        secondary: str_at(v, &["palettes", name, "secondary"]),
        muted: str_at(v, &["palettes", name, "muted"]),
        accent: str_at(v, &["palettes", name, "accent"]),
        accent_muted: str_at(v, &["palettes", name, "accentMuted"]),
    }
}

pub fn read_zen_model(root: &Path) -> Result<ZenStyleModel> {
    let markdown = fs::read_to_string(root.join("ZEN.md"))?;
    let tokens = extract_tokens_json(&markdown)?;
    Ok(ZenStyleModel {
        name: str_at(&tokens, &["name"]),
        version: str_at(&tokens, &["version"]),
        page_width: num_at(&tokens, &["layout", "pageWidth"], 1040.0),
        reading_width: num_at(&tokens, &["layout", "readingWidth"], 720.0),
        article_width: num_at(&tokens, &["layout", "articleWidth"], 700.0),
        body_line_height: num_at(&tokens, &["layout", "bodyLineHeight"], 1.8),
        article_line_height: num_at(&tokens, &["layout", "articleLineHeight"], 1.95),
        radius_small: num_at(&tokens, &["radius", "small"], 3.0),
        radius_medium: num_at(&tokens, &["radius", "medium"], 6.0),
        radius_large: num_at(&tokens, &["radius", "large"], 8.0),
        feedback_ms: num_at(&tokens, &["motion", "feedbackMs"], 160.0),
        figure_fine_pt: num_at(&tokens, &["figure", "finePt"], 0.6),
        figure_strong_pt: num_at(&tokens, &["figure", "strongPt"], 1.0),
        figure_label_pt: num_at(&tokens, &["figure", "labelPt"], 10.0),
        figure_margin_pt: num_at(&tokens, &["figure", "marginPt"], 20.0),
        graphite: read_palette(&tokens, "graphite"),
        paper: read_palette(&tokens, "paper"),
    })
}

fn patch_palette(obj: &mut Map<String, Value>, p: &ZenPaletteInput) {
    let entries = [
        ("background", &p.background),
        ("surface", &p.surface),
        ("raised", &p.raised),
        ("border", &p.border),
        ("edge", &p.edge),
        ("ink", &p.ink),
        ("secondary", &p.secondary),
        ("muted", &p.muted),
        ("accent", &p.accent),
        ("accentMuted", &p.accent_muted),
    ];
    for (k, val) in entries {
        obj.insert(k.into(), Value::String(val.trim().to_string()));
    }
}

fn set_num(obj: &mut Map<String, Value>, key: &str, value: f64) {
    if value.fract() == 0.0 && (0.0..=1_000_000.0).contains(&value) {
        obj.insert(key.into(), Value::from(value as u64));
    } else if let Some(n) = serde_json::Number::from_f64(value) {
        obj.insert(key.into(), Value::Number(n));
    }
}

pub fn apply_model_to_markdown(markdown: &str, model: &ZenStyleModel) -> Result<String> {
    let caps = TOKENS_BLOCK
        .captures(markdown)
        .ok_or_else(|| anyhow!("ZEN.md 中未找到 zen:tokens JSON 区块。"))?;
    let mut tokens: Value = serde_json::from_str(&caps[2])?;
    let root = tokens
        .as_object_mut()
        .ok_or_else(|| anyhow!("zen:tokens 必须是 JSON 对象。"))?;
    if !model.name.trim().is_empty() {
        root.insert("name".into(), Value::String(model.name.trim().to_string()));
    }
    if let Some(layout) = root.get_mut("layout").and_then(Value::as_object_mut) {
        set_num(layout, "pageWidth", model.page_width);
        set_num(layout, "readingWidth", model.reading_width);
        set_num(layout, "articleWidth", model.article_width);
        set_num(layout, "bodyLineHeight", model.body_line_height);
        set_num(layout, "articleLineHeight", model.article_line_height);
    }
    if let Some(radius) = root.get_mut("radius").and_then(Value::as_object_mut) {
        set_num(radius, "small", model.radius_small);
        set_num(radius, "medium", model.radius_medium);
        set_num(radius, "large", model.radius_large);
    }
    if let Some(motion) = root.get_mut("motion").and_then(Value::as_object_mut) {
        set_num(motion, "feedbackMs", model.feedback_ms);
    }
    if let Some(figure) = root.get_mut("figure").and_then(Value::as_object_mut) {
        set_num(figure, "finePt", model.figure_fine_pt);
        set_num(figure, "strongPt", model.figure_strong_pt);
        set_num(figure, "labelPt", model.figure_label_pt);
        set_num(figure, "marginPt", model.figure_margin_pt);
    }
    if let Some(palettes) = root.get_mut("palettes").and_then(Value::as_object_mut) {
        if let Some(g) = palettes.get_mut("graphite").and_then(Value::as_object_mut) {
            patch_palette(g, &model.graphite);
        }
        if let Some(p) = palettes.get_mut("paper").and_then(Value::as_object_mut) {
            patch_palette(p, &model.paper);
        }
    }

    let pretty = serde_json::to_string_pretty(&tokens)?;
    let full_match = caps.get(0).unwrap();
    let replacement = format!("{}{}{}", &caps[1], pretty, &caps[3]);
    let mut updated = String::with_capacity(markdown.len() + replacement.len());
    updated.push_str(&markdown[..full_match.start()]);
    updated.push_str(&replacement);
    updated.push_str(&markdown[full_match.end()..]);

    // Validate full ZEN schema before returning.
    zen::read_zen(&updated)?;
    Ok(updated)
}

pub fn preview_zen_model(root: &Path, model: &ZenStyleModel) -> ZenStylePreview {
    let graphite_contrasts = palette_contrasts(&model.graphite);
    let paper_contrasts = palette_contrasts(&model.paper);
    let result = (|| -> Result<String> {
        let original = fs::read_to_string(root.join("ZEN.md"))?;
        let patched = apply_model_to_markdown(&original, model)?;
        zen::studio_css_from_markdown(&patched)
    })();
    match result {
        Ok(css) => ZenStylePreview {
            css,
            error: None,
            graphite_contrasts,
            paper_contrasts,
        },
        Err(error) => ZenStylePreview {
            css: String::new(),
            error: Some(format!("{error:#}")),
            graphite_contrasts,
            paper_contrasts,
        },
    }
}

pub fn save_zen_model(root: &Path, model: &ZenStyleModel) -> Result<ZenStylePreview> {
    let zen_path = root.join("ZEN.md");
    let original = fs::read_to_string(&zen_path)?;
    let patched = apply_model_to_markdown(&original, model)?;
    let css = zen::studio_css_from_markdown(&patched)?;
    let temp = root.join(format!(".ZEN.{}.tmp", std::process::id()));
    let write_res = (|| -> Result<()> {
        fs::write(&temp, &patched)?;
        fs::rename(&temp, &zen_path)?;
        Ok(())
    })();
    if temp.exists() {
        let _ = fs::remove_file(&temp);
    }
    write_res?;
    if let Err(error) = zen::sync(root, false) {
        bail!("ZEN.md 已写入，但同步生成产物失败：{error:#}");
    }
    Ok(ZenStylePreview {
        css,
        error: None,
        graphite_contrasts: palette_contrasts(&model.graphite),
        paper_contrasts: palette_contrasts(&model.paper),
    })
}
