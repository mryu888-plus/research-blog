# Research Blog Studio

基于 Tauri 2、CodeMirror 6 与 `crates/blog-workbench` 的本地桌面写作工作台。不依赖 VS Code，复用 `crates/blog-site` 的构建、实时预览和 `ZEN.md` 样式生成逻辑。

## 目录结构

- `src/`：Vite + TypeScript + React + CodeMirror 6 前端界面，样式直接消费当前博客的 `ZEN.md` 变量。
- `src-tauri/`：Tauri 2 桌面壳，只做命令桥接、窗口生命周期与后台文件变更推送；核心索引、目录管理和预览调度位于 `crates/blog-workbench`。

## 开发运行

需要先安装 Rust stable 和 Node.js 18+（Windows 自带 WebView2）。

```powershell
cd apps/studio
npm install
npm run tauri dev
```

也可以在启动时直接传入博客目录：

```powershell
cd apps/studio
npm run tauri dev -- -- C:\path\to\blog
```

做演示或调试时，建议先用 `blogctl` 在 `.tools/` 下建一个临时站点，避免改动仓库里作者自己的文章：

```powershell
cargo run -p blogctl -- init .tools/studio-demo --name "Studio 演示" --author "Researcher" --url "https://example.invalid/notes/"
```

## 打包桌面程序

```powershell
cd apps/studio
npm run tauri build
```

## 常用快捷键

- `Ctrl+P`：快速跳转文章或打开 `ZEN.md`
- `Ctrl+S`：保存当前文档（保存前会校验磁盘版本，避免覆盖外部 agent 的改动）
- `Ctrl+B`：折叠或展开左侧目录栏
- `Ctrl+\`：折叠或展开右侧预览与大纲面板
- `Ctrl+点击`：跳转到 `[[双链]]` 目标文章/章节，或 `{{ <fig id="..." /> }}` 对应的 `figures/*.typ`
