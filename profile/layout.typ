// 简历排版；日常内容统一编辑 cv.typ。
#let navy = rgb("#163a5f")
#let blue = rgb("#265885")
#let blue-dark = navy
#let ink = rgb("#1e242b")
#let ink-soft = rgb("#3b4652")
#let muted = rgb("#64727f")
#let rule-color = rgb("#d2dce6")
#let accent-warm = rgb("#c85a17")
#let badge-accept-bg = rgb("#e8f1f8")
#let badge-accept-stroke = rgb("#c4d8ea")
#let badge-neutral-bg = rgb("#f1f4f7")
#let badge-neutral-stroke = rgb("#dce3ea")

#let sans = sys.inputs.at("body-font", default: "Noto Sans SC")
#let body-font = sans
#let serif-font = sys.inputs.at("serif-font", default: "Noto Serif SC")
#let venue-column-width = 164pt

#let spacing-presets = (
  compact: (
    page-x: 1.4cm,
    page-y: 1.05cm,
    body-size: 9.5pt,
    section-size: 11.4pt,
    section-before: 5.5pt,
    section-after: 4.5pt,
    section-gap: 2pt,
    edu-inner: 1.5pt,
    edu-after: 4.5pt,
    exp-gutter: 2pt,
    paper-before: 2.5pt,
    bullets-before: 3pt,
    bullet-after: 2pt,
    exp-after: 5pt,
    skill-row: 4.2pt,
    skill-col: 12pt,
    leading: 0.65em,
    inline-degree: false,
  ),
  balanced: (
    page-x: 1.45cm,
    page-y: 1.15cm,
    body-size: 9.8pt,
    section-size: 11.8pt,
    section-before: 6.5pt,
    section-after: 5.5pt,
    section-gap: 3.5pt,
    edu-inner: 2pt,
    edu-after: 6pt,
    exp-gutter: 2.5pt,
    paper-before: 3pt,
    bullets-before: 4pt,
    bullet-after: 2.8pt,
    exp-after: 7pt,
    skill-row: 5pt,
    skill-col: 14pt,
    leading: 0.68em,
    inline-degree: false,
  ),
  relaxed: (
    page-x: 1.55cm,
    page-y: 1.45cm,
    body-size: 10pt,
    section-size: 12pt,
    section-before: 8pt,
    section-after: 7pt,
    section-gap: 7.5pt,
    edu-inner: 2.8pt,
    edu-after: 8.5pt,
    exp-gutter: 3.8pt,
    paper-before: 4.5pt,
    bullets-before: 5.5pt,
    bullet-after: 4.2pt,
    exp-after: 10pt,
    skill-row: 6.5pt,
    skill-col: 18pt,
    leading: 0.78em,
    inline-degree: true,
  ),
)

#let section(title, sp) = {
  v(sp.section-before)
  grid(
    columns: (auto, 1fr),
    column-gutter: 9pt,
    align: horizon,
    text(title, font: sans, fill: navy, weight: "bold", size: sp.section-size, tracking: 0.05em),
    line(length: 100%, stroke: 0.65pt + rule-color),
  )
  v(sp.section-after)
}

#let bullet(body, sp) = {
  grid(
    columns: (7pt, 1fr),
    column-gutter: 4.5pt,
    align: top,
    pad(top: 0.34em, rect(width: 2.8pt, height: 2.8pt, fill: blue, radius: 0.6pt)),
    body,
  )
  v(sp.bullet-after)
}

#let education(entry, sp) = {
  if sp.inline-degree {
    grid(
      columns: (1fr, auto),
      column-gutter: 12pt,
      align: (left + horizon, right + horizon),
      [
        #text(entry.school, font: sans, fill: navy, weight: "bold", size: sp.body-size + 1.2pt)
        #h(5pt)
        #text("·", fill: muted, weight: "bold", size: sp.body-size + 0.2pt)
        #h(5pt)
        #text(entry.degree, font: sans, fill: ink, weight: "semibold", size: sp.body-size + 0.2pt)
      ],
      text(entry.date, font: sans, fill: muted, weight: "medium", size: sp.body-size - 0.6pt),
    )
    if entry.detail != "" {
      v(sp.edu-inner + 1pt)
      text(entry.detail, size: sp.body-size - 0.2pt, fill: ink-soft)
    }
  } else {
    grid(
      columns: (1fr, auto),
      column-gutter: 10pt,
      align: (left + horizon, right + horizon),
      text(entry.school, font: sans, fill: navy, weight: "bold", size: sp.body-size + 1.2pt),
      text(entry.date, font: sans, fill: muted, weight: "medium", size: sp.body-size - 0.5pt),
    )
    v(sp.edu-inner)
    text(entry.degree, font: sans, fill: ink, weight: "semibold", size: sp.body-size + 0.3pt)
    if entry.detail != "" {
      v(sp.edu-inner)
      text(entry.detail, size: sp.body-size - 0.2pt, fill: ink-soft)
    }
  }
  v(sp.edu-after)
}

#let status-badge(status) = {
  if status == "" { return none }
  let accepted = status == "接收" or lower(status) == "accepted"
  box(
    fill: if accepted { badge-accept-bg } else { badge-neutral-bg },
    stroke: 0.45pt + if accepted { badge-accept-stroke } else { badge-neutral-stroke },
    inset: (x: 4.8pt, y: 1.6pt),
    radius: 2.5pt,
    baseline: 0.6pt,
    text(
      status,
      font: sans,
      fill: if accepted { navy } else { ink-soft },
      weight: "semibold",
      size: 7.6pt,
      tracking: 0.03em,
    ),
  )
}

#let venue-heading(venue, status, sp) = {
  text(venue, font: sans, fill: navy, weight: "bold", size: sp.body-size + 1.2pt, tracking: 0.02em)
  if status != "" {
    h(4.5pt)
    status-badge(status)
  }
}

#let experience(entry, sp) = {
  let warm = entry.kind == "internship" or entry.kind == "work"
  let bar-color = if warm { accent-warm } else { blue }
  let venue = entry.at("venue", default: "")
  let status = entry.at("status", default: "")
  let paper-title = entry.at("paper_title", default: "")
  block(
    width: 100%,
    stroke: (left: 2.2pt + bar-color),
    inset: (left: 7.5pt, y: 0.5pt),
    grid(
      columns: (1fr, venue-column-width),
      column-gutter: 10pt,
      row-gutter: sp.exp-gutter,
      align: (left + horizon, right + horizon),
      text(
        entry.org,
        font: sans,
        fill: navy,
        weight: "bold",
        size: if warm { sp.body-size + 1.8pt } else { sp.body-size + 1.2pt },
        tracking: 0.015em,
      ),
      venue-heading(venue, status, sp),
      text(entry.role, font: sans, fill: muted, weight: "medium", size: sp.body-size - 0.5pt),
      text(entry.date, font: sans, fill: muted, weight: "medium", size: sp.body-size - 0.6pt),
    ),
  )
  if paper-title != "" {
    block(inset: (left: 9.7pt))[
      #v(sp.paper-before)
      #text(paper-title, font: sans, fill: ink, weight: "semibold", size: sp.body-size + 0.35pt)
    ]
  }
  v(sp.bullets-before)
  block(inset: (left: 2pt))[
    #for item in entry.bullets {
      bullet(item, sp)
    }
  ]
  v(sp.exp-after)
}

#let zh-labels = (
  education: [教育背景],
  work: [工作经历],
  internships: [实习经历],
  research: [科研经历],
  projects: [项目经历],
  skills: [技能与荣誉],
  honors: [荣誉],
  honors-row: "荣誉",
  honors-sep: "；",
  wechat-prefix: "微信：",
)

#let skill-rows(skills, sp) = {
  grid(
    columns: (auto, 1fr),
    column-gutter: sp.skill-col,
    row-gutter: sp.skill-row,
    align: left + top,
    ..skills
      .map(entry => (
        text(entry.label, font: sans, fill: navy, weight: "semibold", size: sp.body-size - 0.2pt),
        text(entry.items, fill: ink, size: sp.body-size - 0.2pt),
      ))
      .flatten(),
  )
}

#let icon-svgs = (
  pin: "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='#64727f' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M20 10c0 6-8 12-8 12s-8-6-8-12a8 8 0 0 1 16 0Z'/><circle cx='12' cy='10' r='3'/></svg>",
  phone: "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='#64727f' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72 12.84 12.84 0 0 0 .7 2.81 2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45 12.84 12.84 0 0 0 2.81.7A2 2 0 0 1 22 16.92z'/></svg>",
  mail: "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='#64727f' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><rect width='20' height='16' x='2' y='4' rx='2'/><path d='m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7'/></svg>",
  wechat: "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='#7b8894' fill-rule='evenodd'><path d='M9.5 4C5.36 4 2 6.84 2 10.35c0 1.99 1.08 3.77 2.78 4.94L4.1 17.6l2.58-1.29c.88.25 1.83.39 2.82.39.27 0 .53-.01.79-.04-.19-.54-.29-1.12-.29-1.71 0-3.04 2.86-5.5 6.39-5.5.22 0 .44.01.66.03C16.48 6.38 13.32 4 9.5 4zm-2.4 5.2a1 1 0 1 1 0-2 1 1 0 0 1 0 2zm4.8 0a1 1 0 1 1 0-2 1 1 0 0 1 0 2z'/><path d='M16.5 10.5c-3.04 0-5.5 2.09-5.5 4.67 0 2.58 2.46 4.67 5.5 4.67.68 0 1.34-.11 1.95-.3L20.5 20.6l-.54-1.82c1.24-.86 2.04-2.16 2.04-3.61 0-2.58-2.46-4.67-5.5-4.67zm-1.85 3.85a.8.8 0 1 1 0-1.6.8.8 0 0 1 0 1.6zm3.7 0a.8.8 0 1 1 0-1.6.8.8 0 0 1 0 1.6z'/></svg>",
  linkedin: "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='#265885' stroke-width='1.9' stroke-linecap='round' stroke-linejoin='round'><path d='M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-2-2 2 2 0 0 0-2 2v7h-4v-7a6 6 0 0 1 6-6z'/><rect width='4' height='12' x='2' y='9'/><circle cx='4' cy='4' r='2'/></svg>",
  github: "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='#265885' stroke-width='1.9' stroke-linecap='round' stroke-linejoin='round'><path d='M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.403 5.403 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4'/><path d='M9 18c-4.51 2-5-2-7-2'/></svg>",
  blog: "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='#265885' stroke-width='1.9' stroke-linecap='round' stroke-linejoin='round'><circle cx='12' cy='12' r='10'/><path d='M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20'/><path d='M2 12h20'/></svg>",
)

#let inline-icon(name, size: 8.8pt) = {
  box(baseline: 17%, image(bytes(icon-svgs.at(name)), width: size, height: size))
  h(3pt)
}

#let link-icon-name(item) = {
  if "icon" in item { item.icon } else if item.url.contains("linkedin.com") { "linkedin" } else if item.url.contains("github.com") { "github" } else { "blog" }
}

#let render-resume(profile, skills: (), labels: zh-labels, phone: "", wechat: "", links: (), spacing: "compact") = {
  let sp = spacing-presets.at(spacing)
  set page(paper: "a4", margin: (x: sp.page-x, y: sp.page-y))
  set text(font: body-font, size: sp.body-size, fill: ink, tracking: 0.008em)
  set par(leading: sp.leading, spacing: 0.5em)
  show link: set text(fill: ink)
  show strong: set text(fill: ink, weight: "semibold")

  let use-links = links.len() > 0

  if use-links {
    let contact-items = ()
    if phone != "" {
      contact-items.push(box(link("tel:" + phone.replace(" ", ""))[#inline-icon("phone")#text(fill: ink-soft, phone)]))
    }
    contact-items.push(box(link("mailto:" + profile.email)[#inline-icon("mail")#text(fill: ink-soft, profile.email)]))
    if wechat != "" {
      contact-items.push(box[#inline-icon("wechat", size: 9.4pt)#text(fill: ink-soft, wechat)])
    }
    let link-items = links.map(item => box(link(item.url)[#inline-icon(link-icon-name(item))#text(fill: navy, weight: "medium", item.label)]))
    let sep = [#h(5pt)#text("|", fill: rule-color, size: 8.5pt)#h(5pt)]

    grid(
      columns: (1fr, auto),
      column-gutter: 12pt,
      align: (left + bottom, right + bottom),
      [
        #text(profile.display_name, font: sans, fill: navy, weight: "bold", size: 24pt, tracking: 0.02em)
        #h(9pt)
        #text(profile.english_name, font: sans, fill: muted, weight: "medium", size: 11.6pt, tracking: 0.015em)
      ],
      box(
        fill: badge-neutral-bg,
        stroke: 0.45pt + badge-neutral-stroke,
        inset: (x: 6.5pt, y: 2.5pt),
        radius: 3pt,
        text(font: sans, fill: ink-soft, weight: "medium", size: 8.8pt)[#inline-icon("pin", size: 8.6pt)#profile.location],
      ),
    )
    v(6pt)
    grid(
      columns: (1fr, auto),
      column-gutter: 12pt,
      align: (left + horizon, right + horizon),
      text(font: sans, fill: ink-soft, weight: "regular", size: 8.9pt, contact-items.join(sep)),
      text(font: sans, fill: navy, weight: "medium", size: 8.9pt, link-items.join(sep)),
    )
  } else {
    grid(
      columns: (1fr, auto),
      column-gutter: 18pt,
      align: (left + bottom, right + bottom),
      [
        #text(profile.display_name, font: sans, fill: navy, weight: "bold", size: 24pt, tracking: 0.02em)
        #h(9pt)
        #text(profile.english_name, font: sans, fill: muted, weight: "medium", size: 11.6pt, tracking: 0.015em)
        #linebreak()
        #text(profile.tagline, font: sans, fill: muted, weight: "medium", size: 9.8pt)
      ],
      [
        #align(right)[
          #text(profile.location, font: sans, fill: ink-soft, weight: "semibold", size: 9.4pt)
          #linebreak()
          #text(font: sans, fill: ink-soft, size: 9pt)[
            #if phone != "" {
              link("tel:" + phone.replace(" ", ""), phone)
              [ · ]
            }
            #link("mailto:" + profile.email, profile.email)
            #if wechat != "" {
              [ · ]
              labels.at("wechat-prefix", default: "微信：")
              wechat
            }
          ]
        ]
      ],
    )
  }
  v(6pt)
  line(length: 100%, stroke: 1.05pt + navy)

  if profile.education.len() > 0 {
    section(labels.education, sp)
    for entry in profile.education {
      education(entry, sp)
    }
  }

  let work = profile.experiences.filter(entry => entry.kind == "work")
  if work.len() > 0 {
    v(sp.section-gap)
    section(labels.at("work", default: [工作经历]), sp)
    for entry in work {
      experience(entry, sp)
    }
  }

  let internships = profile.experiences.filter(entry => entry.kind == "internship")
  if internships.len() > 0 {
    v(sp.section-gap)
    section(labels.internships, sp)
    for entry in internships {
      experience(entry, sp)
    }
  }

  let research = profile.experiences.filter(entry => entry.kind == "research")
  if research.len() > 0 {
    v(sp.section-gap)
    section(labels.research, sp)
    for entry in research {
      experience(entry, sp)
    }
  }

  let projects = profile.experiences.filter(entry => entry.kind == "project")
  if projects.len() > 0 {
    v(sp.section-gap)
    section(labels.at("projects", default: [项目经历]), sp)
    for entry in projects {
      experience(entry, sp)
    }
  }

  // 有技能时，荣誉并入同一栏，占一行。
  if skills.len() > 0 {
    let honors = profile.honors.map(entry => entry.year + " " + entry.title).join(labels.honors-sep)
    let rows = if honors == "" { skills } else { skills + ((label: labels.honors-row, items: honors),) }
    v(sp.section-gap)
    section(labels.skills, sp)
    skill-rows(rows, sp)
  } else if profile.honors.len() > 0 {
    v(sp.section-gap)
    section(labels.honors, sp)
    grid(
      columns: (1.25fr, 1fr, 0.7fr),
      column-gutter: 14pt,
      row-gutter: 5pt,
      align: left + horizon,
      ..profile.honors.map(entry => [
        #text(entry.year, font: sans, fill: navy, weight: "semibold", size: sp.body-size - 0.2pt)
        #h(5pt)
        #text(entry.title, font: sans, size: sp.body-size - 0.2pt)
      ]),
    )
  }
}
