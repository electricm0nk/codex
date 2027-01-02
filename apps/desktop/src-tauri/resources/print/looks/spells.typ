// The `spells` look (section 2, the daily spells list). Per class (a row of kind `class`: the class,
// its caster level, any note): one table per spell level. Its heading, repeated after a page break, is
// the level's row (kind `level`: the save DC, the spells per day, the number known, the slot boxes:
// a count, "" for none, or no number for a write-in line); under it the level's spells (rows of kind
// `spell`: name, level, component codes, box count), each on a line of its own, its tick boxes first,
// in two columns. Last, "Spells from items" (rows of kind `item`: the item spell's rule, its uses per
// day): one tick box per daily use.
// A psionic class's row of kind `powers` (its power points per day, powers known "N of M", highest
// power level) prints under its class line with one blank box per power point.
// It formats strings it is given; the boxes are drawn as many as the count string says; it
// computes nothing (NR-2).

#let columns = 2

// The heading stays on the page of the block's first line (`sticky`): never alone at a page's foot.
#let heading-of(b) = block(sticky: true, below: 0.5em, {
  text(size: 12pt, weight: "bold", b.heading)
  v(-0.4em)
  line(length: 100%, stroke: 0.6pt + luma(60))
})

#let caption(t) = text(size: 8pt, weight: "bold", fill: luma(60), t)

#let kind(r) = r.at("kind", default: "")

// How many boxes a row's value asks for: the value when it is a whole number, else none.
#let box-count(r, at: 0) = {
  let per-day = r.values.at(at, default: "")
  if per-day.match(regex("^\d+$")) != none { int(per-day) } else { 0 }
}

#let used-box = box(width: 0.34cm, height: 0.34cm, stroke: 0.5pt + luma(60))

#let boxes-of(n) = range(n).map(_ => used-box).join(h(2pt))

// A level's slot boxes, or a write-in line where the engine states no count.
#let used(r) = {
  let slots = r.values.at(3, default: "")
  if slots == "" { none } else if box-count(r, at: 3) == 0 { box(width: 100%, height: 0.34cm, stroke: (bottom: 0.5pt + luma(60))) } else { boxes-of(box-count(r, at: 3)) }
}

// A level's heading: its DC, spells per day and number known, its slot boxes, any note under them.
#let level-heading(r) = {
  let held = r.values.at(2)
  grid(columns: (auto, 1fr), column-gutter: 0.5cm, align: horizon,
    text(size: 9pt)[*#r.label* · DC #r.values.at(0) · *#r.values.at(1)* per day · #if held.contains("/") [Known / Prepared] else [Known] #held],
    used(r))
  for n in r.notes { block(above: 0.4em, below: 0pt, text(size: 8pt, fill: luma(40), n)) }
}

// A spell's two cells: its boxes, then its name, component codes and tags.
#let spell-cells(r) = {
  let extra = (r.values.at(1, default: ""), r.notes.join(", ")).filter(t => t not in ("", none)).map(t => " (" + t + ")").join()
  let n = box-count(r, at: 2)
  // A line with no box is as high as one with boxes.
  (if n == 0 { box(height: 0.34cm) } else { boxes-of(n) }, text(size: 9pt, r.label + extra))
}

// One spell level: its heading, then its spells in pairs. The heading never stands alone at a page's foot.
#let level-look(heading, spells) = {
  let line = (bottom: 0.6pt + luma(60))
  if spells.len() == 0 { block(width: 100%, above: 0.5em, below: 0.5em, inset: (x: 4pt, y: 3pt), stroke: line, heading) } else {
    block(above: 0.5em, below: 0.5em, table(
      columns: (auto, 1fr) * columns,
      stroke: none,
      inset: (x: 4pt, y: 2pt),
      align: left + horizon,
      table.header(table.cell(colspan: 2 * columns, inset: (x: 4pt, y: 3pt), stroke: line, heading)),
      ..spells.map(spell-cells).flatten(),
    ))
  }
}

// One class: its line, then each spell level with its spells.
#let class-look(rows) = {
  let class = rows.first()
  let levels = rows.filter(r => kind(r) == "level")
  let spells = rows.filter(r => kind(r) == "spell")
  block(sticky: true, below: 0.4em, grid(
    columns: (1fr, auto),
    text(size: 10.5pt, weight: "bold", class.label),
    if class.values.at(0, default: "") != "" { text(size: 9pt)[Caster level *#class.values.at(0)*] },
  ))
  for n in class.notes { block(above: 0.2em, below: 0.3em, text(size: 8pt, fill: luma(40), n)) }
  for r in rows.filter(r => kind(r) == "powers") {
    block(above: 0.2em, below: 0.4em, stack(spacing: 0.3em,
      text(size: 9pt)[#r.label *#r.values.at(0)* · Powers known *#r.values.at(1)* · Highest power level *#r.values.at(2)*],
      boxes-of(box-count(r)),
    ))
  }
  for l in levels { level-look(level-heading(l), spells.filter(r => l.label.ends-with(" " + r.values.at(0)))) }
  // A spell whose level no record states has no level line.
  let unleveled = spells.filter(r => not levels.any(l => l.label.ends-with(" " + r.values.at(0))))
  if unleveled.len() > 0 { level-look(text(size: 9pt, weight: "bold")[Level not stated], unleveled) }
}

#let look(b) = {
  let starts = b.rows.enumerate().filter(((i, r)) => kind(r) == "class").map(((i, r)) => i)
  let ends = starts.slice(calc.min(1, starts.len())) + (b.rows.len(),)
  let classes = starts.zip(ends).map(((s, e)) => b.rows.slice(s, e))
  let boxes = b.rows.filter(r => kind(r) == "level").map(r => box-count(r, at: 3)).sum(default: 0)
  let spell-boxes = b.rows.filter(r => kind(r) == "spell").map(r => box-count(r, at: 2))
  let items = b.rows.filter(r => kind(r) == "item")
  let item-boxes = items.map(box-count).sum(default: 0)
  let power-boxes = b.rows.filter(r => kind(r) == "powers").map(box-count).sum(default: 0)
  block(breakable: true, width: 100%, above: 1em, below: 0.6em)[
    #heading-of(b)
    #for r in b.rows.filter(r => kind(r) == "") { block(below: 0.4em, text(size: 9pt, (r.label, ..r.values).filter(t => t != "").join(" "))) }
    #for (i, rows) in classes.enumerate() {
      if i > 0 { v(0.6em) }
      class-look(rows)
    }
    #if items.len() > 0 {
      block(above: 0.8em, below: 0.3em, sticky: true, text(size: 10.5pt, weight: "bold", "Spells from items"))
      table(
        columns: (1fr, auto),
        stroke: (x, y) => (bottom: 0.4pt + luma(190)),
        inset: (x: 4pt, y: 3pt),
        align: left + horizon,
        ..items.map(r => (text(size: 9pt, r.label), boxes-of(box-count(r)))).flatten(),
      )
    }
    #metadata((boxes: boxes, spell-boxes: spell-boxes, columns: columns, item-boxes: item-boxes, power-boxes: power-boxes)) <spells-look>
  ]
}
