# T119 — HTML print: forced breaks and line-edge compensation

**Status: done (branch `claude/m9-defaults`, 2026-12-03).** Size S. Built under D18 (no shift)
as the coordinator's C93–C96, open to the owner's veto (design.md §0.4, T119's paragraph; R13's
T119 record). No shift (C93): c stays per style as design.md exception 11, which now lists layer
0's c in print and on screen; `src/html/design.rs` is unchanged and `line_shift` stays the
furniture's c (C59). `print.css`'s second print block gains one rule (C94): `margin-top: 0` on
the block after a `.page-break` or after a div whose last child is the break, unless that holder
is `.no-print` (hidden in print, it forces no break), on its first child and that child's first
child when they are block elements (a table's or a listing's `figcaption` and a definition
list's `dt` among them; the list spares a display equation's inner math), and on the first block
of each column of a `.columns` grid; its specificity, (0,3,0), is above every design rule that
spaces a block from above, all below (0,2,0). A theme that keeps `.page-break` from breaking in
print must override the rule too (html-output.md, the theme README). A printed `.cell-prompt` is
`text-align: start` (C95): case-o2's prompts under `lang = "ar"` print at the right margin
(−0.36 pt, as body text), where they stood 417.57 pt from it. Tests (C96):
`tests/default_theme.rs` (added to this task's files; the rule's selectors, that it is print's
only top-margin rule, the prompt's `start`; `tables_are_booktabs_like` skips the break rule) and
`tests/html_design.rs` (the rule's matches on rendered HTML with `scraper`, captions, a term and
a `.no-print` holder included, and every design rule with a top margin below (0,2,0), a
caption's and a term's space before included); `tests/html_tables.rs`'s table lines of the theme
gain the rule's two element lists, and `tests/snapshots/html_design__letter_theme.snap` takes the
new print block. The harness adds `t119/b1`, `t119/b2` and `t119/b3` (30 pt before captions and
terms) and records p5 and p6 again.

Measured (Chrome 158.0.8127.107, 25 mm margins; first printed baseline after a forced break,
print / PDF): paragraph, lists, quote, definition list, `spaced` div 82.50 / 80.70; H1 89.25 /
89.19 (130.50 before); H2 85.50 / 85.17 (117.75); H3 82.50 / 82.49 (108.75); table caption and
listing 81.75 / 79.81 (101.25); code and cell 90.75 / 89.18; image caption 162.75 / 160.75
(182.25): all within 0.5 pt after c. Just outside, by Chrome's whole-pixel `@page` margin (25 mm
= 94.488 px → 94, the page area 0.366 pt high) and the 0.75 pt grid, design.md exception 50: a
table without a caption 89.25 / 87.70 (−0.62 after c), a callout 91.50 / 90.05 (−0.72), the
paragraph after a rule 105.00 / 103.45 (−0.62) and a display equation 78.00 / 78.74 (−0.73, by
hand), which also prints a sliver of its tallest glyph at the previous page's foot, as at a
natural page top before T119. p5's and p6's page-2 tops: 39.00 / 39.02 and 42.75 / 42.15 (from
56.25 and 54.75). The harness: 67 tables as recorded, 1796 rows compared, 27 outside tolerance
(b1's two and b2's three under exception 50, b3 none, and the 22 recorded before). The check on
two device pixels per CSS px ran emulated in headless Chrome 158: 452 probed lines of 12 harness
documents identical at one and two, and Chrome rounds in CSS px; a real Retina screen was not
read. Acceptance 1 is met within 0.5 pt, or within exception 50 for those four kinds, under
layer 0 and under b3's spaced captions and term; acceptance 2 does not apply (no shift).

Review fixes (2026-12-03): `figcaption` and `dt` joined the element list (a design that gives
`Table Caption`, `Caption` or `Definition Term` a space before kept it after a forced break in
print only, 29.63 pt low with 30 pt; b3 prints them at 81.75 and 82.50, the layer-0 tops); the
holder skips `.no-print` (a `.no-print` div ending in a break made the next heading lose its
space mid-page, 37.50 pt from the paragraph before instead of 65.25); html-output.md's contract
and the theme README say that a theme which stops `.page-break` from breaking must override the
rule; design.md exception 50 states that a forced break ending the document gives the PDF and
Word an empty last page and printed HTML none (pre-existing; `{pages}` prints one lower), and
the harness doc that such a page's row is not compared; b1 has 17 kinds of first block, not 18.
Gates after the fixes: `cargo fmt --check`, clippy and `cargo doc` with `-D warnings` and
`cargo build --release` clean; `cargo test`: 123 result lines, 2513 passed, 0 failed, 3
ignored; `run.py --check`: 67 documents as expected; the harness's unit tests 81 and 21.

**Follow-up (2026-12-03).** design.md §0.4's "Follow-up to T118 and T119" settles three of the
four items this task left open. A `:::pagebreak` with no rendered block after it makes no page
and warns `page-break-trailing` (D66; a `.typ` source's own PDF keeps a strong break's page,
exception 51, and a break before an empty contents still makes a page in the PDF and Word,
exception 53, retired by D68), and one inside a container the PDF cannot break is the error
`page-break-in-container` (D67),
both from one pass in `prepare` (C98), so exception 50 loses both clauses. The PDF reads a
table's or a listing's caption's and a definition term's space before (C97) and an image
caption's space after (C105), and HTML drops a caption's or a term's space at a quote's or a
spaced div's top as the PDF does (C106; Word keeps it, exception 52). `notebook.css`'s screen
prompts stay as they were. The harness adds t119/b4 and b5: 70 tables, 1863 rows compared, 32
outside tolerance.

| | |
|---|---|
| Milestone | M9 |
| Size | S, or M if D18 chooses the shift (built: S, no shift) |
| Depends on | T118 (and decision D18) |
| Parallel-safe with | nothing: the only task of wave 39 |
| Files you own | `assets/themes/default/styles/print.css` (the rule after a forced break); `src/html/design.rs` (the per-style shift, and the forced-break rule where it depends on c); `tests/html_design.rs`; `tests/default_theme.rs` (added at hand-off, C96: print.css's tests live there) |

## Goal
Two HTML print details. After a forced page break, the first printed baseline sits where the
PDF's does. And, if D18 chooses it, each HTML style carries a paint-time shift `top: −c` so that
screen gaps equal Word's model; otherwise c per style is stated as design.md §0.4's
exception 11 and this task only fixes the forced break.

## Read first
- `docs/spec/design.md` §0.3 ("Agreement"), §0.4 (exception 11)
- `docs/research/R13-single-source-defaults.md` §3.2 (HTML line edges, probe residual)

## API to implement
None: the shift is generated from each style's size, line height and the shipped metrics: T106's
`src/design/metrics.toml` holds, per family, the hhea and OS/2 typo and win ascent and descent
that Chrome uses, besides s and A.

## Steps
1. A rule for the first block after `.page-break`: static in `print.css` where it does not depend
   on c, generated by `src/html/design.rs` from T106's metrics where it does.
2. If D18 compensates: generate c per style and write `position: relative; top: −c`, on an
   inner element for bordered or filled blocks.
3. Tests in `tests/html_design.rs`.

## Acceptance criteria
1. After a forced break, the first printed baseline equals the PDF's plus the first block's c
   within 0.5 pt without D18's shift, or the PDF's within 0.5 pt with it (T102's harness). At
   D3 = 1.6, c is about (1.6 − 1.424)/2 × 11 ≈ 0.97 pt for Source Sans 3, more for Libertinus
   Serif or Calibri.
2. If D18 compensates: the screen-layout gaps of the harness's reference documents equal Word's
   model within 0.1 pt.
3. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- Printed HTML's 0.75 pt baseline grid (print gains the mean, not each gap).
- CSS `text-box-trim` and `text-box-edge`, untested in Chrome.

## Hints (verified)
- `print.css:5` at main: `.page-break { display: block; break-after: page; }` inside
  `@media print`.
- Chrome puts a baseline at round(ascent in px) + floor(half-leading in px) below the box top,
  in CSS px of 0.75 pt (R13 §3.2, probe residual). A relative shift moves paint, not boxes.
- c depends on the platform's metrics source: hhea on macOS; on Windows the win metrics unless
  `USE_TYPO_METRICS` is set. Source Sans 3's hhea and typo metrics agree (1024/−400), its win
  metrics do not (934/288) (R13 §3.2).

## From T115 (2026-11-28)
- Footnote Text (10 pt) and Bibliography (10.5 pt) have their own c. Screen gaps that cross a style change carry the difference: case-u's Heading 1 → first entry is 32.19 pt on screen and 30.00 after c against the PDF's 30.01, its last paragraph → Bibliography heading 65.34 on screen and 67.09 after c (`tests/xfmt/expected/case-u.txt`); gaps within one style (note → note 21.48, entry → entry 24.66) need no shift. Printed notes sit on the 0.75 pt grid (21.00 or 21.75 for the PDF's 21.50), and printed bibliography text starts 0.37 pt left of the design's x (20.63 for 21.00), like every printed line.

## From T116 (2026-11-29)
- Printed furniture already shifts by c (C59): a margin box's near edge is the offset less c for a header and plus c for a footer, with c from `line_shift` (`src/html/design.rs`: round(ascent) + floor(half-leading) CSS px from `metrics.toml`'s `hhea`, less the line box's ascent; 1.401 pt at 8.5 pt / 1.6, 2.166 pt at 11 pt / 1.6; Calibri's metrics for a family the bundled metrics lack). T119's c for body lines should share that function or replace it in both places. The far margin follows the slot's tallest column with 1 pt to spare (`BOX_SLACK`) and may be negative (exception 37); a rule's padding is 0.3em − c − w/2.
- Print rows, against the PDF: the page number 800.25 / 800.46 (25 mm margins), 824.25 / 824.49 (p1–p10), 822.00 / 821.72 (case-z); case-x's header 43.50 / 43.85 and footer lines 794.25 / 793.94 and 807.75 / 807.54; case-x3's image-led header 81.00 / 80.70 (`tests/xfmt/expected/`). All are within T116's 0.5 pt for print and on Chrome's 0.75 pt grid.
- `print = "fixed"` has limits of its own (design.md exception 9): the repeated `rest` box is `position: fixed`, so its offset counts from the `@page` margin's inner edge, it prints on page 1 too, and its placeholders print as `1`. The built-in page number prints as margin boxes in either mode. Screen HTML draws no slot to which no layer above layer 0 gives content, the built-in number trimmed by an empty `first` or `rest` included (D40, exception 10); a user's slot shows on screen with `{page}` and `{pages}` as `1`.
- Printed HTML fills the sheet with `colors.background` (`@page { background-color }` and `print-color-adjust: exact`, C60) when the key is set; the screen keeps `body`'s fill (D42).

## From T117 (2026-12-02)
- `print.css` changed (D45): `h1, h2, h3 { break-after: avoid; }` and the blanket
  `figure, table, pre, .callout, .equation, .cell, li { break-inside: avoid; }` are gone; it now
  has `figure.kind-image, figure.kind-other, .equation { break-inside: avoid; }` and
  `.callout-title, .cell-prompt, figcaption:first-child, thead { break-after: avoid; }`, with
  `.page-break` on line 3. Headings and the other kept blocks keep through the design CSS's
  `break-inside: avoid` and `break-after: avoid` from their styles' keep keys (D44).
- Printed page tops after a kept block moves (the keep probes, `tests/xfmt/keep/`): 82.50 against
  the PDF's 80.70 for a body line, 89.25 against 87.70 for a repeated table head row, 81.75
  against 79.81 for a listing caption. Residuals T119 may meet: k5b's head row at page 2's top
  (`Pr-0.62`, as case-s's top row), k8's callout at page 3's top (`Pr-0.72`, exception 23), and
  k9, a div kept together taller than a page, which print moves to page 2 where the PDF breaks it
  in place (exception 3).

## From T118 (2026-12-03)
- `print.css` lost `p { orphans: 3; widows: 3; }` (D59). Widows and orphans now come from the
  design CSS's one `html{}` rule (`typography_rules`, `src/html/design.rs`, C84), 2 and 2 at
  layer 0, with `hyphens`, `font-kerning` and `font-variant-ligatures`. The printed margin boxes
  inherit it; their `font` shorthand is followed by `font-kerning:inherit` and
  `font-variant-ligatures:inherit`. t118's l3 and l3b put PA3, PB5, PC1 and PD6 on the PDF's
  pages in print; the three-line rule had moved PA3 and PB5.
- The forced break is unchanged (`.page-break`, `print.css:3`). l3 and l3b cross one
  (`::: pagebreak`), and print breaks where the PDF does.
- A right-to-left document (`lang` in Typst's list: ar, dv, fa, he, ks, pa, ps, sd, ug, ur, yi)
  has `dir="rtl"` on `<html>` (the template's `dir`, from `src/html/context.rs`; C82). The design
  CSS's sides are logical properties (D62), so they render as before left to right and from the
  right margin in `ar`. Probe p2's `ar`, PDF / print: text starts 0.00 / −0.36 pt from the right
  margin, the bullet 18.14 / 17.77, the number 14.47 / 14.09, and the code text 9.50 / 9.65 pt in
  from the left margin. If T119 corrects x as well as c, the correction must follow the line's
  direction. The furniture stays physical: footer lines at the left, right lines at the right.
- `print.css`'s `.cell-prompt { text-align: left; }` is still a physical side and was not
  measured right to left.
- Scripts no longer grow a printed line: `sup` and `sub` have `line-height: 0` and a length
  `vertical-align` (C87). l2's pitch is 30.00 pt in print against the PDF's 30.25; it was 33.08.

## Before hand-off
- D18 decided (state c per style as exception 11, or generate the shift).
- The coordinator generates c per style from §3.2's probe and checks it on a screen with two
  device pixels per CSS px.
