import React, { useEffect, useImperativeHandle, useRef, useState } from "react";
import {
  autocompletion,
  type CompletionContext,
  type CompletionResult,
} from "@codemirror/autocomplete";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { markdown } from "@codemirror/lang-markdown";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { linter, type Diagnostic as CmDiagnostic } from "@codemirror/lint";
import { highlightSelectionMatches, searchKeymap } from "@codemirror/search";
import { Compartment, EditorState, RangeSetBuilder } from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  drawSelection,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  hoverTooltip,
  keymap,
  lineNumbers,
  ViewPlugin,
  type ViewUpdate,
} from "@codemirror/view";
import { tags } from "@lezer/highlight";
import { api } from "../api";
import type { DocumentAnalysis, DocumentPayload } from "../types";
import {
  Banner,
  Button,
  DropdownMenu,
  EmptyState,
  IconArrowLeft,
  IconBook,
  IconButton,
  IconCheck,
  IconExternal,
  IconHash,
  IconMore,
  IconPlus,
  IconSave,
  MonoMeta,
  StatusBar,
  StatusDot,
  useContextMenu,
  type ContextMenuItem,
} from "../zen-ui";

export interface EditorHandle {
  jumpToOffset: (utf16Offset: number) => void;
  insertAtCursor: (text: string) => void;
  focus: () => void;
}

interface EditorPaneProps {
  document: DocumentPayload | null;
  liveTitle: string;
  liveDraft: boolean;
  content: string;
  dirty: boolean;
  conflictDiskContent: string | null;
  onChange: (nextContent: string) => void;
  onSave: (force?: boolean) => void;
  onAcceptDisk: () => void;
  onAnalysis: (analysis: DocumentAnalysis) => void;
  onJump: (key: string, offset: number) => void;
  onNewFigure?: (articleKey: string, articleTitle: string) => void;
  onOpenReferences?: () => void;
  onToggleDraft?: (nextDraft: boolean) => void;
  onNotify?: (msg: string) => void;
  editorRef: React.RefObject<EditorHandle | null>;
}

function tokenAtLineOffset(lineText: string, colOffset: number): string | null {
  const patterns = [
    /\[\[[^\]\r\n]+\]\]/g,
    /\[\s*@[^\s@;,\[\]{}<>"\\]+[^\]\r\n]*\]/g,
    /\{\{\s*<fig\b[^>]*\/>\s*\}\}/g,
  ];
  for (const re of patterns) {
    let m: RegExpExecArray | null;
    while ((m = re.exec(lineText)) !== null) {
      if (colOffset >= m.index && colOffset <= m.index + m[0].length) {
        return m[0];
      }
    }
  }
  return null;
}

const zenHighlight = HighlightStyle.define([
  { tag: tags.heading, color: "var(--text-primary)", fontWeight: "600" },
  { tag: tags.processingInstruction, color: "var(--text-muted)" },
  { tag: tags.strong, color: "var(--text-primary)", fontWeight: "600" },
  { tag: tags.emphasis, color: "var(--text-secondary)", fontStyle: "italic" },
  { tag: tags.link, color: "var(--accent)" },
  { tag: tags.url, color: "var(--editor-type)" },
  { tag: tags.string, color: "var(--editor-string)" },
  { tag: tags.number, color: "var(--editor-number)" },
  { tag: tags.keyword, color: "var(--editor-purple)" },
  { tag: tags.comment, color: "var(--text-muted)" },
  { tag: tags.meta, color: "var(--text-muted)" },
  { tag: tags.monospace, color: "var(--editor-function)", fontFamily: "var(--font-mono)" },
  { tag: tags.quote, color: "var(--text-secondary)" },
]);

const wikilinkMark = Decoration.mark({ class: "cm-wikilink" });
const citationMark = Decoration.mark({ class: "cm-citation" });
const mathMark = Decoration.mark({ class: "cm-math-inline" });
const figureMark = Decoration.mark({ class: "cm-figure-tag" });

const fmLineDeco = Decoration.line({ class: "cm-frontmatter-line" });
const h1LineDeco = Decoration.line({ class: "cm-h1-line" });
const h2LineDeco = Decoration.line({ class: "cm-h2-line" });
const h3LineDeco = Decoration.line({ class: "cm-h3-line" });
const codeLineDeco = Decoration.line({ class: "cm-code-line" });

function buildEditorialDecorations(view: EditorView): DecorationSet {
  const doc = view.state.doc;
  const builder = new RangeSetBuilder<Decoration>();
  const items: Array<{ from: number; to: number; deco: Decoration; isLine: boolean }> = [];

  // Pass 1: Line-level editorial formatting (frontmatter, fenced code, headings).
  let inFrontmatter = false;
  let fmDone = false;
  let inCodeFence = false;
  let fenceChar = "";

  for (let lineNo = 1; lineNo <= doc.lines; lineNo++) {
    const line = doc.line(lineNo);
    const text = line.text;
    const trimmed = text.trim();

    if (lineNo === 1 && trimmed === "+++") {
      inFrontmatter = true;
      items.push({ from: line.from, to: line.from, deco: fmLineDeco, isLine: true });
      continue;
    }
    if (inFrontmatter) {
      items.push({ from: line.from, to: line.from, deco: fmLineDeco, isLine: true });
      if (trimmed === "+++") {
        inFrontmatter = false;
        fmDone = true;
      }
      continue;
    }

    const fenceMatch = /^ {0,3}(`{3,}|~{3,})/.exec(text);
    if (fenceMatch) {
      const marker = fenceMatch[1][0];
      if (!inCodeFence) {
        inCodeFence = true;
        fenceChar = marker;
      } else if (marker === fenceChar) {
        inCodeFence = false;
      }
      items.push({ from: line.from, to: line.from, deco: codeLineDeco, isLine: true });
      continue;
    }
    if (inCodeFence) {
      items.push({ from: line.from, to: line.from, deco: codeLineDeco, isLine: true });
      continue;
    }

    if (fmDone || lineNo > 1) {
      if (/^#\s+/.test(text)) {
        items.push({ from: line.from, to: line.from, deco: h1LineDeco, isLine: true });
      } else if (/^##\s+/.test(text)) {
        items.push({ from: line.from, to: line.from, deco: h2LineDeco, isLine: true });
      } else if (/^###\s+/.test(text)) {
        items.push({ from: line.from, to: line.from, deco: h3LineDeco, isLine: true });
      }
    }
  }

  // Pass 2: Inline research tokens in visible ranges.
  for (const { from, to } of view.visibleRanges) {
    const slice = doc.sliceString(from, to);
    const patterns: Array<[RegExp, Decoration]> = [
      [/\[\[[^\]\r\n]+\]\]/g, wikilinkMark],
      [/\[\s*@[^\s@;,\[\]{}<>"\\]+[^\]\r\n]*\]/g, citationMark],
      [/(?<!\\)\$\$[\s\S]*?(?<!\\)\$\$|(?<![\\$])\$(?!\$)[^\n$]+?(?<!\\)\$/g, mathMark],
      [/\{\{\s*<fig\b[^>]*\/>\s*\}\}/g, figureMark],
    ];
    for (const [re, deco] of patterns) {
      let m: RegExpExecArray | null;
      while ((m = re.exec(slice)) !== null) {
        items.push({
          from: from + m.index,
          to: from + m.index + m[0].length,
          deco,
          isLine: false,
        });
      }
    }
  }

  // RangeSetBuilder requires ascending `from`, with line decorations (from === to) before marks at same start.
  items.sort((a, b) => a.from - b.from || (a.isLine === b.isLine ? a.to - b.to : a.isLine ? -1 : 1));
  for (const item of items) {
    builder.add(item.from, item.to, item.deco);
  }
  return builder.finish();
}

const editorialPlugin = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = buildEditorialDecorations(view);
    }
    update(update: ViewUpdate) {
      if (update.docChanged || update.viewportChanged) {
        this.decorations = buildEditorialDecorations(update.view);
      }
    }
  },
  { decorations: (v) => v.decorations }
);

export function EditorPane({
  document: doc,
  liveTitle,
  liveDraft,
  content,
  dirty,
  conflictDiskContent,
  onChange,
  onSave,
  onAcceptDisk,
  onAnalysis,
  onJump,
  onNewFigure,
  onOpenReferences,
  onToggleDraft,
  onNotify,
  editorRef,
}: EditorPaneProps) {
  const ctx = useContextMenu();
  const hostRef = useRef<HTMLDivElement | null>(null);
  const viewRef = useRef<EditorView | null>(null);
  const gutterCompRef = useRef(new Compartment());
  const docKeyRef = useRef<string | null>(doc?.key ?? null);
  const onChangeRef = useRef(onChange);
  const onSaveRef = useRef(onSave);
  const onAnalysisRef = useRef(onAnalysis);
  const onJumpRef = useRef(onJump);
  const [cursorInfo, setCursorInfo] = useState({ line: 1, col: 1, chars: 0 });
  const [showLineNumbers, setShowLineNumbers] = useState(false);

  const isArticleProse = Boolean(doc && doc.language === "markdown" && doc.key !== "ZEN.md");
  const effectiveLineNumbers = !isArticleProse || showLineNumbers;

  docKeyRef.current = doc?.key ?? null;
  onChangeRef.current = onChange;
  onSaveRef.current = onSave;
  onAnalysisRef.current = onAnalysis;
  onJumpRef.current = onJump;

  useImperativeHandle(
    editorRef,
    () => ({
      jumpToOffset(utf16Offset: number) {
        const view = viewRef.current;
        if (!view) return;
        const clamped = Math.max(0, Math.min(utf16Offset, view.state.doc.length));
        view.dispatch({
          selection: { anchor: clamped },
          effects: EditorView.scrollIntoView(clamped, { y: "center" }),
        });
        view.focus();
      },
      insertAtCursor(text: string) {
        const view = viewRef.current;
        if (!view) return;
        const { from, to } = view.state.selection.main;
        view.dispatch({
          changes: { from, to, insert: text },
          selection: { anchor: from + text.length },
          effects: EditorView.scrollIntoView(from + text.length, { y: "center" }),
        });
        view.focus();
      },
      focus() {
        viewRef.current?.focus();
      },
    }),
    []
  );

  // Toggle line numbers dynamically without remounting the editor.
  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;
    view.dispatch({
      effects: gutterCompRef.current.reconfigure(
        effectiveLineNumbers ? [lineNumbers(), highlightActiveLineGutter()] : []
      ),
    });
  }, [effectiveLineNumbers]);

  // Mount / remount CodeMirror whenever the active document key switches.
  useEffect(() => {
    const container = hostRef.current;
    if (!container || !doc) return;

    const isMarkdown = doc.language === "markdown";
    const isProse = isMarkdown && doc.key !== "ZEN.md";

    const completionSource = async (
      context: CompletionContext
    ): Promise<CompletionResult | null> => {
      if (!isProse || !docKeyRef.current) return null;
      const before = context.state.sliceDoc(Math.max(0, context.pos - 80), context.pos);
      const shouldTrigger =
        context.explicit ||
        /\[\[[^\]\n|]*$/.test(before) ||
        /(?:\[@|;\s*@)[^\s@;,\[\]{}<>"\\]*$/.test(before) ||
        /\{\{\s*<fig\b[^\n]*\bid\s*=\s*"[^"\n]*$/.test(before) ||
        /\btags\s*=\s*\[[^\]]*$/.test(before);
      if (!shouldTrigger) return null;

      try {
        const items = await api.completions(
          docKeyRef.current,
          context.state.doc.toString(),
          context.pos
        );
        if (!items.length) return null;
        return {
          from: items[0].from,
          to: items[0].to,
          options: items.map((item) => ({
            label: item.label,
            detail: item.detail,
            type: item.kind,
            apply: (view) => {
              const docLen = view.state.doc.length;
              const from = Math.min(item.from, docLen);
              const to = Math.min(item.to, docLen);
              view.dispatch({
                changes: { from, to, insert: item.apply },
                selection: { anchor: from + item.apply.length },
              });
            },
          })),
        };
      } catch {
        return null;
      }
    };

    const liveLinter = linter(
      async (view): Promise<CmDiagnostic[]> => {
        if (!isProse || !docKeyRef.current) return [];
        try {
          const text = view.state.doc.toString();
          const analysis = await api.analyzeLive(docKeyRef.current, text);
          onAnalysisRef.current(analysis);
          const docLen = view.state.doc.length;
          return analysis.diagnostics.map((d) => ({
            from: Math.max(0, Math.min(d.from, docLen)),
            to: Math.max(0, Math.min(Math.max(d.to, d.from + 1), docLen)),
            severity: d.severity,
            message: d.message,
            source: "research-blog",
          }));
        } catch {
          return [];
        }
      },
      { delay: 320 }
    );

    const liveHover = hoverTooltip(async (view, pos) => {
      if (!isProse || !docKeyRef.current) return null;
      try {
        const info = await api.hover(docKeyRef.current, view.state.doc.toString(), pos);
        if (!info) return null;
        return {
          pos: Math.min(info.from, view.state.doc.length),
          end: Math.min(info.to, view.state.doc.length),
          above: true,
          create() {
            const dom = window.document.createElement("div");
            dom.className = "zen-hover-card";
            const title = window.document.createElement("div");
            title.className = "zen-hover-title";
            title.textContent = info.title;
            dom.appendChild(title);
            if (info.subtitle) {
              const sub = window.document.createElement("div");
              sub.className = "zen-hover-subtitle";
              sub.textContent = info.subtitle;
              dom.appendChild(sub);
            }
            if (info.body) {
              const body = window.document.createElement("div");
              body.className = "zen-hover-body";
              body.textContent = info.body;
              dom.appendChild(body);
            }
            return { dom };
          },
        };
      } catch {
        return null;
      }
    });

    const clickJump = EditorView.domEventHandlers({
      mousedown(event, view) {
        if (!(event.ctrlKey || event.metaKey) || !isProse || !docKeyRef.current) {
          return false;
        }
        const pos = view.posAtCoords({ x: event.clientX, y: event.clientY });
        if (pos == null) return false;
        const activeKey = docKeyRef.current;
        const text = view.state.doc.toString();
        void api.definition(activeKey, text, pos).then((target) => {
          if (target) {
            onJumpRef.current(target.key, target.from);
          }
        });
        event.preventDefault();
        return true;
      },
    });

    const extensions = [
      gutterCompRef.current.of(
        effectiveLineNumbers ? [lineNumbers(), highlightActiveLineGutter()] : []
      ),
      highlightActiveLine(),
      drawSelection(),
      history(),
      highlightSelectionMatches(),
      EditorView.lineWrapping,
      syntaxHighlighting(zenHighlight),
      keymap.of([
        {
          key: "Mod-s",
          run: () => {
            onSaveRef.current(false);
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
          onChangeRef.current(update.state.doc.toString());
        }
        if (update.selectionSet || update.docChanged) {
          const head = update.state.selection.main.head;
          const lineObj = update.state.doc.lineAt(head);
          setCursorInfo({
            line: lineObj.number,
            col: head - lineObj.from + 1,
            chars: update.state.doc.length,
          });
        }
      }),
    ];

    if (isMarkdown) {
      extensions.push(markdown());
    }
    if (isProse) {
      extensions.push(
        editorialPlugin,
        autocompletion({ override: [completionSource] }),
        liveLinter,
        liveHover,
        clickJump
      );
    }

    const state = EditorState.create({
      doc: content,
      extensions,
    });
    const view = new EditorView({ state, parent: container });
    viewRef.current = view;
    setCursorInfo({ line: 1, col: 1, chars: content.length });

    return () => {
      view.destroy();
      viewRef.current = null;
    };
    // Intentionally keyed by doc.key so typing does not recreate the EditorView.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [doc?.key]);

  // Synchronize external content replacements (e.g. external Agent reload).
  useEffect(() => {
    const view = viewRef.current;
    if (!view || !doc) return;
    const current = view.state.doc.toString();
    if (current !== content) {
      const sel = Math.min(view.state.selection.main.head, content.length);
      view.dispatch({
        changes: { from: 0, to: current.length, insert: content },
        selection: { anchor: sel },
      });
    }
  }, [content, doc]);

  if (!doc) {
    return (
      <section className="editor-column" aria-label="写作区">
        <EmptyState
          fill
          glyph={
            <>
              Γ ⊨ φ <span style={{ color: "var(--accent)" }}>⟺</span> Γ ⊢ φ
            </>
          }
          description="从左侧选择一篇文章开始写作，或按 Ctrl+P 快速跳转。"
        />
      </section>
    );
  }

  const handleEditorContextMenu = (event: React.MouseEvent<HTMLDivElement>) => {
    const view = viewRef.current;
    if (!view || !doc) return;

    const clickPos = view.posAtCoords({ x: event.clientX, y: event.clientY });
    const sel = view.state.selection.main;
    const hasSelection = sel.from !== sel.to;
    const selectedText = hasSelection ? view.state.sliceDoc(sel.from, sel.to) : "";

    let clickedToken: string | null = null;
    if (isArticleProse && clickPos !== null) {
      const line = view.state.doc.lineAt(clickPos);
      clickedToken = tokenAtLineOffset(line.text, clickPos - line.from);
    }

    const wrapSelection = (before: string, after: string) => {
      const s = view.state.selection.main;
      const inner = view.state.sliceDoc(s.from, s.to);
      view.dispatch({
        changes: { from: s.from, to: s.to, insert: `${before}${inner}${after}` },
        selection: { anchor: s.from + before.length, head: s.from + before.length + inner.length },
      });
      view.focus();
    };

    const insertAt = (text: string, cursorBack = 0) => {
      const s = view.state.selection.main;
      const anchor = clickPos !== null && !hasSelection ? clickPos : s.from;
      const to = hasSelection ? s.to : anchor;
      view.dispatch({
        changes: { from: anchor, to, insert: text },
        selection: { anchor: anchor + text.length - cursorBack },
      });
      view.focus();
    };

    const items: ContextMenuItem[] = [];

    if (clickedToken && clickPos !== null) {
      items.push({
        id: "goto-def",
        label: "跳转到定义",
        icon: <IconExternal size={13} />,
        onSelect: () => {
          void api.definition(doc.key, view.state.doc.toString(), clickPos).then((target) => {
            if (target) {
              onJump(target.key, target.from);
            } else {
              onNotify?.("未找到对应目标");
            }
          });
        },
      });
    }

    items.push(
      {
        id: "cut",
        label: "剪切",
        shortcut: "Ctrl X",
        disabled: !hasSelection,
        separatorBefore: items.length > 0,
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
      }
    );

    if (isArticleProse) {
      if (hasSelection) {
        items.push(
          {
            id: "fmt-bold",
            label: "加粗",
            separatorBefore: true,
            onSelect: () => wrapSelection("**", "**"),
          },
          {
            id: "fmt-code",
            label: "行内代码",
            onSelect: () => wrapSelection("`", "`"),
          },
          {
            id: "fmt-math",
            label: "行内公式",
            onSelect: () => wrapSelection("$", "$"),
          }
        );
      }

      items.push(
        ...(onOpenReferences
          ? [
              {
                id: "insert-ref",
                label: "插入文献",
                shortcut: "Ctrl Shift R",
                icon: <IconBook size={13} />,
                separatorBefore: true,
                onSelect: onOpenReferences,
              },
            ]
          : []),
        ...(onNewFigure && doc.key.startsWith("posts/")
          ? [
              {
                id: "new-fig",
                label: "新建 Typst 图形",
                icon: <IconPlus size={13} />,
                separatorBefore: !onOpenReferences,
                onSelect: () => onNewFigure(doc.key, liveTitle || doc.title),
              },
            ]
          : []),
        {
          id: "insert-math-block",
          label: "插入公式块",
          separatorBefore: !onOpenReferences && !(onNewFigure && doc.key.startsWith("posts/")),
          onSelect: () => insertAt("\n$$\n\n$$\n", 5),
        }
      );
    }

    items.push({
      id: "save",
      label: "保存",
      shortcut: "Ctrl S",
      icon: <IconSave size={13} />,
      disabled: !dirty,
      separatorBefore: true,
      onSelect: () => onSave(false),
    });

    if (isArticleProse) {
      if (onToggleDraft) {
        items.push({
          id: "toggle-draft",
          label: liveDraft ? "切换为已发布" : "标记为草稿",
          icon: <IconCheck size={13} />,
          onSelect: () => onToggleDraft(!liveDraft),
        });
      }
      items.push({
        id: "line-numbers",
        label: showLineNumbers ? "隐藏行号" : "显示行号",
        icon: <IconHash size={13} />,
        onSelect: () => setShowLineNumbers((v) => !v),
      });
    } else if (doc.language === "typst" && doc.key.startsWith("posts/")) {
      items.push({
        id: "back-to-article",
        label: "返回所属文章",
        icon: <IconArrowLeft size={13} />,
        onSelect: () => {
          const parentArticle = doc.key.replace(/\/figures\/[^/]+\.typ$/i, "/index.md");
          onJump(parentArticle, 0);
        },
      });
    }

    ctx.open(event, items, clickedToken ? { header: clickedToken } : undefined);
  };

  return (
    <section className="editor-column" aria-label="写作区">
      {conflictDiskContent !== null && (
        <Banner
          tone="accent"
          role="alert"
          actions={
            <>
              <Button variant="ghost" size="sm" onClick={onAcceptDisk}>
                采用磁盘最新
              </Button>
              <Button variant="ink" size="sm" onClick={() => onSave(true)}>
                强制覆盖保存
              </Button>
            </>
          }
        >
          磁盘文件已被外部修改（例如 Agent 刚改过这篇文章），尚未覆盖本地内容。
        </Banner>
      )}

      {isArticleProse && (
        <div className="editor-float-tools">
          {liveDraft && <MonoMeta>草稿</MonoMeta>}
          <DropdownMenu
            align="end"
            items={[
              ...(onToggleDraft
                ? [
                    {
                      id: "toggle-draft",
                      label: liveDraft ? "切换为已发布" : "标记为草稿",
                      icon: <IconCheck size={13} />,
                      onSelect: () => onToggleDraft(!liveDraft),
                    },
                  ]
                : []),
              ...(onOpenReferences
                ? [
                    {
                      id: "open-refs",
                      label: "插入文献",
                      icon: <IconBook size={13} />,
                      onSelect: onOpenReferences,
                    },
                  ]
                : []),
              ...(onNewFigure && doc.key.startsWith("posts/")
                ? [
                    {
                      id: "new-figure",
                      label: "新建 Typst 图形",
                      icon: <IconPlus size={13} />,
                      onSelect: () => onNewFigure(doc.key, liveTitle || doc.title),
                    },
                  ]
                : []),
              {
                id: "line-numbers",
                label: showLineNumbers ? "隐藏行号" : "显示行号",
                icon: <IconHash size={13} />,
                separatorBefore: Boolean(onToggleDraft || onNewFigure),
                onSelect: () => setShowLineNumbers((v) => !v),
              },
            ]}
            trigger={({ open, toggle }) => (
              <IconButton
                size="sm"
                active={open}
                onClick={toggle}
                title="文档选项"
                aria-label="文档选项"
              >
                <IconMore size={17} />
              </IconButton>
            )}
          />
        </div>
      )}

      {!isArticleProse && doc.language === "typst" && doc.key.startsWith("posts/") && (
        <div className="editor-typ-bar">
          <Button
            variant="subtle"
            size="xs"
            onClick={() => {
              const parentArticle = doc.key.replace(/\/figures\/[^/]+\.typ$/i, "/index.md");
              onJump(parentArticle, 0);
            }}
          >
            <IconArrowLeft size={13} />
            返回文章
          </Button>
          <MonoMeta>{doc.key}</MonoMeta>
        </div>
      )}

      <div
        className={`editor-host${isArticleProse ? "" : " code-mode"}`}
        ref={hostRef}
        onContextMenu={handleEditorContextMenu}
      />

      <div className={`editor-statusbar-auto${dirty ? " is-visible" : ""}`}>
        <StatusBar
          left={
            <>
              {dirty && <StatusDot tone="accent" />}
              <span>{doc.key}</span>
              {dirty && <span>未保存</span>}
            </>
          }
          right={
            <>
              <span>{cursorInfo.chars} 字</span>
              <span>
                {cursorInfo.line}:{cursorInfo.col}
              </span>
            </>
          }
        />
      </div>
    </section>
  );
}
