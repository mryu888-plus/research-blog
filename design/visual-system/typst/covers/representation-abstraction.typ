// ZEN 系列封面 03：表示与抽象（独立原生 Typst 0.15.1 模板，无需外部包）
// 浅色导出：typst compile representation-abstraction.typ representation-abstraction.svg
// 深色导出：typst compile --input theme=graphite representation-abstraction.typ representation-abstraction-dark.svg
// 纯图版（不含文字标题）：typst compile --input titled=false representation-abstraction.typ plate.svg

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
  label-at(16pt, 15pt, "03", color: accent, size: 8.5pt)
  place(top + right, dx: -16pt, dy: 15pt,
    text(font: mono-font, size: 8pt, fill: muted, tracking: 0.08em)[SERIES III]
  )
  seg((16pt, 33pt), (200pt, 33pt), stroke: border + 0.75pt)
}

// Bottom Plane: Raw Input Space X (with isometric 4x4 grid)
#place(top + left, polygon(
  fill: surface,
  stroke: edge + 0.9pt,
  (108pt, 132pt), (174pt, 154pt), (108pt, 176pt), (42pt, 154pt),
))
#let grid-stroke = edge.transparentize(40%) + 0.6pt
#seg((75pt, 143pt), (141pt, 165pt), stroke: grid-stroke)
#seg((91.5pt, 137.5pt), (157.5pt, 159.5pt), stroke: grid-stroke)
#seg((58.5pt, 148.5pt), (124.5pt, 170.5pt), stroke: grid-stroke)
#seg((141pt, 143pt), (75pt, 165pt), stroke: grid-stroke)
#seg((124.5pt, 137.5pt), (58.5pt, 159.5pt), stroke: grid-stroke)
#seg((157.5pt, 148.5pt), (91.5pt, 170.5pt), stroke: grid-stroke)

// Middle Plane: Latent Representation Z (reduced clusters)
#place(top + left, polygon(
  fill: surface.transparentize(12%),
  stroke: sec + 0.9pt,
  (108pt, 94pt), (166pt, 114pt), (108pt, 134pt), (50pt, 114pt),
))
#place(top + left, dx: 78pt, dy: 109.5pt,
  ellipse(width: 20pt, height: 9pt, fill: none, stroke: muted + 0.7pt)
)
#place(top + left, dx: 118pt, dy: 109.5pt,
  ellipse(width: 20pt, height: 9pt, fill: none, stroke: muted + 0.7pt)
)

// Top Plane: Quotient Equivalence Space X / ~
#place(top + left, polygon(
  fill: surface.transparentize(8%),
  stroke: ink + strong,
  (108pt, 58pt), (156pt, 75pt), (108pt, 92pt), (60pt, 75pt),
))

// Single terracotta vertical invariant axis piercing all three strata
#seg((108pt, 48pt), (108pt, 180pt), stroke: stroke(paint: accent, thickness: emphasis, cap: "round"))

// Intersection rings at each stratum
#for (cy, sw) in ((154pt, 1pt), (114pt, 1pt), (75pt, 1.15pt)) {
  place(top + left, dx: 102pt, dy: cy - 2.6pt,
    ellipse(width: 12pt, height: 5.2pt, fill: bg, stroke: accent + sw)
  )
}
#place(top + left, dx: 105.8pt, dy: 72.8pt,
  circle(radius: 2.2pt, fill: accent)
)

// Strata labels
#label-at(162pt, 70pt, "X / ~", color: muted)
#label-at(171pt, 109pt, "Z", color: muted)
#label-at(178pt, 149pt, "X", color: muted)
#label-at(114pt, 42pt, "~", color: accent, size: 8.5pt)

// Footer title block
#if titled {
  seg((16pt, 194pt), (200pt, 194pt), stroke: border + 0.75pt)
  label-at(16pt, 204pt, "表示与抽象", color: ink, size: 13pt, font: sans-font, weight: "semibold")
  label-at(16pt, 224pt, "REPRESENTATION", color: muted, size: 7.5pt, font: mono-font)
  label-at(16pt, 238pt, "3 STRATA · INVARIANT ~", color: sec, size: 7pt, font: mono-font)
}
