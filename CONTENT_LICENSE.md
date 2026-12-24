# 工具与内容的许可范围

Research Blog 的工具代码、设计系统、可复用模板及内置演示数据采用根目录 [MIT License](LICENSE)。使用者用 `blogctl init` 创建的独立站点中，使用者自己撰写的文章、简历与素材由使用者自行决定许可。

## MIT 范围

除文件另有第三方通知或本页列明的内容外，以下项目由 Research Blog contributors 按 MIT 提供：

- Rust、Python 和 JavaScript/TypeScript 工具代码、测试、工作流与编辑器扩展。
- 网站模板、组件 CSS、交互代码和站点配置结构。
- `ZEN.md` 的设计参数与规则，以及由其生成的网站变量、VS Code 主题、Typst 模板参数和代码片段。
- 可复用 Typst 排版代码，如 `profile/layout.typ`、`design/visual-system/typst/blog-diagram.typ` 与 `design/visual-system/typst/covers/*.typ`。
- 项目说明文档、演示页面代码、界面截图，以及源码仓库和 `blogctl init` 内置的匿名示例文章与虚构演示简历（`profile/cv.typ`）。

可以复制这些工具、模板和示例创建自己的站点，按 MIT 要求保留版权与许可通知。

## 使用者内容与探索素材档案

以下内容不因工具本身采用 MIT 而自动改变权利归属：

- 使用者在各自独立站点中编写的个人文章、阅读笔记、简历内容、研究图形、文献书目与批注。
- 源码仓库 `design/visual-system/assets/` 与 `extensions/research-blog/assets/editorial-reference.png` 中保留的早期视觉探索样图及其提示词档案；它们仅用于展示视觉系统的演进过程，不单独授予素材再分发许可。

界面截图可用于介绍本项目；这不授予其中展示的第三方论文标题或引用条目的独立再利用权。

## 第三方内容

依赖、字体、引用的论文、上游软件和第三方素材保持原有许可或权利状态。根目录 MIT 不能改变这些条款；AI 配图的来源记录也不能替代生成服务的适用条款。具体依赖与来源入口见 [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)。

引用信息和摘录是研究写作输入，不代表可公开分发整篇论文。发布阅读笔记前，请检查自己的文字、引文和图片来源；工具不会为内容自动授予授权。
