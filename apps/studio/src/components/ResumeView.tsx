import React, { useCallback, useEffect, useRef, useState } from "react";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { highlightSelectionMatches, searchKeymap } from "@codemirror/search";
import { EditorState } from "@codemirror/state";
import {
  drawSelection,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  keymap,
  lineNumbers,
} from "@codemirror/view";
import { tags } from "@lezer/highlight";
import { api } from "../api";
import type { ResumeDocument, TypstCompileResult } from "../types";
import {
  Banner,
  Button,
  DropdownMenu,
  EmptyState,
  IconButton,
  IconMore,
  IconRefresh,
  IconSave,
  MonoMeta,
  PaneHeader,
  ProgressLine,
  SplitHandle,
  StatusBar,
  StatusDot,
  useContextMenu,
  type DropdownMenuItem,
} from "../zen-ui";

interface ResumeWorkspacePaneProps {
  resumeName: string;
  hasLocalContact: boolean;
  showPreview: boolean;
  previewWidth: number;
  resizingPreview: boolean;
  onStartResizePreview: () => void;
  onDirtyChange: (dirty: boolean) => void;
  saveRef: React.MutableRefObject<(() => Promise<void>) | null>;
  onNotify: (msg: string) => void;
}

const typstHighlight = HighlightStyle.define([
  { tag: tags.heading, color: "var(--text-primary)", fontWeight: "600" },
  { tag: tags.string, color: "var(--editor-string)" },
  { tag: tags.number, color: "var(--editor-number)" },
  { tag: tags.keyword, color: "var(--editor-purple)" },
  { tag: tags.comment, color: "var(--text-muted)" },
]);

export function ResumeWorkspacePane({
  resumeName,
  hasLocalContact,
  showPreview,
  previewWidth,
  resizingPreview,
  onStartResizePreview,
  onDirtyChange,
  saveRef,
  onNotify,
}: ResumeWorkspacePaneProps) {
  const ctx = useContextMenu();
  const [doc, setDoc] = useState<ResumeDocument | null>(null);
  const [content, setContent] = useState("");
  const [savedRevision, setSavedRevision] = useState<string | null>(null);
  const [dirty, setDirty] = useState(false);
  const [conflictDiskContent, setConflictDiskContent] = useState<string | null>(null);
  const [cursorInfo, setCursorInfo] = useState({ line: 1, col: 1 });

  const [includePrivate, setIncludePrivate] = useState(false);
  const [compileResult, setCompileResult] = useState<TypstCompileResult | null>(null);
  const [compiling, setCompiling] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [zoom, setZoom] = useState<number>(100);

  const hostRef = useRef<HTMLDivElement | null>(null);
  const viewRef = useRef<EditorView | null>(null);
  const activeNameRef = useRef<string>(resumeName);
  const contentRef = useRef("");
  const revisionRef = useRef<string | null>(null);

  activeNameRef.current = resumeName;
  contentRef.current = content;
  revisionRef.current = savedRevision;

  useEffect(() => {
    onDirtyChange(dirty);
  }, [dirty, onDirtyChange]);

  useEffect(() => {
    return () => onDirtyChange(false);
  }, [onDirtyChange]);

  const compileSvg = useCallback(async (name: string, withPrivate: boolean) => {
    setCompiling(true);
    try {
      const res = await api.compileResumeSvg(name, withPrivate);
      setCompileResult(res);
    } catch (e) {
      setCompileResult({ ok: false, svgs: [], durationMs: 0, error: String(e) });
    } finally {
      setCompiling(false);
    }
  }, []);

  const loadFile = useCallback(
    async (name: string, withPrivate: boolean) => {
      try {
        const loaded = await api.readResume(name);
        setDoc(loaded);
        setContent(loaded.content);
        setSavedRevision(loaded.revision);
        setDirty(false);
        setConflictDiskContent(null);
        void compileSvg(loaded.name, withPrivate);
      } catch (e) {
        onNotify(`读取简历失败：${String(e)}`);
      }
    },
    [compileSvg, onNotify]
  );

  useEffect(() => {
    void loadFile(resumeName, includePrivate && hasLocalContact);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [resumeName]);

  useEffect(() => {
    if (doc) {
      void compileSvg(doc.name, includePrivate && hasLocalContact);
    }
  }, [includePrivate, hasLocalContact, doc, compileSvg]);

  const handleSave = useCallback(
    async (force = false) => {
      const name = activeNameRef.current;
      if (!name) return;
      try {
        const res = await api.saveResume({
          name,
          content: contentRef.current,
          expectedRevision: revisionRef.current,
          force,
        });
        if (res.conflict) {
          setConflictDiskContent(res.diskContent);
          onNotify("磁盘简历文件已被外部修改");
          return;
        }
        setSavedRevision(res.revision);
        setDirty(false);
        setConflictDiskContent(null);
        onNotify(`已保存 ${name}`);
        void compileSvg(name, includePrivate && hasLocalContact);
      } catch (e) {
        onNotify(`保存失败：${String(e)}`);
      }
    },
    [compileSvg, hasLocalContact, includePrivate, onNotify]
  );

  const handleSaveRef = useRef(handleSave);
  handleSaveRef.current = handleSave;

  useEffect(() => {
    saveRef.current = () => handleSaveRef.current(false);
    return () => {
      saveRef.current = null;
    };
  }, [saveRef]);

  useEffect(() => {
    const container = hostRef.current;
    if (!container || !doc) return;

    const state = EditorState.create({
      doc: content,
      extensions: [
        lineNumbers(),
        highlightActiveLineGutter(),
        highlightActiveLine(),
        drawSelection(),
        history(),
        highlightSelectionMatches(),
        EditorView.lineWrapping,
        syntaxHighlighting(typstHighlight),
        keymap.of([
          {
            key: "Mod-s",
            run: () => {
              void handleSaveRef.current(false);
              return true;
            },
          },
          indentWithTab,
          ...defaultKeymap,
          ...historyKeymap,
          ...searchKeymap,
        ]),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            setContent(update.state.doc.toString());
            setDirty(true);
          }
          if (update.selectionSet || update.docChanged) {
            const head = update.state.selection.main.head;
            const lineObj = update.state.doc.lineAt(head);
            setCursorInfo({ line: lineObj.number, col: head - lineObj.from + 1 });
          }
        }),
      ],
    });

    const view = new EditorView({ state, parent: container });
    viewRef.current = view;
    setCursorInfo({ line: 1, col: 1 });

    return () => {
      view.destroy();
      viewRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [doc?.name]);

  useEffect(() => {
    const view = viewRef.current;
    if (!view || !doc) return;
    const current = view.state.doc.toString();
    if (current !== content) {
      view.dispatch({
        changes: { from: 0, to: current.length, insert: content },
      });
    }
  }, [content, doc]);

  const handleExportPdf = async () => {
    if (!doc) return;
    if (dirty) {
      await handleSave(false);
    }
    setExporting(true);
    try {
      const res = await api.exportResumePdf(doc.name, includePrivate && hasLocalContact);
      onNotify(
        res.syncedAboutPage
          ? `已导出并同步个人页（${res.durationMs}ms）`
          : `已导出 PDF 到 output/pdf/（${res.durationMs}ms）`
      );
    } catch (e) {
      onNotify(`导出失败：${String(e)}`);
    } finally {
      setExporting(false);
    }
  };

  const pageCount = compileResult?.svgs.length ?? 0;

  const previewMenuItems: DropdownMenuItem[] = [
    ...(hasLocalContact
      ? [
          {
            id: "private",
            label: includePrivate ? "含本地联系方式 ✓" : "含本地联系方式",
            onSelect: () => setIncludePrivate((v) => !v),
          },
        ]
      : []),
    ...([75, 100, 125] as const).map((pct, i) => ({
      id: `zoom-${pct}`,
      label: `缩放 ${pct}%${zoom === pct ? " ✓" : ""}`,
      separatorBefore: i === 0 && hasLocalContact,
      onSelect: () => setZoom(pct),
    })),
    {
      id: "recompile",
      label: "重新编译",
      icon: <IconRefresh size={13} />,
      separatorBefore: true,
      disabled: compiling || !doc,
      onSelect: () => doc && void compileSvg(doc.name, includePrivate && hasLocalContact),
    },
  ];

  const handleSourceContextMenu = (event: React.MouseEvent<HTMLDivElement>) => {
    const view = viewRef.current;
    if (!view) return;
    const sel = view.state.selection.main;
    const hasSelection = sel.from !== sel.to;
    const selectedText = hasSelection ? view.state.sliceDoc(sel.from, sel.to) : "";
    ctx.open(event, [
      {
        id: "cut",
        label: "剪切",
        shortcut: "Ctrl X",
        disabled: !hasSelection,
        onSelect: () => {
          void navigator.clipboard?.writeText(selectedText).catch(() => {});
          view.dispatch({ changes: { from: sel.from, to: sel.to, insert: "" } });
          view.focus();
        },
      },
      {
        id: "copy",
        label: "复制",
        shortcut: "Ctrl C",
        disabled: !hasSelection,
        onSelect: () => {
          void navigator.clipboard?.writeText(selectedText).catch(() => {});
          view.focus();
        },
      },
      {
        id: "paste",
        label: "粘贴",
        shortcut: "Ctrl V",
        onSelect: () => {
          void navigator.clipboard
            ?.readText()
            .then((clip) => {
              const s = view.state.selection.main;
              view.dispatch({
                changes: { from: s.from, to: s.to, insert: clip },
                selection: { anchor: s.from + clip.length },
              });
              view.focus();
            })
            .catch(() => {
              view.focus();
              document.execCommand("paste");
            });
        },
      },
      {
        id: "select-all",
        label: "全选",
        shortcut: "Ctrl A",
        onSelect: () => {
          view.dispatch({ selection: { anchor: 0, head: view.state.doc.length } });
          view.focus();
        },
      },
      {
        id: "save",
        label: "保存并编译",
        shortcut: "Ctrl S",
        icon: <IconSave size={13} />,
        disabled: !dirty,
        separatorBefore: true,
        onSelect: () => void handleSave(false),
      },
      {
        id: "export",
        label: "导出 PDF",
        disabled: !doc || exporting,
        onSelect: () => void handleExportPdf(),
      },
    ]);
  };

  return (
    <>
      <section className="editor-column" aria-label="简历源码">
        {conflictDiskContent !== null && (
          <Banner
            tone="accent"
            role="alert"
            actions={
              <>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => doc && void loadFile(doc.name, includePrivate && hasLocalContact)}
                >
                  采用磁盘最新
                </Button>
                <Button variant="ink" size="sm" onClick={() => void handleSave(true)}>
                  强制覆盖
                </Button>
              </>
            }
          >
            磁盘上的简历文件已被外部修改。
          </Banner>
        )}

        <div
          className="editor-host code-mode"
          ref={hostRef}
          onContextMenu={handleSourceContextMenu}
        />

        <div className={`editor-statusbar-auto${dirty ? " is-visible" : ""}`}>
          <StatusBar
            left={
              <>
                {dirty && <StatusDot tone="accent" />}
                <span>profile/{resumeName}</span>
                {dirty && <span>未保存</span>}
              </>
            }
            right={
              <span>
                {cursorInfo.line}:{cursorInfo.col}
              </span>
            }
          />
        </div>
      </section>

      {showPreview && (
        <>
          <SplitHandle
            dragging={resizingPreview}
            onMouseDown={onStartResizePreview}
            label="调整预览宽度"
          />

          <aside
            className="preview-column"
            style={{ width: previewWidth }}
            aria-label="简历预览"
            onContextMenu={(e) =>
              ctx.open(e, [
                {
                  id: "export",
                  label: "导出 PDF",
                  disabled: !doc || exporting,
                  onSelect: () => void handleExportPdf(),
                },
                ...previewMenuItems.map((it, idx) =>
                  idx === 0 ? { ...it, separatorBefore: true } : it
                ),
              ])
            }
          >
            <PaneHeader
              left={
                <div style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  <span style={{ fontSize: 12.5, fontWeight: 500 }}>预览</span>
                  {pageCount > 1 && <MonoMeta tone="warn">{pageCount} 页</MonoMeta>}
                  {includePrivate && hasLocalContact && <MonoMeta tone="accent">含私密联系</MonoMeta>}
                </div>
              }
              right={
                <>
                  <Button
                    variant="ink"
                    size="sm"
                    disabled={!doc || exporting}
                    onClick={() => void handleExportPdf()}
                  >
                    {exporting ? "导出中…" : "导出 PDF"}
                  </Button>
                  <DropdownMenu
                    align="end"
                    items={previewMenuItems}
                    trigger={({ open, toggle }) => (
                      <IconButton
                        size="sm"
                        active={open}
                        onClick={toggle}
                        title="更多"
                        aria-label="简历选项"
                      >
                        <IconMore size={16} />
                      </IconButton>
                    )}
                  />
                </>
              }
            />

            {compileResult?.error && (
              <div className="preview-error-box" role="alert">
                {compileResult.error}
              </div>
            )}

            <div className="studio-resume-pages">
              {compiling && !compileResult ? (
                <EmptyState fill action={<ProgressLine />} />
              ) : compileResult?.svgs.length ? (
                compileResult.svgs.map((svg, idx) => (
                  <div key={idx} className="studio-resume-page-wrap">
                    {pageCount > 1 && (
                      <div className="studio-resume-page-label">
                        <MonoMeta>{idx + 1}</MonoMeta>
                      </div>
                    )}
                    <div
                      className="studio-resume-page-card"
                      style={{ width: `${zoom}%` }}
                      dangerouslySetInnerHTML={{ __html: svg }}
                    />
                  </div>
                ))
              ) : (
                <EmptyState fill description="按 Ctrl+S 保存后自动刷新预览" />
              )}
            </div>
          </aside>
        </>
      )}
    </>
  );
}
