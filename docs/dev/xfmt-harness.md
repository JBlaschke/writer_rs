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
   mark or a subscript stays with its line.
3. **HTML on screen.** One headless Chrome loads the HTML with the
   document's media emulated and a viewport as wide as the DOCX's text
   width (`cdp-print.mjs`). `lines.js` reads each line box's baseline. Each
   baseline is the fragment top plus the font's ascent, which is measured
   with a zero-size inline-block marker. It also reads the offset of each
   block's first baseline below its content top.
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

Word's single line s and ascent A per font come from the build's
`writer-design.json` (`lines`), else from the font files (the document's
folder, `vendor/typst-assets/files/fonts`, the system font folders and
Word's own fonts), else from a short list in `metrics.py`.

Lines are matched across the formats by their text. The key drops a code
line's number before a probe's label (`1 LD1 EFH`: Word and the PDF set the
number as text, HTML in `::before`, which the screen layout does not read;
T113), a list marker, a task's box (☐, ☑ or ☒, after a marker or in its place: HTML's box
is a checkbox, not text), a contents leader with its page number, and
spaces, and folds the case: a style's `case` changes the PDF's text (`upper(..)`), where Word's
`w:caps` and CSS's `text-transform` keep the source's. The first 16
characters of what is left are matched in order with `difflib`.

## The table

```text
== p3
   Word     PDF  screen   scr+c   print  verdict            line
  39.05   39.02       -       -   39.00  ok                 p1 top: HA1 EFH (FirstParagraph)
  25.08   25.06   25.04   25.04   24.75  ok                 HA1 EFH → HA2 EFH (BodyText)
      -  832.73       -       -       -  -                  p1 at: 1
xfmt result: p3: 15 gaps checked, 0 outside tolerance; print: 15 baselines, 0 off the 0.75 pt grid, mean gap after c -0.01 pt against the PDF over 14 gaps ok
```

Rows follow the PDF's lines; a document without a PDF follows the screen
layout. Values are in pt.

- **`pN top:`** is the first line of page N, measured from the page top.
- **`A → B`** is the gap from line A's baseline to line B's. The style in
  brackets is B's Word style, else its HTML `data-style`, class or tag.
- **`pN at:`** is a PDF line that neither Word nor the screen layout has,
  such as a page number in the footer, measured from the page top. It
  takes no part in the gaps around it.

Columns:

- **Word**: the model's gap. It is empty when a table, a drawing, an
  equation or a frame lies between the two lines, because the model does
  not lay those out.
- **PDF**: Typst's gap, read from the PDF.
- **screen**: Chrome's gap on screen.
- **scr+c**: the screen gap corrected for c. c is how far Chrome puts a
  block's first baseline below the block's content top, minus the space
  Word puts above that baseline (R13 §3.2). Two fonts at the same line
  height can give different c, so the gap after correction is screen minus
  (c of B minus c of A). It is empty for a line Word does not have.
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

The `xfmt result` line gives the number of rows compared and the number of
checks outside tolerance. It then gives the number of printed baselines off
the 0.75 pt grid by more than 0.01 pt; each one gets an `off grid:` line
above it. Last comes the mean of (print gap minus the change in c minus the
PDF gap). It is `ok` within 0.1 pt over at least 8 gaps, else `outside`.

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
| HTML printed ↔ PDF, mean gap after c over ≥ 8 gaps | 0.1 pt |
| HTML printed baselines on the 0.75 pt grid | 0.01 pt |

The DOCX's XML is compared exactly elsewhere (the Rust tests); the harness
only reads it.

## What the Word model leaves out

- **Wrapping.** The model does not break lines. A paragraph whose text is
  the exact join of several PDF lines takes the PDF's line breaks;
  otherwise it is one line.
- **Tables, drawings, equations and frames** are opaque, except a
  paragraph that holds one inline picture alone (above). Lines on either
  side keep their positions relative to their own segment, but no gap is
  computed across them.
- **Widow control and keep rules** are not modelled, so Word's page breaks
  can come earlier than the model's.
- **`atLeast` line heights** are used only when the height is at most the
  natural one; otherwise the line gets no Word value.
- **Notes, headers and footers** are not modelled.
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
  the default theme's narrow-screen rule (`max-width: 40rem`) sets the
  title at 2em. T109's criteria 2 to 4 read it.
- `case-d.md`: T110's probe (d), the built-in design's figures and
  captions, no `[design]`: three image figures (an untagged 200 × 100 px
  PNG, 150 pt wide; a 300 × 150 px PNG tagged at 300 dpi, 72 pt; a
  2000 × 100 px one, clamped to the text width), a table figure and a code
  listing, between body paragraphs. It fits one page in every format.
  Word's picture lines and its table are not compared; the rows across
  the table and the listing's code carry T113's and T114's differences.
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
top border at a page top included): 26 tables, 553 lines in all. 423
rows are compared, and 10 checks are outside tolerance, all rows:
printed HTML's first line after the forced page breaks of p5 and p6, its
page numbers in p5, p6, p10, case-c and case-n2, and p10's figure
caption on screen (below).
p10's theme sets `text.screen_scale = 1`, so that its screen layout is
not 12/11 larger than the PDF (D8). These are the differences M9 sets out
to remove, such as tables (p7, case-d) and HTML's space before after a
forced page break (p5, p6). p10's figure row keeps a screen-only
difference: its `width=30%` image is 30% of a column that the
default theme's narrow-viewport padding makes 44 px narrower than the
print's. Another Chrome version or other fonts may move the screen and
print columns. Record the tables again (`--update`) and say so in the
commit.

To add a document, put it and its `writer.toml` under `tests/xfmt/`, add a
`[[doc]]` entry, run `--update` and check the new table by hand before
committing it.

## Files

| File | Role |
|---|---|
| `scripts/xfmt/run.py` | The runner: builds, measures, matches, prints the tables |
| `scripts/xfmt/word.py` | Word's model from the DOCX's XML |
| `scripts/xfmt/baselines.py` | PDF baselines through Ghostscript; usable on its own |
| `scripts/xfmt/metrics.py` | s and A of font files; usable on its own |
| `scripts/xfmt/cdp.mjs` | The DevTools client and Chrome's lifetime |
| `scripts/xfmt/cdp-print.mjs` | Screen lines and printed PDF for a list of pages |
| `scripts/xfmt/cdp-eval.mjs` | One script evaluated in one page |
| `scripts/xfmt/lines.js` | The baseline reader evaluated in the page |
| `scripts/xfmt/probes/` | R13's probes (§1.2, §3.2), kept as reference, and T112's list geometry (`lists/`) |
