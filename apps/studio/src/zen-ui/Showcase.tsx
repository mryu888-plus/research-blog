import { useState } from "react";
import {
  AppBar,
  AppBarDivider,
  Badge,
  Banner,
  BrandMark,
  Button,
  CommandPalette,
  ConfirmDialog,
  Dialog,
  DropdownMenu,
  EditorialList,
  EditorialRow,
  EmptyState,
  Eyebrow,
  Field,
  IconArrowDown,
  IconArrowLeft,
  IconArrowUp,
  IconBook,
  IconChevronDown,
  IconDocument,
  IconExternal,
  IconFolderPlus,
  IconHash,
  IconMoon,
  IconMore,
  IconMove,
  IconPalette,
  IconPlus,
  IconRefresh,
  IconSave,
  IconSearch,
  IconSidebar,
  IconSpark,
  IconSplit,
  IconSun,
  IconButton,
  Input,
  InspectorItem,
  InspectorSection,
  Kbd,
  LinkArrow,
  MonoMeta,
  PaneHeader,
  ProgressLine,
  SearchInput,
  SectionHeading,
  SegmentedControl,
  Select,
  StatusBar,
  StatusBarButton,
  StatusDot,
  Switch,
  Textarea,
  Toast,
  TreeRow,
  UnderlineTabs,
  ZEN_ICON_CATALOG,
} from "./index";

export interface ZenShowcaseProps {
  theme: "dark" | "light";
  onToggleTheme: () => void;
  onBack?: () => void;
}

const SURFACE_SWATCHES = [
  { name: "主纸面", token: "--surface-0" },
  { name: "退后侧栏", token: "--editor-panel" },
  { name: "抬起浮层", token: "--surface-1" },
  { name: "控件表面", token: "--surface-2" },
  { name: "细线分隔", token: "--surface-3" },
  { name: "强化边界", token: "--surface-4" },
  { name: "主要文字", token: "--text-primary" },
  { name: "次要文字", token: "--text-secondary" },
  { name: "辅助文字", token: "--text-muted" },
  { name: "陶土强调", token: "--accent" },
  { name: "错误语义", token: "--editor-error" },
  { name: "警告语义", token: "--editor-warning" },
  { name: "成功语义", token: "--editor-success" },
  { name: "信息语义", token: "--editor-info" },
];

export function ZenShowcase({ theme, onToggleTheme, onBack }: ZenShowcaseProps) {
  const [workspaceMode, setWorkspaceMode] = useState<"blog" | "refs" | "resume" | "style">("blog");
  const [searchText, setSearchText] = useState("");
  const [selectedSeries, setSelectedSeries] = useState("notes");
  const [autoPreview, setAutoPreview] = useState(true);
  const [paneTab, setPaneTab] = useState<"preview" | "inspector" | "ai">("preview");
  const [selectedTree, setSelectedTree] = useState("demo-a");
  const [showLineNo, setShowLineNo] = useState(false);

  const [dialogOpen, setDialogOpen] = useState(false);
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [toastMsg, setToastMsg] = useState<string | null>(null);

  const triggerToast = (msg: string) => {
    setToastMsg(msg);
    window.setTimeout(() => setToastMsg((curr) => (curr === msg ? null : curr)), 2200);
  };

  return (
    <div className="zen-showcase">
      <AppBar
        left={
          <>
            {onBack && (
              <>
                <Button variant="subtle" size="sm" onClick={onBack}>
                  <IconArrowLeft size={14} />
                  <span>返回</span>
                </Button>
                <AppBarDivider />
              </>
            )}
            <BrandMark name="ZEN UI" />
            <MonoMeta>SPECIMEN</MonoMeta>
          </>
        }
        center={
          <UnderlineTabs
            ariaLabel="工作台视图演示"
            value={workspaceMode}
            onChange={setWorkspaceMode}
            items={[
              { id: "blog", label: "写作" },
              { id: "refs", label: "文献" },
              { id: "resume", label: "简历" },
              { id: "style", label: "风格" },
            ]}
          />
        }
        right={
          <>
            <button
              type="button"
              className="zen-search-trigger"
              onClick={() => setPaletteOpen(true)}
            >
              <IconSearch size={13} />
              <Kbd>Ctrl P</Kbd>
            </button>
            <AppBarDivider />
            <IconButton
              onClick={onToggleTheme}
              title={theme === "dark" ? "切换到 Paper 暖纸白" : "切换到 Graphite 石墨黑"}
              aria-label="切换明暗主题"
            >
              {theme === "dark" ? <IconSun size={16} /> : <IconMoon size={16} />}
            </IconButton>
          </>
        }
      />

      <main className="zen-showcase-scroll">
        <div className="zen-showcase-inner">
          <section className="zen-showcase-hero">
            <Eyebrow mark="00 /">ZEN DESIGN SYSTEM · WORKBENCH SPECIMEN</Eyebrow>
            <h1>纸墨与细线的应用组件语言</h1>
            <p>
              所有颜色、字体、圆角与过渡均由根目录 <code>ZEN.md</code> 经{" "}
              <code>blogctl zen</code> 同步生成。黑白灰建立结构，主操作采用黑白反转墨块，陶土红严格用于选中线、焦点与关键状态。当前为{" "}
              <strong>{theme === "light" ? "Paper 暖纸白" : "Graphite 石墨黑"}</strong>{" "}
              主题，页面内示例文本均为演示数据。
            </p>
          </section>

          {/* 01 / Colors & Surfaces */}
          <section className="zen-showcase-section">
            <SectionHeading
              mark="01 /"
              title="色彩与表面阶梯"
              meta="ZEN.md → tokens.generated.css"
            />
            <div className="zen-swatch-grid">
              {SURFACE_SWATCHES.map((s) => (
                <div key={s.token} className="zen-swatch">
                  <div className="zen-swatch-chip" style={{ background: `var(${s.token})` }} />
                  <div className="zen-swatch-name">{s.name}</div>
                  <div className="zen-swatch-token">{s.token}</div>
                </div>
              ))}
            </div>
          </section>

          {/* 02 / Typography & Metadata */}
          <section className="zen-showcase-section">
            <SectionHeading mark="02 /" title="排版、等宽元数据与标记" meta="Sans / Mono / Math" />
            <div className="zen-showcase-grid-2">
              <div className="zen-specimen-box">
                <div className="zen-specimen-pad">
                  <Eyebrow mark="#">TYPOGRAPHY</Eyebrow>
                  <div style={{ fontSize: 22, fontWeight: 550, letterSpacing: "-0.03em" }}>
                    我们应当知道，我们必将知道。
                  </div>
                  <div style={{ fontSize: 15, lineHeight: 1.9, color: "var(--text-secondary)" }}>
                    长文正文保持 15.5px / 1.9 行高与克制字距，标题靠字重与留白区分层级，不加装饰边框。
                  </div>
                  <div
                    style={{
                      fontFamily: '"Cambria Math", "STIX Two Math", var(--font-serif)',
                      fontSize: 24,
                      color: "var(--text-secondary)",
                    }}
                  >
                    Γ ⊨ φ <span style={{ color: "var(--accent)" }}>⟺</span> Γ ⊢ φ
                  </div>
                </div>
              </div>

              <div className="zen-specimen-box">
                <div className="zen-specimen-pad">
                  <Eyebrow mark="/">MONO META &amp; LINKS</Eyebrow>
                  <div className="zen-showcase-row">
                    <MonoMeta>2026.12.08</MonoMeta>
                    <MonoMeta tone="secondary">1,420 字</MonoMeta>
                    <MonoMeta tone="accent">@citekey</MonoMeta>
                    <MonoMeta tone="ok">PASS</MonoMeta>
                    <MonoMeta tone="warn">2 提示</MonoMeta>
                    <MonoMeta tone="error">ZEN 错误</MonoMeta>
                  </div>
                  <div className="zen-showcase-row">
                    <Kbd framed>Ctrl P</Kbd>
                    <Kbd framed>Ctrl S</Kbd>
                    <Kbd framed>Ctrl B</Kbd>
                    <Kbd framed>Ctrl \</Kbd>
                  </div>
                  <div className="zen-showcase-row">
                    <LinkArrow onClick={() => triggerToast("点击了演示文本外链")}>
                      查看设计规范文档
                    </LinkArrow>
                  </div>
                </div>
              </div>
            </div>
          </section>

          {/* 03 / Actions & Forms */}
          <section className="zen-showcase-section">
            <SectionHeading mark="03 /" title="操作按钮与表单控件" meta="Monochrome Ink Primary" />
            <div className="zen-showcase-grid-2">
              <div className="zen-showcase-group">
                <div className="zen-showcase-subhead">按钮变体与尺寸</div>
                <div className="zen-showcase-row">
                  <Button variant="ink" onClick={() => triggerToast("触发主操作（演示）")}>
                    <IconSave size={14} />
                    <span>保存并同步</span>
                  </Button>
                  <Button variant="ghost">次要操作</Button>
                  <Button variant="subtle">静音操作</Button>
                  <Button variant="danger">放弃修改</Button>
                  <Button variant="ink" disabled>
                    禁用
                  </Button>
                </div>
                <div className="zen-showcase-row">
                  <Button variant="ink" size="xs">
                    超小 xs
                  </Button>
                  <Button variant="ghost" size="sm">
                    工具栏 sm
                  </Button>
                  <Button variant="ghost" size="md">
                    默认 md
                  </Button>
                  <Button variant="ghost" size="lg">
                    主入口 lg
                  </Button>
                </div>

                <div className="zen-showcase-subhead" style={{ marginTop: 8 }}>
                  细线图标按钮与底部指示线
                </div>
                <div className="zen-showcase-row">
                  <IconButton indicator aria-label="侧栏开启演示" title="已开启（陶土红底线）">
                    <IconSidebar size={16} />
                  </IconButton>
                  <IconButton active aria-label="激活态演示" title="激活表面">
                    <IconSplit size={16} />
                  </IconButton>
                  <IconButton aria-label="新建演示" title="默认图标按钮">
                    <IconPlus size={16} />
                  </IconButton>
                  <IconButton disabled aria-label="禁用演示" title="禁用">
                    <IconSave size={16} />
                  </IconButton>
                </div>

                <div className="zen-showcase-subhead" style={{ marginTop: 8 }}>
                  开关与分段切换
                </div>
                <div className="zen-showcase-row" style={{ gap: 18 }}>
                  <Switch
                    checked={autoPreview}
                    onCheckedChange={setAutoPreview}
                    label="保存后自动刷新预览"
                  />
                  <SegmentedControl
                    size="md"
                    ariaLabel="主题示例"
                    value={theme}
                    onChange={() => onToggleTheme()}
                    options={[
                      { value: "light", label: "Paper" },
                      { value: "dark", label: "Graphite" },
                    ]}
                  />
                </div>
              </div>

              <div className="zen-specimen-box">
                <div className="zen-specimen-pad">
                  <Field label="标题" htmlFor="demo-title" hint="演示表单">
                    <Input id="demo-title" placeholder="输入文章或简历变体名称…" />
                  </Field>
                  <Field label="所属系列（自定义 ZEN Select）" htmlFor="demo-select">
                    <Select
                      id="demo-select"
                      value={selectedSeries}
                      onChange={setSelectedSeries}
                      options={[
                        { value: "none", label: "暂不加入系列（未归类）" },
                        { value: "notes", label: "研究手记（演示系列）", meta: "4 篇" },
                        { value: "notes/foundations", label: "研究手记 / 基础推导", meta: "2 篇" },
                        { value: "resume", label: "简历变体（演示）", meta: "Typst" },
                      ]}
                    />
                  </Field>
                  <Field label="目录筛选" htmlFor="demo-search">
                    <SearchInput
                      value={searchText}
                      onValueChange={setSearchText}
                      placeholder="按标题或标签筛选（演示）…"
                    />
                  </Field>
                  <Field label="备注" error="演示校验提示：路径不能为空。">
                    <Textarea rows={2} placeholder="简要说明用途…" invalid />
                  </Field>
                </div>
              </div>
            </div>
          </section>

          {/* 04 / Workbench Structure */}
          <section className="zen-showcase-section">
            <SectionHeading mark="04 /" title="导航、树形目录与工作台骨架" meta="Frameless Hairlines" />
            <div className="zen-showcase-grid-2">
              <div className="zen-specimen-box">
                <PaneHeader
                  left={
                    <UnderlineTabs
                      ariaLabel="演示面板标签"
                      value={paneTab}
                      onChange={setPaneTab}
                      items={[
                        { id: "preview", label: "实时预览" },
                        { id: "inspector", label: "大纲与关系", count: 2, countTone: "warn" },
                        { id: "ai", label: "AI 建议" },
                      ]}
                    />
                  }
                  right={
                    <>
                      <IconButton size="xs" title="刷新" aria-label="刷新">
                        <IconRefresh size={13} />
                      </IconButton>
                      <IconButton size="xs" title="外部打开" aria-label="外部打开">
                        <IconExternal size={13} />
                      </IconButton>
                    </>
                  }
                />
                <div style={{ padding: "12px 10px", background: "var(--editor-panel)" }}>
                  <TreeRow
                    variant="heading"
                    leading={<IconChevronDown size={13} />}
                    label="示例系列（演示）"
                    actions={
                      <>
                        <IconButton size="xs" aria-label="新建文章">
                          <IconPlus size={13} />
                        </IconButton>
                        <IconButton size="xs" aria-label="新建分组">
                          <IconFolderPlus size={13} />
                        </IconButton>
                      </>
                    }
                  />
                  <TreeRow
                    indent={22}
                    selected={selectedTree === "demo-a"}
                    label="已选中的文章行（左侧 2px 红条）"
                    meta="12.08"
                    onClick={() => setSelectedTree("demo-a")}
                    actions={
                      <>
                        <IconButton size="xs" aria-label="上移">
                          <IconArrowUp size={12} />
                        </IconButton>
                        <IconButton size="xs" aria-label="下移">
                          <IconArrowDown size={12} />
                        </IconButton>
                        <IconButton size="xs" aria-label="移动">
                          <IconMove size={12} />
                        </IconButton>
                      </>
                    }
                  />
                  <TreeRow
                    indent={22}
                    selected={selectedTree === "demo-b"}
                    leading={<StatusDot tone="draft" title="草稿" />}
                    label="草稿状态文章（空心小圆点）"
                    meta="12.07"
                    onClick={() => setSelectedTree("demo-b")}
                    actions={
                      <IconButton size="xs" aria-label="移动">
                        <IconMove size={12} />
                      </IconButton>
                    }
                  />
                </div>
                <StatusBar
                  left={
                    <>
                      <span>posts/demo/index.md</span>
                      <span>已保存</span>
                    </>
                  }
                  right={
                    <>
                      <StatusBarButton
                        active={showLineNo}
                        onClick={() => setShowLineNo((v) => !v)}
                      >
                        <IconHash size={11} />
                        <span>行号</span>
                      </StatusBarButton>
                      <span>12:08</span>
                    </>
                  }
                />
              </div>

              <div className="zen-showcase-group">
                <SectionHeading mark="#" title="出版式列表（演示数据）" meta="2 项" />
                <EditorialList ariaLabel="演示出版列表">
                  <EditorialRow
                    title="个人研究手记工作区（演示）"
                    meta="C:\Users\demo\research-blog"
                    onClick={() => triggerToast("打开工作区（演示）")}
                  />
                  <EditorialRow
                    title="定向岗位简历变体 · cv.demo.typ（演示）"
                    meta="profile/cv.demo.typ · 1 页"
                    onClick={() => triggerToast("打开简历变体（演示）")}
                  />
                </EditorialList>

                <div className="zen-specimen-box" style={{ marginTop: 6 }}>
                  <div className="zen-specimen-pad">
                    <InspectorSection title="检查器分组（演示）" count={2}>
                      <InspectorItem
                        title="示例诊断项：未解析的双链目标"
                        meta="L42 · broken-wikilink"
                        tone="warn"
                        onClick={() => triggerToast("跳转到 L42（演示）")}
                      />
                      <InspectorItem
                        title="figures/demo-diagram.typ"
                        meta="已编译 SVG"
                        onClick={() => triggerToast("打开图形源码（演示）")}
                      />
                    </InspectorSection>
                  </div>
                </div>
              </div>
            </div>
          </section>

          {/* 05 / Overlays, Feedback & AI Pattern */}
          <section className="zen-showcase-section">
            <SectionHeading mark="05 /" title="浮层、反馈与 AI 提案模式" meta="Portal + Keyboard" />
            <div className="zen-showcase-row">
              <Button variant="ghost" onClick={() => setDialogOpen(true)}>
                打开 Dialog
              </Button>
              <Button variant="ghost" onClick={() => setConfirmOpen(true)}>
                打开 ConfirmDialog
              </Button>
              <Button variant="ghost" onClick={() => setPaletteOpen(true)}>
                打开 CommandPalette
              </Button>
              <DropdownMenu
                items={[
                  {
                    id: "ai-polish",
                    label: "按 ZEN 文风润色选区（演示）",
                    icon: <IconSpark size={14} />,
                    onSelect: () => triggerToast("触发 AI 润色演示"),
                  },
                  {
                    id: "open-ref",
                    label: "从文献库插入引用（演示）",
                    icon: <IconBook size={14} />,
                    shortcut: "@",
                    onSelect: () => triggerToast("打开文献插入演示"),
                  },
                  {
                    id: "open-cv",
                    label: "导出本地简历 PDF（演示）",
                    icon: <IconDocument size={14} />,
                    separatorBefore: true,
                    onSelect: () => triggerToast("导出简历演示"),
                  },
                  {
                    id: "discard",
                    label: "放弃未保存修改",
                    danger: true,
                    separatorBefore: true,
                    onSelect: () => setConfirmOpen(true),
                  },
                ]}
                trigger={({ toggle }) => (
                  <Button variant="ghost" onClick={toggle}>
                    <IconMore size={14} />
                    <span>DropdownMenu</span>
                  </Button>
                )}
              />
              <Button variant="subtle" onClick={() => triggerToast("已保存并同步 ZEN.md（演示）")}>
                触发 Toast
              </Button>
            </div>

            <div className="zen-showcase-row">
              <StatusDot tone="accent" title="未保存" />
              <StatusDot tone="draft" title="草稿" />
              <StatusDot tone="ok" title="正常" />
              <StatusDot tone="warn" title="警告" />
              <StatusDot tone="error" title="错误" />
              <StatusDot tone="info" title="信息" />
              <Badge>草稿</Badge>
              <Badge tone="accent">ZEN 1.0</Badge>
              <Badge tone="ok">PASS</Badge>
              <Badge tone="warn">2 提示</Badge>
              <Badge tone="error">失败</Badge>
              <Badge tone="info">Typst</Badge>
            </div>

            <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
              <Banner
                tone="accent"
                boxed
                actions={
                  <>
                    <Button variant="ghost" size="sm" onClick={() => triggerToast("放弃提案（演示）")}>
                      放弃
                    </Button>
                    <Button variant="ink" size="sm" onClick={() => triggerToast("应用 Diff（演示）")}>
                      应用修改
                    </Button>
                  </>
                }
              >
                AI 提案审阅模式（演示）：生成结果先以差异展示，由作者手动确认写入，不静默改写源文件。
              </Banner>
              <Banner tone="warn" boxed>
                警告横幅（演示）：检测到磁盘文件已被外部工具修改，尚未覆盖当前缓冲区。
              </Banner>
              <Banner tone="error" boxed>
                错误横幅（演示）：ZEN.md 解析失败，已保留上一次有效的界面样式。
              </Banner>
            </div>

            <div className="zen-specimen-box">
              <EmptyState
                glyph={
                  <>
                    Γ ⊨ φ <span style={{ color: "var(--accent)" }}>⟺</span> Γ ⊢ φ
                  </>
                }
                title="空状态与细线进度条"
                description="保持安静与居中留白，等待工作区内容或后台编译完成。"
                action={<ProgressLine width={160} label="演示进度条" />}
              />
            </div>
          </section>

          {/* 06 / Icon Set */}
          <section className="zen-showcase-section">
            <SectionHeading
              mark="06 /"
              title="1.5px 细线图标集"
              meta={`${ZEN_ICON_CATALOG.length} icons`}
            />
            <div className="zen-icon-grid">
              {ZEN_ICON_CATALOG.map(([name, Icon]) => (
                <div key={name} className="zen-icon-cell">
                  <Icon size={18} />
                  <span>{name}</span>
                </div>
              ))}
            </div>
          </section>
        </div>
      </main>

      <Dialog
        open={dialogOpen}
        onClose={() => setDialogOpen(false)}
        title="新建文章草稿（演示对话框）"
        description="弹窗统一使用 surface-1 表面、1px 细边与顶部 edge-light 微光，支持 Esc 关闭与焦点还原。"
        showCloseButton
        footer={
          <>
            <Button variant="ghost" onClick={() => setDialogOpen(false)}>
              取消
            </Button>
            <Button
              variant="ink"
              onClick={() => {
                setDialogOpen(false);
                triggerToast("演示对话框已确认");
              }}
            >
              确认创建
            </Button>
          </>
        }
      >
        <Field label="标题" htmlFor="dlg-demo">
          <Input id="dlg-demo" placeholder="输入文章标题…" />
        </Field>
      </Dialog>

      <ConfirmDialog
        open={confirmOpen}
        title="放弃当前未保存修改？"
        description="替代浏览器原生 confirm 弹窗，保持桌面工作台一致的纸墨语气与键盘体验。"
        confirmLabel="放弃并切换"
        danger
        onCancel={() => setConfirmOpen(false)}
        onConfirm={() => {
          setConfirmOpen(false);
          triggerToast("已确认操作（演示）");
        }}
      />

      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        placeholder="搜索演示命令或文档…"
        items={[
          {
            id: "doc-1",
            group: "文档",
            title: "示例研究笔记（演示）",
            subtitle: "posts/demo",
            draft: true,
          },
          {
            id: "zen-md",
            group: "风格",
            title: "ZEN.md（风格唯一参数源）",
            subtitle: "ZEN.md",
            icon: <IconPalette size={14} />,
          },
          {
            id: "toggle-theme",
            group: "视图",
            title: theme === "dark" ? "切换到 Paper 暖纸白" : "切换到 Graphite 石墨黑",
            shortcut: "Theme",
            icon: theme === "dark" ? <IconSun size={14} /> : <IconMoon size={14} />,
          },
        ]}
        onSelect={(id) => {
          if (id === "toggle-theme") {
            onToggleTheme();
          } else {
            triggerToast(`选择了 ${id}（演示）`);
          }
        }}
      />

      <Toast message={toastMsg} />
    </div>
  );
}
