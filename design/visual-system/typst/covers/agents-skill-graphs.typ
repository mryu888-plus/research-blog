// ZEN 系列封面 01：智能体与技能图谱（独立原生 Typst 0.15.1 模板，无需外部包）
// 浅色导出：typst compile agents-skill-graphs.typ agents-skill-graphs.svg
// 深色导出：typst compile --input theme=graphite agents-skill-graphs.typ agents-skill-graphs-dark.svg
// 纯图版（不含文字标题）：typst compile --input titled=false agents-skill-graphs.typ plate.svg

#let dark = sys.inputs.at("theme", default: "paper") == "graphite"
#let titled = sys.inputs.at("titled", default: "true") == "true"

#let bg = if dark { rgb("#121213") } else { rgb("#f8f7f4") }
#let surface = if dark { rgb("#171719") } else { rgb("#ffffff") }
#let border = if dark { rgb("#2c2c30") } else { rgb("#deddd8") }
#let edge = if dark { rgb("#424247") } else { rgb("#bcbcc4") }
#let ink = if dark { rgb("#ededee") } else { rgb("#242427") }
#let sec = if dark { rgb("#aaaab2") } else { rgb("#5e5e68") }
#let muted = if dark { rgb("#92929b") } else { rgb("#666670") }
#let accent = if dark { rgb("#de8b82") } else { rgb("#9d4941") }
#let accent-soft = accent.transparentize(55%)
#let fine = 0.6pt
#let strong = 1pt
#let emphasis = 1.4pt

#let sans-font = ("Segoe UI", "Noto Sans SC", "Microsoft YaHei", "Arial")
#let mono-font = ("Cascadia Code", "Consolas", "DejaVu Sans Mono")

#set page(width: 216pt, height: 258pt, margin: 0pt, fill: bg)
#set text(font: sans-font, size: 9pt, fill: ink)

#let seg(p1, p2, stroke: border + fine) = place(top + left,
  line(start: p1, end: p2, stroke: stroke)
)

#let node(p, r: 5pt, fill: bg, stroke: sec + 0.9pt) = place(
  top + left,
  dx: p.at(0) - r,
  dy: p.at(1) - r,
  circle(radius: r, fill: fill, stroke: stroke),
)

#let chevron(from, to, back: 9pt, len: 5.5pt, half: 2.3pt, fill: accent) = {
  let dx = (to.at(0) - from.at(0)) / 1pt
  let dy = (to.at(1) - from.at(1)) / 1pt
  let dist = calc.sqrt(dx * dx + dy * dy)
  let ux = dx / dist
  let uy = dy / dist
  let tip-x = to.at(0) - ux * back
  let tip-y = to.at(1) - uy * back
  let base-x = tip-x - ux * len
  let base-y = tip-y - uy * len
  let px = -uy * half
  let py = ux * half
  place(top + left, polygon(
    fill: fill,
    (tip-x, tip-y),
    (base-x + px, base-y + py),
    (base-x - px, base-y - py),
  ))
}

#let label-at(x, y, body, color: muted, size: 7.5pt, font: mono-font, weight: "regular") = place(
  top + left,
  dx: x,
  dy: y,
  text(font: font, size: size, fill: color, weight: weight)[#body],
)

// Corner registration marks
#let reg = stroke(paint: edge, thickness: 0.5pt)
#seg((10pt, 15pt), (10pt, 10pt), stroke: reg)
#seg((10pt, 10pt), (15pt, 10pt), stroke: reg)
#seg((201pt, 10pt), (206pt, 10pt), stroke: reg)
#seg((206pt, 10pt), (206pt, 15pt), stroke: reg)
#seg((10pt, 243pt), (10pt, 248pt), stroke: reg)
#seg((10pt, 248pt), (15pt, 248pt), stroke: reg)
#seg((201pt, 248pt), (206pt, 248pt), stroke: reg)
#seg((206pt, 243pt), (206pt, 248pt), stroke: reg)

// Header folio
#if titled {
  label-at(16pt, 15pt, "01", color: accent, size: 8.5pt)
  place(top + right, dx: -16pt, dy: 15pt,
    text(font: mono-font, size: 8pt, fill: muted, tracking: 0.08em)[SERIES I]
  )
  seg((16pt, 33pt), (200pt, 33pt), stroke: border + 0.75pt)
}

// Coordinate datum crosshairs & subtle dot grid
#let datum = stroke(paint: border, thickness: 0.5pt, dash: (2pt, 4pt))
#seg((16pt, 115pt), (200pt, 115pt), stroke: datum)
#seg((108pt, 44pt), (108pt, 184pt), stroke: datum)
#for gx in range(5) {
  for gy in range(4) {
    let px = 36pt + gx * 36pt
    let py = 62pt + gy * 34pt
    place(top + left, dx: px - 0.55pt, dy: py - 0.55pt,
      circle(radius: 0.55pt, fill: edge.transparentize(45%))
    )
  }
}

// Graph coordinates
#let s0 = (38pt, 152pt)
#let s1 = (82pt, 122pt)
#let s2 = (138pt, 115pt)
#let goal = (176pt, 115pt)
#let n1 = (82pt, 78pt)
#let n2 = (142pt, 72pt)
#let n3 = (114pt, 150pt)

// Neutral dependency edges
#let neutral-edge = stroke(paint: edge, thickness: 0.8pt)
#let dashed-edge = stroke(paint: edge, thickness: 0.7pt, dash: (2.5pt, 2.5pt))
#seg(s0, n1, stroke: neutral-edge)
#seg(n1, n2, stroke: neutral-edge)
#seg(n2, goal, stroke: neutral-edge)
#seg(n1, n3, stroke: neutral-edge)
#seg(n3, goal, stroke: neutral-edge)
#seg(s0, n3, stroke: neutral-edge)
#seg(s1, n2, stroke: dashed-edge)

// Single terracotta verified execution path
#let active-stroke = stroke(paint: accent, thickness: emphasis)
#seg(s0, s1, stroke: active-stroke)
#seg(s1, s2, stroke: active-stroke)
#seg(s2, goal, stroke: active-stroke)
#chevron(s0, s1, back: 8.5pt)
#chevron(s1, s2, back: 8.5pt)
#chevron(s2, goal, back: 11pt)

// Neutral nodes
#node(n1, r: 4.8pt, fill: bg, stroke: sec + 0.85pt)
#node(n2, r: 4.8pt, fill: bg, stroke: sec + 0.85pt)
#node(n3, r: 4.8pt, fill: bg, stroke: sec + 0.85pt)

// Active path nodes & goal target reticle
#node(s0, r: 5pt, fill: bg, stroke: ink + strong)
#node(s1, r: 5pt, fill: bg, stroke: accent + 1.1pt)
#node(s2, r: 5pt, fill: bg, stroke: accent + 1.1pt)
#node(goal, r: 10.5pt, fill: none, stroke: accent-soft + 0.7pt)
#node(goal, r: 5.5pt, fill: bg, stroke: accent + 1.15pt)
#node(goal, r: 2.2pt, fill: accent, stroke: none)

// Node labels
#label-at(33pt, 161pt, "s₀", color: muted)
#label-at(77pt, 131pt, "s₁", color: sec)
#label-at(133pt, 124pt, "s₂", color: sec)
#label-at(173pt, 129pt, "g", color: accent)

// Footer title block
#if titled {
  seg((16pt, 194pt), (200pt, 194pt), stroke: border + 0.75pt)
  label-at(16pt, 204pt, "智能体与技能图谱", color: ink, size: 13pt, font: sans-font, weight: "semibold")
  label-at(16pt, 224pt, "AGENTS & SKILL GRAPHS", color: muted, size: 7.5pt, font: mono-font)
  label-at(16pt, 238pt, "TOPOLOGY · 1 ACTIVE PATH", color: sec, size: 7pt, font: mono-font)
}
