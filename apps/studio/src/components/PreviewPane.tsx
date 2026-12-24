import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "../api";
import type {
  BacklinkInfo,
  CitationUsage,
  DiagnosticItem,
  FigureInfo,
  HeadingInfo,
  PreviewStatus,
  SiteCheckReport,
  ToolsReport,
  TypstCompileResult,
} from "../types";
import {
  Banner,
  Button,
  DropdownMenu,
  EmptyState,
  IconButton,
  IconCheck,
  IconClose,
  IconDocument,
  IconExternal,
  IconMore,
  IconPlay,
  IconPlus,
  IconRefresh,
  IconStop,
  Inspector,
  InspectorItem,
  InspectorSection,
  MonoMeta,
  PaneHeader,
  ProgressLine,
  StatusDot,
  UnderlineTabs,
  useContextMenu,
  type DropdownMenuItem,
} from "../zen-ui";

interface PreviewPaneProps {
  width: number;
  theme: "dark" | "light";
  activeKey: string | null;
  activeTitle: string;
  activeUrlPath: string;
  saveVersion: number;
  preview: PreviewStatus;
  startingPreview: boolean;
  headings: HeadingInfo[];
  backlinks: BacklinkInfo[];
  citations: CitationUsage[];
  diagnostics: DiagnosticItem[];
  figures: FigureInfo[];
  onStartPreview: () => void;
  onStopPreview: () => void;
  onJumpOffset: (offset: number) => void;
  onOpenKey: (key: string) => void;
  onNewFigure: (articleKey: string) => void;
  onInsertText: (text: string, label: string) => void;
  onCopyText: (text: string, label: string) => void;
  onNotify: (msg: string) => void;
}

function buildPreviewUrl(baseUrl: string, urlPath: string): string {
  const cleanBase = baseUrl.replace(/\/+$/, "");
  if (!urlPath) return `${cleanBase}/`;
  const encoded = urlPath
    .split("/")
    .filter(Boolean)
    .map((segment) => encodeURIComponent(segment))
    .join("/");
  return `${cleanBase}/${encoded}/`;
}

export function PreviewPane({
  width,
  theme,
  activeKey,
  activeTitle,
  activeUrlPath,
  saveVersion,
  preview,
  startingPreview,
  headings,
  backlinks,
  citations,
  diagnostics,
  figures,
  onStartPreview,
  onStopPreview,
  onJumpOffset,
  onOpenKey,
  onNewFigure,
  onInsertText,
  onCopyText,
  onNotify,
}: PreviewPaneProps) {
  const ctx = useContextMenu();
  const [tab, setTab] = useState<"preview" | "inspector">("preview");
  const [reloadNonce, setReloadNonce] = useState(0);
  const iframeRef = useRef<HTMLIFrameElement | null>(null);
  const initialThemeRef = useRef(theme);

  // Typst figure live SVG preview state.
  const isTypstFigure = Boolean(activeKey && activeKey.endsWith(".typ"));
  const [figResult, setFigResult] = useState<TypstCompileResult | null>(null);
  const [compilingFig, setCompilingFig] = useState(false);
  const [figZoom, setFigZoom] = useState<number>(100);

  // On-demand site check / tools panel (hidden unless invoked from menu).
  const [toolsReport, setToolsReport] = useState<ToolsReport | null>(null);
  const [checkReport, setCheckReport] = useState<SiteCheckReport | null>(null);
  const [busyTask, setBusyTask] = useState<string | null>(null);

  const compileCurrentFigure = useCallback(async () => {
    if (!activeKey || !activeKey.endsWith(".typ")) return;
    setCompilingFig(true);
    try {
      const res = await api.compileFigureSvg(activeKey);
      setFigResult(res);
    } catch (e) {
      setFigResult({ ok: false, svgs: [], durationMs: 0, error: String(e) });
    } finally {
      setCompilingFig(false);
    }
  }, [activeKey]);

  useEffect(() => {
    if (isTypstFigure) {
      setTab("preview");
      void compileCurrentFigure();
    } else {
      setFigResult(null);
    }
  }, [isTypstFigure, saveVersion, compileCurrentFigure]);

  const handleLoadTools = async () => {
    setBusyTask("检查工具链…");
    setTab("inspector");
    try {
      const report = await api.getToolsReport();
      setToolsReport(report);
    } catch (e) {
      onNotify(`检查工具失败：${String(e)}`);
    } finally {
      setBusyTask(null);
    }
  };

  const handleRunCheck = async () => {
    setBusyTask("运行全站检查…");
    setTab("inspector");
    try {
      const res = await api.runSiteCheck();
      setCheckReport(res);
      onNotify(res.ok ? `全站检查通过（${res.pages} 页）` : "全站检查发现问题");
    } catch (e) {
      setCheckReport({
        ok: false,
        pages: 0,
        links: 0,
        articles: 0,
        durationMs: 0,
        error: String(e),
      });
    } finally {
      setBusyTask(null);
    }
  };

  const handleRunBuild = async () => {
    setBusyTask("公开构建…");
    try {
      const ms = await api.runSiteBuild();
      onNotify(`公开构建完成（${ms}ms）`);
    } catch (e) {
      onNotify(`构建失败：${String(e)}`);
    } finally {
      setBusyTask(null);
    }
  };

  const iframeUrl = useMemo(() => {
    if (!preview.running || !preview.url) return null;
    const base = buildPreviewUrl(preview.url, activeUrlPath);
    const params = new URLSearchParams();
    params.set("studio_theme", initialThemeRef.current);
    if (reloadNonce > 0) params.set("studio_r", String(reloadNonce));
    return `${base}?${params.toString()}`;
  }, [preview.running, preview.url, activeUrlPath, reloadNonce]);

  const externalUrl = useMemo(() => {
    if (!preview.running || !preview.url) return null;
    return buildPreviewUrl(preview.url, activeUrlPath);
  }, [preview.running, preview.url, activeUrlPath]);

  useEffect(() => {
    initialThemeRef.current = theme;
    const win = iframeRef.current?.contentWindow;
    if (win) {
      win.postMessage({ type: "studio-theme", theme }, "*");
    }
  }, [theme]);

  const menuItems: DropdownMenuItem[] = useMemo(() => {
    if (isTypstFigure) {
      return [
        {
          id: "recompile",
          label: "重新编译",
          icon: <IconRefresh size={13} />,
          disabled: compilingFig,
          onSelect: () => void compileCurrentFigure(),
        },
        ...([75, 100, 125, 150] as const).map((pct, i) => ({
          id: `zoom-${pct}`,
          label: `缩放 ${pct}%${figZoom === pct ? " ✓" : ""}`,
          separatorBefore: i === 0,
          onSelect: () => setFigZoom(pct),
        })),
        ...(figResult?.svgs[0]
          ? [
              {
                id: "copy-svg",
                label: "复制 SVG 源码",
                separatorBefore: true,
                onSelect: () => onCopyText(figResult.svgs[0], "SVG 源码"),
              },
            ]
          : []),
      ];
    }

    const items: DropdownMenuItem[] = [];
    if (preview.running && iframeUrl) {
      items.push(
        {
          id: "reload",
          label: "刷新预览",
          icon: <IconRefresh size={13} />,
          onSelect: () => setReloadNonce((n) => n + 1),
        },
        {
          id: "external",
          label: "在浏览器打开",
          icon: <IconExternal size={13} />,
          onSelect: () => {
            if (externalUrl) void api.openExternalUrl(externalUrl);
          },
        },
        {
          id: "stop",
          label: "停止预览",
          icon: <IconStop size={13} />,
          onSelect: onStopPreview,
        }
      );
    } else {
      items.push({
        id: "start",
        label: "启动预览",
        icon: <IconPlay size={13} />,
        disabled: startingPreview,
        onSelect: onStartPreview,
      });
    }

    if (activeKey && activeKey.startsWith("posts/") && activeKey.endsWith(".md")) {
      items.push({
        id: "new-fig",
        label: "新建 Typst 图形",
        icon: <IconPlus size={13} />,
        separatorBefore: true,
        onSelect: () => onNewFigure(activeKey),
      });
    }

    items.push(
      {
        id: "check",
        label: "全站检查",
        icon: <IconCheck size={13} />,
        separatorBefore: true,
        disabled: Boolean(busyTask),
        onSelect: () => void handleRunCheck(),
      },
      {
        id: "build",
        label: "公开构建",
        disabled: Boolean(busyTask),
        onSelect: () => void handleRunBuild(),
      },
      {
        id: "tools",
        label: "工具链状态",
        disabled: Boolean(busyTask),
        onSelect: () => void handleLoadTools(),
      }
    );

    return items;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [
    isTypstFigure,
    compilingFig,
    figZoom,
    figResult,
    preview.running,
    iframeUrl,
    externalUrl,
    startingPreview,
    activeKey,
    busyTask,
  ]);

  const hasAnyInspectorItem =
    headings.length > 0 ||
    diagnostics.length > 0 ||
    backlinks.length > 0 ||
    citations.length > 0 ||
    figures.length > 0 ||
    checkReport !== null ||
    toolsReport !== null ||
    busyTask !== null;

  return (
    <aside
      className="preview-column"
      style={{ width }}
      aria-label="预览与大纲"
      onContextMenu={(e) => ctx.open(e, menuItems)}
    >
      <PaneHeader
        left={
          isTypstFigure ? (
            <span style={{ fontSize: 12.5, fontWeight: 500 }}>图形</span>
          ) : (
            <UnderlineTabs
              ariaLabel="右侧面板"
              value={tab}
              onChange={setTab}
              items={[
                { id: "preview", label: "预览" },
                {
                  id: "inspector",
                  label: "大纲",
                  count: diagnostics.length > 0 ? diagnostics.length : undefined,
                  countTone: "warn",
                },
              ]}
            />
          )
        }
        right={
          <DropdownMenu
            align="end"
            items={menuItems}
            trigger={({ open, toggle }) => (
              <IconButton
                size="sm"
                active={open}
                onClick={toggle}
                title="更多"
                aria-label="更多操作"
              >
                <IconMore size={16} />
              </IconButton>
            )}
          />
        }
      />

      {preview.lastError && tab === "preview" && !isTypstFigure && (
        <div className="preview-error-box" role="status">
          {preview.lastError}
        </div>
      )}

      {isTypstFigure ? (
        <div className="typst-preview-shell">
          {figResult?.error && (
            <div className="preview-error-box" role="alert">
              {figResult.error}
            </div>
          )}
          <div className="typst-svg-canvas">
            {compilingFig && !figResult ? (
              <ProgressLine label="正在编译 Typst 图形" />
            ) : figResult?.svgs.length ? (
              figResult.svgs.map((svg, idx) => (
                <div
                  key={idx}
                  className="typst-svg-frame"
                  style={{ transform: `scale(${figZoom / 100})` }}
                  dangerouslySetInnerHTML={{ __html: svg }}
                />
              ))
            ) : (
              <EmptyState fill description="按 Ctrl+S 保存后自动编译 SVG" />
            )}
          </div>
        </div>
      ) : tab === "preview" ? (
        preview.running && iframeUrl ? (
          <iframe
            ref={iframeRef}
            key={iframeUrl}
            src={iframeUrl}
            title="博客实时预览"
            className="preview-iframe"
            style={{ colorScheme: theme }}
            onLoad={() => {
              iframeRef.current?.contentWindow?.postMessage(
                { type: "studio-theme", theme },
                "*"
              );
            }}
          />
        ) : startingPreview ? (
          <EmptyState fill description="正在启动预览…" action={<ProgressLine />} />
        ) : (
          <EmptyState
            fill
            description="本地预览已停止"
            action={
              <Button variant="ink" size="sm" onClick={onStartPreview}>
                启动预览
              </Button>
            }
          />
        )
      ) : !hasAnyInspectorItem ? (
        <EmptyState fill description="当前文档暂无大纲与引用关系" />
      ) : (
        <Inspector>
          {busyTask && <ProgressLine width="100%" label={busyTask} />}

          {checkReport && (
            <Banner
              tone={checkReport.ok ? "neutral" : "error"}
              boxed
              actions={
                <IconButton
                  size="xs"
                  aria-label="关闭检查结果"
                  onClick={() => setCheckReport(null)}
                >
                  <IconClose size={12} />
                </IconButton>
              }
            >
              {checkReport.ok ? (
                <MonoMeta tone="ok">
                  检查通过 · {checkReport.pages} 页 · {checkReport.links} 链接 ·{" "}
                  {checkReport.durationMs}ms
                </MonoMeta>
              ) : (
                <span>{checkReport.error ?? "检查失败"}</span>
              )}
            </Banner>
          )}

          {toolsReport && (
            <InspectorSection title="工具链">
              <div className="studio-kv-list">
                {toolsReport.tools.map((tool) => (
                  <div key={tool.name} className="studio-kv-row">
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                      <StatusDot tone={tool.ok ? "ok" : "error"} />
                      <span>{tool.name}</span>
                    </span>
                    <MonoMeta tone={tool.ok ? "secondary" : "error"}>
                      {tool.found ?? `缺少 ${tool.required}`}
                    </MonoMeta>
                  </div>
                ))}
              </div>
              <div style={{ display: "flex", justifyContent: "flex-end", paddingTop: 4 }}>
                <Button variant="subtle" size="xs" onClick={() => setToolsReport(null)}>
                  收起
                </Button>
              </div>
            </InspectorSection>
          )}

          {diagnostics.length > 0 && (
            <InspectorSection title="提示" count={diagnostics.length}>
              {diagnostics.map((d, i) => (
                <InspectorItem
                  key={`${d.code}-${d.from}-${i}`}
                  title={d.message}
                  meta={`L${d.line}`}
                  tone={d.severity === "error" ? "error" : "warn"}
                  onClick={() => onJumpOffset(d.from)}
                  onContextMenu={(e) =>
                    ctx.open(e, [
                      {
                        id: "jump",
                        label: "跳转到问题处",
                        onSelect: () => onJumpOffset(d.from),
                      },
                      {
                        id: "copy",
                        label: "复制提示",
                        onSelect: () => onCopyText(d.message, "提示信息"),
                      },
                    ])
                  }
                />
              ))}
            </InspectorSection>
          )}

          {headings.length > 0 && (
            <InspectorSection title="目录" count={headings.length}>
              {headings.map((h) => {
                const headingText = h.title || h.id;
                const anchorLink = activeTitle
                  ? `[[${activeTitle}#${headingText}]]`
                  : `#${h.id}`;
                return (
                  <InspectorItem
                    key={`${h.id}-${h.line}`}
                    title={headingText}
                    indent={8 + (h.level - 1) * 14}
                    onClick={() => onJumpOffset(h.from)}
                    onContextMenu={(e) =>
                      ctx.open(e, [
                        {
                          id: "jump",
                          label: "跳转到此节",
                          onSelect: () => onJumpOffset(h.from),
                        },
                        {
                          id: "copy-anchor",
                          label: "复制双链锚点",
                          onSelect: () => onCopyText(anchorLink, "双链锚点"),
                        },
                      ])
                    }
                  />
                );
              })}
            </InspectorSection>
          )}

          {backlinks.length > 0 && (
            <InspectorSection title="反向链接" count={backlinks.length}>
              {backlinks.map((b, i) => (
                <InspectorItem
                  key={`${b.sourceKey}-${b.line}-${i}`}
                  title={b.sourceTitle}
                  meta={`L${b.line}`}
                  onClick={() => onOpenKey(b.sourceKey)}
                  onContextMenu={(e) =>
                    ctx.open(e, [
                      {
                        id: "open",
                        label: "打开文章",
                        icon: <IconDocument size={13} />,
                        onSelect: () => onOpenKey(b.sourceKey),
                      },
                      {
                        id: "copy",
                        label: "复制双链",
                        onSelect: () => onCopyText(`[[${b.sourceTitle}]]`, "双链"),
                      },
                    ])
                  }
                />
              ))}
            </InspectorSection>
          )}

          {citations.length > 0 && (
            <InspectorSection title="引用" count={citations.length}>
              {citations.map((c, i) => {
                const link = c.entry?.doi
                  ? `https://doi.org/${c.entry.doi}`
                  : c.entry?.url && /^https?:\/\//i.test(c.entry.url)
                    ? c.entry.url
                    : null;
                return (
                  <InspectorItem
                    key={`${c.citekey}-${c.from}-${i}`}
                    title={`@${c.citekey}`}
                    meta={c.entry?.year || (c.resolved ? undefined : "缺失")}
                    tone={c.resolved ? "default" : "warn"}
                    onClick={() => onJumpOffset(c.from)}
                    onContextMenu={(e) =>
                      ctx.open(e, [
                        {
                          id: "jump",
                          label: "跳转到引用处",
                          onSelect: () => onJumpOffset(c.from),
                        },
                        {
                          id: "copy",
                          label: "复制引用",
                          onSelect: () => onCopyText(`[@${c.citekey}]`, "引用"),
                        },
                        ...(link
                          ? [
                              {
                                id: "open-ext",
                                label: "打开外部链接",
                                icon: <IconExternal size={13} />,
                                separatorBefore: true,
                                onSelect: () => void api.openExternalUrl(link),
                              },
                            ]
                          : []),
                      ])
                    }
                  />
                );
              })}
            </InspectorSection>
          )}

          {figures.length > 0 && (
            <InspectorSection title="图形" count={figures.length}>
              {figures.map((fig) => {
                const shortcode = `{{ <fig id="${fig.id}" caption="${fig.id}" alt="${fig.id}" /> }}`;
                return (
                  <InspectorItem
                    key={fig.typKey}
                    title={`${fig.id}.typ`}
                    meta={fig.svgExists ? "SVG" : "待编译"}
                    onClick={() => onOpenKey(fig.typKey)}
                    onContextMenu={(e) =>
                      ctx.open(e, [
                        {
                          id: "edit",
                          label: "编辑源码",
                          icon: <IconDocument size={13} />,
                          onSelect: () => onOpenKey(fig.typKey),
                        },
                        {
                          id: "insert",
                          label: "插入短代码",
                          onSelect: () => onInsertText(`\n${shortcode}\n`, "图形短代码"),
                        },
                        {
                          id: "copy",
                          label: "复制短代码",
                          onSelect: () => onCopyText(shortcode, "图形短代码"),
                        },
                      ])
                    }
                  />
                );
              })}
            </InspectorSection>
          )}
        </Inspector>
      )}
    </aside>
  );
}
