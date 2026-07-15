// Test transformations.

--- transform-tex-logo paged ---
// Test creating the TeX and XeTeX logos.
#let size = 11pt
#let tex = {
  [T]
  h(-0.14 * size)
  box(move(dy: 0.22 * size)[E])
  h(-0.12 * size)
  [X]
}

#let xetex = {
  [X]
  h(-0.14 * size)
  box(scale(x: -100%, move(dy: 0.26 * size)[E]))
  h(-0.14 * size)
  [T]
  h(-0.14 * size)
  box(move(dy: 0.26 * size)[E])
  h(-0.12 * size)
  [X]
}

#set text(font: "New Computer Modern", size)
Neither #tex, \
nor #xetex!

--- transform-rotate-and-scale paged ---
// Test combination of scaling and rotation.
#set page(height: 80pt)
#align(center + horizon,
  rotate(20deg, scale(70%, image("/assets/images/tiger.jpg")))
)

--- transform-rotate-origin paged ---
// Test setting rotation origin.
#rotate(10deg, origin: top + left,
  image("/assets/images/tiger.jpg", width: 50%)
)

--- transform-scale-origin paged ---
// Test setting scaling origin.
#let r = rect(width: 100pt, height: 10pt, fill: forest)
#set page(height: 65pt)
#box(scale(r, x: 50%, y: 200%, origin: left + top))
#box(scale(r, x: 50%, origin: center))
#box(scale(r, x: 50%, y: 200%, origin: right + bottom))

--- transform-rotate paged ---
// Test that rotation impact layout.
#set page(width: 200pt)
#set rotate(reflow: true)

#let one(angle) = box(fill: aqua, rotate(angle)[Test Text])
#for angle in range(0, 360, step: 15) {
  one(angle * 1deg)
}

--- transform-rotate-180deg paged ---
// Test that rotation impact layout.
#set page(width: 200pt)
#set rotate(reflow: true)

#let one(angle) = box(fill: aqua, rotate(angle)[Test Text\ Test Text])
#one(0deg)
#one(180deg)

- #one(0deg)
- #one(180deg)

--- transform-rotate-relative-sizing paged ---
// Test relative sizing in rotated boxes.
#set page(width: 200pt, height: 200pt)
#set text(size: 32pt)
#let rotated(body) = box(rotate(
  90deg,
  box(stroke: 0.5pt, height: 20%, clip: true, body)
))

#set rotate(reflow: false)
Hello #rotated[World]!\

#set rotate(reflow: true)
Hello #rotated[World]!

--- transform-scale paged ---
// Test that scaling impacts layout.
#set page(width: 200pt)
#set text(size: 32pt)
#let scaled(body) = box(scale(
  x: 20%,
  y: 40%,
  body
))

#set scale(reflow: false)
Hello #scaled[World]!

#set scale(reflow: true)
Hello #scaled[World]!

--- transform-scale-relative-sizing paged ---
// Test relative sizing in scaled boxes.
#set page(width: 200pt, height: 200pt)
#set text(size: 32pt)
#let scaled(body) = box(scale(
  x: 60%,
  y: 40%,
  box(stroke: 0.5pt, width: 30%, clip: true, body)
))

#set scale(reflow: false)
Hello #scaled[World]!\

#set scale(reflow: true)
Hello #scaled[World]!

--- transform-scale-abs-and-auto paged ---
// Test scaling by absolute lengths and auto.
#set page(width: 200pt, height: 200pt)
#let cylinder = image("/assets/images/cylinder.svg")

#cylinder
#scale(x: 100pt, y: 50pt, reflow: true, cylinder)
#scale(x: auto, y: 50pt, reflow: true, cylinder)
#scale(x: 100pt, y: auto, reflow: true, cylinder)
#scale(x: 150%, y: auto, reflow: true, cylinder)

--- transform-skew paged ---
// Test skewing along one axis.
#set page(width: 100pt, height: 60pt)
#set text(size: 12pt)
#let skewed(body) = box(skew(ax: -30deg, body))

#set skew(reflow: false)
Hello #skewed[World]!

#set skew(reflow: true)
Hello #skewed[World]!

--- transform-skew-both-axes paged ---
// Test skewing along both axes.
#set page(width: 100pt, height: 250pt)
#set text(size: 12pt)
#let skewed(angle) = box(skew(ax: 30deg, ay: angle)[Some Text])

#set skew(reflow: true)
#for angle in range(-30, 31, step: 10) {
  skewed(angle * 1deg)
}

--- transform-skew-origin paged ---
// Test setting skewing origin.
#set page(width: 100pt, height:40pt)
#set text(spacing: 20pt)
#let square = square.with(width: 8pt)
#let skew-square(origin) = box(place(square(stroke: gray))
  + place(skew(ax: -30deg, ay: -30deg, origin: origin, square())))
#skew-square(center+horizon)
#skew-square(bottom+left)
#skew-square(top+right)
#skew-square(horizon+right)

--- transform-skew-relative-sizing paged ---
// Test relative sizing in skewed boxes.
#set page(width: 100pt, height: 60pt)
#set text(size: 12pt)
#let skewed(body) = box(skew(
  ax: 30deg,
  box(stroke: 0.5pt, width: 30%, clip: true, body)
))

#set skew(reflow: false)
Hello #skewed[World]!\

#set skew(reflow: true)
Hello #skewed[World]!

--- transform-combinations paged ---
#block[
  #rect(width: 10pt, height: 10pt)
  #block(inset: 10pt)[
    #rect(width: 10pt, height: 10pt)
    #rotate(45deg, block(inset: 10pt)[
      #block(inset: 10pt)[
        #rect(width: 10pt, height: 10pt)
        Hello world
        #rect(width: 10pt, height: 10pt, radius: 10pt)
        #rotate(45deg, block(inset: 10pt)[
          #rect(width: 10pt, height: 10pt, radius: 10pt)
          #rect(width: 10pt, height: 10pt, radius: 10pt)
        ])
      ]
    ])
  ]
]

--- issue-7872-negative-scale paged ---
#scale(x: -100%, y: -101%)[hey]
#scale(x: -100%, y: -100%)[hey]
#set text(size: -1em)
#scale(x: -100%, y: -100%)[hey]

--- transform-rotate-breakable paged ---
// An opted-in reflowing 90° rotation breaks its content across pages
// (lscape-style), keeping the page orientation. Content that would overflow a
// single page continues on the next one.
#set page(width: 3cm, height: 4cm, margin: 2mm)
#rotate(-90deg, reflow: true, breakable: true, block(breakable: true, lorem(30)))

--- transform-rotate-breakable-partial paged ---
// When the rotated block does not start on a fresh region, it advances to the
// next full region first (so all slices see the full page height).
#set page(width: 3cm, height: 4cm, margin: 2mm)
Intro.
#rotate(-90deg, reflow: true, breakable: true, block(breakable: true, lorem(20)))

--- transform-rotate-breakable-off-by-default paged ---
// Without `breakable: true`, a reflowing 90° rotation stays a single rigid
// frame (which may overflow), preserving the previous behaviour.
#set page(width: 4cm, height: 4cm, margin: 2mm)
#rotate(90deg, reflow: true)[Hello]

--- transform-rotate-breakable-oblique paged ---
// `breakable` has no effect on oblique angles; they stay rigid.
#set page(width: 4cm, height: 4cm, margin: 2mm)
#rotate(30deg, reflow: true, breakable: true)[Hello]

--- issue-6979-rotate-breakable-table paged ---
// Wide table rotated 90° and broken across pages, with a repeating header.
#set page(width: 4cm, height: 5cm, margin: 2mm)
#show table: set block(breakable: true)
#rotate(-90deg, reflow: true, breakable: true, table(
  columns: 3,
  table.header(repeat: true)[N][x2][x3],
  ..range(1, 16).map(n => ([#n], [#(n * 2)], [#(n * 3)])).flatten(),
))

--- transform-rotate-breakable-recto-verso paged ---
// In a two-sided layout, a breakable rotation flips 180° on mirrored pages so
// that rotated tables face outward across the recto/verso spread. Here the
// table spans two pages: the first (recto) keeps the -90° orientation, the
// second (verso) is flipped.
#set page(
  width: 4cm,
  height: 5cm,
  margin: (inside: 8mm, outside: 4mm, y: 3mm),
  binding: left,
)
#show table: set block(breakable: true)
#rotate(-90deg, reflow: true, breakable: true, table(
  columns: 2,
  ..range(1, 26).map(n => ([#n], [#(n * n)])).flatten(),
))

--- transform-rotate-breakable-angles paged ---
// 90deg, 270deg, and 450deg (≡ 90deg) all take the breakable multi path.
#set page(width: 3cm, height: 3cm, margin: 2mm)
#let b = block(breakable: true, lorem(8))
#rotate(90deg, reflow: true, breakable: true, b)
#pagebreak()
#rotate(270deg, reflow: true, breakable: true, b)
#pagebreak()
#rotate(450deg, reflow: true, breakable: true, b)

--- transform-rotate-breakable-in-box paged ---
// A bounded context (here a `box`) cannot break, so the breakable rotation
// falls back to a single rigid frame instead of paginating.
#set page(width: 6cm, height: 3cm, margin: 2mm)
Before #box(rotate(-90deg, reflow: true, breakable: true, [tall])) after.

--- transform-rotate-breakable-no-two-sided paged ---
// `binding` alone, without inside/outside margins, is not a two-sided layout,
// so no verso flip happens: every page keeps the same orientation.
#set page(width: 4cm, height: 5cm, margin: 3mm, binding: left)
#show table: set block(breakable: true)
#rotate(-90deg, reflow: true, breakable: true, table(
  columns: 2,
  ..range(1, 26).map(n => ([#n], [#(n * n)])).flatten(),
))

--- transform-rotate-breakable-binding-right paged ---
// Right binding mirrors on odd pages instead of even, so the flip alternation
// is the opposite of the left-bound recto/verso test.
#set page(
  width: 4cm,
  height: 5cm,
  margin: (inside: 8mm, outside: 4mm, y: 3mm),
  binding: right,
)
#show table: set block(breakable: true)
#rotate(-90deg, reflow: true, breakable: true, table(
  columns: 2,
  ..range(1, 26).map(n => ([#n], [#(n * n)])).flatten(),
))

--- transform-rotate-breakable-footnote paged ---
// Footnotes anchored inside breakable-rotated content reserve space that
// shortens the following regions, which the uniform-height requirement cannot
// represent. This currently errors rather than laying out wrong (see M3).
#set page(width: 5cm, height: 5cm, margin: 3mm)
#show table: set block(breakable: true)
// Error: 1:2-4:3 breakable rotation requires all spanned pages to have the same height
// Hint: 1:2-4:3 footnotes or floats inside the rotated content also reserve page space and are not yet supported here
#rotate(-90deg, reflow: true, breakable: true, table(
  columns: 2,
  ..range(1, 12).map(n => ([#n], [x#footnote[note #n]])).flatten(),
))

--- transform-rotate-breakable-needs-reflow paged empty ---
// Warning: 2-34 `breakable` rotation has no effect without `reflow: true`
// Hint: 2-34 add `reflow: true` to let the rotation break across pages
#rotate(90deg, breakable: true)[]
