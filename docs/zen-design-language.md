# ZEN 应用设计语言（Workbench Design Language）

[风格唯一参数源](../ZEN.md) · [自定义风格指南](style-guide.md) · [组件库源码](../apps/studio/src/zen-ui/)

这份文档把 [ZEN.md](../ZEN.md) 里的纸墨美学扩展到桌面工作台（Research Studio）的交互语言和组件体系。网站、写作工作台、文献管理、简历工作室和风格面板共用同一份 Token 和视觉文法。

## 1. 四条基本约束

1. **黑、白、灰承担主体。** 深色为 Graphite（石墨黑 `#121213`），浅色为 Paper（暖纸白 `#f8f7f4`）。界面层次靠明度差、对齐、留白和 1px 细线建立，不用渐变、厚重阴影或嵌套卡片框。
2. **墨色主操作，陶土红控制在 3% 预算内。** 主操作按钮一律使用黑白反转墨块（`--text-primary` 底 + `--surface-0` 字），不用陶土红铺满按钮。陶土红（`--accent`）只允许出现在四处：
   - 当前选中项的 `1.5–2px` 指示线（标签下划线、侧栏选中竖条、拖拽分割线高亮）；
   - 输入光标与键盘焦点环（`:focus-visible`）；
   - 单点状态信号（未保存圆点、Toast 左侧细条、品牌 `/` 记号）；
   - 关键关系高亮（双链、悬停 `↗` 箭头、数学等式核心符号）。
3. **先细线，后留白，最后才加框。** 正文区、目录树、检查器列表不加外框；仅输入框、浮层弹窗、下拉菜单、代码块和明确操作组使用 `1px solid var(--surface-3)` 细边与小圆角。
4. **出版态与工作台态双密度。** 长文写作画布保持宽裕阅读比例；周围的壳层控件保持克制、紧凑、静音，不抢占注意力。

## 2. 表面阶梯（Surface Ladder）

所有组件只使用 `ZEN.md` 生成的语义变量，不在组件 CSS 中写死色值。

| 角色 | CSS 变量 | 职责 |
| --- | --- | --- |
| 主纸面 | `--surface-0` | 正文写作画布、欢迎页底色、输入框底色、顶栏与底栏 |
| 退后侧栏 | `--editor-panel` | 左侧目录树、次级导航区（比主纸面略退半档） |
| 抬起表面 | `--surface-1` | 弹窗、下拉菜单、命令面板、悬停浮卡、列表悬停底 |
| 控件表面 | `--surface-2` | 激活工具按钮、分段控件轨道、代码块与元数据底 |
| 细线分隔 | `--surface-3` | 所有默认 `1px` 分隔线和边框 |
| 强化边界 | `--surface-4` | 输入框聚焦边界、悬停边框、引用线 |

组件需要的半透明悬停底、柔和状态底与遮罩统一通过 `color-mix()` 在 `apps/studio/src/zen-ui/zen-ui.css` 里从上述变量派生（前缀 `--zen-*`），确保修改 `ZEN.md` 后两套主题与高对比度模式自动成立。

## 3. 色彩与语义状态

| 语义 | 变量 | 使用规则 |
| --- | --- | --- |
| 主要文字 | `--text-primary` | 标题、正文、激活项、主按钮背景 |
| 次要文字 | `--text-secondary` | 导航项、列表默认文字、表单标签、说明 |
| 辅助文字 | `--text-muted` | 日期、计数、路径、占位符、快捷键提示 |
| 强调色 | `--accent` | 遵守 3% 预算；只标焦点、选中线与关键状态 |
| 错误 / 警告 / 成功 / 信息 | `--editor-error` / `--editor-warning` / `--editor-success` / `--editor-info` | 低饱和度语义色；**必须同时配文字或形状**，不单独靠色块表达含义 |

## 4. 排版与尺寸尺度

### 字体分工

- **无衬线（`--font-sans`）**：界面标签、标题、长文正文。
- **等宽（`--font-mono` + `tabular-nums`）**：所有元数据——日期、字数、行号、计数、路径、快捷键（`Kbd`）、`citekey`、诊断代码、代码与 `ZEN.md` 源码。
- **数学与衬线（`Cambria Math` / `STIX Two Math` / `--font-serif`）**：公式题词与数学符号。

### 密度规格

| 区域 / 控件 | 尺寸 | 说明 |
| --- | --- | --- |
| 顶栏（`AppBar`） | `48px` | 左导航与品牌 `/`、中当前上下文、右全局工具 |
| 面板头（`PaneHeader`） | `40px` | 下划线标签 + 右侧细线工具图标 |
| 状态栏（`StatusBar`） | `28px` | 纯等宽小字（`11px`），放路径、保存态与光标位置 |
| 控件高度 | `xs 24px` / `sm 28px` / `md 34px` / `lg 38px` | 工具栏用 `sm`，表单与弹窗用 `md`，欢迎页主操作用 `lg` |
| 树与列表行 | `30px`（树）/ 自由高度（出版列表） | 树行悬停时把等宽日期平滑替换为细线操作图标 |
| 圆角 | `--radius-sm` (`3px`) / `--radius-md` (`6px`) / `--radius-lg` (`8px`) | 按钮/输入用 `sm`，菜单/气泡用 `md`，弹窗/命令面板用 `lg` |
| 写作正文 | `15.5px` / 行高 `1.9` / 最大列宽 `760px` | 默认隐藏行号，按需一键切回 |

## 5. 图标、浮层与动效

- **图标**：统一 `24×24` 视口、`1.5px` 线宽、圆头圆角几何 SVG（见 `apps/studio/src/zen-ui/icons.tsx`），常用尺寸 `12 / 14 / 16 / 18px`。不混用粗实心图标或彩色 Emoji。
- **浮层**：弹窗、下拉菜单、命令面板统一使用 `background: var(--surface-1)`、`1px solid var(--surface-3)`、`box-shadow: inset 0 1px var(--edge-light), var(--panel-shadow)`；背景遮罩轻度模糊（`blur(6px)`）。
- **动效**：统一 `var(--feedback-duration)`（默认 `160ms`）`ease` 过渡，仅用于状态切换与细微位移（例如 `↗` 箭头 `translate(2px, -2px)`）；在 `@media (prefers-reduced-motion: reduce)` 下全部归零。
- **键盘与无障碍**：所有交互控件具备可见的 `1.5px solid var(--accent)` 焦点环；弹窗支持 `Escape` 关闭与焦点还原；自定义 `Select`、`CommandPalette`、`DropdownMenu` 完整支持方向键与回车选择。

## 6. Token 单一来源闭环

```text
ZEN.md
  └── blogctl zen
        ├── site/static/zen.css                        （静态博客）
        ├── apps/studio/src/zen-ui/tokens.generated.css（Studio / zen-ui 默认 Token）
        ├── design/visual-system/typst/blog-diagram.typ（Typst 图形参数）
        └── design/zen.generated.cjs + 主题产物        （源码仓库兼容产物）
```

- `apps/studio/src/zen-ui/tokens.generated.css` 由 `blogctl zen` 生成，禁止手改，`blogctl zen --check` 会校验其同步状态。
- Studio 打开具体博客目录后，仍会实时解析该目录的 `ZEN.md` 并注入 `<style id="studio-zen-tokens">` 覆盖默认 Token，保存 `ZEN.md` 后界面、组件与右侧预览同步更新。

## 7. `zen-ui` 组件目录与分工

所有桌面工作台视图（写作、文献、简历、风格与后续 AI 副栏）统一组合 `apps/studio/src/zen-ui/` 下的原语，禁止直接手写一次性按钮/弹窗/原生 `<select>` 样式：

| 类别 | 组件 | 适用场景 |
| --- | --- | --- |
| 操作 | `Button`、`IconButton`、`LinkArrow`、`Kbd` | 主/次操作、工具栏按钮、外链与快捷键提示 |
| 排版 | `BrandMark`、`Eyebrow`、`SectionHeading`、`MonoMeta` | 品牌 `/`、分区标题、等宽计数与状态字 |
| 表单 | `Field`、`Input`、`SearchInput`、`Textarea`、`Select`、`Switch`、`SegmentedControl` | 弹窗表单、筛选框、工作区模式与选项切换 |
| 布局 | `AppBar`、`SplitHandle`、`PaneHeader`、`StatusBar`、`TreeRow`、`InspectorSection`、`InspectorItem` | 三栏工作台骨架、目录树、大纲与诊断检查器 |
| 导航与列表 | `UnderlineTabs`、`EditorialList`、`EditorialRow` | 面板标签页、欢迎页最近目录、文献/简历列表 |
| 浮层与反馈 | `Dialog`、`ConfirmDialog`、`CommandPalette`、`DropdownMenu`、`Banner`、`StatusDot`、`Badge`、`ProgressLine`、`Toast`、`EmptyState` | 模态框、确认框、`Ctrl+P` 命令面板、冲突/AI Diff 提示、轻反馈 |

### AI 交互的统一视觉约定（供后续接入复用）

后续接入写作补全、Typst 绘图、配图生成和简历定向定制时，统一遵循同一套组件语言：
- **不做喧闹的聊天泡泡**：AI 副栏复用 `PaneHeader` + `InspectorSection` + 细线分隔的提案块。
- **先 Diff，后落盘**：修改建议用 `--editor-success` / `--editor-error` 低饱和底色标注增删，底部用 `Button variant="ghost"`（放弃）+ `Button variant="ink"`（应用）手动确认。
- **过程反馈克制**：生成中使用 `1.5px` 的 `ProgressLine` 与等宽状态字，不做闪烁骨架屏或彩色渐变边框。

## 8. 实时标本页（Showcase）

`zen-ui` 自带交互式标本页 `apps/studio/src/zen-ui/Showcase.tsx`，一屏展示全部 Token 色块、排版尺度和组件状态，支持一键切换 Paper / Graphite：

- 在 Studio 欢迎页顶栏点击「标本」，或在打开工作区后按 `Ctrl+P` 搜索 `ZEN UI`，或点击左侧底栏图标进入。
- 在开发服务器中可直接打开 `http://localhost:1420/?showcase=1` 独立预览与调试。
