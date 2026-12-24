// 演示数据：以下姓名、学校与经历均为虚构示例，不含真实人物、学术结论或论文引用。
// 常用命令：
//   blogctl resume                                  编译主简历到 output/pdf/
//   blogctl resume --variant <name> --max-pages 1   编译 profile/cv.<name>.typ 并检查单页上限
// 本地私密联系方式写入 profile/contact.local.json（Git 已忽略）：
//   {"phone": "13800000000", "wechat": "demo_wechat"}
// 仅本地投递 PDF 会注入电话和微信；加 --public-only 或生成公开简历时不会带入。
// 准备在网站 /about/ 公开个人页时：先将本文件改为真实信息，再在 site/config.toml 的 [extra] 中
// 设置 profile_enabled = true，并在 site/content/about.md 的 frontmatter 中加上 template = "about.html"。
#import "layout.typ": render-resume

#let profile = (
  schema_version: 1,
  display_name: "陈知行（演示数据）",
  english_name: "Demo Author",
  intro: "演示数据：用同一份 Typst 主简历维护多版本投递 PDF，并在需要时同步生成博客关于页。",
  current_research: "演示数据：围绕技术写作、结构化排版与本地证据检索整理工程笔记。",
  research_interests: "技术写作、Typst 排版、Rust 命令行工具、Markdown 知识管理（演示数据）。",
  github: "https://github.com/example/research-notes",
  email: "demo@example.org",
  location: "演示城市",
  tagline: "技术写作 · Typst 排版 · Rust 工具（演示数据）",
  education: (
    (
      degree: "计算机科学硕士（演示数据）",
      school: "示例理工大学",
      date: "2024.09 - 2027.06",
      detail: "演示教育经历条目：用于展示学位、院校、起止时间与补充说明的排版。",
    ),
    (
      degree: "软件工程学士（演示数据）",
      school: "示例大学",
      date: "2020.09 - 2024.06",
      detail: "演示本科经历条目：所有内容均为模板占位示例。",
    ),
  ),
  // kind 支持 work、internship、research、project。
  experiences: (
    (
      kind: "internship",
      org: "示例开源工具组（演示数据）",
      role: "研发实习（演示条目）",
      date: "2026.06 - 2026.09",
      venue: "工程实践",
      status: "演示",
      paper_title: "纯文本笔记与多版本简历构建工具链（演示项目）",
      web_title: "笔记与简历构建工具链（演示）",
      summary: "演示实习经历：展示同一段经历如何在 PDF 简历中渲染要点、在网页中显示摘要。",
      bullets: (
        "使用 Rust 与 Typst 维护静态博客构建、公式保护、矢量图编译与单页简历校验。",
        "通过结构化元数据校验隔离公开资料与本地联系方式，避免私密字段进入静态产物。",
      ),
    ),
    (
      kind: "research",
      org: "示例软件实验室（演示数据）",
      role: "研究助理（演示条目）",
      date: "2025.09 - 至今",
      venue: "技术报告",
      status: "演示",
      paper_title: "基于博客文章与主简历证据库的岗位匹配检查（演示课题）",
      web_title: "本地证据库与岗位匹配（演示）",
      summary: "演示科研经历：所有文字均为功能说明，不代表真实学术发表或实验结果。",
      bullets: (
        "对照本地 Markdown 技术文章与 cv.typ 经历条目匹配职位描述，标出未覆盖要求。",
        "围绕单一设计文件 ZEN.md 同步生成网站 CSS 与 Typst 图形模板参数。",
      ),
    ),
  ),
  honors: (
    (year: "2026", title: "开源文档与排版演示条目 A（演示数据）"),
    (year: "2025", title: "静态站点校验演示条目 B（演示数据）"),
  ),
)

// 技能栏只渲染在 PDF 简历中，不写入公开网页的 profile.json。
#let skills = (
  (label: "写作与排版", items: "Markdown、KaTeX、Typst、Zotero 本地书目"),
  (label: "编程与工具", items: "Rust、Zola、Git、GitHub Actions"),
  (label: "语言", items: "中文、英文（演示数据）"),
)

#let header-links = (
  (label: "GitHub", url: "https://github.com/example/research-notes"),
  (label: "研究笔记", url: "https://example.org/notes/"),
)

#metadata(profile) <profile>
#render-resume(
  profile,
  skills: skills,
  phone: sys.inputs.at("phone", default: ""),
  wechat: sys.inputs.at("wechat", default: ""),
  links: header-links,
)
