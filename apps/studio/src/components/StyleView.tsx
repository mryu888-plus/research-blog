import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "../api";
import type { ZenPaletteInput, ZenStyleModel, ZenStylePreview } from "../types";
import {
  Badge,
  Button,
  DropdownMenu,
  EmptyState,
  Field,
  IconButton,
  IconGrid,
  IconMore,
  IconPalette,
  IconRefresh,
  IconSave,
  Input,
  Inspector,
  MonoMeta,
  PaneHeader,
  ProgressLine,
  UnderlineTabs,
  useContextMenu,
} from "../zen-ui";

interface StyleViewProps {
  theme: "dark" | "light";
  onSetTheme: (theme: "dark" | "light") => void;
  previewUrl: string | null;
  onApplyPreviewCss: (css: string) => void;
  onRestoreSavedZen: () => void;
  onSavedZen: (css: string) => void;
  onOpenZenSource: () => void;
  onOpenFullShowcase: () => void;
  onNotify: (msg: string) => void;
}

const CORE_PALETTE_FIELDS: Array<{ key: keyof ZenPaletteInput; label: string }> = [
  { key: "background", label: "主纸面" },
  { key: "ink", label: "主要文字" },
  { key: "accent", label: "强调色" },
];

const EXTRA_PALETTE_FIELDS: Array<{ key: keyof ZenPaletteInput; label: string }> = [
  { key: "surface", label: "浮层表面" },
  { key: "raised", label: "控件表面" },
  { key: "border", label: "细线边界" },
  { key: "edge", label: "强化边界" },
  { key: "secondary", label: "次要文字" },
  { key: "muted", label: "辅助文字" },
  { key: "accentMuted", label: "次级强调" },
];

function isHexColor(value: string): boolean {
  return /^#[0-9a-fA-F]{6}$/.test(value.trim());
}

export function StyleView({
  theme,
  onSetTheme,
  previewUrl,
  onApplyPreviewCss,
  onRestoreSavedZen,
  onSavedZen,
  onOpenZenSource,
  onOpenFullShowcase,
  onNotify,
}: StyleViewProps) {
  const ctx = useContextMenu();
  const [savedModel, setSavedModel] = useState<ZenStyleModel | null>(null);
  const [model, setModel] = useState<ZenStyleModel | null>(null);
  const [previewData, setPreviewData] = useState<ZenStylePreview | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [dirty, setDirty] = useState(false);

  const [activePalette, setActivePalette] = useState<"paper" | "graphite">(
    theme === "light" ? "paper" : "graphite"
  );
  const [rightTab, setRightTab] = useState<"specimen" | "blog">("specimen");
  const [iframeNonce, setIframeNonce] = useState(0);

  const dirtyRef = useRef(false);
  const restoreRef = useRef(onRestoreSavedZen);
  dirtyRef.current = dirty;
  restoreRef.current = onRestoreSavedZen;

  const loadModel = useCallback(async () => {
    setLoading(true);
    try {
      const m = await api.readZenModel();
      setSavedModel(m);
      setModel(m);
      setDirty(false);
      const preview = await api.previewZenModel(m);
      setPreviewData(preview);
    } catch (e) {
      onNotify(`读取 ZEN.md 失败：${String(e)}`);
    } finally {
      setLoading(false);
    }
  }, [onNotify]);

  useEffect(() => {
    void loadModel();
  }, [loadModel]);

  useEffect(() => {
    setActivePalette(theme === "light" ? "paper" : "graphite");
  }, [theme]);

  useEffect(() => {
    return () => {
      if (dirtyRef.current) {
        restoreRef.current();
      }
    };
  }, []);

  useEffect(() => {
    if (!model || !dirty) return;
    const timer = window.setTimeout(() => {
      void api
        .previewZenModel(model)
        .then((res) => {
          setPreviewData(res);
          if (res.css) onApplyPreviewCss(res.css);
        })
        .catch(() => {});
    }, 120);
    return () => window.clearTimeout(timer);
  }, [model, dirty, onApplyPreviewCss]);

  const updatePalette = (key: keyof ZenPaletteInput, value: string) => {
    setModel((prev) => {
      if (!prev) return prev;
      return {
        ...prev,
        [activePalette]: {
          ...prev[activePalette],
          [key]: value,
        },
      };
    });
    setDirty(true);
  };

  const updateNumeric = (key: keyof ZenStyleModel, raw: string) => {
    const parsed = Number(raw);
    if (!Number.isFinite(parsed)) return;
    setModel((prev) => (prev ? { ...prev, [key]: parsed } : prev));
    setDirty(true);
  };

  const handleReset = () => {
    if (!savedModel) return;
    setModel(savedModel);
    setDirty(false);
    onRestoreSavedZen();
    void api.previewZenModel(savedModel).then(setPreviewData);
    onNotify("已恢复");
  };

  const handleSaveAndSync = async () => {
    if (!model) return;
    setSaving(true);
    try {
      const res = await api.saveZenModel(model);
      setSavedModel(model);
      setPreviewData(res);
      setDirty(false);
      if (res.css) onSavedZen(res.css);
      setIframeNonce((n) => n + 1);
      onNotify("已保存 ZEN.md 并同步全站");
    } catch (e) {
      onNotify(`保存失败：${String(e)}`);
    } finally {
      setSaving(false);
    }
  };

  if (loading || !model) {
    return (
      <div className="studio-view-split">
        <EmptyState fill action={<ProgressLine />} />
      </div>
    );
  }

  const palette = model[activePalette];
  const contrasts =
    activePalette === "paper"
      ? (previewData?.paperContrasts ?? [])
      : (previewData?.graphiteContrasts ?? []);
  const failedContrasts = contrasts.filter((c) => !c.passAa).length;

  const renderColorRow = ({ key, label }: { key: keyof ZenPaletteInput; label: string }) => {
    const value = palette[key];
    const savedValue = savedModel?.[activePalette][key];
    const validHex = isHexColor(value);
    const isModified = Boolean(savedValue && savedValue !== value);
    return (
      <div
        key={key}
        className="studio-color-row"
        onContextMenu={(e) =>
          ctx.open(e, [
            {
              id: "copy-hex",
              label: "复制色值",
              onSelect: () => {
                void navigator.clipboard?.writeText(value).catch(() => {});
                onNotify(`已复制 ${value}`);
              },
            },
            {
              id: "reset-one",
              label: "重置此色",
              icon: <IconRefresh size={13} />,
              disabled: !isModified,
              onSelect: () => savedValue && updatePalette(key, savedValue),
            },
          ])
        }
      >
        <span className="studio-color-label">{label}</span>
        <div className="studio-color-inputs">
          <label className="studio-color-swatch" title={label}>
            <input
              type="color"
              value={validHex ? value : "#888888"}
              onChange={(e) => updatePalette(key, e.target.value)}
              aria-label={`选择 ${label}`}
            />
            <span
              className="studio-color-swatch-fill"
              style={{ background: validHex ? value : "transparent" }}
            />
          </label>
          <Input
            inputSize="sm"
            mono
            value={value}
            invalid={!validHex}
            onChange={(e) => updatePalette(key, e.target.value)}
            aria-label={`${label} 色值`}
          />
        </div>
      </div>
    );
  };

  return (
    <div className="studio-view-split">
      {/* Left Style Token Panel */}
      <aside className="style-editor-col" aria-label="风格参数">
        <PaneHeader
          left={
            <UnderlineTabs
              ariaLabel="切换调色板"
              value={activePalette}
              onChange={(p) => {
                setActivePalette(p);
                onSetTheme(p === "paper" ? "light" : "dark");
              }}
              items={[
                { id: "paper", label: "Paper" },
                { id: "graphite", label: "Graphite" },
              ]}
            />
          }
          right={
            <DropdownMenu
              align="end"
              items={[
                {
                  id: "source",
                  label: "编辑 ZEN.md 源码",
                  icon: <IconPalette size={13} />,
                  onSelect: onOpenZenSource,
                },
                {
                  id: "showcase",
                  label: "打开完整组件标本",
                  icon: <IconGrid size={13} />,
                  onSelect: onOpenFullShowcase,
                },
                ...(dirty
                  ? [
                      {
                        id: "reset",
                        label: "恢复已保存",
                        icon: <IconRefresh size={13} />,
                        separatorBefore: true,
                        onSelect: handleReset,
                      },
                    ]
                  : []),
              ]}
              trigger={({ open, toggle }) => (
                <IconButton size="sm" active={open} onClick={toggle} aria-label="风格选项">
                  <IconMore size={16} />
                </IconButton>
              )}
            />
          }
        />

        {previewData?.error && (
          <div className="preview-error-box" role="alert">
            {previewData.error}
          </div>
        )}

        <Inspector>
          <div className="style-color-grid">{CORE_PALETTE_FIELDS.map(renderColorRow)}</div>

          <details className="studio-collapse">
            <summary>
              <span>更多表面与文字色</span>
              <MonoMeta>7 项</MonoMeta>
            </summary>
            <div className="studio-collapse-body style-color-grid">
              {EXTRA_PALETTE_FIELDS.map(renderColorRow)}
            </div>
          </details>

          <details className="studio-collapse">
            <summary>
              <span>对比度校验</span>
              <MonoMeta tone={failedContrasts > 0 ? "error" : "ok"}>
                {failedContrasts > 0 ? `${failedContrasts} 项不足` : "通过 AA"}
              </MonoMeta>
            </summary>
            <div className="studio-collapse-body studio-kv-list">
              {contrasts.map((c) => (
                <div key={c.label} className="studio-kv-row">
                  <span>{c.label}</span>
                  <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                    <MonoMeta>{c.ratio.toFixed(2)}</MonoMeta>
                    <Badge tone={c.passAaa ? "ok" : c.passAa ? "info" : "error"}>
                      {c.passAaa ? "AAA" : c.passAa ? "AA" : "不足"}
                    </Badge>
                  </span>
                </div>
              ))}
            </div>
          </details>

          <details className="studio-collapse">
            <summary>
              <span>版面与行距</span>
              <MonoMeta>
                {model.articleWidth}px · {model.articleLineHeight}
              </MonoMeta>
            </summary>
            <div className="studio-collapse-body studio-form-grid">
              <Field label="页宽" htmlFor="zen-page-width">
                <Input
                  id="zen-page-width"
                  type="number"
                  inputSize="sm"
                  mono
                  value={model.pageWidth}
                  onChange={(e) => updateNumeric("pageWidth", e.target.value)}
                />
              </Field>
              <Field label="阅读宽" htmlFor="zen-reading-width">
                <Input
                  id="zen-reading-width"
                  type="number"
                  inputSize="sm"
                  mono
                  value={model.readingWidth}
                  onChange={(e) => updateNumeric("readingWidth", e.target.value)}
                />
              </Field>
              <Field label="文章宽" htmlFor="zen-article-width">
                <Input
                  id="zen-article-width"
                  type="number"
                  inputSize="sm"
                  mono
                  value={model.articleWidth}
                  onChange={(e) => updateNumeric("articleWidth", e.target.value)}
                />
              </Field>
              <Field label="正文行高" htmlFor="zen-article-lh">
                <Input
                  id="zen-article-lh"
                  type="number"
                  step="0.05"
                  inputSize="sm"
                  mono
                  value={model.articleLineHeight}
                  onChange={(e) => updateNumeric("articleLineHeight", e.target.value)}
                />
              </Field>
            </div>
          </details>

          <details className="studio-collapse">
            <summary>
              <span>圆角、动效与图形线宽</span>
              <MonoMeta>
                {model.radiusSmall}/{model.radiusMedium}/{model.radiusLarge}px
              </MonoMeta>
            </summary>
            <div className="studio-collapse-body" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
              <div className="studio-form-grid studio-form-grid--3">
                <Field label="小" htmlFor="zen-r-sm">
                  <Input
                    id="zen-r-sm"
                    type="number"
                    inputSize="sm"
                    mono
                    value={model.radiusSmall}
                    onChange={(e) => updateNumeric("radiusSmall", e.target.value)}
                  />
                </Field>
                <Field label="中" htmlFor="zen-r-md">
                  <Input
                    id="zen-r-md"
                    type="number"
                    inputSize="sm"
                    mono
                    value={model.radiusMedium}
                    onChange={(e) => updateNumeric("radiusMedium", e.target.value)}
                  />
                </Field>
                <Field label="大" htmlFor="zen-r-lg">
                  <Input
                    id="zen-r-lg"
                    type="number"
                    inputSize="sm"
                    mono
                    value={model.radiusLarge}
                    onChange={(e) => updateNumeric("radiusLarge", e.target.value)}
                  />
                </Field>
              </div>
              <div className="studio-form-grid">
                <Field label="动效" hint="ms" htmlFor="zen-feedback-ms">
                  <Input
                    id="zen-feedback-ms"
                    type="number"
                    inputSize="sm"
                    mono
                    value={model.feedbackMs}
                    onChange={(e) => updateNumeric("feedbackMs", e.target.value)}
                  />
                </Field>
                <Field label="细线" hint="pt" htmlFor="zen-fig-fine">
                  <Input
                    id="zen-fig-fine"
                    type="number"
                    step="0.05"
                    inputSize="sm"
                    mono
                    value={model.figureFinePt}
                    onChange={(e) => updateNumeric("figureFinePt", e.target.value)}
                  />
                </Field>
                <Field label="主线" hint="pt" htmlFor="zen-fig-strong">
                  <Input
                    id="zen-fig-strong"
                    type="number"
                    step="0.05"
                    inputSize="sm"
                    mono
                    value={model.figureStrongPt}
                    onChange={(e) => updateNumeric("figureStrongPt", e.target.value)}
                  />
                </Field>
                <Field label="图注" hint="pt" htmlFor="zen-fig-label">
                  <Input
                    id="zen-fig-label"
                    type="number"
                    step="0.5"
                    inputSize="sm"
                    mono
                    value={model.figureLabelPt}
                    onChange={(e) => updateNumeric("figureLabelPt", e.target.value)}
                  />
                </Field>
              </div>
            </div>
          </details>
        </Inspector>

        {dirty && (
          <div className="style-actions-footer">
            <Button variant="ghost" size="sm" disabled={saving} onClick={handleReset}>
              恢复
            </Button>
            <Button
              variant="ink"
              size="sm"
              disabled={saving}
              onClick={() => void handleSaveAndSync()}
            >
              <IconSave size={13} />
              {saving ? "同步中…" : "保存并同步"}
            </Button>
          </div>
        )}
      </aside>

      {/* Right Live Preview Column */}
      <section className="style-preview-col" aria-label="风格预览">
        <PaneHeader
          left={
            <UnderlineTabs
              ariaLabel="风格预览"
              value={rightTab}
              onChange={setRightTab}
              items={[
                { id: "specimen", label: "标本" },
                { id: "blog", label: "博客" },
              ]}
            />
          }
        />

        {rightTab === "specimen" ? (
          <div className="style-specimen-scroll">
            <div className="style-specimen-inner">
              <div className="style-swatch-strip">
                {[
                  ["S0", "var(--surface-0)"],
                  ["S1", "var(--surface-1)"],
                  ["S2", "var(--surface-2)"],
                  ["S3", "var(--surface-3)"],
                  ["S4", "var(--surface-4)"],
                  ["强调", "var(--accent)"],
                ].map(([name, bg]) => (
                  <div key={name} className="style-swatch-chip">
                    <div className="style-swatch-box" style={{ background: bg }} />
                    <MonoMeta>{name}</MonoMeta>
                  </div>
                ))}
              </div>

              <section className="style-specimen-block">
                <h3 className="style-sample-h">以单一风格源驱动博客、简历与工作台</h3>
                <p className="style-sample-p" style={{ lineHeight: model.articleLineHeight }}>
                  所有表面、细线与圆角均从根目录{" "}
                  <code className="style-sample-code">ZEN.md</code> 派生。主体由黑白灰构成，
                  <span style={{ color: "var(--accent)", fontWeight: 500 }}>陶土强调色</span>
                  只落在当前焦点与关键链接。
                </p>
                <div className="style-controls-row" style={{ marginTop: 8 }}>
                  <Button variant="ink" size="sm">
                    主操作
                  </Button>
                  <Button variant="ghost" size="sm">
                    次操作
                  </Button>
                  <Button variant="subtle" size="sm">
                    轻操作
                  </Button>
                </div>
              </section>
            </div>
          </div>
        ) : previewUrl ? (
          <iframe
            key={`${previewUrl}-${iframeNonce}`}
            src={`${previewUrl.replace(/\/+$/, "")}/?studio_theme=${theme}&studio_r=${iframeNonce}`}
            title="博客风格预览"
            className="preview-iframe"
            style={{ colorScheme: theme }}
          />
        ) : (
          <EmptyState fill description="在「写作」中启动本地预览后可查看真实博客页面" />
        )}
      </section>
    </div>
  );
}
