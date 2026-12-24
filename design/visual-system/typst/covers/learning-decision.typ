// ZEN 系列封面 02：学习与决策（独立原生 Typst 0.15.1 模板，无需外部包）
// 浅色导出：typst compile learning-decision.typ learning-decision.svg
// 深色导出：typst compile --input theme=graphite learning-decision.typ learning-decision-dark.svg
// 纯图版（不含文字标题）：typst compile --input titled=false learning-decision.typ plate.svg

#let dark = sys.inputs.at("theme", default: "paper") == "graphite"
#let titled = sys.inputs.at("titled", default: "true") == "true"

#let bg = if dark { rgb("#121213") } else { rgb("#f8f7f4") }
#let border = if dark { rgb("#2c2c30") } else { rgb("#deddd8") }
#let edge = if dark { rgb("#424247") } else { rgb("#bcbcc4") }
#let ink = if dark { rgb("#ededee") } else { rgb("#242427") }
#let sec = if dark { rgb("#aaaab2") } else { rgb("#5e5e68") }
#let muted = if dark { rgb("#92929b") } else { rgb("#666670") }
#let accent = if dark { rgb("#de8b82") } else { rgb("#9d4941") }
#let accent-soft = accent.transparentize(45%)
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
  label-at(16pt, 15pt, "02", color: accent, size: 8.5pt)
  place(top + right, dx: -16pt, dy: 15pt,
    text(font: mono-font, size: 8pt, fill: muted, tracking: 0.08em)[SERIES II]
  )
  seg((16pt, 33pt), (200pt, 33pt), stroke: border + 0.75pt)
}

// Left vertical elevation scale axis
#seg((22pt, 54pt), (22pt, 176pt), stroke: border + 0.7pt)
#for (y, w) in ((62pt, 5pt), (88pt, 3.5pt), (114pt, 5pt), (140pt, 3.5pt), (166pt, 5pt)) {
  seg((22pt, y), (22pt + w, y), stroke: muted + 0.65pt)
}

// Asymmetric topographic value contours centered around policy optimum (135pt, 96pt)
#place(top + left, curve(
  stroke: border + 0.75pt,
  curve.move((44pt, 166pt)),
  curve.cubic((34pt, 118pt), (66pt, 56pt), (134pt, 50pt)),
  curve.cubic((184pt, 46pt), (198pt, 86pt), (184pt, 128pt)),
  curve.cubic((170pt, 168pt), (96pt, 186pt), (44pt, 166pt)),
  curve.close(mode: "straight"),
))
#place(top + left, curve(
  stroke: edge + 0.85pt,
  curve.move((62pt, 150pt)),
  curve.cubic((54pt, 114pt), (80pt, 68pt), (134pt, 62pt)),
  curve.cubic((172pt, 58pt), (182pt, 88pt), (170pt, 120pt)),
  curve.cubic((158pt, 150pt), (102pt, 164pt), (62pt, 150pt)),
  curve.close(mode: "straight"),
))
#place(top + left, curve(
  stroke: muted + 0.75pt,
  curve.move((84pt, 132pt)),
  curve.cubic((80pt, 106pt), (98pt, 76pt), (135pt, 72pt)),
  curve.cubic((160pt, 70pt), (166pt, 90pt), (156pt, 112pt)),
  curve.cubic((146pt, 134pt), (110pt, 142pt), (84pt, 132pt)),
  curve.close(mode: "straight"),
))
#place(top + left, curve(
  stroke: ink.transparentize(25%) + 0.9pt,
  curve.move((106pt, 114pt)),
  curve.cubic((104pt, 98pt), (116pt, 82pt), (136pt, 80pt)),
  curve.cubic((150pt, 79pt), (154pt, 90pt), (147pt, 104pt)),
  curve.cubic((140pt, 116pt), (118pt, 120pt), (106pt, 114pt)),
  curve.close(mode: "straight"),
))
#place(top + left, dx: 125pt, dy: 88.5pt,
  rotate(-14deg, ellipse(width: 20pt, height: 15pt, fill: none, stroke: ink + 0.85pt))
)

// Single terracotta optimal policy trajectory
#place(top + left, curve(
  stroke: stroke(paint: accent, thickness: emphasis, cap: "round"),
  curve.move((40pt, 168pt)),
  curve.cubic((58pt, 148pt), (76pt, 144pt), (96pt, 124pt)),
  curve.cubic((112pt, 108pt), (120pt, 100pt), (135pt, 96pt)),
))

// Start point x0
#place(top + left, dx: 37pt, dy: 165pt,
  circle(radius: 3pt, fill: bg, stroke: ink + strong)
)

// Optimum crosshair reticle & dot
#seg((135pt, 84pt), (135pt, 108pt), stroke: accent-soft + 0.75pt)
#seg((123pt, 96pt), (147pt, 96pt), stroke: accent-soft + 0.75pt)
#place(top + left, dx: 131.6pt, dy: 92.6pt,
  circle(radius: 3.4pt, fill: accent)
)

// Labels with clean knockout behind pi*
#label-at(35pt, 174pt, "x₀", color: muted)
#place(top + left, dx: 147pt, dy: 73pt,
  box(fill: bg, inset: (x: 2.5pt, y: 1pt), radius: 1.5pt,
    text(font: mono-font, size: 8pt, fill: accent)[π\*]
  )
)

// Footer title block
#if titled {
  seg((16pt, 194pt), (200pt, 194pt), stroke: border + 0.75pt)
  label-at(16pt, 204pt, "学习与决策", color: ink, size: 13pt, font: sans-font, weight: "semibold")
  label-at(16pt, 224pt, "LEARNING & DECISION", color: muted, size: 7.5pt, font: mono-font)
  label-at(16pt, 238pt, "CONTOUR FIELD · POLICY π*", color: sec, size: 7pt, font: mono-font)
}
