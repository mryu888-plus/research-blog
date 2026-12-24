import { useMemo, useState } from "react";
import type { ArticleSummary, CatalogTree, GroupNode, ResumeFileInfo, SeriesNode } from "../types";
import {
  DropdownMenu,
  IconArrowDown,
  IconArrowUp,
  IconButton,
  IconChevronDown,
  IconChevronRight,
  IconDocument,
  IconFolder,
  IconFolderPlus,
  IconGrid,
  IconMoon,
  IconMore,
  IconMove,
  IconPalette,
  IconPlus,
  IconRefresh,
  IconSearch,
  IconSettings,
  IconSidebar,
  IconSun,
  SearchInput,
  StatusDot,
  TreeRow,
  useContextMenu,
  type ContextMenuItem,
} from "../zen-ui";

interface SidebarProps {
  width: number;
  author: string;
  theme: "dark" | "light";
  showStyle: boolean;
  isFocused: boolean;
  catalog: CatalogTree | null;
  resumeFiles: ResumeFileInfo[];
  activeKey: string | null;
  activeResumeName: string | null;
  onSelectKey: (key: string) => void;
  onSelectResume: (name: string) => void;
  onNewSeries: () => void;
  onNewGroup: (seriesId: string, seriesTitle: string) => void;
  onRenameContainer: (
    targetId: string,
    currentTitle: string,
    currentDescription: string,
    containerLabel: "系列" | "分组"
  ) => void;
  onNewArticle: (targetId: string | null, targetLabel: string) => void;
  onAssignArticle: (article: ArticleSummary) => void;
  onRemoveFromSeries: (article: ArticleSummary) => void;
  onMoveArticle: (key: string, delta: number) => void;
  onNewFigure: (articleKey: string, articleTitle: string) => void;
  onExportResume: (name: string) => void;
  onOpenStyle: () => void;
  onToggleTheme: () => void;
  onToggleFocus: () => void;
  onQuickOpen: () => void;
  onOpenShowcase: () => void;
  onCloseWorkspace: () => void;
  onCopyText: (text: string, label: string) => void;
  onNotify: (msg: string) => void;
  onRefresh: () => void;
}

function authorInitial(author: string): string {
  const clean = author.trim();
  if (!clean) return "R";
  return Array.from(clean)[0].toUpperCase();
}

export function Sidebar({
  width,
  author,
  theme,
  showStyle,
  isFocused,
  catalog,
  resumeFiles,
  activeKey,
  activeResumeName,
  onSelectKey,
  onSelectResume,
  onNewSeries,
  onNewGroup,
  onRenameContainer,
  onNewArticle,
  onAssignArticle,
  onRemoveFromSeries,
  onMoveArticle,
  onNewFigure,
  onExportResume,
  onOpenStyle,
  onToggleTheme,
  onToggleFocus,
  onQuickOpen,
  onOpenShowcase,
  onCloseWorkspace,
  onCopyText,
  onNotify,
  onRefresh,
}: SidebarProps) {
  const ctx = useContextMenu();
  const [query, setQuery] = useState("");
  const [showSearch, setShowSearch] = useState(false);
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});

  const toggle = (id: string) => {
    setCollapsed((prev) => ({ ...prev, [id]: !prev[id] }));
  };

  const normalizedQuery = query.trim().toLowerCase();

  const matchesArticle = (article: ArticleSummary) => {
    if (!normalizedQuery) return true;
    return (
      article.title.toLowerCase().includes(normalizedQuery) ||
      article.slug.toLowerCase().includes(normalizedQuery) ||
      article.tags.some((t) => t.toLowerCase().includes(normalizedQuery)) ||
      article.aliases.some((a) => a.toLowerCase().includes(normalizedQuery))
    );
  };

  const filteredSeries: SeriesNode[] = useMemo(() => {
    if (!catalog) return [];
    if (!normalizedQuery) return catalog.series;
    return catalog.series
      .map((s) => ({
        ...s,
        articles: s.articles.filter(matchesArticle),
        groups: s.groups
          .map((g) => ({ ...g, articles: g.articles.filter(matchesArticle) }))
          .filter(
            (g) => g.articles.length > 0 || g.title.toLowerCase().includes(normalizedQuery)
          ),
      }))
      .filter(
        (s) =>
          s.articles.length > 0 ||
          s.groups.length > 0 ||
          s.title.toLowerCase().includes(normalizedQuery)
      );
  }, [catalog, normalizedQuery]);

  const filteredUnassigned = useMemo(() => {
    if (!catalog) return [];
    return catalog.unassigned.filter(matchesArticle);
  }, [catalog, normalizedQuery]);

  const openBlankMenu = (event: React.MouseEvent) => {
    ctx.open(event, [
      {
        id: "new-article",
        label: "新建文章",
        icon: <IconPlus size={13} />,
        onSelect: () => onNewArticle(null, "未归类"),
      },
      {
        id: "new-series",
        label: "新建系列",
        icon: <IconFolderPlus size={13} />,
        onSelect: onNewSeries,
      },
      {
        id: "filter",
        label: showSearch ? "隐藏筛选" : "筛选目录",
        icon: <IconSearch size={13} />,
        separatorBefore: true,
        onSelect: () => {
          if (showSearch) setQuery("");
          setShowSearch((v) => !v);
        },
      },
      {
        id: "refresh",
        label: "刷新目录",
        icon: <IconRefresh size={13} />,
        onSelect: onRefresh,
      },
      {
        id: "zen-source",
        label: "编辑 ZEN.md",
        icon: <IconPalette size={13} />,
        separatorBefore: true,
        onSelect: () => onSelectKey("ZEN.md"),
      },
    ]);
  };

  const openSeriesMenu = (event: React.MouseEvent, series: SeriesNode, isCollapsed: boolean) => {
    ctx.open(event, [
      {
        id: "new-article",
        label: "新建文章",
        icon: <IconPlus size={13} />,
        onSelect: () => onNewArticle(series.id, series.title),
      },
      {
        id: "new-group",
        label: "新建分组",
        icon: <IconFolderPlus size={13} />,
        onSelect: () => onNewGroup(series.id, series.title),
      },
      {
        id: "rename",
        label: "重命名系列",
        separatorBefore: true,
        onSelect: () => onRenameContainer(series.id, series.title, series.description, "系列"),
      },
      {
        id: "toggle",
        label: isCollapsed ? "展开" : "折叠",
        onSelect: () => toggle(series.id),
      },
    ]);
  };

  const openGroupMenu = (
    event: React.MouseEvent,
    series: SeriesNode,
    group: GroupNode,
    isCollapsed: boolean
  ) => {
    ctx.open(event, [
      {
        id: "new-article",
        label: "新建文章",
        icon: <IconPlus size={13} />,
        onSelect: () => onNewArticle(group.id, `${series.title} / ${group.title}`),
      },
      {
        id: "rename",
        label: "重命名分组",
        separatorBefore: true,
        onSelect: () => onRenameContainer(group.id, group.title, group.description, "分组"),
      },
      {
        id: "toggle",
        label: isCollapsed ? "展开" : "折叠",
        onSelect: () => toggle(group.id),
      },
    ]);
  };

  const openArticleMenu = (
    event: React.MouseEvent,
    article: ArticleSummary,
    inSeries: boolean
  ) => {
    const isCurrent = !activeResumeName && activeKey === article.key;
    const items: ContextMenuItem[] = [
      ...(!isCurrent
        ? [
            {
              id: "open",
              label: "打开",
              icon: <IconDocument size={13} />,
              onSelect: () => onSelectKey(article.key),
            },
          ]
        : []),
      {
        id: "copy-wikilink",
        label: "复制双链",
        onSelect: () => onCopyText(`[[${article.title}]]`, "双链"),
      },
      {
        id: "copy-path",
        label: "复制路径",
        onSelect: () => onCopyText(article.key, "路径"),
      },
      ...(inSeries
        ? [
            {
              id: "move-up",
              label: "上移",
              icon: <IconArrowUp size={13} />,
              separatorBefore: true,
              onSelect: () => onMoveArticle(article.key, -1),
            },
            {
              id: "move-down",
              label: "下移",
              icon: <IconArrowDown size={13} />,
              onSelect: () => onMoveArticle(article.key, 1),
            },
          ]
        : []),
      {
        id: "assign",
        label: "移动到系列",
        icon: <IconMove size={13} />,
        separatorBefore: !inSeries,
        onSelect: () => onAssignArticle(article),
      },
      ...(inSeries
        ? [
            {
              id: "unassign",
              label: "移出系列",
              onSelect: () => onRemoveFromSeries(article),
            },
          ]
        : []),
      {
        id: "new-figure",
        label: "新建 Typst 图形",
        icon: <IconPlus size={13} />,
        separatorBefore: true,
        onSelect: () => onNewFigure(article.key, article.title),
      },
    ];
    ctx.open(event, items);
  };

  const openDockIdentityContextMenu = (event: React.MouseEvent) => {
    const primaryResume = resumeFiles.find((f) => f.isPrimary) ?? resumeFiles[0] ?? null;
    ctx.open(event, [
      ...(primaryResume
        ? [
            {
              id: "open-cv",
              label: "打开个人简历",
              icon: <IconDocument size={13} />,
              onSelect: () => onSelectResume(activeResumeName ?? primaryResume.name),
            },
            {
              id: "export-cv",
              label: "导出简历 PDF",
              onSelect: () => onExportResume(activeResumeName ?? primaryResume.name),
            },
            {
              id: "copy-cv-path",
              label: "复制简历路径",
              onSelect: () =>
                onCopyText(`profile/${activeResumeName ?? primaryResume.name}`, "路径"),
            },
          ]
        : []),
      {
        id: "style",
        label: "风格与主题",
        icon: <IconPalette size={13} />,
        separatorBefore: Boolean(primaryResume),
        onSelect: onOpenStyle,
      },
      {
        id: "switch",
        label: "切换工作区",
        icon: <IconFolder size={13} />,
        separatorBefore: true,
        onSelect: onCloseWorkspace,
      },
    ]);
  };

  const renderArticleRow = (
    article: ArticleSummary,
    variant: "series" | "nested" | "unassigned",
    inSeries: boolean
  ) => {
    const indent = variant === "nested" ? 32 : variant === "unassigned" ? 10 : 20;
    return (
      <TreeRow
        key={article.key}
        indent={indent}
        selected={!activeResumeName && activeKey === article.key}
        leading={article.draft ? <StatusDot tone="draft" title="草稿" /> : undefined}
        label={article.title}
        title={article.title}
        onClick={() => onSelectKey(article.key)}
        onContextMenu={(e) => openArticleMenu(e, article, inSeries)}
      />
    );
  };

  const displayAuthor = author.trim() || "个人";

  const dockMenuItems = [
    ...(resumeFiles.length === 1
      ? [
          {
            id: "open-cv",
            label: "个人简历",
            icon: <IconDocument size={14} />,
            shortcut: activeResumeName === resumeFiles[0].name ? "当前" : undefined,
            onSelect: () => onSelectResume(resumeFiles[0].name),
          },
          {
            id: "export-cv",
            label: "导出简历 PDF",
            onSelect: () => onExportResume(resumeFiles[0].name),
          },
        ]
      : resumeFiles.length > 1
        ? [
            ...resumeFiles.map((file) => ({
              id: `resume-${file.name}`,
              label: `简历 · ${file.name}`,
              icon: <IconDocument size={14} />,
              shortcut:
                file.name === activeResumeName ? "当前" : file.isPrimary ? "主" : undefined,
              onSelect: () => onSelectResume(file.name),
            })),
            {
              id: "export-cv",
              label: "导出简历 PDF",
              onSelect: () => onExportResume(activeResumeName ?? resumeFiles[0].name),
            },
          ]
        : [
            {
              id: "no-cv",
              label: "个人简历",
              icon: <IconDocument size={14} />,
              onSelect: () => onNotify("当前目录尚未配置 profile/cv.typ"),
            },
          ]),
    {
      id: "style",
      label: "风格与主题",
      icon: <IconPalette size={14} />,
      separatorBefore: true,
      onSelect: onOpenStyle,
    },
    {
      id: "theme",
      label: theme === "dark" ? "浅色主题" : "深色主题",
      icon: theme === "dark" ? <IconSun size={14} /> : <IconMoon size={14} />,
      onSelect: onToggleTheme,
    },
    {
      id: "focus",
      label: isFocused ? "退出专注模式" : "专注模式",
      icon: <IconSidebar size={14} />,
      separatorBefore: true,
      onSelect: onToggleFocus,
    },
    {
      id: "quick-open",
      label: "快速跳转",
      shortcut: "Ctrl P",
      icon: <IconSearch size={14} />,
      onSelect: onQuickOpen,
    },
    {
      id: "zen-md",
      label: "编辑 ZEN.md",
      separatorBefore: true,
      onSelect: () => onSelectKey("ZEN.md"),
    },
    {
      id: "showcase",
      label: "组件标本",
      icon: <IconGrid size={14} />,
      onSelect: onOpenShowcase,
    },
    {
      id: "switch-workspace",
      label: "切换工作区",
      icon: <IconFolder size={14} />,
      separatorBefore: true,
      onSelect: onCloseWorkspace,
    },
  ];

  return (
    <aside
      className="sidebar"
      style={{ width }}
      aria-label="目录"
      onContextMenu={openBlankMenu}
    >
      <div className="sidebar-top">
        <div className="sidebar-bar">
          <span className="sidebar-heading">目录</span>
          <div className="sidebar-tools hover-reveal-tools">
            <IconButton
              size="xs"
              title="新建文章"
              aria-label="新建文章"
              onClick={() => onNewArticle(null, "未归类")}
            >
              <IconPlus size={16} />
            </IconButton>
            <DropdownMenu
              align="end"
              items={[
                {
                  id: "filter",
                  label: showSearch ? "隐藏筛选" : "筛选目录",
                  icon: <IconSearch size={14} />,
                  onSelect: () => {
                    if (showSearch) setQuery("");
                    setShowSearch((v) => !v);
                  },
                },
                {
                  id: "new-series",
                  label: "新建系列",
                  icon: <IconFolderPlus size={14} />,
                  onSelect: onNewSeries,
                },
                {
                  id: "refresh",
                  label: "刷新目录",
                  icon: <IconRefresh size={14} />,
                  onSelect: onRefresh,
                },
              ]}
              trigger={({ open, toggle: toggleMenu }) => (
                <IconButton
                  size="xs"
                  active={open}
                  title="目录选项"
                  aria-label="目录选项"
                  onClick={toggleMenu}
                >
                  <IconMore size={16} />
                </IconButton>
              )}
            />
          </div>
        </div>

        {showSearch && (
          <SearchInput
            value={query}
            onValueChange={setQuery}
            placeholder="筛选标题或标签…"
            ariaLabel="筛选目录"
          />
        )}
      </div>

      <div className="sidebar-scroll">
        {filteredSeries.map((series) => {
          const isCollapsed = !normalizedQuery && Boolean(collapsed[series.id]);
          return (
            <div key={series.id} className="tree-section">
              <TreeRow
                variant="heading"
                indent={8}
                leading={
                  isCollapsed ? <IconChevronRight size={13} /> : <IconChevronDown size={13} />
                }
                label={series.title}
                onClick={() => toggle(series.id)}
                onContextMenu={(e) => openSeriesMenu(e, series, isCollapsed)}
              />

              {!isCollapsed && (
                <>
                  {series.articles.map((article) => renderArticleRow(article, "series", true))}
                  {series.groups.map((group) => {
                    const groupCollapsed = !normalizedQuery && Boolean(collapsed[group.id]);
                    return (
                      <div key={group.id}>
                        <TreeRow
                          variant="group"
                          indent={18}
                          leading={
                            groupCollapsed ? (
                              <IconChevronRight size={12} />
                            ) : (
                              <IconChevronDown size={12} />
                            )
                          }
                          label={group.title}
                          onClick={() => toggle(group.id)}
                          onContextMenu={(e) => openGroupMenu(e, series, group, groupCollapsed)}
                        />
                        {!groupCollapsed &&
                          group.articles.map((article) =>
                            renderArticleRow(article, "nested", true)
                          )}
                      </div>
                    );
                  })}
                </>
              )}
            </div>
          );
        })}

        {filteredUnassigned.length > 0 && (
          <div className="tree-section">
            <div className="tree-section-head">
              <span>未归类</span>
            </div>
            {filteredUnassigned.map((article) => renderArticleRow(article, "unassigned", false))}
          </div>
        )}
      </div>

      {/* Bottom-left Personal / Resume / Style / Settings Dock */}
      <div className="sidebar-dock" onContextMenu={(e) => e.stopPropagation()}>
        <DropdownMenu
          align="start"
          placement="top"
          items={dockMenuItems}
          trigger={({ open, toggle: toggleMenu }) => (
            <button
              type="button"
              className={`sidebar-dock-btn${activeResumeName || showStyle || open ? " is-active" : ""}`}
              onClick={toggleMenu}
              onContextMenu={openDockIdentityContextMenu}
              aria-label="个人简历、风格与设置"
            >
              <span className="sidebar-dock-left">
                <span className="sidebar-dock-avatar" aria-hidden="true">
                  {authorInitial(displayAuthor)}
                </span>
                <span className="sidebar-dock-name">{displayAuthor}</span>
              </span>
              <span className="sidebar-dock-cue" aria-hidden="true">
                {activeResumeName ? (
                  <span className="sidebar-dock-badge">{activeResumeName}</span>
                ) : (
                  <IconSettings size={17} />
                )}
              </span>
            </button>
          )}
        />
      </div>
    </aside>
  );
}
