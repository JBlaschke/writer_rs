# T114 — Tables

**Status: done (branch `claude/m9-defaults`, 2026-11-28).** Built in five stages (harness,
layer 0, PDF, Word, HTML) and an integration stage under the owner's D30 and D31 and the
coordinator's C31–C43 (design.md §0.4's T114 paragraph); see "Done" at the end. Word itself was
read on 2026-11-28 (docs/dev/docx-validation.md, "T114 Word record"): every row gap within
0.46 pt of the model, the rules and cell starts within 0.3, and Word's own column split within
0.28 of HTML's and the PDF's but where the reading's synthetic bold narrowed it; the four gap
flags are Word's 0.2 pt screen grid, and no model or code change follows. design.md's D30,
exceptions 7, 12, 23, 26 and 28 and docx-output.md §4.12 carry the readings.

| | |
|---|---|
| Milestone | M9 |
| Size | M |
| Depends on | T103, T113 (and decision D9) |
| Parallel-safe with | nothing: the only task of wave 34 |
| Files you own | `src/design/defaults/table.toml` and its bit in `APPLIED`; `assets/themes/default/styles/theme.css`'s table block (`:154-169` at main; gone, a comment at `:81-84` since T114); `assets/typst/writer-doc/design.typ`'s `cell-inset` (`:512`; R12's y inset from `Compact`) and, as built, `table-spec`, `column-widths`, `full-columns` and `table-look` (`:543-759`; the x inset and the rules' halves join the y inset there); `lib.typ`'s `writer-table` and `writer-th` (`:484-513`) and the `<writer-table>` spaces in `block-layout` (`:845-875`), beside R12's `empty-cell` rule; `cells.typ`'s `table-edge` (`:35`); `assets/docx/styles.xml` (`Normal Table`'s `tblCellMar`, `Table`; `:54-55`); `src/docx/tables.rs`; `src/docx/design.rs`'s `paint_table`; `src/docx/body.rs` (`separate_table` `:1833`, `separator` `:1926`, `finish_block_sequence` `:1962` and the direct spacing around tables); `src/typst/emit.rs` (tables) and the frontend's `writer-table` reading (`src/typst/frontend/tables.rs`, `calls.rs`); `src/html/design.rs` (`table_rules`, `:1513`) and `src/html/emit.rs` (`percent`, `:859`; the colgroup, `:1238`); `scripts/xfmt/word.py` and `lines.js` and the probes case-p to case-r (C42) and case-s (the review); the snapshots that change |

## Goal
Tables follow R13 §3.4 M10 in all three formats: three rules of 1.5/0.75 pt in the text colour,
a bold header, an x inset in em and the y inset from `Compact`'s before and after (R12), a row
pitch of line box + 2y + the rule's stroke, and space around a table under the larger-of rule,
written in Word as direct spacing on the neighbouring paragraphs.

## Read first
- `docs/spec/design.md` §0.4, §6.2 (`cell-inset`, which R12's `vocabulary-layout` applies)
- `docs/research/R13-single-source-defaults.md` §2.6 (inventory), §3.3 (row Table), §3.4 M10,
  §4.3 (row Table)

## API to implement
Set at hand-off: `[design.table]` `rule`, `header_rule`, `inset_x`, `header_bold`,
`header_fill` and `width` (R13 §4.2; D9 decides `width`'s default).

## Steps
1. Add the defaults and switch the bit on.
2. Typst: `stroke: none`, `table.hline` at the top, under the header and at the bottom, the x
   inset and the stroke in `cell-inset`, a bold header row.
3. Word: `tblBorders`, the header rule, `tblCellMar` left and right only, and the separator
   paragraph with an exact 0.7 pt line.
4. HTML: `border-collapse` and `padding: y x`; remove the duplicated values from `theme.css`.
5. Accept the snapshots after reading them.

## Acceptance criteria
1. Three rules of 1.5/0.75 pt in all three.
2. R12 §8's table rows: Word (u) ↔ PDF within 0.3 pt with the stroke counted, HTML within 0.3 pt
   after c (T102's harness).
3. `tblCellMar` holds x only; the space between two tables is exact in the XML.
4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- Table captions (T110); a table ending a cell, which occurs only in raw OpenXML (R13 M10).
- LaTeX, unless the coordinator adds it at hand-off (T120 maps only T108's domains).

## Hints (verified at hand-off; the line numbers after "now" are the branch's after T114)
- `styles.xml` at main: `Normal Table` (:53, now :54) has `tblCellMar` left and right 108 twips,
  top and bottom 0; `Table` (:54, now :55) had top and bottom borders `w:sz="8"` and a `firstRow`
  bottom border `w:sz="4"`, all `1F2328` (since T111 `colors.text`); since T114 it holds the
  name alone and `paint_table` writes the rest.
- `src/docx/tables.rs` at main: `grid` (:135, now :233), `table` (:178, now :307) ensures the
  `Table` style and `Compact` for the cells (now :383).
- `src/docx/body.rs:772-785` at main: `separate_table` and `finish_block_sequence` wrote `<w:p/>`
  after a table that another table or the end follows (now :1833 and :1962, with `separator`
  at :1926).
- `docx/furniture.rs:578-580` (now :589-591) documents Word's minimum exact line, 0.7 pt.
- `src/typst/emit.rs` at main: `table` (:803, now :888), `table_cell` (:864, now :967).
- `theme.css` at main: tables :154-169, cell padding `.5em .65em` (:164); gone since T114.
- `src/html/emit.rs` writes `colgroup` widths (:1195-1210 at main, now :1238-1251).

## Wave 26's results (coordinator, 2026-11-22)

- T105 named the table keys after R13 §4.2, not after this brief: `rules = {outer, header}`,
  `rule_color`, `inset_x`, `header_weight`, `header_fill` and `width` (`full` or `content`),
  in `src/design/defaults/table.toml`. Steps 2 to 4 render those names.
- T102 re-measured R13 rows 4.5 to 4.7 on R12's build: the row pitch is 25.84 pt in HTML and
  16.12 pt with a declared Compact, which reaches `td` (R13 §2.6).

## From T111 (2026-11-26)
- Typst's tables keep Typst's default black 1 pt strokes (the emitter writes no `stroke`, `src/typst/emit.rs:819` at T111; since T114 `writer-table` draws the design's rules); Word's Table style borders take `colors.text` since T111 and HTML's rules `--w-text` and `--w-border`.

## From T112 (2026-11-26)
- `Compact` now serves table cells only: tight list items take Word's `List Item` (`src/docx/design.rs`, from `[design.lists] tight_spacing`). A table inside a list item gets S above it (C4), but Word writes no `w:tblInd`, so its table starts at the margin where HTML and the PDF put it at the item's text.
- A table in a quote keeps `tblInd` 0 in Word, where HTML and the PDF put it at the quote's text (design.md §0.4 exception 7, T112's review). A table that ends a list item: the PDF does not carry its space below out of the item, as it does a rule's, a figure's, a div's or a quote's (`below` in `lib.typ`'s `block-layout`, design.md §0.4 M4).

## From T113 (2026-11-27)
- Tables in list items, `Compact`'s cell role and a table in a quote stay here (design.md §0.4's T113 paragraph, "Out of scope"). In Word a code block that is a list item's first block carries the item's `w:numPr` on its first line, so the marker belongs to a paragraph of the code box (`w:ind` left 795, the box's borders and shading; probe: a tight list whose first item is a fenced code block); check where Word draws it in the Word reading before a table as an item's first block copies the pattern.
- A table beside a callout: Word draws the callout's bar through a paragraph's spacing, and writer moves the space around a callout onto the neighbouring paragraphs (`callout_gap`, `last_in_flow` in `src/docx/body.rs`), which a table is not, so the bar runs through the whole space next to a table (design.md exception 23); settle it with the space around tables.

## Before hand-off
- D9 decided (full text width or content width).
- T103's table readings in.
- The coordinator prototypes the stroke in Typst rows and measures.

## Done (2026-11-28)
Built on branch `claude/m9-defaults` (design.md §0.4's T114 paragraph has the whole contract,
exceptions 7, 12, 23 and 26–28 its residuals):
- **Layer 0** (`table.toml`, `styles.toml`): `TABLES` in `APPLIED`; `[design.table]` with rules
  1.5/0.75 pt in `text`, `inset_x` 0.65em, bold head rows, `width = "full"` and the new keys
  `space_before`/`space_after` 1.5em (C31); `Compact` 0.5em above and below with
  `align = "left"` (C33).
- **PDF** (package `0.7.0`): the emitter writes `writer-table(head:, body:, foot:, ..)` and
  `writer-th(..)` (D31) and `kind: table` on table figures; `table-look` draws three
  `table.hline`s, counts each rule's halves in the rows' insets (C36), shares a full table's
  columns by content (D30) and puts the table in a `<writer-table>` block with the design's
  spaces and marks for list items (C39); `table-edge` gives the table at a notebook output's
  edge the cell's spaces (C39). The frontend reads both calls back.
- **Word**: `TableLook`, `paint_table` (Table style: `tblBorders` sz 12, `tblCellMar` 0/143,
  `firstRow` bold and sz 6, no `vAlign`), D30's grid (5000 pct with autofit, `auto` for
  content, given widths fixed), `tblInd` and a `dxa` width in containers (C39), head rows'
  direct borders and bold (C36, D31), and the space around a table on its neighbours with a
  separator paragraph between two tables (316 + an exact 14-twip line) and after a table at the
  end of a body, footnote or cell (0 + the line) (C38); the C40 marker paragraph above a table
  that starts an item.
- **HTML**: `table_rules` (rules, insets, header weight and fill, margins, top alignment, the
  loose-item and output-edge rules), the table's `width:S%` and `col` shares for given widths
  (C37); `theme.css` keeps no table literal (C34).
- **Harness** (C42): `word.py` models Word's tables, `lines.js` reads a cell's content top;
  probes case-p, case-q and case-r (case-r with a Markdown output of two tables since the
  integration); expected tables recorded for them and again for p7, p10 and case-d.
- **Tests**: `tests/typst_tables.rs`, `tests/docx_tables.rs`, `tests/html_tables.rs`, and
  acceptance 1 in `tests/design_formats.rs` (the three rules' widths and colour read in each
  format's output, at layer 0 and with a declared `colors.text`).

Measured (Word model / PDF / HTML after c, pt): every table row of case-p, case-q, case-r, p7,
p10 and case-d within 0.03 pt Word ↔ PDF and 0.05 pt HTML ↔ PDF; e.g. a paragraph to a table
41.11 / 41.10 / 41.10, header row to body row 29.36 / 29.35 / 29.34, body rows 28.61 / 28.60 /
28.59, table to table 48.11 / 48.10 / 48.09, a notebook output's table to the text around the
cell 37.26 / 37.25 / 37.24. Rule ink 1.500 / 0.750 pt in `colors.text` in all three; cell text
7.15 pt in from the table's container in the PDF and HTML (37.40 in an item, 22.40 in a quote).
No page break moved.

Read in Word on 2026-11-28 (docs/dev/docx-validation.md, "T114 Word record"): the rows within
−0.46..+0.34 pt of the model (a row's text about 0.2 pt lower against the body on Word's screen
grid, cancelling across each table); the rules drawn 1.4 (or 1.2) and 0.6 pt for 1.5 and 0.75 on
that grid and ending at the table's edge (exception 26); the cell text's x within −0.19..+0.10
pt of HTML's and the PDF's; autofit's split (D30) within 0.28 pt of theirs wherever no cell
wraps (exception 12); the separator's 48.00 (48.11) and no blank page after a table that ends
the body; the C40 marker paragraph, which puts Word's table 26.44 pt below the PDF's (exception
28); and the callout bars beside tables (exception 23). Not read: a quote's bar beside a table
(exception 7), cells that wrap, a `width = "content"` table and a table across a page. Two
findings outside T114's code: Word drew the reading's embedded Libertinus Serif bold synthesised
from its Regular (docs/dev/word-record's README: the copy's names and style bits checked, the
cause not found without Word); and Word moved p10's Figure 1 to page 2 because p10's footer
reaches above its 1 cm bottom margin and Word ends the body at the footer's top, which `word.py`
does not model (xfmt-harness.md; handed to T116).

Review fixes (2026-11-28): a table that opens the document keeps its space before in Word on a
separator paragraph (`separate_table`, `opens_body`; 104.18 / 104.20 pt from the page top in the
Word model and the PDF, probe `case-s`, whose second table is all of a declared design div with
30 pt spaces: 54.61 / 54.60 / 54.60 on both sides); `word.py` keeps a page's first line after an
empty paragraph; the PDF's `column-widths` measures spanning cells and widens the columns they
cover, so that a column only spans cover gets a share (`tests/typst_tables.rs`); HTML's header
rule is on `thead:where(:not(:last-child))`, so that a table of head rows only ends with its
outer rule in all three, also where that rule is narrower or none (`tests/design_formats.rs`);
`tests/docx_tables.rs` checks a design div's `w:tblInd` (440 twips at a 2em indent).
