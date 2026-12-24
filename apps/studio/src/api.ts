import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import type {
  CatalogTree,
  CompletionItem,
  DocumentAnalysis,
  DocumentPayload,
  FigureInfo,
  HoverInfo,
  JumpTarget,
  PreviewEvent,
  PreviewStatus,
  ReferenceInput,
  ResumeDocument,
  ResumeExportResult,
  ResumeWorkspaceInfo,
  SaveResult,
  SiteCheckReport,
  SiteReferenceItem,
  ToolsReport,
  TypstCompileResult,
  WorkspaceChanges,
  WorkspaceInfo,
  ZenPayload,
  ZenStyleModel,
  ZenStylePreview,
  ZoteroAnnotation,
  ZoteroItem,
  ZoteroLibraryPayload,
  ZoteroStatus,
} from "./types";

export const api = {
  getInitialWorkspaceArg: () => invoke<string | null>("get_initial_workspace_arg"),

  openWorkspace: (root: string) => invoke<WorkspaceInfo>("open_workspace", { root }),

  initWorkspace: (params: { dest: string; name: string; author: string; url: string }) =>
    invoke<WorkspaceInfo>("init_workspace", params),

  closeWorkspace: () => invoke<void>("close_workspace"),

  getWorkspaceInfo: () => invoke<WorkspaceInfo | null>("get_workspace_info"),

  getCatalog: () => invoke<CatalogTree>("get_catalog"),

  createSeries: (title: string, description: string) =>
    invoke<string>("create_series", { title, description }),

  createGroup: (seriesId: string, title: string, description: string) =>
    invoke<string>("create_group", { seriesId, title, description }),

  renameContainer: (targetId: string, title: string, description?: string) =>
    invoke<void>("rename_container", { targetId, title, description: description ?? null }),

  createArticle: (title: string, targetId?: string | null) =>
    invoke<string>("create_article", { title, targetId: targetId ?? null }),

  assignArticle: (params: {
    key: string;
    targetId: string | null;
    beforeKey?: string | null;
    expectedRevision?: string | null;
  }) =>
    invoke<void>("assign_article", {
      key: params.key,
      targetId: params.targetId,
      beforeKey: params.beforeKey === undefined ? null : params.beforeKey,
      expectedRevision: params.expectedRevision ?? null,
    }),

  moveArticle: (key: string, delta: number) => invoke<void>("move_article", { key, delta }),

  readDocument: (key: string) => invoke<DocumentPayload>("read_document", { key }),

  saveDocument: (params: {
    key: string;
    content: string;
    expectedRevision: string | null;
    force: boolean;
  }) => invoke<SaveResult>("save_document", params),

  analyzeLive: (key: string, content: string) =>
    invoke<DocumentAnalysis>("analyze_live", { key, content }),

  completions: (key: string, content: string, cursor: number) =>
    invoke<CompletionItem[]>("completions", { key, content, cursor }),

  hover: (key: string, content: string, cursor: number) =>
    invoke<HoverInfo | null>("hover", { key, content, cursor }),

  definition: (key: string, content: string, cursor: number) =>
    invoke<JumpTarget | null>("definition", { key, content, cursor }),

  getZenCss: () => invoke<ZenPayload>("get_zen_css"),

  startPreview: () => invoke<PreviewStatus>("start_preview"),

  stopPreview: () => invoke<PreviewStatus>("stop_preview"),

  getPreviewStatus: () => invoke<PreviewStatus>("get_preview_status"),

  createFigure: (articleKey: string, figureId: string) =>
    invoke<FigureInfo>("create_figure", { articleKey, figureId }),

  compileFigureSvg: (typKey: string) =>
    invoke<TypstCompileResult>("compile_figure_svg", { typKey }),

  getToolsReport: () => invoke<ToolsReport>("get_tools_report"),

  runSiteCheck: () => invoke<SiteCheckReport>("run_site_check"),

  runSiteBuild: () => invoke<number>("run_site_build"),

  listSiteReferences: () => invoke<SiteReferenceItem[]>("list_site_references"),

  upsertSiteReference: (input: ReferenceInput) =>
    invoke<string>("upsert_site_reference", { input }),

  deleteSiteReference: (citekey: string) =>
    invoke<boolean>("delete_site_reference", { citekey }),

  zoteroStatus: (port = 23119) => invoke<ZoteroStatus>("zotero_status", { port }),

  zoteroFetchLibrary: (params: { port?: number; libraryPath?: string; query?: string }) =>
    invoke<ZoteroLibraryPayload>("zotero_fetch_library", {
      port: params.port ?? 23119,
      libraryPath: params.libraryPath ?? "users/0",
      query: params.query ?? "",
    }),

  zoteroFetchAnnotations: (params: { port?: number; libraryPath?: string; itemKey: string }) =>
    invoke<ZoteroAnnotation[]>("zotero_fetch_annotations", {
      port: params.port ?? 23119,
      libraryPath: params.libraryPath ?? "users/0",
      itemKey: params.itemKey,
    }),

  zoteroExportItem: (item: ZoteroItem) => invoke<string>("zotero_export_item", { item }),

  zoteroCreateReadingNote: (params: {
    item: ZoteroItem;
    annotations: ZoteroAnnotation[];
    targetId?: string | null;
  }) =>
    invoke<string>("zotero_create_reading_note", {
      item: params.item,
      annotations: params.annotations,
      targetId: params.targetId ?? null,
    }),

  getResumeInfo: () => invoke<ResumeWorkspaceInfo>("get_resume_info"),

  readResume: (name: string) => invoke<ResumeDocument>("read_resume", { name }),

  saveResume: (params: {
    name: string;
    content: string;
    expectedRevision: string | null;
    force: boolean;
  }) => invoke<SaveResult>("save_resume", params),

  compileResumeSvg: (name: string, includePrivate: boolean) =>
    invoke<TypstCompileResult>("compile_resume_svg", { name, includePrivate }),

  exportResumePdf: (name: string, includePrivate: boolean) =>
    invoke<ResumeExportResult>("export_resume_pdf", { name, includePrivate }),

  readZenModel: () => invoke<ZenStyleModel>("read_zen_model"),

  previewZenModel: (model: ZenStyleModel) =>
    invoke<ZenStylePreview>("preview_zen_model", { model }),

  saveZenModel: (model: ZenStyleModel) => invoke<ZenStylePreview>("save_zen_model", { model }),

  pickDirectory: async (title: string): Promise<string | null> => {
    const selected = await openDialog({
      directory: true,
      multiple: false,
      title,
    });
    return typeof selected === "string" ? selected : null;
  },

  openExternalUrl: (url: string) => openUrl(url),

  onWorkspaceChanged: (handler: (changes: WorkspaceChanges) => void): Promise<UnlistenFn> =>
    listen<WorkspaceChanges>("workspace-changed", (event) => handler(event.payload)),

  onPreviewEvent: (handler: (event: PreviewEvent) => void): Promise<UnlistenFn> =>
    listen<PreviewEvent>("preview-event", (event) => handler(event.payload)),
};
