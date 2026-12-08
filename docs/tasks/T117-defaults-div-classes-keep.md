# T117 — Div-class styles, weights and keep rules

**Status: done (branch `claude/m9-defaults`, 2026-12-02).** Built as D44–D52, taken as
recommended (the owner said continue), and the coordinator's C68–C81 set it out (design.md §0.4,
T117's paragraph): layer 0's `center`, `left`, `right` (`align`), `small` (0.85em, 9.5 pt) and
`large` (1.25em, 14 pt) styles under the new `DIV_CLASSES` bit, with theme.css's div-class and
span rules removed; one style per div, the first that names one, with `writer check`'s
`design-style-multiple` (D49, C81), divs only (D50); the PDF's `writer-styled` making no block for
a style without a space, box or keep key and keeping code at the start (C68), and
`text(overhang: false)` (C73); Word inheriting a div's or a quote's alignment and size (C69) and
giving a spaced div's space to a heading, rule or code at its edge (C74); HTML's note rules for a
div's blocks (C75). The keeps: `keep_with_next` keeps the block whole and with the next in all
three (D44), Word's flags written per paragraph from a keep frame (C70); code, callouts, list
items, cells, tables and table and listing figures break with a caption kept, image figures,
equations and kept blocks do not, and rows may split (D45, D47); print.css keeps only
`figure.kind-image`, `figure.kind-other` and `.equation` whole; a split callout has no padding at
the break (D46); a kept block taller than a page breaks in place in the PDF (`kept-block`, C71);
a definition term sticks to its description in the PDF (C72); exception 23 stays (D48). Word's
`Footer` drops its `w:jc` (D51, exception 40). Word's faces: the DOCX looks up the face of every
weighted style, run, furniture line, head cell and title-block name among the family's readable
files (the PDF's font sources, `src/docx/lines.rs`) and names it by its name ID 1 when that is not
the regular face's (C76, C77): Source Sans 3 at 600 is "Source Sans 3 SemiBold" with `<w:b
w:val="0"/>`; Strong inside it is 300 heavier (C78), Emph the same weight in italic; a family
with no readable file, or a variable face, keeps `w:b` from 600 (D52). HTML serves Libertinus
Serif's Semibold faces when weight 600 applies to text set in that family (C79). The harness
models Word's keeps and `W page N` and reads aligned lines' x (C80). Measured with
`scripts/xfmt/run.py` (60 documents, 1461 rows, 15 checks outside tolerance, all as expected;
case-y, case-y2 and 18 keep probes added, no earlier table moved), Word model / PDF / screen after
c / print: `small`'s pitch 27.86 / 27.85 / 27.84 / 27.75 and `large`'s 35.06 / 35.05 / 35.05 /
34.50; a centred line's middle 226.77 / 226.87 / 226.50 pt and a right-aligned line's end 453.54
/ 453.75 / 453.38 (PDF / screen / print); kept blocks at page 2's top at 80.68 / 80.70 / 82.50
(Word model / PDF / print). Left open: D53, a reading in Word (the SemiBold face with 4 and 16
installed files, Strong inside it, the keep probes' placements, a centred list's number and C38's
separator), and design.md exceptions 39–45: a centred list's number in Word, `Header` and
`Footer` paragraphs in the body, a keep-only div's edges in the PDF, LaTeX's div classes (T120),
other inherited text keys in Word, a bordered div around a table (not decided), and emphasis
inside italic text, upright in the PDF alone.

**Review fixes (2026-12-02).** In Word, a display equation in a div of layer 0's classes keeps
`Equation`, with its spaces and the div's alignment and size (`tests/docx_div_classes.rs`), and
a paragraph after a table, a sub-figure group, a callout or a rule inside a spaced div keeps
Body Text's space after between the div's paragraphs (`tests/docx_div_spacing.rs`). Emph inside
a looked-up face takes that weight's italic face by name where `w:i` on the face around cannot
reach it: "Libertinus Serif Semibold Italic" at 600 (`tests/docx_faces.rs`). A variable face
keeps the design's family and `w:b` from 600, and `face_weight` names no weight for a word it
does not know (`src/docx/lines.rs`'s tests). HTML serves the semibold faces only when weight 600
applies to text set in Libertinus Serif, a style with no `font` counting for the body's and the
heading's family (`src/html/design.rs`'s tests). `design-style-multiple` says that only the
first style applies in HTML, the PDF and Word, and is reported only when a target other than
LaTeX is selected (`tests/check_targets.rs`, `tests/design_styles.rs`). case-y2's `small` div
around a callout opens with four colons, so its definition list and list are small too (a term's
description 17.96 / 17.95 / 17.94 / 17.94 / 18.00 below it), and two `boxed` rows check a
paragraph after a table inside the div (BC1 → BC2 and BF1 → BG1, 30.26 / 30.25 / 30.25 / 30.25
/ 30.75 and 30.00); its table was recorded again after each changed row was read, and no other
table moved. design.md (§0.4, exceptions 44 and 45, §7.4, §8.2, §8.5, §10), docx-output.md,
html-output.md, R13, T121, the guide and the default theme's README follow: `small` and `large`
are 0.85 and 1.25 of the body text size wherever the div is, and raw HTML with these classes is
plain. Left open: in the PDF a heading that ends a kept-together block does not keep it with the
next (`kept-block`), where Word and printed HTML do; no Word reading was taken.

| | |
|---|---|
| Milestone | M9 |
| Size | M |
| Depends on | T116 |
| Parallel-safe with | nothing: the only task of wave 37 |
| Files you own | the `center`, `left`, `right`, `small` and `large` styles of `src/design/defaults/styles.toml` and their bits in `APPLIED`; `assets/themes/default/styles/theme.css:259-263` (removed); `src/docx/design.rs` (the style-level keep rules; the face chosen from `font` plus `weight`); `src/docx/body.rs` (R12's T100 `record_div_paragraph` and `space_div`: record a div whose style sets `keep_together` or `keep_with_next` even without a space key, and write `w:keepNext` per paragraph when it closes; per-paragraph `keep_next` via `ParaProps`, :338 and :537 at main); `tests/docx_div_spacing.rs` (new tests for the keep rules); the snapshots that change |

## Goal
The theme's div classes become built-in styles, so `::: {.center}` is centred and `.small` is
0.85em in all three formats. Word's keep rules match the other formats: `keepNext` on every
paragraph of a `keep_together` div but the last, and on the last only for `keep_with_next`. A
`weight` such as 600 selects a semibold face in Word when the family's files are readable
(design.md open point 15).

## Read first
- `docs/spec/design.md` §0.4, §8 (named styles), open point 15 (a weight Word cannot select)
- `docs/research/R13-single-source-defaults.md` §2.8 (rows 5.8, 5.9), §4.3 (row Div classes)

## API to implement
None: the styles use existing keys.

## Steps
1. Add the five styles and switch their bits on; remove `theme.css:259-263`.
2. Word's keep rules per paragraph. `style_xml` writes `w:keepNext` on the style, so it reaches
   every paragraph, the last included; per-paragraph keeps can be written only when the div
   closes, as R12's `space_div` does for spacing. Extend `record_div_paragraph` to record a div
   whose style sets `keep_together` or `keep_with_next` even without a space key, and set
   `keep_next` on its paragraphs in `space_div`.
3. The face lookup from `font` and `weight`.
4. Accept the snapshots after reading them.

## Acceptance criteria
1. `::: {.center}` is centred and `.small` is 0.85em in all three.
2. Rows 5.8 and 5.9 behave alike in Word's XML (exact).
3. `weight = 600` selects a semibold face in Word when the family's files are readable.
4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- `span.overline` (`theme.css:264`; T118).
- LaTeX, unless the coordinator adds it at hand-off (T120 maps only T108's domains).

## Hints (verified)
- `theme.css` at main: `div.left`, `div.center`, `div.right` (:259-261), `.small` .85em (:262),
  `.large` 1.25em (:263).
- `src/docx/design.rs` at main: `style_xml` (:481) sets `w:keepNext` for `keep_with_next` and
  `w:keepLines` for `keep_together` (:514-518), on the style, so for every paragraph.
- `src/docx/body.rs` at main: `ParaProps.keep_next` is set per paragraph (`inline_paragraph`
  :338, a heading's paragraph :537). R12's T100 adds `record_div_paragraph` and `space_div`
  (spacing-model), which see a div's paragraphs when it closes.

## From T112 (2026-11-26)
- Keeping a list item together (R13 row 2.32) is left here: HTML's print keeps `li { break-inside: avoid }` (`print.css`), Typst's items stay breakable and Word has widow control only; T112 set no keep rule on items or on `List Item`.
- In Word a design div with space keys keeps a heading's or a rule's own space at its first or
  last place, where HTML and the PDF drop it; T112 fixed this for quotes only (`quote_edge`,
  `quote_top`, `quote_bottom` in `src/docx/body.rs`, probe `tests/xfmt/case-i.md`). Extend it
  to the div classes here.

## From T113 (2026-11-27)
- C26 keeps only these: an equation never breaks across pages (all three), Word's code lines 1 and n − 1 `keepNext` (the first two and last two lines together), and printed HTML's `break-inside: avoid` on `pre`, `.callout`, `.equation`, `.cell` and `li` (`print.css`). The PDF's code boxes and callouts are breakable (`code-frame`, `callout.typ`), so the three disagree on breaking a code block or a callout; settle it here.
- A boxed block at the top of a later page (T113's review): Word drops a callout title's `w:before`, top padding included (design.md exception 23), where HTML and the PDF keep the padding inside the box; a code box keeps its top border's space in Word (the harness's `word.py` keeps a top border at a page top since then). Settle the page-top behaviour of boxed blocks with the keep rules.

## From T114 (2026-11-28)
- Keep rules for tables: none were added. Printed HTML keeps `table { break-inside: avoid }` (`print.css`), Typst's tables break between rows (a head row repeats; its header rule keeps its room, design.md §6.2), and Word's rows break freely with `w:tblHeader` repeating the head rows. A table's caption keeps with it in Word (`Table Caption` `keepNext`) and in Typst (the figure); settle the rest here.
- Tables in design divs: case-q's `::: box` (`tests/xfmt/case-q.md`) is a plain div with no `[design.styles.box]`, so it measures only the body flow (41.10). A design div's own spaces hold at its edges (C39), and Word writes its table at the div's text: `w:tblInd` = the div's left indent, with a `dxa` width (`indent.left = "2em"` gives `w:tblInd` 440 and `w:tblW` 8632 dxa; `tests/docx_tables.rs` checks that indent). T114's review probe `tests/xfmt/case-s.md` declares one (`[design.styles.box]`, 30 pt spaces, a 2em indent): a table that is all of it is 54.61 / 54.60 / 54.60 pt from the text on either side, its cells 22 pt further in in the PDF and print; Word's x is not read. A table beside other blocks in a design div and a div class that sets a box or a border around a table are not modelled.
- The residual bar beside a table in Word (design.md exception 23): a callout before or after a table holds the space between them on its own paragraph, so its bar runs through that space, and a table inside a callout has no bar beside it. Word read it so on 2026-11-28 (docs/dev/docx-validation.md, "T114 Word record"): the bar of a callout before a table ends on the table's top rule, 16.44 pt below the PDF's end, that of a callout after a table starts on its bottom rule, 16.40 pt above HTML's and the PDF's top, and a callout that ends in a table stops its bar at the table's top rule, 70.59 pt short of the PDF's. The same holds for a quote's bar (exception 7; not read). Settle it with the boxed blocks' page-top behaviour.

## From T115 (2026-11-28)
- Keep rules for notes and the bibliography: none were added. Typst moves a note that does not fit to the next page with its continuation separator, Word's continuation separator is the separator's paragraph (C49), and HTML's endnotes have no pages; `scripts/xfmt/word.py` does not model a note that splits (docs/dev/xfmt-harness.md). The bibliography's title is an unnumbered `Heading 1` in all three (its `keepNext` in Word), and its entries keep no lines together.
- Blocks with their own design spaces in a note (code, tables, callouts, display math, figures, design divs) keep those spaces (D33, design.md exception 33); a div class used in a note was not measured.

## From T116 (2026-11-29)
- The `Header` and `Footer` styles are layer 0's (1em in `colors.text`, 0.75em in `colors.muted`, no font, D39) and give every header and footer line its font and line height in all three (C63). A line's bold comes from the slot's `weight`, not the style's: Word writes `w:b` from 600 up (`line_runs`, `src/docx/furniture.rs`). The face lookup from `font` plus `weight` (step 3) should reach the furniture's runs too, or say why not.
- HTML's `ELEMENT_STYLES` (`src/html/design.rs`) does not list `Header` or `Footer`, so a div that names one takes its look in HTML, as a paragraph in that style does in Word. Decide whether they join the list when the div classes become styles.

## Before hand-off
- The coordinator prototypes the face lookup.
