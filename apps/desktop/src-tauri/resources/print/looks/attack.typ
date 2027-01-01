// The `attack` look (SD-40 E2.1; E2.3 two to a line): Base Attack Bonus, Melee, Ranged (SD-42 E4.20), CMB and CMD,
// each a labelled box, the label first. It formats strings it is given; it computes nothing (NR-2).
// A box is sized for an attack set of four values of two digits (`+20/+15/+10/+5`) on one line; a set
// prints a size smaller than a single value. The look states each set's measured width against its
// box (`attack-look`), so a test sees a set that would not fit.

#import "/looks/section-title.typ": section-title

#let heading-of(b) = section-title(b.heading)

// A value the engine filled, or (an empty string) a ruled write-in box the player fills.
#let value-box(v, width: 100%, height: 0.75cm, size: 11pt) = box(
  width: width, height: height, stroke: 0.6pt + luma(60),
  align(center + horizon, text(size: size, weight: "bold", v)),
)

#let caption(t) = text(size: 8pt, fill: luma(60), t)

// The box's width, and the size a value prints at: an attack set (`+21/+16/+11/+6`) one size smaller.
#let box-width = 2.9cm
#let size-of(v) = if v.contains("/") { 10pt } else { 11pt }

// A row's notes (a rule's words, a condition), under the boxes.
#let notes-of(b) = {
  let notes = b.rows.map(r => r.notes).flatten()
  if notes.len() > 0 {
    v(0.2em)
    stack(spacing: 0.45em, ..notes.map(n => text(size: 8.5pt, fill: luma(40), n)))
  }
}

// Two labelled boxes to a line (Base Attack Bonus and Melee, then CMB and CMD), so the block sits
// low beside the Armor Class on page 1. With an odd count the first row is alone, so Ranged sits
// beside Melee (Base Attack Bonus; Melee, Ranged; CMB, CMD).
#let look(b) = {
  let n = b.value_columns
  let pair = (1fr,) + (box-width,) * n
  block(breakable: false, width: 100%, above: 1em, below: 0.6em)[
    #heading-of(b)
    #grid(
      columns: pair + (0.3cm,) + pair,
      column-gutter: 0.12cm,
      row-gutter: 0.12cm,
      ..(if calc.odd(b.rows.len()) { (b.rows.slice(0, 1),) + b.rows.slice(1).chunks(2) } else { b.rows.chunks(2) }).map(two => {
        let cells = ()
        for (i, r) in two.enumerate() {
          if i > 0 { cells.push([]) }
          cells.push(align(horizon, text(size: 9pt, weight: "bold", r.label)))
          cells += r.values.map(v => value-box(v, height: 0.6cm, size: size-of(v)))
        }
        if two.len() == 1 { cells += ([],) * (1 + 1 + n) }
        cells
      }).flatten(),
    )
    #notes-of(b)
    #context {
      let sets = b.rows.map(r => r.values).flatten().filter(v => v.contains("/"))
      let measured = sets.map(v => {
        let width = measure(text(size: size-of(v), weight: "bold", v)).width
        (text: v, width: width / 1pt, room: box-width / 1pt, fits: width <= box-width)
      })
      [#metadata((sets: measured)) <attack-look>]
    }
  ]
}
