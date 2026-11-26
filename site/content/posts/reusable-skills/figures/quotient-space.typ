// ZEN 精确图形：从原始执行轨迹到可串联技能契约的商空间抽象。
#let dark = sys.inputs.at("theme", default: "paper") == "graphite"
#let bg = if dark { rgb("#121213") } else { rgb("#f8f7f4") }
#let ink = if dark { rgb("#ededee") } else { rgb("#242427") }
#let muted = if dark { rgb("#aaaab2") } else { rgb("#5e5e68") }
#let accent = if dark { rgb("#de8b82") } else { rgb("#9d4941") }
#let fine = 0.6pt
#let strong = 1pt
#let mono-font = ("Cascadia Code", "Consolas", "Liberation Mono", "DejaVu Sans Mono", "Noto Sans CJK SC")

#set page(width: auto, height: auto, margin: 20pt, fill: bg)
#set text(font: ("Arial", "Noto Sans CJK SC", "Microsoft YaHei"), size: 9.2pt, fill: ink)
#set par(leading: 0.65em)

#let mono(s) = text(font: mono-font, size: 8.1pt)[#s]

#let trace-row(tag, body) = box(
  width: 158pt,
  inset: (x: 7pt, y: 5pt),
  radius: 2pt,
  stroke: fine + muted.lighten(20%),
  stack(dir: ttb, spacing: 2.5pt,
    text(size: 8.3pt, weight: "bold")[#tag],
    text(size: 8pt, fill: muted)[#body],
  ),
)

#grid(
  columns: (auto, 150pt, auto),
  column-gutter: 14pt,
  align: horizon,

  // 左：原始轨迹
  box(
    inset: 11pt,
    radius: 3pt,
    stroke: fine + muted,
    stack(dir: ttb, spacing: 7pt,
      text(size: 9.8pt, weight: "bold")[原始轨迹集 $cal(T)$ · 混杂表面差异],
      trace-row([$tau_1$（#mono("pandas")）], [筛年份 → 算单价 → 按地区求均值]),
      trace-row([$tau_2$（#mono("SQL")）], [先算单价、再筛年份（无依赖换序）]),
      trace-row([$tau_3$（含报错重试）], [写错列名报错 → 查表头 → 重跑跑通]),
      trace-row([$tau_4$（不同落点）], [当前任务同得 1 分，但改坏了原表]),
    ),
  ),

  // 中：商映射与组合同余条件
  align(center, stack(dir: ttb, spacing: 6pt,
    box(
      width: 146pt,
      inset: 8.5pt,
      radius: 2.5pt,
      stroke: fine + muted,
      align(left, stack(dir: ttb, spacing: 4.5pt,
        text(size: 8.6pt, weight: "bold")[组合同余判据 $tau_1 tilde tau_2$],
        text(size: 7.9pt, fill: muted)[单看当前任务 $Q^*$ 相等不够（$tau_4$ 接后续步骤会崩）。须同时满足：],
        line(length: 100%, stroke: fine + muted.lighten(35%)),
        text(size: 8pt)[1. 可启动状态一致：$I_(tau_1) = I_(tau_2)$],
        text(size: 8pt)[2. 落点转移一致：$P(s' | s, tau_1) = P(s' | s, tau_2)$],
      )),
    ),
    text(size: 9.5pt, fill: accent, weight: "bold")[商映射 $pi$ →],
  )),

  // 右：可组合技能空间
  box(
    inset: 11pt,
    radius: 3pt,
    stroke: fine + muted,
    stack(dir: ttb, spacing: 8pt,
      text(size: 9.8pt, weight: "bold")[技能空间 $cal(T) slash tilde$ · 带接口契约],
      box(
        width: 166pt,
        inset: 8pt,
        radius: 2.5pt,
        stroke: strong + accent,
        stack(dir: ttb, spacing: 4pt,
          text(size: 8.6pt, weight: "bold", fill: accent)[$[tau_1] = {tau_1, tau_2, tau_3}$],
          text(size: 8pt)[前置条件 #mono("Pre")：含年份、数量、金额列],
          text(size: 8pt)[确定效果 #mono("Eff")：产地区均价表，原表不变],
        ),
      ),
      box(
        width: 166pt,
        inset: 8pt,
        radius: 2.5pt,
        stroke: fine + muted,
        stack(dir: ttb, spacing: 3.5pt,
          text(size: 8.5pt, weight: "bold")[$[tau_4]$（单独归类，不混入 $[tau_1]$）],
          text(size: 8pt, fill: muted)[副作用改写原表，后续拼接行为不同],
        ),
      ),
      text(size: 7.9pt, fill: muted)[满足同余性：$tau_1 tilde tau_1', tau_2 tilde tau_2' => tau_1;tau_2 tilde tau_1';tau_2'$],
    ),
  ),
)
