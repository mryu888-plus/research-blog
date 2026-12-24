import { useCallback, useEffect, useMemo, useState } from "react";
import { createPortal } from "react-dom";
import { api } from "../api";
import type {
  ReferenceInput,
  SiteReferenceItem,
  ZoteroAnnotation,
  ZoteroCollection,
  ZoteroItem,
  ZoteroStatus,
} from "../types";
import {
  Button,
  ConfirmDialog,
  Dialog,
  DropdownMenu,
  EmptyState,
  Field,
  IconArrowLeft,
  IconButton,
  IconClose,
  IconExternal,
  IconMore,
  IconPlus,
  IconRefresh,
  IconSearch,
  Input,
  Inspector,
  InspectorItem,
  InspectorSection,
  MonoMeta,
  PaneHeader,
  ProgressLine,
  SearchInput,
  Select,
  UnderlineTabs,
  useContextMenu,
  type DropdownMenuItem,
  type SelectOption,
} from "../zen-ui";

interface ReferencesDrawerProps {
  open: boolean;
  hasActiveArticle: boolean;
  onClose: () => void;
  onInsertCitation: (citekey: string) => void;
  onOpenArticle: (key: string) => void;
  onCreatedNote: (key: string) => void;
  onNotify: (msg: string) => void;
}

const ITEM_TYPE_OPTIONS: SelectOption<string>[] = [
  { value: "article-journal", label: "期刊论文" },
  { value: "paper-conference", label: "会议论文" },
  { value: "book", label: "书籍" },
  { value: "chapter", label: "章节" },
  { value: "thesis", label: "学位论文" },
  { value: "report", label: "技术报告" },
  { value: "webpage", label: "网页" },
  { value: "article", label: "预印本 / 其他" },
];

const EMPTY_REF_INPUT: ReferenceInput = {
  citekey: "",
  title: "",
  authors: "",
  year: "",
  containerTitle: "",
  doi: "",
  url: "",
  itemType: "article-journal",
  publisher: "",
  volume: "",
  issue: "",
  page: "",
};

export function ReferencesDrawer({
  open,
  hasActiveArticle,
  onClose,
  onInsertCitation,
  onOpenArticle,
  onCreatedNote,
  onNotify,
}: ReferencesDrawerProps) {
  const ctx = useContextMenu();
  const [source, setSource] = useState<"site" | "zotero">("site");
  const [showSearch, setShowSearch] = useState(false);
  const [query, setQuery] = useState("");
  const [siteFilter, setSiteFilter] = useState<"all" | "cited" | "uncited">("all");

  // Site references state
  const [siteItems, setSiteItems] = useState<SiteReferenceItem[]>([]);
  const [loadingSite, setLoadingSite] = useState(false);
  const [openCitekey, setOpenCitekey] = useState<string | null>(null);

  // Zotero state
  const [zoteroStatus, setZoteroStatus] = useState<ZoteroStatus | null>(null);
  const [zoteroCollections, setZoteroCollections] = useState<ZoteroCollection[]>([]);
  const [zoteroItems, setZoteroItems] = useState<ZoteroItem[]>([]);
  const [selectedCollection, setSelectedCollection] = useState<string>("");
  const [openZoteroKey, setOpenZoteroKey] = useState<string | null>(null);
  const [loadingZotero, setLoadingZotero] = useState(false);
  const [zoteroError, setZoteroError] = useState<string | null>(null);
  const [annotations, setAnnotations] = useState<ZoteroAnnotation[]>([]);
  const [loadingAnnotations, setLoadingAnnotations] = useState(false);

  // Dialogs
  const [busyAction, setBusyAction] = useState(false);
  const [editDialogOpen, setEditDialogOpen] = useState(false);
  const [editingExisting, setEditingExisting] = useState(false);
  const [form, setForm] = useState<ReferenceInput>(EMPTY_REF_INPUT);
  const [formError, setFormError] = useState<string | null>(null);
  const [confirmDeleteKey, setConfirmDeleteKey] = useState<string | null>(null);

  const loadSiteRefs = useCallback(async () => {
    setLoadingSite(true);
    try {
      const list = await api.listSiteReferences();
      setSiteItems(list);
      setOpenCitekey((prev) => (prev && list.some((i) => i.citekey === prev) ? prev : null));
    } catch (e) {
      onNotify(`读取书目失败：${String(e)}`);
    } finally {
      setLoadingSite(false);
    }
  }, [onNotify]);

  const loadZotero = useCallback(async () => {
    setLoadingZotero(true);
    setZoteroError(null);
    try {
      const status = await api.zoteroStatus(23119);
      setZoteroStatus(status);
      if (!status.running || !status.apiEnabled) {
        setZoteroCollections([]);
        setZoteroItems([]);
        return;
      }
      const payload = await api.zoteroFetchLibrary({ port: status.port });
      setZoteroCollections(payload.collections);
      setZoteroItems(payload.items);
      setOpenZoteroKey((prev) =>
        prev && payload.items.some((i) => i.key === prev) ? prev : null
      );
    } catch (e) {
      setZoteroError(String(e));
    } finally {
      setLoadingZotero(false);
    }
  }, []);

  useEffect(() => {
    if (open) {
      void loadSiteRefs();
    }
  }, [open, loadSiteRefs]);

  useEffect(() => {
    if (open && source === "zotero" && !zoteroStatus && !loadingZotero) {
      void loadZotero();
    }
  }, [open, source, zoteroStatus, loadingZotero, loadZotero]);

  useEffect(() => {
    if (!open || source !== "zotero" || !openZoteroKey || !zoteroStatus?.apiEnabled) {
      setAnnotations([]);
      return;
    }
    let cancelled = false;
    setLoadingAnnotations(true);
    void api
      .zoteroFetchAnnotations({ port: zoteroStatus.port, itemKey: openZoteroKey })
      .then((list) => {
        if (!cancelled) setAnnotations(list);
      })
      .catch(() => {
        if (!cancelled) setAnnotations([]);
      })
      .finally(() => {
        if (!cancelled) setLoadingAnnotations(false);
      });
    return () => {
      cancelled = true;
    };
  }, [open, source, openZoteroKey, zoteroStatus]);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && !editDialogOpen && confirmDeleteKey === null) {
        e.preventDefault();
        if (openCitekey || openZoteroKey) {
          setOpenCitekey(null);
          setOpenZoteroKey(null);
        } else {
          onClose();
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, editDialogOpen, confirmDeleteKey, openCitekey, openZoteroKey, onClose]);

  const normalizedQuery = query.trim().toLowerCase();

  const filteredSiteItems = useMemo(() => {
    return siteItems.filter((item) => {
      if (siteFilter === "cited" && item.citedBy.length === 0) return false;
      if (siteFilter === "uncited" && item.citedBy.length > 0) return false;
      if (!normalizedQuery) return true;
      return (
        item.citekey.toLowerCase().includes(normalizedQuery) ||
        item.title.toLowerCase().includes(normalizedQuery) ||
        item.authors.toLowerCase().includes(normalizedQuery) ||
        item.year.toLowerCase().includes(normalizedQuery) ||
        item.containerTitle.toLowerCase().includes(normalizedQuery)
      );
    });
  }, [siteItems, siteFilter, normalizedQuery]);

  const filteredZoteroItems = useMemo(() => {
    return zoteroItems.filter((item) => {
      if (selectedCollection && !item.collections.includes(selectedCollection)) return false;
      if (!normalizedQuery) return true;
      return (
        item.citekey.toLowerCase().includes(normalizedQuery) ||
        item.title.toLowerCase().includes(normalizedQuery) ||
        item.authors.toLowerCase().includes(normalizedQuery) ||
        item.year.toLowerCase().includes(normalizedQuery) ||
        item.containerTitle.toLowerCase().includes(normalizedQuery) ||
        item.tags.some((t) => t.toLowerCase().includes(normalizedQuery))
      );
    });
  }, [zoteroItems, selectedCollection, normalizedQuery]);

  const collectionOptions: SelectOption<string>[] = useMemo(
    () => [
      { value: "", label: "全部分类" },
      ...zoteroCollections.map((c) => ({ value: c.key, label: c.name })),
    ],
    [zoteroCollections]
  );

  const activeSiteItem = useMemo(
    () => siteItems.find((i) => i.citekey === openCitekey) ?? null,
    [siteItems, openCitekey]
  );

  const activeZoteroItem = useMemo(
    () => zoteroItems.find((i) => i.key === openZoteroKey) ?? null,
    [zoteroItems, openZoteroKey]
  );

  if (!open) return null;

  const openAddDialog = () => {
    setForm(EMPTY_REF_INPUT);
    setEditingExisting(false);
    setFormError(null);
    setEditDialogOpen(true);
  };

  const openEditDialog = (item: SiteReferenceItem) => {
    setForm({
      citekey: item.citekey,
      title: item.title,
      authors: item.authors,
      year: item.year,
      containerTitle: item.containerTitle,
      doi: item.doi,
      url: item.url,
      itemType: item.itemType || "article-journal",
      publisher: item.publisher,
      volume: item.volume,
      issue: item.issue,
      page: item.page,
    });
    setEditingExisting(true);
    setFormError(null);
    setEditDialogOpen(true);
  };

  const handleSaveRefForm = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setBusyAction(true);
    setFormError(null);
    try {
      const savedKey = await api.upsertSiteReference(form);
      await loadSiteRefs();
      setOpenCitekey(savedKey);
      setEditDialogOpen(false);
      onNotify(`已保存 @${savedKey}`);
    } catch (e) {
      setFormError(String(e));
    } finally {
      setBusyAction(false);
    }
  };

  const handleDeleteSiteRef = async (citekey: string) => {
    setConfirmDeleteKey(null);
    try {
      const removed = await api.deleteSiteReference(citekey);
      if (removed) {
        setOpenCitekey(null);
        await loadSiteRefs();
        onNotify(`已删除 @${citekey}`);
      }
    } catch (e) {
      onNotify(`删除失败：${String(e)}`);
    }
  };

  const handleExportZoteroItem = async (item: ZoteroItem) => {
    setBusyAction(true);
    try {
      const savedKey = await api.zoteroExportItem(item);
      setZoteroItems((prev) =>
        prev.map((it) => (it.key === item.key ? { ...it, exported: true } : it))
      );
      await loadSiteRefs();
      onNotify(`已同步 @${savedKey}`);
    } catch (e) {
      onNotify(`同步失败：${String(e)}`);
    } finally {
      setBusyAction(false);
    }
  };

  const handleCreateReadingNote = async (item: ZoteroItem) => {
    setBusyAction(true);
    try {
      const createdKey = await api.zoteroCreateReadingNote({
        item,
        annotations,
        targetId: null,
      });
      setZoteroItems((prev) =>
        prev.map((it) => (it.key === item.key ? { ...it, exported: true } : it))
      );
      await loadSiteRefs();
      onClose();
      onCreatedNote(createdKey);
    } catch (e) {
      onNotify(`生成笔记失败：${String(e)}`);
    } finally {
      setBusyAction(false);
    }
  };

  const handleInsertCitekey = async (citekey: string, exportIfZotero?: ZoteroItem) => {
    if (exportIfZotero && !exportIfZotero.exported) {
      try {
        await api.zoteroExportItem(exportIfZotero);
        setZoteroItems((prev) =>
          prev.map((it) => (it.key === exportIfZotero.key ? { ...it, exported: true } : it))
        );
        await loadSiteRefs();
      } catch (e) {
        onNotify(`同步失败：${String(e)}`);
        return;
      }
    }
    onClose();
    onInsertCitation(citekey);
  };

  const renderMetadataRows = (item: {
    authors: string;
    year: string;
    containerTitle: string;
    publisher: string;
    volume: string;
    issue: string;
    page: string;
    doi: string;
    url: string;
  }) => {
    const volParts = [
      item.volume ? `Vol. ${item.volume}` : "",
      item.issue ? `No. ${item.issue}` : "",
      item.page ? `pp. ${item.page}` : "",
    ]
      .filter(Boolean)
      .join(", ");

    const rows: Array<{ label: string; value: string; link?: string }> = [
      { label: "作者", value: item.authors },
      { label: "年份", value: item.year },
      { label: "出处", value: item.containerTitle },
      { label: "卷期", value: volParts },
      { label: "出版", value: item.publisher },
      {
        label: "DOI",
        value: item.doi,
        link: item.doi ? `https://doi.org/${item.doi}` : undefined,
      },
      {
        label: "链接",
        value: item.url,
        link: /^https?:\/\//i.test(item.url) ? item.url : undefined,
      },
    ].filter((r) => r.value);

    if (!rows.length) return null;

    return (
      <div className="studio-kv-list">
        {rows.map((r) => (
          <div key={r.label} className="studio-kv-row">
            <MonoMeta>{r.label}</MonoMeta>
            {r.link ? (
              <button
                type="button"
                className="studio-inline-link"
                onClick={() => void api.openExternalUrl(r.link!)}
                title={r.link}
              >
                <span>{r.value}</span>
                <IconExternal size={12} />
              </button>
            ) : (
              <span className="studio-kv-value">{r.value}</span>
            )}
          </div>
        ))}
      </div>
    );
  };

  const listMenuItems: DropdownMenuItem[] = [
    ...(source === "site"
      ? [
          {
            id: "filter-all",
            label: `全部书目${siteFilter === "all" ? " ✓" : ""}`,
            onSelect: () => setSiteFilter("all"),
          },
          {
            id: "filter-cited",
            label: `已被引用${siteFilter === "cited" ? " ✓" : ""}`,
            onSelect: () => setSiteFilter("cited"),
          },
          {
            id: "filter-uncited",
            label: `未被引用${siteFilter === "uncited" ? " ✓" : ""}`,
            onSelect: () => setSiteFilter("uncited"),
          },
        ]
      : []),
    {
      id: "refresh",
      label: source === "site" ? "刷新书目" : "重新连接 Zotero",
      icon: <IconRefresh size={13} />,
      separatorBefore: source === "site",
      onSelect: () => (source === "site" ? void loadSiteRefs() : void loadZotero()),
    },
  ];

  const showingDetail =
    (source === "site" && activeSiteItem !== null) ||
    (source === "zotero" && activeZoteroItem !== null);

  return createPortal(
    <div
      className="refs-drawer-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label="文献库"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <aside className="refs-drawer">
        {showingDetail ? (
          <>
            <PaneHeader
              left={
                <Button
                  variant="subtle"
                  size="xs"
                  onClick={() => {
                    setOpenCitekey(null);
                    setOpenZoteroKey(null);
                  }}
                >
                  <IconArrowLeft size={13} />
                  返回
                </Button>
              }
              right={
                <>
                  {source === "site" && activeSiteItem && (
                    <>
                      <Button
                        variant="ink"
                        size="xs"
                        onClick={() => void handleInsertCitekey(activeSiteItem.citekey)}
                      >
                        {hasActiveArticle ? "插入" : "复制"}
                      </Button>
                      <DropdownMenu
                        align="end"
                        items={[
                          {
                            id: "edit",
                            label: "编辑书目",
                            onSelect: () => openEditDialog(activeSiteItem),
                          },
                          {
                            id: "delete",
                            label: "删除书目",
                            danger: true,
                            separatorBefore: true,
                            onSelect: () => setConfirmDeleteKey(activeSiteItem.citekey),
                          },
                        ]}
                        trigger={({ open: menuOpen, toggle }) => (
                          <IconButton
                            size="xs"
                            active={menuOpen}
                            onClick={toggle}
                            aria-label="更多操作"
                          >
                            <IconMore size={14} />
                          </IconButton>
                        )}
                      />
                    </>
                  )}
                  {source === "zotero" && activeZoteroItem && (
                    <>
                      <Button
                        variant="ink"
                        size="xs"
                        disabled={busyAction}
                        onClick={() =>
                          void handleInsertCitekey(activeZoteroItem.citekey, activeZoteroItem)
                        }
                      >
                        {hasActiveArticle ? "插入" : "复制"}
                      </Button>
                      <DropdownMenu
                        align="end"
                        items={[
                          {
                            id: "sync",
                            label: activeZoteroItem.exported ? "更新到书目库" : "同步到书目库",
                            disabled: busyAction,
                            onSelect: () => void handleExportZoteroItem(activeZoteroItem),
                          },
                          {
                            id: "note",
                            label: "生成阅读笔记",
                            disabled: busyAction,
                            onSelect: () => void handleCreateReadingNote(activeZoteroItem),
                          },
                        ]}
                        trigger={({ open: menuOpen, toggle }) => (
                          <IconButton
                            size="xs"
                            active={menuOpen}
                            onClick={toggle}
                            aria-label="更多操作"
                          >
                            <IconMore size={14} />
                          </IconButton>
                        )}
                      />
                    </>
                  )}
                  <IconButton size="xs" onClick={onClose} aria-label="关闭">
                    <IconClose size={14} />
                  </IconButton>
                </>
              }
            />

            <Inspector>
              {source === "site" && activeSiteItem && (
                <>
                  <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                    <MonoMeta tone="accent">@{activeSiteItem.citekey}</MonoMeta>
                    <h3 className="refs-detail-title">{activeSiteItem.title}</h3>
                  </div>
                  {renderMetadataRows(activeSiteItem)}
                  {activeSiteItem.citedBy.length > 0 && (
                    <InspectorSection title="引用文章" count={activeSiteItem.citedBy.length}>
                      {activeSiteItem.citedBy.map((refItem) => (
                        <InspectorItem
                          key={refItem.articleKey}
                          title={refItem.articleTitle}
                          meta={refItem.lines.map((l) => `L${l}`).join(", ")}
                          onClick={() => {
                            onClose();
                            onOpenArticle(refItem.articleKey);
                          }}
                        />
                      ))}
                    </InspectorSection>
                  )}
                </>
              )}

              {source === "zotero" && activeZoteroItem && (
                <>
                  <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                    <MonoMeta tone="accent">@{activeZoteroItem.citekey}</MonoMeta>
                    <h3 className="refs-detail-title">{activeZoteroItem.title}</h3>
                  </div>
                  {renderMetadataRows(activeZoteroItem)}
                  {activeZoteroItem.abstractNote && (
                    <InspectorSection title="摘要">
                      <p className="refs-abstract">{activeZoteroItem.abstractNote}</p>
                    </InspectorSection>
                  )}
                  {(loadingAnnotations || annotations.length > 0) && (
                    <InspectorSection title="PDF 批注" count={annotations.length || undefined}>
                      {loadingAnnotations ? (
                        <ProgressLine label="读取批注" />
                      ) : (
                        <div className="refs-annotations">
                          {annotations.map((ann) => (
                            <div
                              key={ann.key}
                              className="refs-annotation-card"
                              onContextMenu={(e) => {
                                const payload = [
                                  ann.text ? `> ${ann.text}` : "",
                                  ann.comment,
                                ]
                                  .filter(Boolean)
                                  .join("\n\n");
                                if (!payload) return;
                                ctx.open(e, [
                                  {
                                    id: "copy-ann",
                                    label: "复制批注",
                                    onSelect: () => {
                                      void navigator.clipboard?.writeText(payload).catch(() => {});
                                      onNotify("已复制批注");
                                    },
                                  },
                                ]);
                              }}
                            >
                              {ann.text && (
                                <blockquote className="refs-annotation-quote">
                                  {ann.text}
                                </blockquote>
                              )}
                              {ann.comment && (
                                <p className="refs-annotation-comment">{ann.comment}</p>
                              )}
                              {ann.pageLabel && <MonoMeta>p. {ann.pageLabel}</MonoMeta>}
                            </div>
                          ))}
                        </div>
                      )}
                    </InspectorSection>
                  )}
                </>
              )}
            </Inspector>
          </>
        ) : (
          <>
            <PaneHeader
              left={
                <UnderlineTabs
                  ariaLabel="文献来源"
                  value={source}
                  onChange={(next) => {
                    setSource(next);
                    setOpenCitekey(null);
                    setOpenZoteroKey(null);
                  }}
                  items={[
                    { id: "site", label: "站内书目", count: siteItems.length || undefined },
                    { id: "zotero", label: "Zotero" },
                  ]}
                />
              }
              right={
                <>
                  <IconButton
                    size="sm"
                    active={showSearch}
                    title="筛选"
                    aria-label="筛选"
                    onClick={() => {
                      if (showSearch) {
                        setQuery("");
                        setSelectedCollection("");
                      }
                      setShowSearch((v) => !v);
                    }}
                  >
                    <IconSearch size={15} />
                  </IconButton>
                  {source === "site" && (
                    <IconButton
                      size="sm"
                      title="新增书目"
                      aria-label="新增书目"
                      onClick={openAddDialog}
                    >
                      <IconPlus size={16} />
                    </IconButton>
                  )}
                  <DropdownMenu
                    align="end"
                    items={listMenuItems}
                    trigger={({ open: menuOpen, toggle }) => (
                      <IconButton size="sm" active={menuOpen} onClick={toggle} aria-label="更多">
                        <IconMore size={16} />
                      </IconButton>
                    )}
                  />
                  <IconButton size="sm" onClick={onClose} aria-label="关闭">
                    <IconClose size={16} />
                  </IconButton>
                </>
              }
            />

            {showSearch && (
              <div className="refs-filter-bar">
                <SearchInput
                  value={query}
                  onValueChange={setQuery}
                  placeholder="筛选标题、作者或 citekey…"
                  ariaLabel="筛选文献"
                />
                {source === "zotero" && zoteroCollections.length > 0 && (
                  <Select
                    size="sm"
                    value={selectedCollection}
                    options={collectionOptions}
                    onChange={setSelectedCollection}
                    ariaLabel="Zotero 分类"
                  />
                )}
              </div>
            )}

            {(loadingSite || loadingZotero) && <ProgressLine width="100%" label="读取文献" />}
            {source === "zotero" && zoteroError && (
              <div className="preview-error-box">{zoteroError}</div>
            )}

            <div className="refs-list-scroll">
              {source === "site" ? (
                filteredSiteItems.length === 0 ? (
                  <EmptyState
                    fill
                    description={siteItems.length === 0 ? "暂无书目" : "没有匹配的条目"}
                    action={
                      siteItems.length === 0 ? (
                        <Button variant="ink" size="sm" onClick={openAddDialog}>
                          新增书目
                        </Button>
                      ) : undefined
                    }
                  />
                ) : (
                  filteredSiteItems.map((item) => {
                    const extLink = item.doi
                      ? `https://doi.org/${item.doi}`
                      : /^https?:\/\//i.test(item.url)
                        ? item.url
                        : null;
                    return (
                      <div
                        key={item.citekey}
                        className="refs-compact-row"
                        role="button"
                        tabIndex={0}
                        onClick={() => setOpenCitekey(item.citekey)}
                        onContextMenu={(e) =>
                          ctx.open(e, [
                            {
                              id: "insert",
                              label: hasActiveArticle ? "插入引用" : "复制引用",
                              onSelect: () => void handleInsertCitekey(item.citekey),
                            },
                            {
                              id: "detail",
                              label: "查看详情",
                              onSelect: () => setOpenCitekey(item.citekey),
                            },
                            {
                              id: "edit",
                              label: "编辑书目",
                              separatorBefore: true,
                              onSelect: () => openEditDialog(item),
                            },
                            {
                              id: "copy-key",
                              label: "复制 Citekey",
                              onSelect: () => {
                                void navigator.clipboard?.writeText(item.citekey).catch(() => {});
                                onNotify(`已复制 ${item.citekey}`);
                              },
                            },
                            ...(extLink
                              ? [
                                  {
                                    id: "ext",
                                    label: "打开外部链接",
                                    icon: <IconExternal size={13} />,
                                    onSelect: () => void api.openExternalUrl(extLink),
                                  },
                                ]
                              : []),
                            {
                              id: "delete",
                              label: "删除书目",
                              danger: true,
                              separatorBefore: true,
                              onSelect: () => setConfirmDeleteKey(item.citekey),
                            },
                          ])
                        }
                        onKeyDown={(e) => {
                          if (e.key === "Enter" || e.key === " ") {
                            e.preventDefault();
                            setOpenCitekey(item.citekey);
                          }
                        }}
                      >
                        <div className="refs-row-top">
                          <span className="refs-row-title">{item.title}</span>
                          <span
                            className="refs-row-quick-insert"
                            onClick={(e) => {
                              e.stopPropagation();
                              void handleInsertCitekey(item.citekey);
                            }}
                          >
                            <Button variant="subtle" size="xs">
                              {hasActiveArticle ? "插入" : "复制"}
                            </Button>
                          </span>
                        </div>
                        <div className="refs-row-meta">
                          <MonoMeta tone="secondary">@{item.citekey}</MonoMeta>
                          {item.authors && <span>{item.authors}</span>}
                          {item.year && <MonoMeta>{item.year}</MonoMeta>}
                          {item.citedBy.length > 0 && <MonoMeta>{item.citedBy.length} 引用</MonoMeta>}
                        </div>
                      </div>
                    );
                  })
                )
              ) : !zoteroStatus?.apiEnabled ? (
                <EmptyState
                  fill
                  title={zoteroStatus?.running ? "Zotero 本地 API 未开启" : "未连接到 Zotero"}
                  description={
                    zoteroStatus?.message ?? "在 Zotero 设置 → 高级开启本地通信后重试。"
                  }
                  action={
                    <Button variant="ink" size="sm" onClick={() => void loadZotero()}>
                      重新连接
                    </Button>
                  }
                />
              ) : filteredZoteroItems.length === 0 ? (
                <EmptyState fill description="没有匹配的文献" />
              ) : (
                filteredZoteroItems.map((item) => {
                  const extLink = item.doi
                    ? `https://doi.org/${item.doi}`
                    : /^https?:\/\//i.test(item.url)
                      ? item.url
                      : null;
                  return (
                    <div
                      key={item.key}
                      className="refs-compact-row"
                      role="button"
                      tabIndex={0}
                      onClick={() => setOpenZoteroKey(item.key)}
                      onContextMenu={(e) =>
                        ctx.open(e, [
                          {
                            id: "insert",
                            label: hasActiveArticle ? "插入引用" : "复制引用",
                            disabled: busyAction,
                            onSelect: () => void handleInsertCitekey(item.citekey, item),
                          },
                          {
                            id: "detail",
                            label: "查看详情",
                            onSelect: () => setOpenZoteroKey(item.key),
                          },
                          {
                            id: "sync",
                            label: item.exported ? "更新到书目库" : "同步到书目库",
                            disabled: busyAction,
                            separatorBefore: true,
                            onSelect: () => void handleExportZoteroItem(item),
                          },
                          {
                            id: "note",
                            label: "生成阅读笔记",
                            disabled: busyAction,
                            onSelect: () => void handleCreateReadingNote(item),
                          },
                          ...(extLink
                            ? [
                                {
                                  id: "ext",
                                  label: "打开外部链接",
                                  icon: <IconExternal size={13} />,
                                  separatorBefore: true,
                                  onSelect: () => void api.openExternalUrl(extLink),
                                },
                              ]
                            : []),
                        ])
                      }
                      onKeyDown={(e) => {
                        if (e.key === "Enter" || e.key === " ") {
                          e.preventDefault();
                          setOpenZoteroKey(item.key);
                        }
                      }}
                    >
                      <div className="refs-row-top">
                        <span className="refs-row-title">{item.title}</span>
                        <span
                          className="refs-row-quick-insert"
                          onClick={(e) => {
                            e.stopPropagation();
                            void handleInsertCitekey(item.citekey, item);
                          }}
                        >
                          <Button variant="subtle" size="xs">
                            {hasActiveArticle ? "插入" : "复制"}
                          </Button>
                        </span>
                      </div>
                      <div className="refs-row-meta">
                        <MonoMeta tone="secondary">@{item.citekey}</MonoMeta>
                        {item.authors && <span>{item.authors}</span>}
                        {item.year && <MonoMeta>{item.year}</MonoMeta>}
                        {item.exported && <MonoMeta tone="ok">已同步</MonoMeta>}
                      </div>
                    </div>
                  );
                })
              )}
            </div>
          </>
        )}
      </aside>

      {/* Add / Edit Site Reference Dialog */}
      <Dialog
        open={editDialogOpen}
        onClose={() => !busyAction && setEditDialogOpen(false)}
        title={editingExisting ? `编辑 @${form.citekey}` : "新增书目"}
        size="lg"
        asForm
        onSubmit={handleSaveRefForm}
        footer={
          <>
            <Button variant="ghost" onClick={() => setEditDialogOpen(false)} disabled={busyAction}>
              取消
            </Button>
            <Button type="submit" variant="ink" disabled={busyAction}>
              {busyAction ? "保存中…" : "保存"}
            </Button>
          </>
        }
      >
        <div className="studio-form-grid">
          <Field label="引用键" hint="citekey" htmlFor="ref-citekey">
            <Input
              id="ref-citekey"
              mono
              value={form.citekey}
              disabled={editingExisting}
              onChange={(e) => setForm((f) => ({ ...f, citekey: e.target.value }))}
              placeholder="vaswani2017attention"
              required
            />
          </Field>
          <Field label="年份" htmlFor="ref-year">
            <Input
              id="ref-year"
              mono
              value={form.year}
              onChange={(e) => setForm((f) => ({ ...f, year: e.target.value }))}
              placeholder="2017"
            />
          </Field>
        </div>

        <Field label="标题" htmlFor="ref-title">
          <Input
            id="ref-title"
            value={form.title}
            onChange={(e) => setForm((f) => ({ ...f, title: e.target.value }))}
            required
          />
        </Field>

        <Field label="作者" htmlFor="ref-authors" hint="分号分隔">
          <Input
            id="ref-authors"
            value={form.authors}
            onChange={(e) => setForm((f) => ({ ...f, authors: e.target.value }))}
          />
        </Field>

        <div className="studio-form-grid">
          <Field label="类型" htmlFor="ref-type">
            <Select
              id="ref-type"
              value={form.itemType}
              options={ITEM_TYPE_OPTIONS}
              onChange={(val) => setForm((f) => ({ ...f, itemType: val }))}
            />
          </Field>
          <Field label="出处" htmlFor="ref-container">
            <Input
              id="ref-container"
              value={form.containerTitle}
              onChange={(e) => setForm((f) => ({ ...f, containerTitle: e.target.value }))}
            />
          </Field>
        </div>

        <details className="studio-collapse">
          <summary>更多信息</summary>
          <div className="studio-collapse-body">
            <div className="studio-form-grid studio-form-grid--3">
              <Field label="卷" htmlFor="ref-vol">
                <Input
                  id="ref-vol"
                  mono
                  value={form.volume}
                  onChange={(e) => setForm((f) => ({ ...f, volume: e.target.value }))}
                />
              </Field>
              <Field label="期" htmlFor="ref-issue">
                <Input
                  id="ref-issue"
                  mono
                  value={form.issue}
                  onChange={(e) => setForm((f) => ({ ...f, issue: e.target.value }))}
                />
              </Field>
              <Field label="页码" htmlFor="ref-page">
                <Input
                  id="ref-page"
                  mono
                  value={form.page}
                  onChange={(e) => setForm((f) => ({ ...f, page: e.target.value }))}
                />
              </Field>
            </div>
            <div className="studio-form-grid">
              <Field label="DOI" htmlFor="ref-doi">
                <Input
                  id="ref-doi"
                  mono
                  value={form.doi}
                  onChange={(e) => setForm((f) => ({ ...f, doi: e.target.value }))}
                />
              </Field>
              <Field label="URL" htmlFor="ref-url">
                <Input
                  id="ref-url"
                  mono
                  value={form.url}
                  onChange={(e) => setForm((f) => ({ ...f, url: e.target.value }))}
                />
              </Field>
            </div>
            <Field label="出版社" htmlFor="ref-publisher">
              <Input
                id="ref-publisher"
                value={form.publisher}
                onChange={(e) => setForm((f) => ({ ...f, publisher: e.target.value }))}
              />
            </Field>
          </div>
        </details>

        {formError && (
          <div className="zen-field-error" role="alert">
            {formError}
          </div>
        )}
      </Dialog>

      <ConfirmDialog
        open={confirmDeleteKey !== null}
        title={`删除书目 @${confirmDeleteKey ?? ""}？`}
        description="将从 site/data/references.json 移除该条目。"
        confirmLabel="删除"
        danger
        onCancel={() => setConfirmDeleteKey(null)}
        onConfirm={() => confirmDeleteKey && void handleDeleteSiteRef(confirmDeleteKey)}
      />
    </div>,
    document.body
  );
}
