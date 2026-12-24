// 演示简历数据（虚构示例，不含真实人物或论文结论）。
// 编辑此文件后运行 cargo run -p blogctl -- resume，同一份数据生成 /about/ 页面与 PDF 简历。
// 电话只通过本地 profile/contact.local.json 构建输入传入，不写入此文件或公开页面的数据。
#import "layout.typ": render-resume

#let current-research = "演示条目：展示如何用同一份 Typst 数据维护博客关于页与多版本 PDF 简历，以下经历均为虚构示例。"

#let profile = (
  schema_version: 1,
  display_name: "林知行（演示）",
  english_name: "Demo Researcher",
  intro: "本页是 Research Blog 的演示个人页，用来展示 profile/cv.typ 同源生成网页介绍与 PDF 简历的效果。",
  current_research: current-research,
  research_interests: "技术写作工作流、Typst 结构化排版、本地文献整理（演示数据）。",
  github: "https://github.com/mryu888-plus/research-blog",
  email: "demo@example.org",
  location: "演示城市",
  tagline: "技术写作 · Typst 排版 · 演示简历数据",
  education: (
    (
      degree: "计算机科学硕士（演示数据）",
      school: "示例理工大学",
      date: "2024.09 - 2027.06",
      detail: "用于演示教育背景字段、时间区间与补充说明在网页和 A4 简历中的排版。",
    ),
    (
      degree: "软件工程学士（演示数据）",
      school: "示例大学",
      date: "2020.09 - 2024.06",
      detail: "用于演示多段教育经历的对齐样式。",
    ),
  ),
  experiences: (
    (
      kind: "internship",
      org: "示例开源实验室（演示数据）",
      role: "研发实习（演示条目）",
      date: "2026.06 - 2026.09",
      venue: "工具工程",
      status: "演示",
      paper_title: "纯文本博客与简历单事实源构建流水线（演示项目）",
      bullets: (
        "将 Markdown 公式保护、Typst 矢量图编译与书目引用整理合并到单一命令行工具 blogctl。",
        "通过 Typst metadata 查询提取结构化简历字段，在构建阶段校验公开 Schema 并隔离本地私密联系方式。",
      ),
      web_title: "博客与简历同源构建（演示）",
      summary: "演示实习经历条目：说明同一段经历如何在网页端显示摘要、在 PDF 简历中渲染分点要项。",
      paper_url: "https://github.com/mryu888-plus/research-blog",
    ),
    (
      kind: "research",
      org: "示例课题组（演示数据）",
      role: "研究助理（演示条目）",
      date: "2025.09 - 至今",
      venue: "技术报告",
      status: "演示",
      paper_title: "面向本地知识库与多版本简历的校验工作流（演示课题）",
      bullets: (
        "围绕设计参数文件 ZEN.md 生成网站 CSS、编辑器配色与 Typst 图形模板参数。",
        "在构建检查阶段验证站内双链、目录锚点、搜索索引、RSS 与静态产物边界。",
      ),
      web_title: "设计参数与站点校验（演示）",
      summary: "演示科研经历条目：所有内容均为功能演示文本，不代表真实学术发表。",
    ),
  ),
  honors: (
    (year: "2026", title: "开源文档与排版演示条目 A"),
    (year: "2025", title: "开源文档与排版演示条目 B"),
  ),
)

// 技能只出现在 PDF 简历里，不进入网站个人页的数据。
#let skills = (
  (label: "写作与排版", items: "Markdown、KaTeX、Typst、Zotero 本地引用"),
  (label: "编程与工具", items: "Rust、TypeScript、Zola、Git、GitHub Actions"),
  (label: "语言", items: "中文、英文（演示条目）"),
)

#let header-links = (
  (label: "GitHub", url: "https://github.com/mryu888-plus/research-blog"),
  (label: "在线演示", url: "https://mryu888-plus.github.io/research-blog/"),
)

// 导出器读取 Typst 实际求值后的数据，不解析源码文本。
#metadata(profile) <profile>
#render-resume(
  profile,
  skills: skills,
  phone: sys.inputs.at("phone", default: ""),
  wechat: sys.inputs.at("wechat", default: ""),
  links: header-links,
)
