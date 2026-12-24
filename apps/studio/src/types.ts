export interface WorkspaceInfo {
  root: string;
  contentRoot: string;
  name: string;
  author: string;
  baseUrl: string;
  isSourceRepo: boolean;
}

export interface ArticleSummary {
  key: string;
  slug: string;
  urlPath: string;
  title: string;
  date: string;
  description: string;
  draft: boolean;
  tags: string[];
  aliases: string[];
  figureCount: number;
  modifiedMs: number;
}

export interface GroupNode {
  id: string;
  seriesId: string;
  title: string;
  description: string;
  articles: ArticleSummary[];
}

export interface SeriesNode {
  id: string;
  title: string;
  description: string;
  articles: ArticleSummary[];
  groups: GroupNode[];
}

export interface CatalogTree {
  revision: string;
  series: SeriesNode[];
  unassigned: ArticleSummary[];
  allArticles: ArticleSummary[];
}

export interface HeadingInfo {
  title: string;
  id: string;
  explicit: boolean;
  level: number;
  line: number;
  from: number;
  to: number;
}

export type DiagnosticSeverity = "error" | "warning" | "info";

export interface DiagnosticItem {
  from: number;
  to: number;
  line: number;
  severity: DiagnosticSeverity;
  code: string;
  message: string;
}

export interface FigureInfo {
  id: string;
  typKey: string;
  svgExists: boolean;
}

export interface CitationEntry {
  citekey: string;
  title: string;
  authors: string;
  year: string;
  containerTitle: string;
  doi: string;
  url: string;
  sourceFile: string;
}

export interface CitationUsage {
  citekey: string;
  from: number;
  to: number;
  line: number;
  resolved: boolean;
  entry: CitationEntry | null;
}

export interface BacklinkInfo {
  sourceKey: string;
  sourceTitle: string;
  sourceDraft: boolean;
  line: number;
  excerpt: string;
  targetHeading: string;
}

export interface DocumentPayload {
  key: string;
  path: string;
  language: string;
  content: string;
  revision: string;
  modifiedMs: number;
  title: string;
  draft: boolean;
  urlPath: string;
  figures: FigureInfo[];
  headings: HeadingInfo[];
  diagnostics: DiagnosticItem[];
  backlinks: BacklinkInfo[];
  citations: CitationUsage[];
}

export interface DocumentAnalysis {
  key: string;
  title: string;
  draft: boolean;
  urlPath: string;
  headings: HeadingInfo[];
  diagnostics: DiagnosticItem[];
  backlinks: BacklinkInfo[];
  citations: CitationUsage[];
}

export interface SaveResult {
  key: string;
  revision: string;
  modifiedMs: number;
  conflict: boolean;
  diskContent: string | null;
}

export type CompletionKind =
  | "article"
  | "heading"
  | "citation"
  | "tag"
  | "figure"
  | "frontmatter";

export interface CompletionItem {
  label: string;
  detail: string;
  apply: string;
  from: number;
  to: number;
  kind: CompletionKind;
}

export interface HoverInfo {
  from: number;
  to: number;
  title: string;
  subtitle: string;
  body: string;
  kind: string;
}

export interface JumpTarget {
  key: string;
  line: number;
  from: number;
}

export interface ZenPayload {
  css: string;
  error: string | null;
}

export interface PreviewStatus {
  running: boolean;
  url: string | null;
  port: number | null;
  lastError: string | null;
  lastSyncedMs: number | null;
}

export interface WorkspaceChanges {
  articlesChanged: string[];
  catalogChanged: boolean;
  zenChanged: boolean;
  referencesChanged: boolean;
  configChanged: boolean;
}

export type PreviewEvent =
  | { kind: "started"; url: string; port: number }
  | { kind: "zen_updated" }
  | { kind: "zen_error"; message: string }
  | { kind: "profile_updated" }
  | { kind: "profile_error"; message: string }
  | { kind: "synced"; changed_count: number }
  | { kind: "sync_error"; message: string }
  | { kind: "figure_error"; message: string }
  | { kind: "exited"; code: number | null; unexpected: boolean };

export type StudioMode = "blog" | "references" | "resume" | "style";

export interface TypstCompileResult {
  ok: boolean;
  svgs: string[];
  durationMs: number;
  error: string | null;
}

export interface ToolItem {
  name: string;
  required: string;
  found: string | null;
  source: string;
  path: string | null;
  ok: boolean;
}

export interface ToolsReport {
  tools: ToolItem[];
  cjkFont: boolean | null;
}

export interface SiteCheckReport {
  ok: boolean;
  pages: number;
  links: number;
  articles: number;
  durationMs: number;
  error: string | null;
}

export interface CitationSiteRef {
  articleKey: string;
  articleTitle: string;
  draft: boolean;
  lines: number[];
}

export interface SiteReferenceItem {
  citekey: string;
  title: string;
  authors: string;
  year: string;
  containerTitle: string;
  doi: string;
  url: string;
  itemType: string;
  publisher: string;
  volume: string;
  issue: string;
  page: string;
  citedBy: CitationSiteRef[];
}

export interface ReferenceInput {
  citekey: string;
  title: string;
  authors: string;
  year: string;
  containerTitle: string;
  doi: string;
  url: string;
  itemType: string;
  publisher: string;
  volume: string;
  issue: string;
  page: string;
}

export interface ZoteroStatus {
  running: boolean;
  apiEnabled: boolean;
  port: number;
  message: string;
}

export interface ZoteroCollection {
  key: string;
  name: string;
  parentKey: string | null;
}

export interface ZoteroAnnotation {
  key: string;
  parentKey: string;
  text: string;
  comment: string;
  pageLabel: string;
  color: string;
}

export interface ZoteroItem {
  key: string;
  citekey: string;
  title: string;
  authors: string;
  year: string;
  itemType: string;
  containerTitle: string;
  doi: string;
  url: string;
  publisher: string;
  volume: string;
  issue: string;
  page: string;
  tags: string[];
  collections: string[];
  abstractNote: string;
  exported: boolean;
}

export interface ZoteroLibraryPayload {
  collections: ZoteroCollection[];
  items: ZoteroItem[];
  total: number;
}

export interface ResumeFileInfo {
  name: string;
  path: string;
  isPrimary: boolean;
  modifiedMs: number;
}

export interface ResumeWorkspaceInfo {
  enabledInConfig: boolean;
  hasProfileDir: boolean;
  hasLocalContact: boolean;
  files: ResumeFileInfo[];
}

export interface ResumeDocument {
  name: string;
  path: string;
  content: string;
  revision: string;
  modifiedMs: number;
  isPrimary: boolean;
}

export interface ResumeExportResult {
  pdfPath: string;
  syncedAboutPage: boolean;
  durationMs: number;
}

export interface ZenPaletteInput {
  background: string;
  surface: string;
  raised: string;
  border: string;
  edge: string;
  ink: string;
  secondary: string;
  muted: string;
  accent: string;
  accentMuted: string;
}

export interface ZenStyleModel {
  name: string;
  version: string;
  pageWidth: number;
  readingWidth: number;
  articleWidth: number;
  bodyLineHeight: number;
  articleLineHeight: number;
  radiusSmall: number;
  radiusMedium: number;
  radiusLarge: number;
  feedbackMs: number;
  figureFinePt: number;
  figureStrongPt: number;
  figureLabelPt: number;
  figureMarginPt: number;
  graphite: ZenPaletteInput;
  paper: ZenPaletteInput;
}

export interface ContrastCheck {
  label: string;
  ratio: number;
  passAa: boolean;
  passAaa: boolean;
}

export interface ZenStylePreview {
  css: string;
  error: string | null;
  graphiteContrasts: ContrastCheck[];
  paperContrasts: ContrastCheck[];
}
