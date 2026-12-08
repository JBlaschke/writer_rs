# Cross-format measurement harness

Writer's purpose is one set of defaults that every format renders the same
way. The harness checks that claim where it is easiest to lose: the vertical
space between lines. One command builds each reference document as DOCX, PDF
and HTML, reads every text baseline in each format and prints one row per
gap between consecutive lines, with a verdict against the tolerances of R13
§0.2.

The harness is a developer tool. **CI does not run it**: it needs Chrome,
Ghostscript, Node and the reference fonts, and its numbers follow the Chrome
version. Run it by hand before and after a change to spacing, and record the
tables again when a change is meant to move them.

## Requirements

- Python 3.11 or later (`tomllib`), standard library only.
- Node 22 or later (the built-in `WebSocket`).
- Ghostscript (`gs`) with the `txtwrite` device.
- Google Chrome or Chromium. The harness looks in `/Applications`; set
  `CHROME_PATH` to use another browser binary.
- A writer binary: `target/release/writer` by default, else `--writer` or
  `XFMT_WRITER`. The harness does not build it.

The reference documents bring their own fonts. Word's model reads the
metrics of the DOCX's fonts from the font files it finds, else from a short
list in `metrics.py`, which covers Consolas (p7's code) on a machine
without Microsoft Word.

## Running

```sh
cargo build --release
python3 scripts/xfmt/run.py                 # every document, tables only
python3 scripts/xfmt/run.py --check         # compare with the expected tables
python3 scripts/xfmt/run.py --update        # record the expected tables
python3 scripts/xfmt/run.py p3 p7 --check   # some documents of the manifest
python3 scripts/xfmt/run.py --doc my.md --config writer.toml
```

`--out` sets where the builds go (default `target/xfmt`). Each document is
built in `<out>/<name>`, a folder that the harness marks as its own with a
file `.xfmt-build` and empties on each run. It refuses to use a folder of
that name that it did not make, unless the folder is empty. `--strict` also
fails when a check is outside tolerance, that is when a result line counts
one (see below). `--verbose` passes on what the DevTools client writes to
stderr. With `--doc`, `--media`, `--root` and `--width` stand in for the
manifest fields below; an `.html` file is measured as it is, in Chrome only.
`--doc` has no expected table, so it takes no `--check` or `--update`.

Exit status: 0 when every table was made (and, with `--check`, matches);
1 when a table differs from its expected table, or with `--strict` when a
check is outside tolerance; 2 when a document could not be built or
measured, Node or Chrome included. A full run of the nine reference
documents takes 5 to 11 s here.

## What it measures

For each document of `tests/xfmt/xfmt.toml`:

1. `writer build --to html,pdf,docx,typst` builds it.
2. **PDF.** Ghostscript's `txtwrite` at 7200 dpi gives each span's baseline
   in 0.01 pt (`baselines.py`). At 720 dpi, odd multiples of 0.75 pt fall on
   half units. Spans that overlap vertically form one line, so a footnote
   mark or a subscript stays with its line. Each line keeps its spans'
   left ends (a bibliography entry's label is a span of its own); a span
   ends at its last glyph that is not a space, since Typst keeps a
   wrapped line's trailing space as a glyph and `txtwrite` reports it
   inside the span (D71, C130). `strokes.py` reads the horizontal strokes
   of the PDF's content streams (their y, ends, width and colour), from
   which the table takes the footnote separator (T115).
3. **HTML on screen.** One headless Chrome loads the HTML with the
   document's media emulated and a viewport as wide as the DOCX's text
   width (`cdp-print.mjs`). `lines.js` reads each line box's baseline. Each
   baseline is the fragment top plus the font's ascent, which is measured
   with a zero-size inline-block marker. It also reads the offset of each
   block's first baseline below its content top. A block's first baseline
   is that of its first line, also where that line joins other blocks', as
   a table row's cells do. A table cell's content top is the top of a
   zero-size block put at the start of its content: with collapsed borders
   half of each rule lies inside the cell's box but not in its
   `borderTopWidth`, and `vertical-align` moves the content within the box
   (T114; before, a cell's c came out 0.37 to 0.75 pt too large).
   Each line also has its left end and its text fragments' (in px from
   the measured element's content edge) and whether it lies in the
   endnotes (`role="doc-endnotes"`, T115).
4. **HTML printed.** The same Chrome then clears the emulation and prints
   the page with `Page.printToPDF`, so the print always has print media,
   whatever the screen layout used. Ghostscript reads the baselines as for
   the PDF.
5. **Word.** `word.py` lays the DOCX out from its XML with Word's model,
   R12 §2. An exact line height h puts 0.8 h above the baseline and 0.2 h
   below. An auto line L = `line`/240 makes a box of L times the font's
   natural height, with min(1, L) times the ascent above the baseline. The
   larger of space after and space before separates paragraphs. A paragraph
   that holds one inline picture and no text, at an auto line rule, is one
   line of the picture's height (`wp:extent`) plus (L − 1) times the
   paragraph mark's natural height, which fits T103's readings C2 and D31
   (`docs/dev/word-record`) within 0.23 pt; that line has no text, so it is
   placed but not compared. A numbered paragraph's first line also holds
   its number's run: the paragraph mark's properties under the level's
   `w:rPr` (`word/numbering.xml`), so a bullet in another font or size
   counts in that line's height. `contextualSpacing` applies. The first
   block on a page keeps its space before only at the start of the
   document. Forced and natural page breaks apply. Word is not run.

   Footnotes (T115) stand at the foot of the page of their reference,
   numbered 1, 2, … in the order of the references in the body
   (`word/footnotes.xml`). A page's notes area is the separator footnote's
   paragraphs followed by the page's notes' paragraphs, in reference
   order, laid out as one run as in a table cell: each paragraph's space
   before (the separator's first included), the larger of two spaces
   between paragraphs, borders and line boxes, but the separator's space
   after and the first note's space before add, as Word adds them (T115's
   follow-up Word reading). It ends on the bottom margin with the last
   paragraph's space after kept above it (T103's N3), and the body's
   bottom moves up by its height: a line whose notes
   would not fit with it goes to the next page with them, unless the
   last note it references, new on the page, can be split (T115's Word
   record, where Word and the PDF split t115-split's note): the line
   then stays with as many of that note's lines as fit, one at least,
   the page takes no more body lines, and the rest opens the next page's
   notes area under the separator footnote (`w:id="-1"`, which Word draws
   there rather than the continuation separator: the follow-up reading),
   with no space before. A note's number (`w:footnoteRef`) and a
   reference's (`w:footnoteReference`) are text, so a note's first line
   reads as the PDF's `1NA1 EFH`, but they add no font to the line's
   box.

   A run raised by `w:position` (a mark, a note's number, raised text)
   grows its line, as Word does (T115's Word record): the box above the
   baseline reaches at least the run's raise plus its ascent, the box
   below is unchanged. T115's 8.5 pt marks raised 4 pt grew a body line
   by 1.77 pt and a note's numbered line by 2.16 (Word read +1.74..+1.94
   and +2.09..+2.29); D36's 7 pt marks raised 3 pt (2.5 in a note) stay
   inside the line's box, so at writer's defaults the growth is 0. Each
   line records the growth as `lift`. D54's superscripts (T118: 7 pt
   raised 3 pt in the body) stay inside the line's box too. A lowered
   run (`w:position` below 0, D54's subscripts) grows the box below the
   baseline by what its lowering plus its descent pass the line's
   descent, added after the line's multiple (T118's Word record: the
   body's 7 pt subscript lowered 1.5 pt read 0.54 pt, modelled 0.52;
   H1's 1.03, modelled 1.28; H2's 0.98, modelled 1.15). `w:vertAlign`
   is not modelled. A
   note's first line also has `text_x`, where its text starts: the
   line's start plus the number's advance, since Word applies no
   character spacing on the number's run, plus the white space after it
   (writer's hair space run) with its `w:spacing`.
   The separator paragraph's top or bottom border gives the page's rule:
   its centre's y (the line box's bottom, the border's `w:space` and half
   its width, for a bottom border), its length (the text width less the
   paragraph's side indents), its width and its colour. This gives
   T103's note readings N1 to N4, D24 and D25 as predicted there (within
   0.01 pt), within 0.23 pt of Word's, and C49's separator design the
   numbers T115 measured against: a note
   pitch of 16.0075 pt, 21.5075 between notes, the rule's centre 10.75
   below the notes area's top. Word itself draws footnotes.xml's
   separator only where settings.xml's `w:footnotePr` names it, which
   writer writes since T115's follow-up, and otherwise its own, 144 pt
   long (T115's Word record, design.md exception 32); the model keeps
   footnotes.xml's.

   Each line also has its start, in pt from the text area's left edge:
   the left indent, with the first-line or hanging indent (`w:ind`) on a
   paragraph's first line. A first line with a tab has a label (its text
   before the tab) and the stop that tab reaches: the nearest beyond the
   label's end of the custom stops (`w:tabs`), the hanging indent's stop
   at the left indent, and the default stops (`w:defaultTabStop` of
   `word/settings.xml`, 720 twips without it) beyond the last custom
   stop. The label's width is that of its text set as Word sets the run
   (`metrics.shaper`): its glyphs' advances in the font's file, after
   the font's standard ligatures where Word forms them, and where Word
   kerns the run, the font's kerning pairs between those glyphs (T118,
   below).

   Word kerns a run when its size is at least `w:kern`'s value (in half
   points; none or 0 turns kerning off). writer writes `w:kern w:val="2"`
   in docDefaults since T118, so every run is kerned. The model then adds
   the font's pairs within each piece of text, as `metrics.kerning` reads
   them from the font's GPOS `kern` feature (glyph and class pairs,
   extension lookups included), or from a legacy `kern` table in a font
   without them. These are the pairs Typst and Chrome apply: in a Typst
   PDF and Chrome's printed PDF of Libertinus Serif all 55 gaps between a
   probe's characters were the advances plus these pairs, as were the 35
   of Source Sans 3 in a Typst PDF. Pairs across two runs are not added.
   Kerning moves x only: no table row changed with it, since no label or
   note number in the reference documents holds a kerned pair. A body
   mark's x moves: the model put t115-foot's FA1 mark 0.655 pt right of
   the PDF's, and with the F,A pair (-0.649 pt at 11 pt) 0.006; case-t's
   TA1 mark went from 0.547 to 0.008 with the T,A pair (-0.539 pt).

   Word forms a run's standard ligatures under `w14:ligatures` (writer
   writes `standardContextual` in docDefaults since T118). The model
   then forms the font's GSUB `liga` ligatures within each piece
   (`metrics.ligatures`), each lookup over the piece in turn, before it
   adds the pairs between the resulting glyphs, as Typst and Chrome do:
   T118's Word reading found Word's widths within 0.1 pt of the PDF's
   with them and 0.5 to 1.0 pt wider without (office, fluffy and fifty
   at 11 pt; the model gives 0.68, 1.23 and 0.56). Under `w:smallCaps`
   Word draws small capitals synthetically, not the font's own: the
   characters that are not capitals, spaces among them, as capitals at
   0.8 of the run's size rounded to a half point (`word.small_caps`; 9
   pt at 11 pt, a width read within 0.03 pt of the model's).

   Tables (T114) are laid out row by row, and nothing collapses at a
   table's edges: the paragraph above keeps its whole space after and the
   paragraph below its whole space before. A rule adds its whole width
   (`w:sz` / 8; `w:space` does not apply to table borders): a cell's own
   `w:tcBorders`, else its style's `firstRow` or `lastRow` where
   `w:tblLook` turns that row on, else the table's `w:tblBorders` (`top`,
   `insideH`, `bottom`), the widest of those given at an edge; so the
   header rule of a table of one row replaces its bottom rule. A cell adds
   its top and bottom margins (`w:tblCellMar`, `w:tcMar`) and its
   paragraphs as in the body; a row is as high as its highest cell, and
   `w:vAlign` moves a lower cell's lines down. The lines of a row's cells
   whose boxes overlap by at least half form one line, their texts joined
   in cell order as the PDF and HTML read a row, at the baseline of the
   first that has text; a cell's further lines are lines of their own,
   and an empty cell is its paragraph mark's line. The separator between
   two tables is a paragraph like any other: its space before and its
   exact line; so is the one before a table that opens the document,
   after which the table's first row is still the page's first line (an
   empty paragraph has no line the harness compares). This gives T103's
   table readings (T1 to T10, C6, D26 to D29; `docs/dev/word-record`) as
   predicted there, within 0.18 pt of Word's. T114's Word record
   (docs/dev/docx-validation.md) read 22 tables of case-p, case-q, case-r,
   p10 and a probe: every row gap within −0.46..+0.34 pt of the model.
   Word's screen draws a row's text about 0.2 pt lower against the body
   than the model on its 0.2 pt grid (into a table +0.17 on average, out
   of one −0.16), and the differences cancel across each table, so the
   model keeps its rows.

   Page breaks (T117, C80; not read in Word, D53). A row that crosses
   the bottom margin splits there when two of its lines fit and two go
   on and it has no `w:cantSplit` (D47), else moves whole to the next
   page, where it keeps its cells' spaces before and has no rule above
   it; there the table's head rows (`w:tblHeader` on its first rows) are
   repeated above it, each with its rule above. A cell's text wraps as a
   paragraph's does (below) where the PDF's line holds it alone, in a
   table of one column. On those lines `word.model_keep` applies Word's
   keep rules: `w:keepNext` keeps a paragraph's last line, or a row with
   a direct `w:keepNext` in it, with the next block; `w:keepLines` keeps
   a paragraph's lines together, `w:cantSplit` a row's; and widow
   control, which Word's Normal style turns on and the model takes as
   on unless `w:widowControl` turns it off, keeps a paragraph's first
   two lines and its last two together. Where a page ends where these
   forbid, the model ends it at the latest allowed place above on that
   page and lays the document out again, until no page end is
   forbidden; where a page holds no allowed place, as a chain of kept
   paragraphs that fills it, the page ends where it fills, as Word gives
   up such keeps.

Word's single line s and ascent A per font come from the build's
`writer-design.json` (`lines`), else from the font files (the document's
folder, `vendor/typst-assets/files/fonts`, the system font folders and
Word's own fonts), else from a short list in `metrics.py`. A file is
found by its typographic family (name ID 16) or its family (name ID 1),
`metrics.family_names`: Typst and CSS name a face by the first, Word by
the second when writer names a looked-up face such as "Source Sans 3
SemiBold" (T117, C77).

Lines are matched across the formats by their text. The key drops an
endnote's link back (`↩︎`, HTML's; a line that is only the link back is
left out), a code line's number before a probe's label (`1 LD1 EFH`: Word
and the PDF set the number as text, HTML in `::before`, which the screen
layout does not read; T113) and a footnote's number (`1NA1 EFH` in the
PDF, `1 NA1 EFH` in Word, HTML's list marker; T115), a list marker, a
task's box (☐, ☑ or ☒, after a marker or in its place: HTML's box is a
checkbox, not text), a contents leader with its page number, and spaces,
and folds the case: a style's `case` changes the PDF's text
(`upper(..)`), where Word's `w:caps` and CSS's `text-transform` keep the
source's. The first 16 characters of what is left are matched in order
with `difflib`.

## The table

```text
== p3
   Word     PDF  screen   scr+c   print  verdict            line
  39.05   39.02       -       -   39.00  ok                 p1 top: HA1 EFH (FirstParagraph)
  25.08   25.06   25.04   25.04   24.75  ok                 HA1 EFH → HA2 EFH (BodyText)
 824.52  824.49       -       -  824.25  ok                 p1 at: 1
xfmt result: p3: 16 gaps checked, 0 outside tolerance; print: 16 baselines, 0 off the 0.75 pt grid, mean gap after c -0.01 pt against the PDF over 14 gaps ok
```

Rows follow the PDF's lines; a document without a PDF follows the screen
layout. Values are in pt.

- **`pN top:`** is the first line of page N, measured from the page top.
  A display equation's has no c (Word has no model of an equation), so
  its verdict reads `-` and its print value is checked by hand; a glyph
  the print spills at the foot of the page before (design.md exception
  50) shows only as one more printed baseline in the result line.
- **`A → B`** is the gap from line A's baseline to line B's. The style in
  brackets is B's Word style, else its HTML `data-style`, class or tag.
- **`pN at:`** is a PDF line that neither Word's body nor the screen
  layout has, such as a page number in the footer, measured from the
  page top. It takes no part in the gaps around it. Word's header or
  footer line of the same text on the same page gives its Word value
  (compared within 0.3 pt) and the print's line its print value (within
  0.5 pt). A row whose page the print does not have reads print `-`,
  and its verdict does not flag the missing page. (A forced break that
  ends the document no longer makes such a page: writer drops it and
  warns, design.md D66.)
- **`pN header rule: y`** and **`pN footer rule: y`** come after the
  last row: a header's or footer's rule (a paragraph border) in Word's
  model against the PDF's nearest stroke on that page in the same half
  of the page that is not a rectangle's edge, its centre from the page
  top, compared within 0.3 pt. Furniture taller than its margin
  (design.md exception 37) draws its rule in the same place in Word and
  the PDF, so its rule is compared too. The label gives the rules'
  widths and colours, which are not compared; the print's rules are
  borders, which the harness does not read. Word's ends, 1.55 pt past
  each end of the text (design.md exception 22), are in the model's
  `x` and `length`, and are not compared either.
- **`pN rule: y`** and **`pN rule: length`** come before page N's first
  footnote: the footnote separator's centre from the page top and its
  length, in Word's model and the PDF (the nearest stroke above the
  first note and below the line before it that is not a rectangle's
  edge), compared within 0.3 pt. The y row's label gives the rules'
  widths and colours, which are not compared.
- **`x: A (label)`**, **`(text)`**, **`(start)`** and
  **`(continuation)`** follow a line of Word's `Bibliography` style:
  where the line starts, in pt from the text area's left edge, on an
  entry's first line with a label (`label`) or without one (`start`) or
  on a further line (`continuation`), and where the text after the label
  starts (`text`: the left end of the first part after the parts that
  make Word's label). The PDF's and the print's are measured from the
  design's left page margin, the screen's from the document element's
  content edge; Word's are the model's. Word's and the screen's are
  compared with the PDF's within 0.3 pt (`W`, `H`), the print's within
  0.5 pt (`Pr`; the print's lines start 0.37 pt left of the design's
  70.866 pt margin: Chrome rounds each `@page` margin to a whole CSS
  px, 25 mm = 94.488 px to 94, 10 mm = 37.795 px to 38 and 40 mm =
  151.18 px to 151, as T119 measured; design.md exception 50).
- **`x: A (number)`** and **`(text)`** follow a note's first line (T115):
  where its number starts and where the text after the number starts
  (the left end of the first part after the number's digits), from the
  text area's left edge, Word's model against the PDF's only (HTML's
  numbers are its list's markers). Both put the text 0.05 em after the
  number's advance: the PDF by its own spacing, Word by the hair space
  run writer puts after the number, its advance plus its `w:spacing`
  (0.26 + 0.25 pt at 10 pt in Libertinus Serif; T115's follow-up Word
  reading, design.md exception 35, resolved). Word's reading put the
  text 0.44 pt after the number's advance against the PDF's 0.50,
  within tolerance.
- **`x: A (middle)`**, **`(end)`** and **`(start)`** follow a line that
  a design div centres or right-aligns (T117): a paragraph's or
  heading's line its middle (`center`) or its right end (`right`), and a
  line of code in such a div its start, which C68 keeps at the div's
  start. They are measured from the text area's left edge, as above, and
  the screen's and the print's are compared with the PDF's within
  0.5 pt; Word's model has no x for them. The div is the nearest one
  with a design style (HTML's `data-style`), and its style's `align`
  comes from the build's `writer-design.json`. A list item's line, whose
  marker the screen layout does not read, a table's cells, which keep
  their column's alignment, and a note's line (HTML's endnotes are an
  indented list, exception 1) have none. Nor has a line in a `small`
  div inside a `center` div, though it is centred: it keys on `small`,
  which sets no `align`;
  case-y2 nests them the other way round (`SC1`, `center` inside
  `small`). Under writer's defaults a
  centred line's middle is 226.77 / 226.87 / 226.50 pt (PDF / screen /
  print), a right-aligned line ends at 453.54 / 453.75 / 453.38, and
  code in a centred div starts at 9.50 / 9.49 / 9.12. A line that ends
  in a stop agrees only since the PDF stopped hanging punctuation past
  the line's end (C73), and a wrapped line only since the harness ends
  a PDF span at its last glyph that is not a space (C130, D71).

The gap from the body's last line to a page's first footnote is compared
between Word and the PDF only: HTML's endnotes follow the body
(exception 1), so the row's screen, scr+c and print columns stay empty.
The gaps between note lines are compared in every column, the endnotes'
lines among themselves, and a note line is not checked for its printed
page. Lines are matched in order, so where notes stand on more than one
page, the screen and print columns lose either a page's notes or the
body after them (HTML puts every endnote after the whole body); T115's
probes keep their notes on one page.

Columns:

- **Word**: the model's gap. It is empty when a drawing, an equation, a
  frame or a table the model does not lay out lies between the two lines
  (below).
- **PDF**: Typst's gap, read from the PDF.
- **screen**: Chrome's gap on screen.
- **scr+c**: the screen gap corrected for c. c is how far Chrome puts a
  block's first baseline below the block's content top, minus the space
  Word puts above that baseline (R13 §3.2). Two fonts at the same line
  height can give different c, so the gap after correction is screen minus
  (c of B minus c of A). Word's space above leaves out what a raised run
  adds to it (`lift`, above, 0 at writer's defaults since D36), which is
  Word's alone. It is empty for a
  line Word does not have.
- **print**: Chrome's gap in its printed PDF. Chrome prints on a 0.75 pt
  grid, so a gap here is within about 0.75 pt of the screen gap.

Verdict: `ok` when every comparison of the row holds, `-` when nothing was
compared, else each fault:

- `W±d`: Word's gap minus the PDF's, beyond 0.3 pt.
- `H±d`: the scr+c gap minus the PDF's, beyond 0.3 pt.
- `Pr±d`: a printed position minus the PDF's, beyond 0.5 pt. It is checked
  at page tops (after c) and on `at:` rows, where both are positions from the
  page top.
- `Pr page N`: the printed HTML puts this line on another page than the PDF
  does, relative to the lines before.
- `W page N` (T117): Word's model puts this line on another page than
  the PDF does, relative to the lines before; a note's line has none.

The `xfmt result` line gives the number of rows compared (rule and x rows
included) and the number of checks outside tolerance. It then gives the
number of printed baselines off the 0.75 pt grid by more than 0.01 pt;
each one gets an `off grid:` line above it. Last comes the mean of
(print gap minus the change in c minus the PDF gap). It is `ok` within
0.1 pt over at least 8 gaps, else `outside`.

The checks outside tolerance are every row with a fault, every printed
baseline off the grid, and the printed mean when it is `outside`: all the
tolerances below. A document passes them all when its result line says
`0 outside tolerance`, and `--strict` fails otherwise. The last line of a
run adds the documents' counts up.

## Tolerances

From R13 §0.2:

| Comparison | Tolerance |
|---|---|
| Word model ↔ PDF, per gap | 0.3 pt |
| HTML screen + c ↔ PDF, per gap | 0.3 pt |
| HTML printed ↔ PDF, per position after c | 0.5 pt |
| HTML screen and printed ↔ PDF, an aligned line's x (T117) | 0.5 pt |
| HTML printed ↔ PDF, mean gap after c over ≥ 8 gaps | 0.1 pt |
| HTML printed baselines on the 0.75 pt grid | 0.01 pt |

The DOCX's XML is compared exactly elsewhere (the Rust tests); the harness
only reads it.

## What the Word model leaves out

- **Wrapping.** The model does not break lines. A paragraph whose text is
  the exact join of several PDF lines takes the PDF's line breaks;
  otherwise it is one line. Where the PDF breaks the text across a page,
  the lines between (the page's footer, a table's repeated head) are
  passed over, up to eight. A cell's text takes the PDF's line breaks
  only where the PDF's line holds it alone (a table of one column).
- **Drawings, equations and frames** are opaque, except a paragraph that
  holds one inline picture alone (above). So is a table that holds one of
  them or a nested table, or that has a row of set height
  (`w:trHeight`). Lines on either side keep their positions relative to
  their own segment, but no gap is computed across them.
- **Tables** are modelled as above, but a cell beside another is one
  line per `w:br`: the PDF's line then joins the cells' texts, which no
  wrap matches. Merged cells count in their own row (`w:vMerge`'s
  content is not spread over the rows it spans). Word has not been read
  at a page break in a table (D53): where a row splits, how many of its
  lines stay, where the rest starts (at the top margin, its first line
  box's top there) and how the repeated head rows are spaced are the
  model's. Without `w:tblLook` no conditional row applies.
- **Keep rules** (T117) are modelled as above but not read in Word:
  `w:keepNext` across a table's last row, a paragraph's `w:keepNext`
  into a table that is opaque, keeps across a forced break and Word's
  own handling of a kept block taller than a page (the model gives up
  only the page that the chain fills) may differ in Word. Widow control
  is taken as on wherever `w:widowControl` does not turn it off.
- **Scripts, kerning and ligatures** (T118): a lowered run's growth is
  fitted to the body's line; in headings Word grows the line 0.2 to 0.3
  pt less than the model (H1 1.03 against 1.28, H2 0.98 against 1.15),
  and a table cell's 0.59 was read once. Kerning and ligatures are
  formed within a run only; a ligature lookup's flags (marks to skip)
  are not read.
- **`atLeast` line heights** are used only when the height is at most the
  natural one; otherwise the line gets no Word value.
- **Footnotes** are modelled as above, but only the last note a line
  references splits, widow control is not applied to a split, a note's
  rest is not split again, and a note that holds a table, a drawing, an
  equation or a frame leaves its page without a notes area; a note
  referenced from a table cell shows its number there but is not placed.
  Footnote marks (a reference's and a note's own number) count as text
  but add no font to a line's box; their raise grows the line (above).
  Word's own separator, which Word draws in place of footnotes.xml's
  without `w:footnotePr` (144 pt, the first note's space before kept
  below it), is not modelled; writer writes `w:footnotePr` since T115's
  follow-up, and Word then draws footnotes.xml's rule. That reading,
  and the confirming one of writer's own build, found its centre 14.80
  pt above the first note's baseline (the model's 14.69, the PDF's
  14.44) and two things the model does not follow (design.md exception
  32): the rule is 151.00 pt long against the model's 149.70, and Word
  ends a page one body line before the model and the PDF where that
  line's note would fill the page's foot (t115-split's note splits 21/7
  against 22/6; t115-foot's FR1 goes to page 2 with 1.4 pt to spare in
  the model). The two page ends fit Word keeping the reference
  paragraph's space after above the notes area; the fit and split tests
  stay as they are until a probe (`after` in
  docs/dev/word-record/t115/variant.py) shows it.
- **Headers and footers** (T116): the model reads the parts a section
  references, the first page's (`w:titlePg`), the even pages' (with
  `w:evenAndOddHeaders`) or the default, and stacks each part's
  paragraphs as it stacks a table cell's, with `PAGE` and `NUMPAGES`
  filled for the page. A header's block starts at `w:pgMar`'s
  `w:header` from the page top; a footer's block ends at `w:footer`
  above the page bottom. An anchored picture takes no room, an inline
  one its height; a paragraph border's centre gives the rule's y. Word
  ends the body above a footer that reaches over the bottom margin and
  starts it below a header that reaches over the top margin, and so
  does the model, notes area included: before T116, p10's 9 pt `PAGE`
  footer at 720 twips from the page's edge, under a 1 cm margin, had its
  top near 793.7 pt against the margin's 813.54. That explains T114's
  Word record, where Word moved p10's Figure 1 to page 2: the caption's
  line no longer fitted above the footer, and the picture followed it by
  Captioned Figure's `keepNext`. Since T116 the built-in page number is
  8.5 pt at half the margin (D37), its line box's top at 816.25 pt on
  p10 and at 814.12 pt on case-z, inside the margin, so no body line
  moves. A part the model cannot read (a table, a frame, a drawing
  other than one inline picture) takes no room and gives no lines.
  design.md's exception 37 covers this difference between the formats:
  the PDF and HTML draw such furniture over the body.
- **Paragraph borders** add their space and width above the first line
  (top) or below the last (bottom), at a natural page top too, where Word
  still draws a paragraph's top border (since T113's review); Word's
  joining of adjacent paragraphs with equal borders into one box is not
  modelled. writer's adjacent code boxes alternate their borders, so that
  Word never joins them (docx-output.md §4.6).
- Word's page top comes from the DOCX's `w:pgMar`. When a design sets no
  margins, writer's DOCX has 1 inch where the PDF has 25 mm. That is a
  difference between the outputs, not a model limit.

These are model limits, not Word measurements. R12 §2 lists what was
measured in Word itself.

## Chrome

The harness drives **one long-lived headless Chrome over the DevTools
protocol** (`cdp.mjs`) for all documents of a run. Chrome's one-shot headless
modes (dumping the DOM, printing to PDF or taking a screenshot from the
command line) hang on this machine and must not be used in `scripts/xfmt`.

Each run uses a fresh profile directory whose name starts with
`xfmt-chrome-`, in `$TMPDIR`. `run.py` starts the DevTools client in its own
process group. On every way out (success, a failed document, a timeout of
300 s, Ctrl-C, SIGTERM or SIGHUP) it stops that group, kills anything still
running with the profile, and removes the profile. After a run,
`pgrep -fl xfmt-chrome` prints nothing. When Node or Chrome cannot be
started, every document fails with exit status 2 and no profile is left.
Only SIGKILL of `run.py` itself skips this. The client then finishes its
jobs, closes Chrome and removes the profile by itself.

`cdp-eval.mjs` uses the same client to evaluate one script in one page, for
probes such as `scripts/xfmt/probes/residual` and `scripts/xfmt/probes/center`:

```sh
node scripts/xfmt/cdp-eval.mjs page.html out.json expr.js --media print --width 600
```

## List geometry

The table compares vertical positions only. T112's horizontal positions
(design.md §0.4) are checked by `tests/typst_lists.rs` for the PDF, from
Typst's frames, and by the probe `scripts/xfmt/probes/lists` for HTML,
through the same DevTools client: `geom.mjs` reads each `li`'s text start,
its `::marker`'s border box (`DOM.getBoxModel`) and its checkbox, and the
boxes and text starts of `dt`, `dd`, `blockquote` and `hr`, in pt from the
document's content edge.

```sh
cargo build --release
mkdir -p "$TMPDIR/lists"
cp scripts/xfmt/probes/lists/doc.md scripts/xfmt/probes/lists/writer.toml \
    "$TMPDIR/lists/"
target/release/writer build --to html,pdf "$TMPDIR/lists/doc.md"
node scripts/xfmt/probes/lists/geom.mjs "$TMPDIR/lists/out/doc.html" \
    "$TMPDIR/lists/print.json" --media print --width 605
```

With writer at T112 and Chrome 158.0.8127.37, print media and the DOCX's
text width (605 px), against the PDF's from the left margin, in pt:

| | HTML (print) | PDF |
|---|---|---|
| Text, levels 1 to 4 | 30.25, 60.49, 90.74, 120.98 | 30.25, 60.50, 90.75, 121.00 |
| Bullet's right edge, levels 1 to 4 | 22.00, 52.24, 82.49, 112.73 | 22.00, 52.25, 82.50, 112.75 |
| Number's right edge, levels 1 and 2 | 22.00, 52.24 | 22.00, 52.25 |
| Task box | checkbox 12.25 to 22.00 | ☐ and ☒ ending at 22.00 |
| Description | 16.50 | 16.50 |
| Quote, nested quote | 15.25, 30.49 | 15.25, 30.50 |
| Rule | 0.75 high | 0.75 high |

On screen the lengths in em are 12/11 of these, as the root font is 12 pt
there (D8); the quote's 1.5 pt border, the rule and the 13 px checkbox
keep their size. Word's are its XML by construction (`tests/docx_lists.rs`).

## Page background (T116)

T116's third criterion, `colors.background` filling the page in all
three formats, is checked by `cargo test` (`tests/typst_furniture.rs`'s
`colors_background_fills_every_page_under_the_page_number`,
`tests/html_furniture.rs`'s `the_background_colour_fills_the_printed_page`
and `tests/docx_furniture.rs`'s
`background_colour_is_a_page_sized_picture_in_every_header`) and was read
once as a raster. The document was case-w's two pages (`case-w.md` and
`case-w.toml`) with `[design.colors] background = "#f3eee0"` added. The
PDF was rasterised by Ghostscript, and printed HTML was printed by
`cdp-print.mjs` (print media, 605 px, `printBackground`) and rasterised
the same way:

```sh
cargo build --release
target/release/writer build "$TMPDIR/bg/doc.md"
gs -q -dNOPAUSE -dBATCH -sDEVICE=ppmraw -r72 \
    -sOutputFile="$TMPDIR/bg/pdf-%d.ppm" "$TMPDIR/bg/dist/doc.pdf"
echo '[{"html": "dist/doc.html", "lines": "lines.json", "pdf": "print.pdf",
    "media": "print", "width": 605}]' > "$TMPDIR/bg/jobs.json"
(cd "$TMPDIR/bg" && node "$OLDPWD/scripts/xfmt/cdp-print.mjs" jobs.json)
gs -q -dNOPAUSE -dBATCH -sDEVICE=ppmraw -r72 \
    -sOutputFile="$TMPDIR/bg/print-%d.ppm" "$TMPDIR/bg/print.pdf"
```

At 72 dpi a pixel is a point, so an A4 page is 595 × 842 pixels. A
short script read the four corners, a point in each margin and the
centre of the text area, and counted each region's pixels that are the
colour, pure white or anything else (glyphs and their anti-aliasing),
with the margins 71 pixels deep (25 mm). With writer at T116 and Chrome
158.0.8127.37:

| Region (pixels) | PDF p1 | PDF p2 | print p1 | print p2 |
|---|---|---|---|---|
| Whole page (500 990) | 500 793 / 0 / 197 | 500 792 / 0 / 198 | 500 463 / 0 / 527 | 500 463 / 0 / 527 |
| Top margin (42 245) | 42 245 / 0 / 0 | 42 245 / 0 / 0 | 42 245 / 0 / 0 | 42 245 / 0 / 0 |
| Bottom margin (42 245) | 42 240 / 0 / 5 | 42 239 / 0 / 6 | 42 227 / 0 / 18 | 42 221 / 0 / 24 |
| Left margin (49 700) | 49 700 / 0 / 0 | 49 700 / 0 / 0 | 49 700 / 0 / 0 | 49 700 / 0 / 0 |
| Right margin (49 700) | 49 700 / 0 / 0 | 49 700 / 0 / 0 | 49 700 / 0 / 0 | 49 700 / 0 / 0 |
| Text area (317 100) | 316 908 / 0 / 192 | 316 908 / 0 / 192 | 316 591 / 0 / 509 | 316 597 / 0 / 503 |

Each cell is colour / white / other. Every corner, every margin point and
the text area's centre read `#f3eee0` on all four pages, and no pixel is
white: the colour fills each sheet edge to edge, margins included, in the
PDF (`set page(fill:)`) and in printed HTML (`@page { background-color }`
with `print-color-adjust: exact`, C60). The bottom margin's other pixels
are the page number; printed HTML has more of them because Chrome
anti-aliases glyphs with more intermediate shades.

Word was not opened (D43 is a later stage). The DOCX's `sectPr`
references `header1.xml` (default) and `footer1.xml`, with `w:header` and
`w:footer` 709. `header1.xml` holds one `wp:anchor`, `behindDoc="1"`,
`relativeHeight="0"`, `positionH` and `positionV` relative to the page at
offset 0, `wp:extent` 7560310 × 10692130 EMU (A4), `a:stretch` and
`adec:decorative`. Its media part is an 82-byte PNG of one pixel (IHDR
1 × 1, 8-bit RGB; IHDR, sRGB, IDAT and IEND chunks) in `#f3eee0`.

## Reference documents

`tests/xfmt/xfmt.toml` lists them, with comments on each field:

- `r12/p1.md` to `r12/p7.md`: R12's probes (R12 §2, §6 to §8), with R12's
  theme and Source Sans 3 in `r12/theme`.
- `r12-vocab/p10.md`: the title block, the contents and tables. It uses a
  theme that extends R12's with the vocabulary styles. Its screen layout
  uses screen media, because print media hid the contents until T109. Its
  print has print media like every other, and since T109 (D10) the
  contents without page numbers.
- `r13/residual.html`: R13 §3.2's plain-CSS probe, in Chrome only. Its
  screen column is R13's "Plain CSS" row.
- `case-a.md` and `case-b.md`: R13's probes (a) and (b), the same eight
  lines without `[design]` and with a theme-like design (Source Sans 3,
  10.5 pt, line height 1.4). T108's first criterion reads case-a.
- `case-c.md`: T109's probe (c), the built-in design's title block (with an
  affiliation), abstract, contents and three heading levels, no
  `[design]`. Its viewport is 800 px, a desktop's: at the DOCX's text width
  the default theme's narrow-screen rule (`max-width: 40rem`) set the title
  at 2em until D70 removed it. T109's criteria 2 to 4 read it.
- `case-d.md`: T110's probe (d), the built-in design's figures and
  captions, no `[design]`: three image figures (an untagged 200 × 100 px
  PNG, 150 pt wide; a 300 × 150 px PNG tagged at 300 dpi, 72 pt; a
  2000 × 100 px one, clamped to the text width), a table figure and a code
  listing, between body paragraphs. It fits one page in every format.
  Word's picture lines are not compared; since T114's harness its table
  rows are.
- `case-e.md` to `case-k.md`: T112's probes, the built-in design, no
  `[design]` but in (k). (e) has tight bullet and numbered lists with a nested level,
  a loose list with a second paragraph in an item, and a task list; (f) has
  two definitions, a block quote of three paragraphs with a nested quote, a
  horizontal rule between paragraphs, a description of two paragraphs and
  one that ends in a tight list; (g), from T112's review, has tight lists
  in loose items before the next item, a continuation paragraph and the
  paragraph after the list, rules that end items, an ordered task list and
  a task list with a plain item; (h), from its second review, has a loose
  list nested in a tight item before the next outer item, a loose list of
  one item, a rule before a heading at the top level and at the end of an
  item, a heading before a rule and a rule between a quote and a list;
  (i), (j) and (k), from its third review, have block quotes that start or
  end with a rule or a heading, list items that start with a quote, a
  heading or a rule, and a rule before a block quote and a design div
  (`::: spaced`) and inside such a div, under a `[design]` that gives
  `Block Text` and `spaced` 30 pt above and below, more than the rule's
  space after. (e) to (h) nearly fill their pages, so (g) to (k) are
  documents of their own. (j)'s rule item adds a PDF-only `p1 at: •` row,
  not compared. T112's first criterion reads them and p7's list and quote
  rows.
- `case-l.md` to `case-o.md`: T113's probes, the built-in design, no
  `[design]`. (l) has a plain code block, a numbered one and one with a
  highlighted line, inline code in a line, and code in a tight list item
  and in a block quote; its numbered lines key without their numbers
  (above). (m) has two display equations, one labelled, and inline math,
  with `[math] html = "mathml"` (KaTeX sets text as spaced lines, which
  breaks a line's key); Word's equations are not modelled (`word.py`), so
  its rows compare the PDF and HTML only. (n) has a GitHub-style note and a
  `warning` div, each with a title and two paragraphs, and a `tip` after a
  rule. (o) includes one notebook cell (`case-o/cell.ipynb`) between
  paragraphs, with `[notebook] show_prompts = false`; its input lines
  start with a label, as `MARKER` would strip HTML's tokenised `" OB2"`
  but not Word's. T113's PDF stage recorded their tables first; its
  Word and HTML stages record them again.
- `case-n2.md` and `case-o2.md`: T113's integration probes, the built-in
  design, no `[design]`. (n2) puts a note after a note, then a note after
  a heading, before a figure, after a figure, before a code block and a
  warning after one (C30's callout → callout row, 52.80 pt); after a
  forced page break, a tip nested at the end of a note, then a paragraph,
  and again, then a heading (T113's review: the inner box's padding stays
  inside the outer one, 52.80 pt to the paragraph). (o2) has two
  code blocks in a row, then one notebook cell (`case-o2/cell.ipynb`) with
  `[notebook] show_prompts = true` (D29): an input with its `In [1]:`
  prompt, a stdout and a stderr stream, an `Out [1]:` result and an error,
  so its rows read the prompts and the stderr and error boxes in every
  format.
- `case-p.md` to `case-r.md`: T114's probes, the built-in design, no
  `[design]`, from its survey. (p) has tables in the body flow: a
  paragraph before and after a table of three rows, two tables in a row,
  a heading before a table, a captioned table and a table that ends the
  document. (q) has tables in containers: after a loose list item's text,
  a block quote that is only a table, a table that ends a note, one in a
  div (`::: box`), and, after a forced page break, a table between two
  notes; its second page's number added a `Pr+7.88` fault, as case-n2's
  did, until T116 (C59) put printed HTML's page number where the PDF's
  is. (r) includes a notebook (`case-r/cell.ipynb`) with
  `[notebook] show_prompts = false`: two code cells whose outputs are HTML
  tables, a Markdown cell between them. The first table has no head row,
  and its middle row's last cell holds two lines (so that the second line
  keys alike in every format); the second has row headers and an empty
  first head cell. A third code cell, after a second Markdown cell, has a
  Markdown output of two tables with a paragraph between them (T114's
  integration: only the tables at an output's edges take the cell's
  spaces, the inner ones keep the table's). A row's line is its cells'
  text in order (`RB1 EFH RB2 EFH`).
- `case-s.md`: T114's review probe, the built-in design and one declared
  div style (`[design.styles.box]`, 30 pt spaces and a 2em indent): a
  table that opens the document (Word holds its space before on a
  separator paragraph, design.md §0.3 "Page tops"; `word.py` keeps the
  row after an empty paragraph the page's first line, so that its top is
  compared), a paragraph, and a table that is all of that div, then a
  paragraph. Its top row in print is `Pr-0.62`: printed HTML's row
  stands 1.55 pt below the PDF's, as its paragraph does 1.60 pt below,
  but the row's c (Chrome's whole-pixel offset less the Word model's
  part of a `Compact` line above its baseline) is 0.37 pt larger than a
  paragraph's; the gaps below it agree.

- `case-t.md` to `case-v.md`: T115's probes, the built-in design, no
  `[design]`, each on one page. (t) has footnotes: three one-line notes,
  a note of two lines (a line break), a note of two paragraphs, a note
  that holds a block quote of two paragraphs and ends with it, and an
  inline note (`^[…]`). (u) has an IEEE
  bibliography (`case-u.bib`) of eleven entries, so that its labels reach
  `[10]`, one of them two lines long, cited as a group, with a prefix and
  a locator, and bare, placed by a `::: bibliography` div between
  paragraphs. (v) has an APA bibliography (`[references] style =
  "apa"`): a hanging indent and no label, one entry two lines long.
  `case-t2.md`, T115's integration probe, has lists in notes: a note
  whose paragraph is followed by a tight list with a nested item and then
  a paragraph, and a note that holds a loose ordered list (D33: a tight
  list's items stay List Item's space apart, a loose list's take the
  note's gap, and the paragraphs around a list keep the gap).
- `case-w.md` to `case-z.md`: T116's probes, the built-in design, each
  page with two or three body lines and the furniture. (w) has no
  `[design]`: the built-in page number on both pages (D6, D37). (x) has
  three pages, a 12 mm `header_offset` and a 10 mm `footer_offset`, a
  header whose `first` variant is empty, so that it shows on pages 2
  and 3 only, and a footer of two lines, the second with `{page}`; both
  slots replace the built-in footer whole (D38), so they take the slots'
  own alignment, size and colour (R13 rows 5.20 and 5.21). (x2) has a
  header with a rule below it, a 12 mm offset and a 40 mm top margin
  (row 5.28; its `header rule: y` rows compare Word's border with the
  PDF's stroke). (x3) has a header image 40 mm wide
  (`case-x3/logo.png`, 400 × 100 px, no density) with a 3 mm gap above
  its line, a 12 mm offset and a 40 mm top margin (row 5.31). (x4) has
  three pages, a 9 pt header of two lines beside one flush-right line,
  with a rule below, and a 7 pt footer of one line beside three
  flush-right lines, the last with `{page}`, with a rule above: the tab
  between the columns takes the line's size, and the footer's rule
  reaches into the body's area (design.md exception 37), so its row
  checks that a rule is found on its slot's half of the page; the header
  rule's rows are outside tolerance by Word's whole-point border gap
  (exception 18). (z) has three pages with a 1 cm bottom margin, p10's,
  under the built-in footer: at half the margin Word's footer stays
  inside it and moves no body line.
- `case-y.md` and `case-y2.md`: T117's probes of the built-in design's
  div classes (D49). (y) has no `[design]`: `center`, `right`, `left`,
  `small` and `large` around paragraphs, a centred div that starts with
  a heading and ends with a rule, one around a callout and a table, and
  one around code. (y2) declares a `boxed` style with 30 pt spaces and a
  `framed` one with a border on all sides. Its first page has centred
  and right-aligned lines that end in a stop (C73), `small` around
  `center` (sizes combine by nesting, C69), a heading, code, a list and
  a quote in `small`, and one div that names two classes (only the
  first applies); its second a table, a callout, a definition and a
  list in `small`, and a heading, quote, list and table in `center`; its
  third a table among paragraphs in `boxed`, `framed` around a table
  (from T114) and a `boxed` div that opens with a table and has two
  paragraphs after it; its last `boxed` divs whose edges are a heading,
  a rule or code (C74) and a note that holds `center` and `small` divs
  (C69, C75), last so that HTML's endnotes follow it there too.
- `keep/k1.md` to `keep/k16.md` (tables `k1` to `k16`, under
  `keep/writer.toml`): T117's probes of where a page breaks (D44 to D47,
  C70 to C72, C80). Each fills page 1 with `F` lines and ends it with
  the block it probes, which `together` keeps together (row 5.9) or
  `sticky` keeps with the next (row 5.8): (k1) and (k2b) such divs that
  the page end would split, and (k2) one that fits but its next does
  not, which go to page 2 whole (D44); (k3, k3d) code and (k4) a
  callout, which break; (k5, k5b) a table, which breaks between rows
  with its head repeated, and (k5c) a row of one column whose cell wraps
  to six lines, which splits (D47); (k6) a list item; (k8) a callout at
  a page top (exception 23); (k9) a div kept together taller than a
  page (C71); (k12, k12b) a table figure and (k12d, k12e) a listing
  figure, which break with the caption kept with what follows; (k15) a
  term kept with its description (C72); (k16) a div kept together
  around a list, code and a table. Their `W page N` and `Pr page N`
  rows, and the page-top rows, show where each format breaks.
- `t118/l1.md` to `t118/l3b.md` (tables `l1`, `l2`, `l3` and `l3b`,
  under `t118/t118.toml`, and `t118/l3b.toml` for l3b): T118's probes
  (C90) in German (`de-DE`) with the built-in design. (l1) Long
  compounds in three paragraphs, a tight list, a quote, a table and a
  note: hyphenation is off by default (D60), so every format breaks at
  the same spaces, and a hyphen would change a line's key and leave rows
  unmatched. (l2) Superscripts and subscripts (D54) in body lines, both
  headings, a quote, a table cell and a note, each between plain
  lines: every pitch is the plain one (body 30.25 pt in the PDF, 30.00
  in print), where print gave 33.08 before T118; in Word a line with a
  subscript grows below (exception 36), its `W+` rows modelled from
  T118's Word record. (l3) A paragraph of six
  lines at page 1's foot with two lines' room and, after a forced break,
  one at page 3's foot with four lines' room: widows and orphans of two
  lines (D59) leave those breaks alone, so page 2 starts with PA3 and
  page 4 with PB5 in every format (print.css's old 3 moved both). (l3b)
  Widows and orphans of one line, with one line's room at page 1's foot
  and five at page 3's: PC1 stays alone at page 1's foot and PD6 goes
  alone to page 4's top. Their text has no f, whose ligatures
  Ghostscript's text garbles.
- `t118/j1.md` (table `j1`, under `t118/j1.toml`): the follow-up to
  T118 and T119's probe of headings under justified text (D64), in
  English (`en-GB`) with `text.justify` on and `text.hyphenate` off, so
  that line keys stay stable. A level-1 heading over three lines and a
  level-2 heading over two, each with a justified paragraph after it;
  a level-2 heading in a `center` div and a level-3 heading in a
  `right` div, each with a paragraph, whose `x:` rows compare the
  lines' middle and end; and a level-2 heading in a div whose style
  (`wide`) is aligned `justify`. Every line of every heading breaks
  where the PDF's does and keeps the div's alignment, never its
  justification. The case has no contents list: the Word model sets no
  right tab, so its contents rows would measure the model, not Word.
  Until D71 the first line of the centred and the right-aligned bold
  heading stood 1.90 and 3.04 pt further right in the PDF than on
  screen (`H-1.90 Pr-2.27`, `H-3.04 Pr-3.41`), while the second line
  agreed: that was the line's trailing space, which Typst keeps as a
  glyph and `txtwrite` reported inside the PDF's span. Since C130 a span
  ends at its last glyph that is not a space, and the two rows read
  226.77 and 453.54 in the PDF, `ok`.
- `t119/b1.md`, `t119/b2.md` and `t119/b3.md` (tables `b1`, `b2` and
  `b3`, under `t119/t119.toml` and b3 under `t119/b3.toml`, with
  `img-a.png` and `cell.ipynb` beside them): T119's probes of the page
  top after a forced break, with the built-in design, MathML and no
  prompts. (b1) A break before each of 17 kinds of first block: a
  paragraph, H1, H2, H3, a bullet and a numbered list, a quote, a table
  without and with a caption, code, a callout, an image
  figure, a listing, a display equation, a `spaced` div (30 pt before
  and after), a definition list and a notebook cell, each followed by
  two body paragraphs. (b2) Breaks inside plain divs (`box`, `center`)
  before a heading, a break before a div that opens with a heading, two
  divs deep and in a `center` div, a break that ends a `box`, a callout
  and a table in a `box`, a list item that starts with a heading, and a
  rule. Each page top prints within 0.5 pt of the PDF's after c but
  b1's table without a caption and callout and b2's callout, table and
  paragraph after the rule (`Pr-0.62`, `Pr-0.72`; design.md exception
  50, the callouts' `W-9.37` exception 23); b1's equation is 0.73 pt
  high by hand and spills a sliver at page 14's foot (84 printed
  baselines). (b3) b1's captioned table, listing and definition list
  after a break, under t119.toml with 30 pt before `Table Caption`,
  `Caption` and `Definition Term`, which layer 0 does not give them:
  the captions print at 81.75 and the term at 82.50 (PDF 79.81 and
  80.70), as at layer 0, where they printed 29.63 pt lower before
  print.css's rule named `figcaption` and `dt`. writer refuses a page
  break inside a list item, a quote, a callout or a div the PDF makes a
  block (design.md D67, `page-break-in-container`), and the PDF stacks
  a `.columns` grid, so neither is in the case (tests/html_design.rs
  checks the columns). A `.no-print` div is
  hidden in print only, so a break at its end, which breaks the PDF's
  page and not the print's, is not in the case either
  (tests/html_design.rs checks that the rule skips it).
- `t119/b4.md` and `t119/b5.md` (tables `b4` and `b5`, b4 under
  `t119/b3.toml`, b5 under `t119/b5.toml`, which adds 30 pt after
  `Image Caption`): the follow-up to T118 and T119's probes of a
  caption's and a term's space in the middle of a page (design.md C97,
  C105, C106). (b4) b3's captioned table, listing and three definition
  terms with no break: the PDF now sets the larger of `Figure`'s space
  and the caption's or the term's own above it, as HTML and Word do, so
  a paragraph to a table's or a listing's caption is 46.71 pt and to a
  term 47.60 in every format (the PDF gave 35.96 and 30.25 before). (b5)
  An image figure at the top level and at the end of a list item, whose
  caption's space after is the space below (46.89 pt in the PDF, 46.88
  on screen after c, 46.90 in Word; 36.14 before), a table caption that
  opens a quote, and a term and a captioned table that open a `center`
  div. The PDF and HTML drop the opening caption's space at the quote's
  top (29.36 and 29.35); Word kept it until D73 (`W+17.35`, design.md
  exception 52, retired; `W+6.60` at layer 0) and since C147 drops it
  too, 29.36. The table that ends the quote was
  `H+3.85` and with it the printed mean (+0.25 pt) until D71: HTML let
  the table's space after out of the quote, as at layer 0. Since C127
  it reads 37.26 / 37.25 / 37.24 (Word / PDF / screen after c) and the
  printed mean +0.00 pt. The `center` div's table falls to page 2 in
  every format.
- `d71/c1.md` (table `c1`, under `d71/c1.toml`, with `img-a.png` beside
  it): D71's probe of a container's last block (design.md §0.3,
  C127–C129), under styles `ten` (10 pt before and after), `forty`
  (40 pt) and `pre` (10 pt before only, so the body's space after
  below, C128). A captioned table, a loose list, a definition list, a
  callout, a display equation and an image figure that end a `ten`
  div; a definition list that ends a `forty` div; a loose list and a
  captioned table that end a callout; a captioned table that ends a
  `pre` div; an image figure that ends a quote; and a quote in a
  non-last list item of a quote, ending in a captioned table. The
  container's space after holds below each in every format: for
  example 34.61 / 34.60 / 34.59 (Word / PDF / screen after c) below the
  table in `ten`, 57.61 / 57.60 / 57.60 below the definition list in
  `forty`, 50.46 / 50.45 / 50.44 below the callout's table. Before D71
  eleven of its rows and its printed mean (+0.97 pt) were outside
  tolerance, HTML up to 16.49 pt and Word up to 27.34 pt off the PDF.
  The nested quote's row stays `H+3.85` (37.26 / 37.25 / 41.10):
  below the outer quote's non-last list item HTML's chain stops, so the
  inner quote keeps only its direct last child's rule (design.md
  exception 57). The equation's rows are not compared. Pages 5 to 7
  hold the review's cases (C136–C139): a non-last loose item that ends
  in a `ten` div, the div ending in a paragraph, a definition list or a
  loose list, and a non-last definition that ends in one, each the
  body's 30.26 / 30.25 / 30.25 above the next item or term; a rule that
  ends a quote's last loose item or last definition, 53.01 / 53.00 /
  52.99 below the quote; a callout between paragraphs in a `forty` and
  in a `ten` div, 43.46 / 43.45 / 43.44 on either side, as in the body;
  and an empty `ten` and `forty` div, which stand nothing between their
  neighbours (30.26 / 30.25 / 30.25). Pages 8 to 15 hold D73's review
  (C141–C152), under a fourth style, `bar`, a rule on the left with
  padding above: non-last definitions that end in a callout, a captioned
  or an uncaptioned table, an image, a rule or a `forty` div, and a
  description that opens with one, each the closing block's or the
  div's space to the next term (43.46 / 43.45 / 43.44 after the
  callout, 62.36 / 62.35 / 62.34 after the rule, 57.61 / 57.60 / 57.60
  around the `forty` div; C148); non-last loose items that end in a
  `ten` div that ends in a callout or a captioned table, and a
  definition list that ends a non-last loose item; loose lists with a
  heading-only and a code-only item; a term with two definitions, the
  first ending in a `ten` div (27.61 / 27.60 / 27.60 to the second,
  C149); empty divs at a quote's top, last in a `forty` div after a
  captioned table, holding only a raw LaTeX block and nested at a
  quote's top; an empty `bar` div, which draws (C142); a callout and a
  table before and opening a `forty` div; two adjacent `forty` divs and
  a `ten` nested last in a `forty`; and two lists of each kind around
  an empty div and a div with only an id, which stay two lists in every
  format (C144). Four of these rows are outside tolerance: a
  heading-only loose item before a code-only one, `W-3.14 H-7.35`, and
  the same in a list whose other items hold paragraphs, `W-3.14 H-3.15`
  (design.md exception 58: the PDF sets the block after a heading-only
  item 3.14 pt lower, and HTML cannot tell a loose list in which no
  item holds a paragraph); the heading after nested empty divs at a
  quote's top, `H+13.34` (exception 59: the outer div is not `:empty`,
  so the heading's margin stands); and the empty `bar` div, 30.26 /
  48.90 / 48.89, `W-18.64` (exception 61: Word writes nothing; the PDF
  and HTML draw the bar, which C142 brought back, and space it alike
  since C157; at cda672ac no format drew it, 30.26 / 30.25 / 30.25).
- `d73/t1.md` (table `t1`, under `d73/t1.toml`, with `img-a.png` beside
  it): D73's probe of a container's top (design.md §0.3, C146, C147),
  under styles `ten`, `forty` and `aft` (10 pt after only, so the
  body's space before, none, at its top). A heading, a captioned table,
  an image figure, an uncaptioned table, a callout, a display equation,
  a captioned listing, a definition list, a paragraph, a tight and a
  loose list and code that open an `aft` div, each with its own space
  above it: for example 32.05 / 32.04 / 32.03 (Word / PDF / screen
  after c) above the heading, 29.36 / 29.36 / 29.35 above the caption
  and 110.31 / 110.30 / 110.28 above the image. A captioned table and a
  term that open a `ten` and a `forty` div, a callout that opens a
  quote and a `forty` div, a heading before an `aft` div that opens
  with one, an `aft` div in an `aft` div, a `ten` and a quote, a
  heading in a `center` div in an `aft` div and a quote, all take the
  container's space in every format, Word included (exception 52
  retired). Pages 8 to 12 hold D73's second review (C158, C160): a
  nested bullet and numbered list in a quote and a nested list in an
  `aft` and a `ten` div, 20.36 / 20.35 / 20.34 from an item's text to
  the nested item; code under a tight item's text in an `aft` and a
  `ten` div, 28.84 / 28.83 / 28.82; and descriptions that open with an
  `aft` div that opens with a callout, a captioned table, an image, a
  heading or a paragraph, with a captioned table in a quote, and with a
  quote, a list and code, each the term's `Definition` space before or
  the block's own, the larger (29.71 / 29.70 / 29.68 to the callout, 19.46 / 19.46
  / 19.45 to the caption, 22.15 / 22.14 / 22.13 to the heading, 20.36 /
  20.35 / 20.34 to the quote). The last paragraph's note holds a quote
  that opens with a nested list, 18.76 / 18.75 / 18.73 between its
  items. Seven rows are outside tolerance, as expected: a paragraph in
  a `forty` div in a `ten` div, 57.61 / 30.25 / 30.25, `W+27.36`, and
  in a `ten` div in a `forty` div, 30.26 / 57.60 / 57.60, `W-27.34`:
  Word's top is the inner div's space, the PDF's and HTML's the outer's
  (exception 60); a table that starts a list item in a quote, 67.52 /
  37.25 / 37.24, `W+30.27` (exception 28); a captioned table that opens
  the first item of a list in an `aft` div, 35.96 / 30.25 / 30.25,
  `W+5.71`; and the note's quote, which in Word stands no space under
  the note's paragraph, 16.01 / 21.50, `W-5.49`, so the note area
  starts lower, `W+5.44` from the body's last line and `W+5.25` at its
  rule (the last three open point 33). The equation's rows are not
  compared.
- `d73/t2.md` (table `t2`, under `d73/t2.toml`): open point 32's
  probe, under a `Definition` style whose `space_after` is 4 pt. A
  definition of two paragraphs, a last definition before a paragraph,
  a term with two definitions and a note that holds a definition list.
  Word reads `Definition`'s space after between a definition's
  paragraphs and below the list, where the PDF and HTML keep the
  body's: four rows `W-8.64` (21.61 / 30.25 / 30.25). In the note Word
  writes the list in the body's `Definition Term` and `Definition` at
  the body's size, so its seven note rows are outside tolerance
  (`W+1.61` three times between term and definition, `W-4.60` above
  the list, `W+0.71` below it, and with the taller note area the rule
  `W-1.17` and the body's last line to the first note `W+33.59`); HTML's
  note list agrees with the PDF (C149).

Each document's table is kept in `tests/xfmt/expected/<name>.txt`. The
tables were recorded with writer at ead21e88 and Chrome 157.0.8103.79 on
macOS, again with T108's built-in design, again with T109's, and with
T110's under Chrome 158.0.8127.37 (case-d added; p10 recorded again, as
only T110 moved it: the gap above its table caption now agrees in every
format, and printed HTML no longer moves its figure to page 2), and with
T112's under the same Chrome (case-e to case-k added; p7 recorded again:
its list and quote rows now agree in every format), and with T113's PDF
stage under the same Chrome (case-l to case-o added; p7 and case-d
recorded again: their code rows in the PDF are C30's), and with its Word
stage (p7, case-d and case-l to case-o recorded again: their Word rows
now agree with the PDF), and with its HTML stage (p7, case-d and case-l
to case-o recorded again: their HTML rows now agree with the PDF, and
case-m's equations, which are not compared, sit closer to the text), and
with its integration stage (case-n2 and case-o2 added; no other table
moved: the stage's Word fix, `Cell Prompt`'s own line, shows only in
case-o2's prompt rows, and `Source Code` taking `[design.code]`'s equal
line height changes no output), and with its review fixes (case-n2
recorded again with its second page; no other table moved, the model's
top border at a page top included), and with T114's integration stage
under the same Chrome (case-p to case-r added; p7, p10 and case-d
recorded again: only their table rows changed, which Word's model now
places and which agree in every format, and with them p10's page-2 top
row, which the model now reaches; no page break moved), and with
T114's review fixes (case-s added; no other table moved), and with
T115's integration stage under the same Chrome (case-t, case-t2, case-u
and case-v added; no other table moved), and with T115's review fixes
(case-t recorded again: its quote in a note has two paragraphs, which
HTML now puts the note gap apart, and the note after it is the gap
below, its back-link in the quote's last paragraph; no other table
moved), and with T115's follow-up (case-t and case-t2 recorded again:
D36's smaller, lower marks, the separator's space after added to the
first note's and the hair space after a note's number bring every Word
row to the PDF's, within 0.3 pt, and with them back to `ok`; no other
table moved), and with T116's under the same Chrome (case-w, case-x,
case-x2, case-x3 and case-z added; every other table recorded again for
its page-number rows alone: each now has a Word value and, under C59,
printed HTML's within 0.5 pt of the PDF's, at 800.44 / 800.46 / 800.25
pt under 25 mm margins and 824.52 / 824.49 / 824.25 on R12's 10 mm
probes, Word / PDF / print; no body row moved), and with T116's review
fixes (case-x4 added; no other table moved), and with T117's under
Chrome 158.0.8127.107 (case-y, case-y2 and the 18 keep probes k1 to k16
added; no other table moved, case-f's included), and with T118's
harness stage under the same Chrome (l1, l2, l3 and l3b added; no other
table moved: T118's scripts, widows, orphans and hyphenation change no
line of the other documents, and the kerning the model now adds changes
no x row, since no label or note number holds a kerned pair), and
with T118's Word stage (l2 recorded again: Word's model now grows a line
that holds a lowered run, as Word does, so l2's six lines after a
subscript are 0.52 to 1.28 pt longer in Word than in the PDF (exception
36), its note's number line 0.65, and the notes area and its rule 0.64
higher, which leaves the body's last line 5.23 closer to the first
note; no other table moved, ligatures and small capitals included,
since no label or note number holds a ligature or small capitals), and
with T119's under the same Chrome (b1 and b2 added; p5 and p6 recorded
again: printed HTML's first line after their forced page break now
meets the PDF's, 39.00 against 39.02 and 42.75 against 42.15, where it
printed at 56.25 and 54.75, and p5's page-2 gaps keep their mean, the
0.75 pt grid's phase swapped; no other table moved), and with T119's
review (b3 added, all rows within tolerance; `figcaption` and `dt` in
the rule's list and its `.no-print` exception move no line of the other
tables), and with the follow-up to T118 and T119 under the same Chrome
(j1, b4 and b5 added; no other table moved: layer 0 gives no caption or
term a space larger than `Figure`'s, no recorded case holds a trailing
or contained break or justifies its text, and b3's page tops after a
break did not move), and with D71 under Chrome 158.0.8127.108 (c1
added; j1 recorded again for its two `x:` rows, C130, and b5 for its
table that ends a quote and its printed mean, C127, above; no other
table moved), and with D71's and D72's review under the same Chrome
(c1's pages 5 to 7 added, all within tolerance; no other table moved),
and with D73 and D74 under the same Chrome (c1's pages 8 to 15, t1 and
t2 added; b5 recorded again for its caption that opens a quote, which
Word now sets at 29.36, as the PDF does, C147; no other table moved):
73 tables, 2546 lines in all. 2305 rows are compared, and 50 are
outside tolerance:
c1's nested quote (`H+3.85`, exception 57), its two loose items
without a paragraph (`W-3.14 H-7.35` and `W-3.14 H-3.15`, exception
58), its heading after nested empty divs at a quote's top (`H+13.34`,
exception 59) and its empty `bar` div (`W-18.64`, exception 61), t1's
nested spaced divs (`W+27.36` and `W-27.34`, exception 60), its table
that starts a list item (`W+30.27`, exception 28), its captioned table
that opens a list item in an `aft` div (`W+5.71`) and its note's quote
that opens with a list (`W-5.49`, `W+5.44` and `W+5.25`; open point 33)
and t2's four definition rows (`W-8.64`, open point 32) and seven note
rows (Word's note definition list at the body's size) above,
l2's nine above, b1's and b2's five above (exception 50), case-s's top
row in print (`Pr-0.62`, above; exception 50), p10's
figure caption on screen (`H-3.98`, below), case-x4's header rule on
each of its three pages (`W-0.42`, exception 18), case-y2's bordered
div around a table (`W-0.89 H+16.49` and `W-0.89 H+3.84`, and with
them its printed mean, +0.37 pt; design.md exception 44), k5b's
repeated head row at page 2's top in print (`Pr-0.62`, case-s's), k8's
callout at page 3's top (`Pr-0.72 W-9.37`, exceptions 50 and 23) and k9's div
kept together taller than a page, which the PDF breaks where it stands
and Word's model and print first move to page 2 (`Pr page 2 W page 2`,
`Pr page 3 W page 3` and `Pr+604.88`, exception 3). k5c's row of six
lines splits 2 + 4 in the PDF and print and 3 + 3 in Word's model; the
line Word's model carries over has no match and no row. T116 removed
eight others, printed HTML's page numbers in p5, p6, p10, case-c,
case-n2 and case-q.
p10's theme sets `text.screen_scale = 1`, so that its screen layout is
not 12/11 larger than the PDF (D8). M9 set out to remove such
differences; T119 removed HTML's space before after a forced page
break (p5, p6). p10's figure row keeps a screen-only
difference: its `width=30%` image is 30% of a column that the
default theme's narrow-viewport padding makes 44 px narrower than the
print's. Another Chrome version or other fonts may move the screen and
print columns. Record the tables again (`--update`) and say so in the
commit.

T114's harness stage gave p7's, p10's and case-d's table rows a Word
value (`word.py`) and their HTML rows a cell's true c (`lines.js`); its
integration stage recorded them with T114's tables, so every table row
of the six documents is compared in all four columns and is `ok`; so is
every row of case-s but its top row in print (above).

To add a document, put it and its `writer.toml` under `tests/xfmt/`, add a
`[[doc]]` entry, run `--update` and check the new table by hand before
committing it.

## Unit tests

`scripts/xfmt/test_word.py` checks Word's table model on DOCX it builds
(rules, header rows, two tables, cells of two lines, empty cells,
`w:vAlign`, `w:tblLook`, tables the model leaves opaque, a row moved to
the next page), its footnotes (the stack from the bottom margin with the
last space after kept, the larger of two spaces between notes, the
separator's rule, the body ending above the notes area, the numbers in
reference order, C49's design), its labels and tab stops and its
headers and footers (a footer from the page's bottom edge, a header at
its offset, the body and notes area moved by furniture over a margin,
the first, even and default parts, page fields, an anchored picture and
a rule), its keep rules (T117: `w:keepNext`, widow control and
`w:keepLines`, a chain that fills a page, a row split or kept whole by
`w:cantSplit`, the rest of a split row at the margin, repeated head
rows, a head row kept with the first body row, a wrapped cell and where
`forbidden` forbids a page end), and on
T103's documents in `docs/dev/word-record` (the table readings and the
note readings N1 to N4, D24 and D25), against the gaps predicted there
and Word's readings. `scripts/xfmt/test_run.py` checks the table's x
rows of aligned lines (T117): which lines get one, where each is and
the 0.5 pt tolerance; and the `W page N` fault and the PDF's line breaks
taken across a page turn; and Word's widths with the font's kerning
pairs within a piece, not across two (T118), with the standard
ligatures and in Word's small capitals (T118's Word record); and a PDF
span's right end at its last glyph that is not a space (D71, C130).
`scripts/xfmt/test_metrics.py` checks that a face is found by its
typographic family and by the family Word names it by (T117), and the
kerning pairs it reads (T118): F,A and T,A in Libertinus Serif (-59 and
-49 thousandths of an em), no pair for a label's or a note number's
characters, Source Sans 3's extension lookups with glyph and class
pairs, none in DejaVu Sans Mono, and a legacy `kern` table in a font
built by the test; and Libertinus Serif's standard ligatures (office,
fluffy, fifty) with the pairs taken between the ligatures' glyphs.
`test_word.py` also checks when a run is kerned (`w:kern`, T118), when
it is ligated (`w14:ligatures`) or in small capitals (`w:smallCaps`),
the small capitals' sizes, and a lowered run's growth. They need Python
only, and neither CI nor `cargo test` runs them. From the repository root:

```sh
python3 -B -I -m unittest discover -s scripts/xfmt -p 'test_*.py'
```

## Files

| File | Role |
|---|---|
| `scripts/xfmt/run.py` | The runner: builds, measures, matches, prints the tables |
| `scripts/xfmt/word.py` | Word's model from the DOCX's XML |
| `scripts/xfmt/test_word.py` | Unit tests of Word's table, footnote, furniture and keep model, of kerned, ligated and small-caps runs and of lowered runs |
| `scripts/xfmt/test_run.py` | Unit tests of the table's x rows, `W page N`, the borrowed line breaks, shaped widths and a PDF span's right end |
| `scripts/xfmt/test_metrics.py` | Unit tests of finding a font file by name ID 16 or 1, of the kerning pairs and of the ligatures |
| `scripts/xfmt/baselines.py` | PDF baselines through Ghostscript; usable on its own |
| `scripts/xfmt/strokes.py` | A PDF's horizontal strokes (the footnote separator); usable on its own |
| `scripts/xfmt/metrics.py` | s and A of font files, their advances, kerning pairs and ligatures; usable on its own |
| `scripts/xfmt/cdp.mjs` | The DevTools client and Chrome's lifetime |
| `scripts/xfmt/cdp-print.mjs` | Screen lines and printed PDF for a list of pages |
| `scripts/xfmt/cdp-eval.mjs` | One script evaluated in one page |
| `scripts/xfmt/lines.js` | The baseline reader evaluated in the page |
| `scripts/xfmt/probes/` | R13's probes (§1.2, §3.2), kept as reference, and T112's list geometry (`lists/`) |
