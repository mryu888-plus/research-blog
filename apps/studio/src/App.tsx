import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "./api";
import { EditorPane, type EditorHandle } from "./components/EditorPane";
import { ModalDialog, type ModalSpec } from "./components/ModalDialog";
import { PreviewPane } from "./components/PreviewPane";
import { QuickOpenModal } from "./components/QuickOpenModal";
import { ReferencesDrawer } from "./components/ReferencesView";
import { ResumeWorkspacePane } from "./components/ResumeView";
import { Sidebar } from "./components/Sidebar";
import { StyleView } from "./components/StyleView";
import { WelcomeView } from "./components/WelcomeView";
import type {
  BacklinkInfo,
  CatalogTree,
  CitationUsage,
  DiagnosticItem,
  DocumentAnalysis,
  DocumentPayload,
  HeadingInfo,
  PreviewStatus,
  ResumeWorkspaceInfo,
  WorkspaceInfo,
} from "./types";
import {
  AppBar,
  BrandMark,
  Button,
  ConfirmDialog,
  IconArrowLeft,
  IconBook,
  IconButton,
  IconMoon,
  IconPalette,
  IconSave,
  IconSearch,
  IconSidebar,
  IconSplit,
  IconSun,
  MonoMeta,
  SplitHandle,
  Toast,
  useContextMenu,
} from "./zen-ui";
import { ZenShowcase } from "./zen-ui/Showcase";

const RECENT_KEY = "research-blog-studio.recent";
const THEME_KEY = "research-blog-studio.theme";

interface PendingConfirm {
  title: string;
  description: string;
  confirmLabel: string;
  onConfirm: () => void;
}

function loadRecent(): string[] {
  try {
    const raw = localStorage.getItem(RECENT_KEY);
    const parsed = raw ? JSON.parse(raw) : [];
    return Array.isArray(parsed) ? parsed.filter((x) => typeof x === "string") : [];
  } catch {
    return [];
  }
}

function saveRecent(root: string): string[] {
  const next = [root, ...loadRecent().filter((r) => r !== root)].slice(0, 8);
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(next));
  } catch {
    // Ignore storage quota issues.
  }
  return next;
}

function removeRecentRoot(root: string): string[] {
  const next = loadRecent().filter((r) => r !== root);
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(next));
  } catch {
    // Ignore storage errors.
  }
  return next;
}

function injectZenCss(css: string) {
  let style = document.getElementById("studio-zen-tokens") as HTMLStyleElement | null;
  if (!style) {
    style = document.createElement("style");
    style.id = "studio-zen-tokens";
    document.head.appendChild(style);
  }
  style.textContent = css;
}

function initialShowcaseFlag(): boolean {
  try {
    return new URLSearchParams(window.location.search).has("showcase");
  } catch {
    return false;
  }
}

function updateFrontmatterDraft(content: string, nextDraft: boolean): string {
  const normalized = content.replace(/\r\n/g, "\n");
  if (!normalized.startsWith("+++\n")) return content;
  const closeIdx = normalized.indexOf("\n+++", 4);
  if (closeIdx < 0) return content;

  const fm = normalized.slice(4, closeIdx);
  const rest = normalized.slice(closeIdx);
  const useCrlf = content.includes("\r\n");

  let nextFm: string;
  if (/^\s*draft\s*=\s*(true|false)\s*$/m.test(fm)) {
    nextFm = fm.replace(/^\s*draft\s*=\s*(true|false)\s*$/m, `draft = ${nextDraft}`);
  } else {
    nextFm = `${fm}\ndraft = ${nextDraft}`;
  }

  const rebuilt = `+++\n${nextFm}${rest}`;
  return useCrlf ? rebuilt.replace(/\n/g, "\r\n") : rebuilt;
}

export default function App() {
  const ctx = useContextMenu();
  const [theme, setTheme] = useState<"dark" | "light">(() => {
    try {
      return localStorage.getItem(THEME_KEY) === "dark" ? "dark" : "light";
    } catch {
      return "light";
    }
  });
  const [showStyle, setShowStyle] = useState(false);
  const [showShowcase, setShowShowcase] = useState<boolean>(() => initialShowcaseFlag());
  const [recentRoots, setRecentRoots] = useState<string[]>(() => loadRecent());
  const [workspace, setWorkspace] = useState<WorkspaceInfo | null>(null);
  const [catalog, setCatalog] = useState<CatalogTree | null>(null);
  const [resumeInfo, setResumeInfo] = useState<ResumeWorkspaceInfo | null>(null);
  const [zenError, setZenError] = useState<string | null>(null);

  // Active item in unified workspace: either an article document OR a resume file in profile/.
  const [activeDoc, setActiveDoc] = useState<DocumentPayload | null>(null);
  const [activeResumeName, setActiveResumeName] = useState<string | null>(null);
  const [resumeDirty, setResumeDirty] = useState(false);
  const resumeSaveRef = useRef<(() => Promise<void>) | null>(null);

  const [editorContent, setEditorContent] = useState("");
  const [savedRevision, setSavedRevision] = useState<string | null>(null);
  const [dirty, setDirty] = useState(false);
  const [saveVersion, setSaveVersion] = useState(0);
  const [conflictDiskContent, setConflictDiskContent] = useState<string | null>(null);

  const [headings, setHeadings] = useState<HeadingInfo[]>([]);
  const [diagnostics, setDiagnostics] = useState<DiagnosticItem[]>([]);
  const [backlinks, setBacklinks] = useState<BacklinkInfo[]>([]);
  const [citations, setCitations] = useState<CitationUsage[]>([]);
  const [liveTitle, setLiveTitle] = useState("");
  const [liveDraft, setLiveDraft] = useState(false);
  const [liveUrlPath, setLiveUrlPath] = useState("");

  const [preview, setPreview] = useState<PreviewStatus>({
    running: false,
    url: null,
    port: null,
    lastError: null,
    lastSyncedMs: null,
  });
  const [startingPreview, setStartingPreview] = useState(false);

  const [showSidebar, setShowSidebar] = useState(true);
  const [showPreview, setShowPreview] = useState(true);
  const [showReferences, setShowReferences] = useState(false);
  const [sidebarWidth, setSidebarWidth] = useState(244);
  const [previewWidth, setPreviewWidth] = useState(500);
  const [resizing, setResizing] = useState<"sidebar" | "preview" | null>(null);

  const [modal, setModal] = useState<ModalSpec | null>(null);
  const [quickOpen, setQuickOpen] = useState(false);
  const [pendingConfirm, setPendingConfirm] = useState<PendingConfirm | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const editorRef = useRef<EditorHandle | null>(null);
  const toastTimer = useRef<number | null>(null);
  const activeKeyRef = useRef<string | null>(null);
  const dirtyRef = useRef(false);
  const resumeDirtyRef = useRef(false);
  const activeResumeRef = useRef<string | null>(null);
  const contentRef = useRef("");
  const revisionRef = useRef<string | null>(null);
  const savedZenCssRef = useRef<string>("");
  const initialArgCheckedRef = useRef(false);
  const previewEpochRef = useRef(0);

  activeKeyRef.current = activeDoc?.key ?? null;
  dirtyRef.current = dirty;
  resumeDirtyRef.current = resumeDirty;
  activeResumeRef.current = activeResumeName;
  contentRef.current = editorContent;
  revisionRef.current = savedRevision;

  const notify = useCallback((message: string) => {
    setToast(message);
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 2400);
  }, []);

  const toggleTheme = useCallback(() => {
    setTheme((t) => (t === "dark" ? "light" : "dark"));
  }, []);

  useEffect(() => {
    if (theme === "light") {
      document.documentElement.setAttribute("data-theme", "light");
    } else {
      document.documentElement.removeAttribute("data-theme");
    }
    try {
      localStorage.setItem(THEME_KEY, theme);
    } catch {
      // Ignore storage errors.
    }
  }, [theme]);

  useEffect(() => {
    if (!resizing) return;
    const onMove = (event: MouseEvent) => {
      if (resizing === "sidebar") {
        setSidebarWidth(Math.max(196, Math.min(400, event.clientX)));
      } else if (resizing === "preview") {
        setPreviewWidth(
          Math.max(320, Math.min(window.innerWidth - 440, window.innerWidth - event.clientX))
        );
      }
    };
    const onUp = () => setResizing(null);
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
    return () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    };
  }, [resizing]);

  const refreshZen = useCallback(async () => {
    try {
      const payload = await api.getZenCss();
      if (payload.css) {
        savedZenCssRef.current = payload.css;
        injectZenCss(payload.css);
      }
      setZenError(payload.error);
    } catch (e) {
      setZenError(String(e));
    }
  }, []);

  const restoreSavedZenCss = useCallback(() => {
    if (savedZenCssRef.current) {
      injectZenCss(savedZenCssRef.current);
    } else {
      void refreshZen();
    }
  }, [refreshZen]);

  const refreshResumeInfo = useCallback(async () => {
    try {
      const info = await api.getResumeInfo();
      setResumeInfo(info);
    } catch {
      setResumeInfo(null);
    }
  }, []);

  const refreshCatalog = useCallback(async () => {
    try {
      const tree = await api.getCatalog();
      setCatalog(tree);
      return tree;
    } catch (e) {
      notify(`读取目录失败：${String(e)}`);
      return null;
    }
  }, [notify]);

  const handleStartPreview = useCallback(async () => {
    const epoch = ++previewEpochRef.current;
    setStartingPreview(true);
    try {
      const status = await api.startPreview();
      if (epoch === previewEpochRef.current) {
        setPreview(status);
      }
    } catch (e) {
      const msg = String(e);
      if (epoch === previewEpochRef.current) {
        setPreview((prev) => ({ ...prev, running: false, lastError: msg }));
        notify(`预览启动失败：${msg}`);
      }
    } finally {
      if (epoch === previewEpochRef.current) {
        setStartingPreview(false);
      }
    }
  }, [notify]);

  const handleStopPreview = useCallback(async () => {
    const epoch = ++previewEpochRef.current;
    try {
      const status = await api.stopPreview();
      if (epoch === previewEpochRef.current) {
        setPreview(status);
        notify("本地预览已停止");
      }
    } catch (e) {
      notify(`停止预览失败：${String(e)}`);
    }
  }, [notify]);

  const loadDocumentDirect = useCallback(
    async (key: string, jumpOffset?: number) => {
      try {
        const doc = await api.readDocument(key);
        setActiveResumeName(null);
        setResumeDirty(false);
        setShowStyle(false);
        setActiveDoc(doc);
        setEditorContent(doc.content);
        setSavedRevision(doc.revision);
        setDirty(false);
        setConflictDiskContent(null);
        setHeadings(doc.headings);
        setDiagnostics(doc.diagnostics);
        setBacklinks(doc.backlinks);
        setCitations(doc.citations);
        setLiveTitle(doc.title);
        setLiveDraft(doc.draft);
        setLiveUrlPath(doc.urlPath);
        if (jumpOffset !== undefined) {
          setTimeout(() => editorRef.current?.jumpToOffset(jumpOffset), 30);
        }
      } catch (e) {
        notify(`打开文档失败：${String(e)}`);
      }
    },
    [notify]
  );

  const openDocument = useCallback(
    async (key: string, jumpOffset?: number) => {
      const currentDirty = activeResumeRef.current
        ? resumeDirtyRef.current
        : dirtyRef.current && activeKeyRef.current !== key;
      if (currentDirty) {
        setPendingConfirm({
          title: "放弃未保存修改？",
          description: "当前文档还有未保存的更改，确认放弃并切换吗？",
          confirmLabel: "放弃并切换",
          onConfirm: () => {
            setPendingConfirm(null);
            void loadDocumentDirect(key, jumpOffset);
          },
        });
        return;
      }
      await loadDocumentDirect(key, jumpOffset);
    },
    [loadDocumentDirect]
  );

  const openResume = useCallback((name: string) => {
    setShowStyle(false);
    if (activeResumeRef.current === name) return;
    const currentDirty = activeResumeRef.current ? resumeDirtyRef.current : dirtyRef.current;
    if (currentDirty) {
      setPendingConfirm({
        title: "放弃未保存修改？",
        description: "当前文档还有未保存的更改，确认放弃并切换吗？",
        confirmLabel: "放弃并切换",
        onConfirm: () => {
          setPendingConfirm(null);
          setDirty(false);
          setActiveResumeName(name);
        },
      });
      return;
    }
    setActiveResumeName(name);
  }, []);

  const handleWorkspaceOpened = useCallback(
    async (info: WorkspaceInfo) => {
      setWorkspace(info);
      setShowStyle(false);
      setActiveResumeName(null);
      setResumeDirty(false);
      setRecentRoots(saveRecent(info.root));
      setActiveDoc(null);
      setDirty(false);
      setConflictDiskContent(null);
      setPreview({
        running: false,
        url: null,
        port: null,
        lastError: null,
        lastSyncedMs: null,
      });
      await Promise.all([refreshZen(), refreshResumeInfo()]);
      const tree = await refreshCatalog();
      const first =
        tree?.series[0]?.articles[0] ??
        tree?.series[0]?.groups[0]?.articles[0] ??
        tree?.unassigned[0];
      if (first) {
        await loadDocumentDirect(first.key);
      }
      void handleStartPreview();
    },
    [handleStartPreview, loadDocumentDirect, refreshCatalog, refreshResumeInfo, refreshZen]
  );

  useEffect(() => {
    if (initialArgCheckedRef.current) return;
    initialArgCheckedRef.current = true;
    void (async () => {
      try {
        const existing = await api.getWorkspaceInfo();
        if (existing) {
          setWorkspace(existing);
          await Promise.all([refreshZen(), refreshResumeInfo()]);
          const tree = await refreshCatalog();
          const first =
            tree?.series[0]?.articles[0] ??
            tree?.series[0]?.groups[0]?.articles[0] ??
            tree?.unassigned[0];
          if (first) await loadDocumentDirect(first.key);
          const status = await api.getPreviewStatus();
          if (status.running) {
            setPreview(status);
          } else {
            void handleStartPreview();
          }
          return;
        }
        const arg = await api.getInitialWorkspaceArg();
        if (arg) {
          const info = await api.openWorkspace(arg);
          await handleWorkspaceOpened(info);
        }
      } catch {
        // Ignore outside Tauri.
      }
    })();
  }, [
    handleStartPreview,
    handleWorkspaceOpened,
    loadDocumentDirect,
    refreshCatalog,
    refreshResumeInfo,
    refreshZen,
  ]);

  const handleSave = useCallback(
    async (force = false) => {
      if (activeResumeRef.current) {
        await resumeSaveRef.current?.();
        return;
      }
      const key = activeKeyRef.current;
      if (!key) return;
      try {
        const result = await api.saveDocument({
          key,
          content: contentRef.current,
          expectedRevision: revisionRef.current,
          force,
        });
        if (result.conflict) {
          setConflictDiskContent(result.diskContent);
          notify("磁盘文件已被外部修改");
          return;
        }
        setSavedRevision(result.revision);
        setDirty(false);
        setConflictDiskContent(null);
        setSaveVersion((v) => v + 1);
        if (key === "ZEN.md") {
          await refreshZen();
          notify("ZEN.md 已保存并同步");
        } else if (key.endsWith(".typ")) {
          notify("已保存图形源码");
        } else {
          await refreshCatalog();
          notify("已保存");
        }
      } catch (e) {
        notify(`保存失败：${String(e)}`);
      }
    },
    [notify, refreshCatalog, refreshZen]
  );

  const handleAcceptDisk = useCallback(async () => {
    const key = activeKeyRef.current;
    if (!key) return;
    try {
      const doc = await api.readDocument(key);
      setActiveDoc(doc);
      setEditorContent(doc.content);
      setSavedRevision(doc.revision);
      setDirty(false);
      setConflictDiskContent(null);
      setHeadings(doc.headings);
      setDiagnostics(doc.diagnostics);
      setBacklinks(doc.backlinks);
      setCitations(doc.citations);
      setLiveTitle(doc.title);
      setLiveDraft(doc.draft);
      setLiveUrlPath(doc.urlPath);
      notify("已采用磁盘最新内容");
    } catch (e) {
      notify(`重新加载失败：${String(e)}`);
    }
  }, [notify]);

  const handleAnalysis = useCallback((analysis: DocumentAnalysis) => {
    if (analysis.key !== activeKeyRef.current) return;
    setHeadings(analysis.headings);
    setDiagnostics(analysis.diagnostics);
    setBacklinks(analysis.backlinks);
    setCitations(analysis.citations);
    setLiveTitle(analysis.title);
    setLiveDraft(analysis.draft);
    setLiveUrlPath(analysis.urlPath);
  }, []);

  const handleToggleDraft = useCallback(
    (nextDraft: boolean) => {
      const updated = updateFrontmatterDraft(contentRef.current, nextDraft);
      if (updated === contentRef.current) {
        notify("未能识别文章开头的 TOML 元数据块");
        return;
      }
      setEditorContent(updated);
      setLiveDraft(nextDraft);
      setDirty(true);
      notify(nextDraft ? "已标记为草稿" : "已切换为已发布");
    },
    [notify]
  );

  const handleInsertCitation = useCallback(
    (citekey: string) => {
      const snippet = `[@${citekey}]`;
      const canInsert = Boolean(
        !activeResumeRef.current &&
          activeDoc &&
          activeDoc.language === "markdown" &&
          activeDoc.key !== "ZEN.md"
      );
      if (canInsert) {
        editorRef.current?.insertAtCursor(snippet);
        editorRef.current?.focus();
        notify(`已插入 ${snippet}`);
      } else {
        void navigator.clipboard?.writeText(snippet).catch(() => {});
        notify(`已复制 ${snippet}`);
      }
    },
    [activeDoc, notify]
  );

  const copyText = useCallback(
    (text: string, label: string) => {
      void navigator.clipboard?.writeText(text).catch(() => {});
      notify(`已复制${label}`);
    },
    [notify]
  );

  const insertIntoEditor = useCallback(
    (text: string, label: string) => {
      if (!activeResumeRef.current && activeDoc && activeDoc.language === "markdown") {
        editorRef.current?.insertAtCursor(text);
        editorRef.current?.focus();
        notify(`已插入${label}`);
      } else {
        copyText(text, label);
      }
    },
    [activeDoc, copyText, notify]
  );

  const handleExportResumeFromSidebar = useCallback(
    async (name: string) => {
      try {
        const res = await api.exportResumePdf(name, false);
        notify(
          res.syncedAboutPage
            ? `已导出并同步个人页（${res.durationMs}ms）`
            : `已导出 PDF（${res.durationMs}ms）`
        );
      } catch (e) {
        notify(`导出失败：${String(e)}`);
      }
    },
    [notify]
  );

  const openReferencesDrawer = useCallback(() => {
    setShowStyle(false);
    setShowReferences(true);
  }, []);

  useEffect(() => {
    if (!workspace) return;
    let unlistenWorkspace: (() => void) | null = null;
    let unlistenPreview: (() => void) | null = null;

    void api
      .onWorkspaceChanged(async (changes) => {
        if (changes.zenChanged) {
          await refreshZen();
          notify("ZEN.md 风格已同步");
        }
        if (
          changes.catalogChanged ||
          changes.articlesChanged.length > 0 ||
          changes.configChanged ||
          changes.referencesChanged
        ) {
          await refreshCatalog();
        }
        const currentKey = activeKeyRef.current;
        if (
          !activeResumeRef.current &&
          currentKey &&
          ((currentKey === "ZEN.md" && changes.zenChanged) ||
            changes.articlesChanged.includes(currentKey))
        ) {
          try {
            const diskDoc = await api.readDocument(currentKey);
            if (diskDoc.revision === revisionRef.current) return;
            if (!dirtyRef.current) {
              setActiveDoc(diskDoc);
              setEditorContent(diskDoc.content);
              setSavedRevision(diskDoc.revision);
              setHeadings(diskDoc.headings);
              setDiagnostics(diskDoc.diagnostics);
              setBacklinks(diskDoc.backlinks);
              setCitations(diskDoc.citations);
              setLiveTitle(diskDoc.title);
              setLiveDraft(diskDoc.draft);
              setLiveUrlPath(diskDoc.urlPath);
              notify("已同步外部修改");
            } else {
              setConflictDiskContent(diskDoc.content);
              notify("磁盘文件被外部修改");
            }
          } catch {
            // File may have been deleted externally.
          }
        }
      })
      .then((fn) => {
        unlistenWorkspace = fn;
      });

    void api
      .onPreviewEvent((event) => {
        setPreview((prev) => {
          switch (event.kind) {
            case "started":
              return {
                running: true,
                url: event.url,
                port: event.port,
                lastError: null,
                lastSyncedMs: Date.now(),
              };
            case "synced":
            case "zen_updated":
              return { ...prev, lastError: null, lastSyncedMs: Date.now() };
            case "sync_error":
            case "zen_error":
            case "figure_error":
            case "profile_error":
              return { ...prev, lastError: event.message };
            case "exited":
              return {
                ...prev,
                running: false,
                lastError: event.unexpected ? `预览异常退出 (${event.code ?? -1})` : null,
              };
            default:
              return prev;
          }
        });
      })
      .then((fn) => {
        unlistenPreview = fn;
      });

    return () => {
      unlistenWorkspace?.();
      unlistenPreview?.();
    };
  }, [workspace, notify, refreshCatalog, refreshZen]);

  useEffect(() => {
    if (!workspace || showShowcase) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (showStyle && event.key === "Escape") {
        event.preventDefault();
        setShowStyle(false);
        return;
      }
      const mod = event.ctrlKey || event.metaKey;
      if (!mod) return;
      const k = event.key.toLowerCase();
      if (k === "p") {
        event.preventDefault();
        setQuickOpen((v) => !v);
      } else if (event.shiftKey && k === "r") {
        event.preventDefault();
        setShowStyle(false);
        setShowReferences((v) => !v);
      } else if (!showStyle && k === "b") {
        event.preventDefault();
        setShowSidebar((v) => !v);
      } else if (!showStyle && event.key === "\\") {
        event.preventDefault();
        setShowPreview((v) => !v);
      } else if (!showStyle && k === "s") {
        event.preventDefault();
        void handleSave(false);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [workspace, showShowcase, showStyle, handleSave]);

  const closeWorkspaceDirect = async () => {
    await api.closeWorkspace();
    setWorkspace(null);
    setCatalog(null);
    setResumeInfo(null);
    setActiveDoc(null);
    setActiveResumeName(null);
    setShowStyle(false);
    setDirty(false);
    setResumeDirty(false);
    setConflictDiskContent(null);
  };

  const handleCloseWorkspace = () => {
    if (dirty || resumeDirty) {
      setPendingConfirm({
        title: "关闭当前工作区？",
        description: "当前文档尚未保存，关闭后将放弃修改。",
        confirmLabel: "放弃并关闭",
        onConfirm: () => {
          setPendingConfirm(null);
          void closeWorkspaceDirect();
        },
      });
      return;
    }
    void closeWorkspaceDirect();
  };

  if (showShowcase) {
    return (
      <ZenShowcase
        theme={theme}
        onToggleTheme={toggleTheme}
        onBack={() => setShowShowcase(false)}
      />
    );
  }

  if (!workspace) {
    return (
      <WelcomeView
        recentRoots={recentRoots}
        theme={theme}
        onToggleTheme={toggleTheme}
        onOpenShowcase={() => setShowShowcase(true)}
        onRemoveRecent={(root) => setRecentRoots(removeRecentRoot(root))}
        onOpened={handleWorkspaceOpened}
      />
    );
  }

  const isResumeActive = activeResumeName !== null;
  const activeDirty = isResumeActive ? resumeDirty : dirty;
  const hasActiveArticle = Boolean(
    !isResumeActive && activeDoc && activeDoc.language === "markdown" && activeDoc.key !== "ZEN.md"
  );

  return (
    <div className="studio-shell">
      <AppBar
        onContextMenu={(e) => {
          if (showStyle) return;
          ctx.open(e, [
            {
              id: "quick-open",
              label: "快速跳转",
              shortcut: "Ctrl P",
              icon: <IconSearch size={14} />,
              onSelect: () => setQuickOpen(true),
            },
            {
              id: "references",
              label: "文献库",
              shortcut: "Ctrl Shift R",
              icon: <IconBook size={14} />,
              onSelect: openReferencesDrawer,
            },
            {
              id: "focus",
              label: showSidebar || showPreview ? "专注模式" : "退出专注模式",
              icon: <IconSidebar size={14} />,
              onSelect: () => {
                const anyOpen = showSidebar || showPreview;
                setShowSidebar(!anyOpen);
                setShowPreview(!anyOpen);
              },
            },
            {
              id: "style",
              label: "风格与主题",
              icon: <IconPalette size={14} />,
              separatorBefore: true,
              onSelect: () => setShowStyle(true),
            },
            {
              id: "theme",
              label: theme === "dark" ? "浅色主题" : "深色主题",
              icon: theme === "dark" ? <IconSun size={14} /> : <IconMoon size={14} />,
              onSelect: toggleTheme,
            },
          ]);
        }}
        left={
          showStyle ? (
            <>
              <Button variant="subtle" size="sm" onClick={() => setShowStyle(false)}>
                <IconArrowLeft size={14} />
                返回
              </Button>
              <BrandMark name="风格与主题" />
            </>
          ) : (
            <>
              <IconButton
                indicator={showSidebar}
                onClick={() => setShowSidebar((v) => !v)}
                title="目录 (Ctrl+B)"
                aria-label="切换目录"
              >
                <IconSidebar size={18} />
              </IconButton>
              <BrandMark name={workspace.name} />
              {zenError && <MonoMeta tone="error">ZEN 错误</MonoMeta>}
            </>
          )
        }
        right={
          showStyle ? (
            <IconButton
              onClick={toggleTheme}
              title={theme === "dark" ? "浅色主题" : "深色主题"}
              aria-label="切换主题"
            >
              {theme === "dark" ? <IconSun size={18} /> : <IconMoon size={18} />}
            </IconButton>
          ) : (
            <>
              {activeDirty && (
                <IconButton
                  indicator
                  onClick={() => void handleSave(false)}
                  title="保存 (Ctrl+S)"
                  aria-label="保存"
                >
                  <IconSave size={18} />
                </IconButton>
              )}
              <IconButton
                indicator={showReferences}
                onClick={openReferencesDrawer}
                title="文献库 (Ctrl+Shift+R)"
                aria-label="打开文献库"
              >
                <IconBook size={18} />
              </IconButton>
              <IconButton
                indicator={showPreview}
                onClick={() => setShowPreview((v) => !v)}
                title="右侧面板 (Ctrl+\)"
                aria-label="切换右侧面板"
              >
                <IconSplit size={18} />
              </IconButton>
            </>
          )
        }
      />

      {showStyle ? (
        <StyleView
          theme={theme}
          onSetTheme={setTheme}
          previewUrl={preview.running ? preview.url : null}
          onApplyPreviewCss={(css) => injectZenCss(css)}
          onRestoreSavedZen={restoreSavedZenCss}
          onSavedZen={(css) => {
            savedZenCssRef.current = css;
            injectZenCss(css);
            setZenError(null);
          }}
          onOpenZenSource={() => void openDocument("ZEN.md")}
          onOpenFullShowcase={() => setShowShowcase(true)}
          onNotify={notify}
        />
      ) : (
        <div className={`studio-body${resizing ? " resizing" : ""}`}>
          {showSidebar && (
            <>
              <Sidebar
                width={sidebarWidth}
                author={workspace.author}
                theme={theme}
                showStyle={showStyle}
                isFocused={!showSidebar && !showPreview}
                catalog={catalog}
                resumeFiles={resumeInfo?.files ?? []}
                activeKey={activeDoc?.key ?? null}
                activeResumeName={activeResumeName}
                onSelectKey={(key) => void openDocument(key)}
                onSelectResume={openResume}
                onNewSeries={() => setModal({ kind: "new-series" })}
                onNewGroup={(seriesId, seriesTitle) =>
                  setModal({ kind: "new-group", seriesId, seriesTitle })
                }
                onRenameContainer={(targetId, currentTitle, currentDescription, containerLabel) =>
                  setModal({
                    kind: "rename-container",
                    targetId,
                    currentTitle,
                    currentDescription,
                    containerLabel,
                  })
                }
                onNewArticle={(targetId, targetLabel) =>
                  setModal({ kind: "new-article", targetId, targetLabel })
                }
                onAssignArticle={(article) => setModal({ kind: "assign-article", article })}
                onRemoveFromSeries={async (article) => {
                  try {
                    await api.assignArticle({ key: article.key, targetId: null });
                    await refreshCatalog();
                    notify("已移出系列");
                  } catch (e) {
                    notify(`操作失败：${String(e)}`);
                  }
                }}
                onMoveArticle={async (key, delta) => {
                  try {
                    await api.moveArticle(key, delta);
                    await refreshCatalog();
                  } catch (e) {
                    notify(`移动失败：${String(e)}`);
                  }
                }}
                onNewFigure={(articleKey, articleTitle) =>
                  setModal({ kind: "new-figure", articleKey, articleTitle })
                }
                onExportResume={(name) => void handleExportResumeFromSidebar(name)}
                onOpenStyle={() => setShowStyle(true)}
                onToggleTheme={toggleTheme}
                onToggleFocus={() => {
                  const anyOpen = showSidebar || showPreview;
                  setShowSidebar(!anyOpen);
                  setShowPreview(!anyOpen);
                }}
                onQuickOpen={() => setQuickOpen(true)}
                onOpenShowcase={() => setShowShowcase(true)}
                onCloseWorkspace={handleCloseWorkspace}
                onCopyText={copyText}
                onNotify={notify}
                onRefresh={() => {
                  void refreshCatalog();
                  void refreshResumeInfo();
                }}
              />
              <SplitHandle
                dragging={resizing === "sidebar"}
                onMouseDown={() => setResizing("sidebar")}
                label="调整目录宽度"
              />
            </>
          )}

          {isResumeActive ? (
            <ResumeWorkspacePane
              resumeName={activeResumeName}
              hasLocalContact={Boolean(resumeInfo?.hasLocalContact)}
              showPreview={showPreview}
              previewWidth={previewWidth}
              resizingPreview={resizing === "preview"}
              onStartResizePreview={() => setResizing("preview")}
              onDirtyChange={setResumeDirty}
              saveRef={resumeSaveRef}
              onNotify={notify}
            />
          ) : (
            <>
              <EditorPane
                document={activeDoc}
                liveTitle={liveTitle}
                liveDraft={liveDraft}
                content={editorContent}
                dirty={dirty}
                conflictDiskContent={conflictDiskContent}
                onChange={(next) => {
                  setEditorContent(next);
                  setDirty(true);
                }}
                onSave={(force) => void handleSave(force)}
                onAcceptDisk={() => void handleAcceptDisk()}
                onAnalysis={handleAnalysis}
                onJump={(targetKey, offset) => {
                  if (targetKey === activeDoc?.key) {
                    editorRef.current?.jumpToOffset(offset);
                  } else {
                    void openDocument(targetKey, offset);
                  }
                }}
                onNewFigure={(articleKey, articleTitle) =>
                  setModal({ kind: "new-figure", articleKey, articleTitle })
                }
                onOpenReferences={openReferencesDrawer}
                onToggleDraft={handleToggleDraft}
                onNotify={notify}
                editorRef={editorRef}
              />

              {showPreview && (
                <>
                  <SplitHandle
                    dragging={resizing === "preview"}
                    onMouseDown={() => setResizing("preview")}
                    label="调整预览宽度"
                  />
                  <PreviewPane
                    width={previewWidth}
                    theme={theme}
                    activeKey={activeDoc?.key ?? null}
                    activeTitle={liveTitle || activeDoc?.title || ""}
                    activeUrlPath={liveUrlPath}
                    saveVersion={saveVersion}
                    preview={preview}
                    startingPreview={startingPreview}
                    headings={headings}
                    backlinks={backlinks}
                    citations={citations}
                    diagnostics={diagnostics}
                    figures={activeDoc?.figures ?? []}
                    onStartPreview={() => void handleStartPreview()}
                    onStopPreview={() => void handleStopPreview()}
                    onJumpOffset={(offset) => editorRef.current?.jumpToOffset(offset)}
                    onOpenKey={(key) => void openDocument(key)}
                    onNewFigure={(articleKey) =>
                      setModal({
                        kind: "new-figure",
                        articleKey,
                        articleTitle: liveTitle || activeDoc?.title || "当前文章",
                      })
                    }
                    onInsertText={insertIntoEditor}
                    onCopyText={copyText}
                    onNotify={notify}
                  />
                </>
              )}
            </>
          )}
        </div>
      )}

      <ModalDialog
        spec={modal}
        catalog={catalog}
        onClose={() => setModal(null)}
        onCreateSeries={async (title, description) => {
          await api.createSeries(title, description);
          await refreshCatalog();
          notify(`已创建系列「${title}」`);
        }}
        onCreateGroup={async (seriesId, title, description) => {
          await api.createGroup(seriesId, title, description);
          await refreshCatalog();
          notify(`已创建分组「${title}」`);
        }}
        onRenameContainer={async (targetId, title, description) => {
          await api.renameContainer(targetId, title, description);
          await refreshCatalog();
          notify(`已重命名为「${title}」`);
        }}
        onCreateArticle={async (title, targetId) => {
          const createdKey = await api.createArticle(title, targetId);
          await refreshCatalog();
          await loadDocumentDirect(createdKey);
          notify(`已创建草稿「${title}」`);
        }}
        onAssignArticle={async (key, targetId) => {
          await api.assignArticle({ key, targetId });
          await refreshCatalog();
          notify("已更新文章所属系列");
        }}
        onCreateFigure={async (articleKey, figureId, caption) => {
          const fig = await api.createFigure(articleKey, figureId);
          const safeCaption = (caption.trim() || fig.id).replace(/"/g, "'");
          const shortcode = `\n{{ <fig id="${fig.id}" caption="${safeCaption}" alt="${safeCaption}" /> }}\n`;
          if (activeKeyRef.current === articleKey) {
            editorRef.current?.insertAtCursor(shortcode);
            setActiveDoc((prev) =>
              prev
                ? {
                    ...prev,
                    figures: prev.figures.some((f) => f.id === fig.id)
                      ? prev.figures
                      : [...prev.figures, fig],
                  }
                : prev
            );
            notify(`已创建 figures/${fig.id}.typ`);
          } else {
            await openDocument(fig.typKey);
            notify(`已创建并打开 figures/${fig.id}.typ`);
          }
        }}
      />

      <QuickOpenModal
        open={quickOpen}
        articles={catalog?.allArticles ?? []}
        resumeFiles={resumeInfo?.files ?? []}
        onClose={() => setQuickOpen(false)}
        onSelectArticle={(key) => void openDocument(key)}
        onSelectResume={openResume}
        onOpenReferences={openReferencesDrawer}
        onOpenStyle={() => setShowStyle(true)}
        onOpenShowcase={() => setShowShowcase(true)}
      />

      <ReferencesDrawer
        open={showReferences}
        hasActiveArticle={hasActiveArticle}
        onClose={() => setShowReferences(false)}
        onInsertCitation={handleInsertCitation}
        onOpenArticle={(key) => void openDocument(key)}
        onCreatedNote={async (key) => {
          await refreshCatalog();
          await openDocument(key);
          notify("已生成阅读笔记草稿");
        }}
        onNotify={notify}
      />

      <ConfirmDialog
        open={pendingConfirm !== null}
        title={pendingConfirm?.title ?? ""}
        description={pendingConfirm?.description}
        confirmLabel={pendingConfirm?.confirmLabel}
        danger
        onCancel={() => setPendingConfirm(null)}
        onConfirm={() => pendingConfirm?.onConfirm()}
      />

      <Toast message={toast} />
    </div>
  );
}
