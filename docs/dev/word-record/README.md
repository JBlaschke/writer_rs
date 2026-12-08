# Word record inputs (T103)

R13's T103 measures in Word for Mac what R12 §2 left open: where `atLeast`
lines put their extra height, the widow-control default, s and A of Word's
own fonts, and the spacing of lists, quotes, rules, code, equations, tables,
footnotes and captions. This folder holds what the owner needs to take
those readings: the DOCX inputs, their sources, a predicted value for every
reading with its derivation, and the reading sheet below.

Status, 2026-11-23: the readings are taken (Word 16.115.1, macOS 26.7)
and fill the **Word** column; docs/dev/docx-validation.md's "T103 Word
record" lists them by task, with every difference over 0.3 pt flagged
(R13 §6.2, T103 "Accept"). The values live in readings.json, which
`python3 predict.py --write` puts in the sheet.

The committed DOCX files were built with writer 0.3.1
(v0.3.1-16-gead21e88), the release binary of commit ead21e88.

## Before the readings

Record with the readings:
- the date, Word's version (Word > About Microsoft Word; the installed
  bundle said 16.115.1 on 2026-11-22, the earlier records in
  docx-validation.md used 16.114.3) and macOS's;
- the view and zoom: Print Layout at 500 %, as in R12 §2.1;
- the appearance: R12's captures show a dark page with light text (see C).

Fonts:
- w01 to w13 are set in **Source Sans 3** (Regular, Italic, SemiBold,
  Bold), which must be installed: the TTFs in ~/Library/Fonts are the ones
  R12 used and build.sh reads. If Word substitutes another font, every
  design (b) value moves. Check the font box on a body line.
- Calibri, Calibri Light, Consolas and Cambria with Cambria Math come with
  Word (Microsoft Word.app/Contents/Resources/DFonts).

Scripting Word: docx-validation.md's release checklist says not to automate
Word through osascript, since an earlier attempt hung. R12 §2.1 later took
its readings with the scripts in tools/, which drive Word through osascript
with timeouts. Methods C and P can be done by hand; Q and F need the
scripts.

## Inputs

| File | Source | Design | What it probes | Task |
|---|---|---|---|---|
| w01-atleast.docx | design/w01-atleast.md | (b) | where an `atLeast` line puts its extra (raw OpenXML) | T106 |
| w02-widows.docx | design/w02-widows.md | (b) | widow control: none, on, off (raw OpenXML); 12 pages | T118 |
| w03-calibri.docx | design/w03-calibri.md | (b) | s and A of Calibri at 24 pt | T106 |
| w04-calibri-light.docx | design/w04-calibri-light.md | (b) | s and A of Calibri Light | T106 |
| w05-consolas.docx | design/w05-consolas.md | (b) | s and A of Consolas | T106 |
| w06-cambria-math.docx | design/w06-cambria-math.md | (b) | s and A of Cambria Math (captured at 200 %) | T106 |
| w07-lists.docx | design/w07-lists.md | (b) | tight, loose and nested lists, definitions; R13 M4's item style (raw) | T112 |
| w08-quotes-rules.docx | design/w08-quotes-rules.md | (b) | block quote, nested quote, rule | T112 |
| w09-code.docx | design/w09-code.md | (b) | code today; one paragraph per line, three ways (raw) | T113 |
| w10-equations.docx | design/w10-equations.md | (b) | unnumbered, numbered and fraction equations | T113 |
| w11-tables.docx | design/w11-tables.md | (b) | rows and rules; two tables with today's and M10's separator; 3 pt rules (raw) | T114 |
| w12-footnotes.docx | design/w12-footnotes.md | (b) | note pitch, gap between notes, last note, separator | T115 |
| w13-captions.docx | design/w13-captions.md | (b) | figure, image caption, table caption | T110, T114 |
| w14-defaults.docx | default/w14-defaults.md | (a) | R13's (u) rows: body, heading, lists, quote, rule, code, equation, notes | T108, T109, T112, T113, T115 |
| w15-defaults-blocks.docx | default/w15-defaults-blocks.md | (a) | R13's (u) rows: table, figure | T110, T114 |

- **(b)**, design/writer.toml: R12's probe design (R12 §2.1), so that the
  readings sit next to R12 §2 and §8. Source Sans 3 11 pt at 1.35
  (`w:line` 228), P = 3.6 mm = 10.2 pt (Body Text 0 before, 204 twips
  after), A4, margins 10, 20, 30 and 20 mm (top, right, bottom, left). The
  30 mm bottom margin keeps Word's footer inside the margin. X12 and X20
  are exact 12.1 pt and 20 pt lines with no spaces: fences around the
  lines under test. FCalibri and its siblings set one family at 24 pt on
  `w:line` 240, one single line of the family (design/writer.toml says
  why); FCalibriX and its siblings are exact 30 pt fences in the same
  family.
- **(a)**, default/writer.toml: no design, writer's built-in Word styles
  (assets/docx/styles.xml): Calibri 11 pt at `w:line` 264, Body Text 6 pt
  before and after, Heading 1 Calibri Light 18 pt with 18 pt before and
  6 pt after, A4 with 1 in margins. R13's Word values marked (u) are
  computed for this case.
- **Raw OpenXML**: where R13 proposes XML that writer does not write yet
  (M4's item style, a code block as one paragraph per line, M10's 0.7 pt
  separator, thicker table rules, direct spacing after a table, the
  widow-control switch, `atLeast` lines), the source holds a raw
  `{=openxml}` block. The comments in each source say what it is.
- Every text line reads `H<tag> EFH`: flat-footed capitals starting with
  an H, so that captures can follow the H's left stem (R12 §2.1). The
  sheet names lines by their tag.

## Methods

The **Method** column names one or more. Run the commands below from
this folder (docs/dev/word-record) and keep their output outside the
repository, here in ~/word-record-out.

- **C**, baselines from window captures at 500 % (0.2 pt per pixel),
  R12 §2.1. With the scripts:
  `python3 tools/wordrun.py w07-lists.docx ~/word-record-out/w07 --captures 8`
  opens a copy, reads Q, captures the window (`--captures` captures, each
  `--step` small scrolls further down), reads the baselines of page 1 and
  prints both; it creates the output folder. By hand: open the DOCX in
  Print Layout at 500 %, scroll fully left so that the page's left edge
  shows and up so that its top edge shows, and capture the document
  window without its shadow (`screencapture -i -w -o c0.png`, then click
  the window; or Shift-Command-4, Space, then Option-click). Scroll down
  keeping at least two lines of the previous capture in view, capture
  again, and so on; then
  `python3 tools/wordcap.py c0.png c1.png ... --zoom 500` prints each
  baseline in pt from the page's top edge and the gap to the line above.
  - wordcap.py takes a capture's left edge to be Word's canvas and the
    first column that differs to be the page's left edge: a capture with
    the window's shadow, or without the page's left edge, does not read.
  - wordcap.py looks for ink brighter than the paper: R12's Word showed a
    dark page with light text. With a white page, invert each capture
    first (`magick c0.png -negate c0.png`; not tried here). It needs
    ImageMagick's `magick` on the PATH.
  - Page 1 only; the first capture must show the page's top edge, and
    each further capture must share at least two baselines with the ones
    before it.
  - **w06** (Cambria Math): its lines stand up to 134 pt apart, so the
    capture that adds HB2 must show HA2 to HB2, about 285 pt of page or
    1430 pixels at 500 %, more than a window holds. Capture w06 at 200 %
    and pass `--zoom 200` to wordcap.py. After wordq.py has opened it
    (Q, below): `python3 tools/wordshot.py ~/word-record-out/w06/c0.png
    --zoom 200 --up 60`; for each further capture the same command with
    c1.png, c2.png, ... and `--down 5` in place of `--zoom 200 --up 60`;
    then `python3 tools/wordcap.py ~/word-record-out/w06/c*.png --zoom
    200`. At 0.5 pt per pixel this still tells 134.59 from 28.80 and
    gives A to about 0.02; F11 also comes from Q at 500 %. wordrun.py
    captures at 500 % only.
  - wordrun.py pairs Q's page-1 lines with the captured baselines in
    order. A rule, a border, an image, an equation or a table row (two
    cells, one captured line, two Q paragraphs) breaks that pairing, and
    the note lines at the page's foot, which Q leaves out, add baselines.
    So first compare the number of wordcap.py's baselines with the tags.
    For w08, w10, w11, w13, w14 and w15 read wordcap.py's own list and
    match it to the tags by eye. In w14 the quote's left border, the
    empty rule paragraph and the equation come before D19 to D21; D24 and
    D25, like w12's N rows, are note lines that only wordcap.py lists.
  - Lines that do not start with an H cannot be read: caption labels,
    the equation number. A line with a footnote mark, and a note's first
    line (the mark comes first), may read off; the sheet avoids them
    (w12's HA1 and HB1 and w14's HU2 carry the marks).
- **Q**, Word's own line tops: `mkdir -p ~/word-record-out/w07` (wordq.py
  does not create the folder), then `python3 tools/wordq.py
  w07-lists.docx ~/word-record-out/w07/word.json --zoom 500` copies the
  DOCX to ~/Documents/writer-spacing-scratch (without `w:updateFields`),
  opens it, and prints every line's page and `vertical position relative
  to page` (pt from the page's top edge, on a 0.2 pt grid at 500 %) with
  the gap to the line above. `python3 tools/wordtops.py
  ~/word-record-out/*/word.json` reprints them; `python3
  tools/wordclose.py` closes the copies without saving and empties the
  scratch folder.
  - A line top leaves out the paragraph's space before, so the gap between
    two tops is the upper line's box + the space between (+ any border or
    rule). With equal boxes it equals the baseline gap; where it does not,
    the sheet gives the top gap as "Q x".
  - Q reads the main text only, not the notes. Each table cell is a
    paragraph: read the first cell of a row (the tag ending in 1).
- **P**, the page a line lands on: Q's page column, or Word's page view.
- **F**, footnote tops through AppleScript. This snippet was not run;
  run it (Script Editor or `osascript`) on the document wordq.py opened:

  ```applescript
  tell application "Microsoft Word"
      set d to active document
      set acc to ""
      repeat with i from 1 to count of footnotes of d
          set r to text object of footnote i of d
          set y to get range information r ¬
              information type vertical position relative to page
          set acc to acc & i & ": " & y & linefeed
      end repeat
      return acc
  end tell
  ```

- **V**, look at 500 % and describe.

The scripts in tools/ (wordq.py, wordrun.py, wordshot.py, wordcap.py,
wordclose.py, wordtops.py, winlist.swift) are R12's, copied from its probe
tools; wordcap.py gained `--scale` for Retina captures. The readings of
2026-11-23 were taken with two more:

- `python3 tools/wordread.py w07-lists.docx ~/word-record-out/w07-lists`
  reads Q, then captures page 1 at 0.2 pt per pixel (500 % on a 1×
  display, 250 % on a Retina one; `--pt-per-px 0.5` for w06), closes its
  copy, and writes read.json: the baselines, tagged with Q's H lines in
  order. Each capture is placed by the baselines it shares with the ones
  before, within half a scroll click of the expected step; a capture that
  shows the page's bottom edge, where Word may have stopped scrolling, by
  that edge. `--reuse` reads the saved captures again without Word.
- `python3 tools/wordsheet.py ~/word-record-out` takes every row of the
  sheet from those folders (TAGS in the script retags tables, equations,
  captions and notes), prints it next to the prediction with any
  difference over 0.3 pt, and with `--write` saves readings.json.

## How the predictions follow

The model is R12's line box and spaces (design.md §0.3; R12 §2.2 to §2.4)
with R13 §3.3's rule that every block element follows it:

- An auto line of `w:line` L at size z is (L/240)·s·z tall, with
  min(1, L/240)·A·z above the baseline and the rest below. An exact line
  of h has 0.8h above and 0.2h below.
- Between two paragraphs the larger of the space after and the space
  before holds. At a table edge nothing collapses: the paragraph's space,
  the rule and the cell paragraph's space add up (R12 §8's 27.67 pt). Rules
  and paragraph borders add their full width, a border also its `w:space`
  (R13 §3.3 rule 3).
- s and A come from the font tables, as src/docx/lines.rs computes them:
  s = (winAscent + winDescent + max(0, hhea lineGap − (winAscent +
  winDescent − hhea ascender + hhea descender))) / unitsPerEm, and
  A = s − |hhea descender| / unitsPerEm.

| Family | File | s | A |
|---|---|---|---|
| Source Sans 3 | SourceSans3-Regular.ttf | 1.424 | 1.024 |
| Calibri | DFonts/Calibri.ttf | 2500/2048 = 1.220703 | 1950/2048 = 0.952148 |
| Calibri Light | DFonts/calibril.ttf | 2500/2048 = 1.220703 | 1950/2048 = 0.952148 |
| Consolas | DFonts/Consola.ttf | 2398/2048 = 1.170898 | 1871/2048 = 0.913574 |
| Cambria Math | DFonts/Cambria.ttc, face 1 | 11428/2048 = 5.580078 | 10973/2048 = 5.357910 |
| Cambria | DFonts/Cambria.ttc, face 0 | 2401/2048 = 1.172363 | 1946/2048 = 0.950195 |

Cambria Math's win metrics are tall (6383 and 5045 units) to hold large
operators; its hhea and typo lines equal Cambria's. F10 to F12 give both:
the formula's value, and the value if Word uses those shorter lines.
`python3 predict.py --fonts` reads the numbers from the files again.

The line boxes the sheet uses (pt):

| Line | Box | Above | Below |
|---|---|---|---|
| (b) body: Source Sans 3 11 pt, `w:line` 228 | 14.881 | 10.701 | 4.180 |
| (b) single line: Source Sans 3 11 pt, 240 | 15.664 | 11.264 | 4.400 |
| (b) code: Consolas 10 pt, 228 | 11.124 | 8.679 | 2.445 |
| (b) code: Consolas 10 pt, 277 | 13.514 | 9.136 | 4.378 |
| (b) note: Source Sans 3 9 pt, 228 | 12.175 | 8.755 | 3.420 |
| (b) caption: Source Sans 3 10 pt, 228 | 13.528 | 9.728 | 3.800 |
| (a) body: Calibri 11 pt, 264 | 14.771 | 10.474 | 4.297 |
| (a) Heading 1: Calibri Light 18 pt, 264 | 24.170 | 17.139 | 7.031 |
| (a) code: Consolas 10 pt, 264 | 12.880 | 9.136 | 3.744 |
| (a) note: Calibri 9 pt, 264 | 12.085 | 8.569 | 3.516 |
| (a) caption: Calibri 10 pt, 264 | 13.428 | 9.521 | 3.906 |

Readings the model does not settle:
- **`atLeast` (A1, A3).** R13 gives no value (§3.1 M3 leaves `atLeast`
  lines to T103). Three hypotheses: H1, the extra goes above the text;
  H2, the text keeps its single-line ascent and the extra goes below;
  H3, the line behaves like an exact line (0.8 above, 0.2 below).
- **Equations (E1 to E6, D22, D23).** An OMML line's box is outside the
  model. "(M)" marks a value under the guess that it takes the body
  line's box; Q − 6 below an equation gives its box either way.
- **Images (C2, D31).** The image line's box is outside the model; Q − 3
  gives it.
- **Table edges (C5, T10, D29).** R12 §8's 27.67 pt shows that nothing
  collapses between a paragraph and the table below it: the larger-of
  rule falls about 3 pt short there. R12 read no table bottom edge with
  space on both sides, and R13 4.20 takes the larger of a caption's 6 pt
  after and the cell's 1.8 pt before. These rows give both values, the
  second marked "larger of"; the reading decides for T110 and T114.
- **Widows (W1, W2).** R13 0.25 says Word's default is likely on, about
  2 lines; the sheet gives the page each outcome predicts.

## Reading sheet

One table per input. Gaps are in pt, between baselines unless the row
says line tops; "(Q x)" is the gap between the two lines' tops where it
differs from the baseline gap, and "larger of: x" the gap if the spaces at
a table edge collapse to the larger one. "From the model" adds up the
terms (below, space, above: the parts of the two line boxes and what lies
between). "R13, R12" quotes R13 §2's row for the case (its legend: (a) no
design, (b) the probe design, (u) a Word value computed, not measured), or
R12 §8's Word measurement of the same transition, "other cells" where
R12's table cells had another style. Fill in **Word**; for a reading that
could not be taken, say why. **Task** names the task whose acceptance
compares against the reading (R13 §6.2): a difference over 0.3 pt is
flagged for it.

<!-- sheet:begin -->
### w01-atleast.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| A1 | HA2 → HB1 baselines (into a 30 pt atLeast line) | C | H1 28.02; H2 13.68; H3 26.42 | 2.42 below X12 + above HB1. H1, the extra above the text: 30 - 4.40 = 25.60; H2, ascent kept as in an auto line: 11.26; H3, as an exact line: 24 | R13: no value (§3.1 M3 leaves atLeast to T103) | C 28.00 | T106 |
| A2 | HB1 → HB2 (the atLeast line's pitch) | C, Q | 30.00 | 30.00 w:line 600 | – | C 30.00; Q 29.80 | T106 |
| A3 | HB2 → HC1 baselines (out of the atLeast line) | C | H1 14.08; H2 28.42; H3 15.68 | below HB2 + 9.68 above X12. Below: H1 4.40, H2 18.74, H3 6 | R13: no value | C 14.20 | T106 |
| A4 | HC2 → HD1 (into a 10 pt atLeast line, below a single line) | C | 13.68 | 2.42 below X12 + 11.26 single-line ascent | – | C 13.60 | T106 |
| A5 | HD1 → HD2 | C, Q | 15.66 | 15.66 single line 1.424 em | – | C 15.60; Q 15.50 | T106 |
| A6 | HD2 → HE1 | C | 14.08 | 4.40 single-line descent + 9.68 above X12 | – | C 14.20 | T106 |

### w02-widows.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| W1 | Test 1, no w:widowControl, orphan: the first test line on p2 | P | on: HB1; off: HB2 | 36 lines of 20 pt fit a page; widow control moves a lone first line (orphan) to the next page, or takes a second line along with a lone last line (widow) | R13 0.25: likely on, about 2 lines (u) | P: HB1 | T118 |
| W2 | Test 2, no w:widowControl, widow: the first test line on p4 | P | on: HD4; off: HD5 | 36 lines of 20 pt fit a page; widow control moves a lone first line (orphan) to the next page, or takes a second line along with a lone last line (widow) | R13 0.25: likely on, about 2 lines (u) | P: HD4 | T118 |
| W3 | Test 3, w:widowControl on, orphan: the first test line on p6 | P | on: HF1 | 36 lines of 20 pt fit a page; widow control moves a lone first line (orphan) to the next page, or takes a second line along with a lone last line (widow) | control | P: HF1 | T118 |
| W4 | Test 4, w:widowControl on, widow: the first test line on p8 | P | on: HK4 | 36 lines of 20 pt fit a page; widow control moves a lone first line (orphan) to the next page, or takes a second line along with a lone last line (widow) | control | P: HK4 | T118 |
| W5 | Test 5, w:widowControl off, orphan: the first test line on p10 | P | off: HM2 | 36 lines of 20 pt fit a page; widow control moves a lone first line (orphan) to the next page, or takes a second line along with a lone last line (widow) | control | P: HM2 | T118 |
| W6 | Test 6, w:widowControl off, widow: the first test line on p12 | P | off: HP5 | 36 lines of 20 pt fit a page; widow control moves a lone first line (orphan) to the next page, or takes a second line along with a lone last line (widow) | control | P: HP5 | T118 |

### w03-calibri.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| F1 | Calibri: HA2 → HB1 baselines (gives A) | C | 28.85 | 6 below the exact 30 pt fence + 24 A (0.952148) | R13 §0.3: s 1.2207; §6.4: A about 0.952 | C 28.80 | T106 |
| F2 | Calibri: HB1 → HB2 (gives s) | C, Q | 29.30 | 24 s (1.220703) | R13 §0.3: s 1.2207; §6.4: A about 0.952 | C 29.40; Q 29.15 | T106 |
| F3 | Calibri: HB2 → HC1 baselines (check) | C | 30.45 | 24 (s - A) = 6.45 + 24 above the fence | R13 §0.3: s 1.2207; §6.4: A about 0.952 | C 30.40 | T106 |

### w04-calibri-light.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| F4 | Calibri Light: HA2 → HB1 baselines (gives A) | C | 28.85 | 6 below the exact 30 pt fence + 24 A (0.952148) | – (R13 §3.1 M3: computed from the tables) | C 28.80 | T106 |
| F5 | Calibri Light: HB1 → HB2 (gives s) | C, Q | 29.30 | 24 s (1.220703) | – (R13 §3.1 M3: computed from the tables) | C 29.40; Q 29.15 | T106 |
| F6 | Calibri Light: HB2 → HC1 baselines (check) | C | 30.45 | 24 (s - A) = 6.45 + 24 above the fence | – (R13 §3.1 M3: computed from the tables) | C 30.40 | T106 |

### w05-consolas.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| F7 | Consolas: HA2 → HB1 baselines (gives A) | C | 27.93 | 6 below the exact 30 pt fence + 24 A (0.913574) | – (R13 §3.1 M3: computed from the tables) | C 28.00 | T106 |
| F8 | Consolas: HB1 → HB2 (gives s) | C, Q | 28.10 | 24 s (1.170898) | – (R13 §3.1 M3: computed from the tables) | C 28.00; Q 27.90 | T106 |
| F9 | Consolas: HB2 → HC1 baselines (check) | C | 30.18 | 24 (s - A) = 6.18 + 24 above the fence | – (R13 §3.1 M3: computed from the tables) | C 30.00 | T106 |

### w06-cambria-math.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| F10 | Cambria Math: HA2 → HB1 baselines (gives A) | C at 200 % | 134.59 | 6 below the exact 30 pt fence + 24 A (5.357910); with hhea metrics (as Cambria): 28.80 | – (R13 §3.1 M3: computed from the tables) | C 28.50 | T106 |
| F11 | Cambria Math: HB1 → HB2 (gives s) | C at 200 %, Q | 133.92 | 24 s (5.580078); with hhea metrics (as Cambria): 28.14 | – (R13 §3.1 M3: computed from the tables) | C 28.00; Q 27.90 | T106 |
| F12 | Cambria Math: HB2 → HC1 baselines (check) | C at 200 % | 29.33 | 24 (s - A) = 5.33 + 24 above the fence; with hhea metrics (as Cambria): 29.33 | – (R13 §3.1 M3: computed from the tables) | C 29.50 | T106 |

### w07-lists.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| L1 | HA1 → HB1, paragraph → tight item | C, Q | 25.08 | 4.18 below + 10.20 P (Compact 1.8 before) + 10.70 above | R12 §8 Word 25.00 | C 25.00; Q 24.85 | T112 |
| L2 | HB1 → HB2, tight item → item | C, Q | 16.68 | 4.18 below + 1.80 Compact + 10.70 above | R12 §8 Word 16.80 | C 16.80; Q 16.75 | T112 |
| L3 | HB2 → HC1, item → nested item | C, Q | 16.68 | 4.18 below + 1.80 Compact + 10.70 above | R13 2.6: 1.8 pt | C 16.60; Q 16.75 | T112 |
| L4 | HC2 → HB3, nested item → next item | C, Q | 16.68 | 4.18 below + 1.80 Compact + 10.70 above | R13 2.7: 1.8 pt | C 16.80; Q 16.75 | T112 |
| L5 | HB3 → HD1, tight list → paragraph | C, Q | 16.68 | 4.18 below + 1.80 Compact after (paragraph before 0) + 10.70 above | R12 §8 Word 16.60; R13 2.3 (b) | C 16.60; Q 16.15 | T112 |
| L6 | HD1 → HE1, paragraph → loose item | C, Q | 25.08 | 4.18 below + 10.20 P + 10.70 above | – | C 25.20; Q 25.45 | T112 |
| L7 | HE1 → HE2, loose item → item | C, Q | 25.08 | 4.18 below + 10.20 P + 10.70 above | R12 §8 Word 25.20; R13 2.4 (b) | C 25.00; Q 24.85 | T112 |
| L8 | HE3 → HF1, loose list → paragraph | C, Q | 25.08 | 4.18 below + 10.20 P + 10.70 above | – | C 25.20; Q 24.80 | T112 |
| L9 | HG1 → HG2, paragraphs in one item | C, Q | 25.08 | 4.18 below + 10.20 P + 10.70 above | R13 2.5 (a) only | C 25.20; Q 25.45 | T112 |
| L10 | HH1 → HK1, paragraph → term | C, Q | 25.08 | 4.18 below + 10.20 max(P, 6) + 10.70 above | R13 2.19 (b): 25.08 (u) | C 25.00; Q 24.85 | T112 |
| L11 | HK1 → HL1, term → definition | C, Q | 14.88 | 4.18 below + 0.00 term after 0, definition before 0 + 10.70 above | – | C 15.00; Q 14.90 | T112 |
| L12 | HL1 → HK2, definition → next term | C, Q | 20.88 | 4.18 below + 6.00 6 + 6 → 6 + 10.70 above | R13 2.19 (b): 20.88 (u) | C 20.80; Q 21.10 | T112 |
| L13 | HL2 → HM1, definition → paragraph | C, Q | 20.88 | 4.18 below + 6.00 definition after 6 + 10.70 above | – | C 20.80; Q 20.45 | T112 |
| L14 | HM1 → HN1, paragraph → M4 item | C, Q | 25.08 | 4.18 below + 10.20 P (LI before 0) + 10.70 above | R13 M4 | C 25.20; Q 25.45 | T112 |
| L15 | HN1 → HN2, M4 item → item | C, Q | 17.63 | 4.18 below + 2.75 S + 10.70 above | R13 M4: S = 2.75 | C 17.60; Q 17.40 | T112 |
| L16 | HN2 → HP1, M4 item → nested item | C, Q | 17.63 | 4.18 below + 2.75 S + 10.70 above | R13 M4 | C 17.60; Q 18.00 | T112 |
| L17 | HP2 → HN3, M4 nested → next item | C, Q | 17.63 | 4.18 below + 2.75 S + 10.70 above | R13 M4 | C 17.60; Q 17.40 | T112 |
| L18 | HN3 → HQ1, M4 last item (after P) → paragraph | C, Q | 25.08 | 4.18 below + 10.20 direct after P + 10.70 above | R13 M4 | C 25.20; Q 25.45 | T112 |

### w08-quotes-rules.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| Q1 | HA1 → HB1, paragraph → quote | Q | 25.08 | 4.18 below + 10.20 max(P, 5) + 10.70 above | R12 §8 Word 25.20; R13 2.25 (b) | C 24.80; Q 24.85 | T112 |
| Q2 | HB1 → HB2, inside the quote | Q | 19.88 | 4.18 below + 5.00 5 + 5 → 5 + 10.70 above | R13 2.26 (a) only | C 19.60; Q 19.85 | T112 |
| Q3 | HB2 → HC1, into the nested quote | Q | 19.88 | 4.18 below + 5.00 5 + 10.70 above | R13 2.27: same style | C 20.00; Q 19.85 | T112 |
| Q4 | HC1 → HB3, out of the nested quote | Q | 19.88 | 4.18 below + 5.00 5 + 10.70 above | – | C 20.00; Q 19.85 | T112 |
| Q5 | HB3 → HD1, quote → paragraph | Q | 19.88 | 4.18 below + 5.00 max(5, 0) + 10.70 above | R12 §8 Word 19.80; R13 2.25 (b) | C 20.00; Q 19.90 | T112 |
| Q6 | HD1 → HE1, paragraph, rule, paragraph | Q | 47.71 | 4.18 below + 10.20 P + 14.88 rule's empty line + 1.00 border space + 0.75 border + 6.00 rule after + 10.70 above | R13 2.31 (a) only | C 47.60; Q 47.75 | T112 |

### w09-code.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| K1 | HA1 → HB1, paragraph → code (today) | C, Q | 23.06 (Q 25.08) | 4.18 below + 10.20 P + 8.68 code above; Q: 14.88 body line + 10.20 P | R12 §8 Word 23.00 | C 22.80; Q 24.85 | T113 |
| K2 | HB1 → HB2, code line pitch (today) | C, Q | 11.12 | 11.12 Consolas 10 pt at w:line 228 | R12 §8 Word 11.20 | C 11.20; Q 11.15 | T113 |
| K3 | HB3 → HC1, code → paragraph (today) | C, Q | 19.15 (Q 17.12) | 2.44 code below + 6.00 code after + 10.70 above; Q: 11.12 code line + 6.00 code after | R12 §8 Word 19.20 | C 19.20; Q 17.40 | T113 |
| K4 | HC1 → HD1, paragraph → code (c1) | C, Q | 23.06 (Q 25.08) | 4.18 below + 10.20 P + 8.68 code above; Q: 14.88 body line + 10.20 P | – | C 22.80; Q 24.85 | T113 |
| K5 | HD1 → HD2, code line pitch (c1) | C, Q | 11.12 | 11.12 Consolas 10 pt at w:line 228 | R13 3.7 (a) only | C 10.80; Q 11.15 | T113 |
| K6 | HD3 → HE1, code → paragraph (c1) | C, Q | 19.15 (Q 17.12) | 2.44 code below + 6.00 code after + 10.70 above; Q: 11.12 code line + 6.00 code after | – | C 19.60; Q 16.75 | T113 |
| K7 | HE1 → HF1, paragraph → code (c2) | C, Q | 23.06 (Q 25.08) | 4.18 below + 10.20 P + 8.68 code above; Q: 14.88 body line + 10.20 P | – | C 22.80; Q 25.45 | T113 |
| K8 | HF1 → HF2, code line pitch (c2) | C, Q | 11.12 | 11.12 Consolas 10 pt at w:line 228 | R13 3.7 (a) only | C 10.80; Q 11.15 | T113 |
| K9 | HF3 → HG1, code → paragraph (c2) | C, Q | 19.15 (Q 17.12) | 2.44 code below + 6.00 code after + 10.70 above; Q: 11.12 code line + 6.00 code after | – | C 19.60; Q 16.75 | T113 |
| K10 | HH2 → HK1, two c1 blocks | C, Q | 17.12 | 2.44 code below + 6.00 6 + 6 → 6 + 8.68 code above | – | C 16.80; Q 16.75 | T113 |
| K11 | HM2 → HN1, two c2 blocks | C, Q | 11.12 | 11.12 contextualSpacing drops both | – | C 10.80; Q 11.20 | T113 |
| K12 | HP1 → HQ1, paragraph → code (c3, w:line 277) | C, Q | 23.52 (Q 25.08) | 4.18 below + 10.20 P + 9.14 code above; Q: 14.88 body line + 10.20 P | R13 §3.1 M3: a code line height on the mono face | C 23.20; Q 25.45 | T113 |
| K13 | HQ1 → HQ2, code line pitch (c3) | C, Q | 13.51 | 13.51 Consolas 10 pt at w:line 277 | R13 §3.1 M3 | C 13.61; Q 13.65 | T113 |
| K14 | HQ3 → HR1, code → paragraph (c3) | C, Q | 21.08 (Q 19.51) | 4.38 code below + 6.00 code after + 10.70 above; Q: 13.51 code line + 6.00 code after | R13 §3.1 M3 | C 21.60; Q 19.85 | T113 |
| K15 | Shading of HD, HF, HQ: one grey block per code block, no white seam between lines; HQ2's yellow bar spans the full width | V | yes | per-line paragraphs with equal shading and no space | R13 3.19 | V: yes; one grey band per block, no seam; HQ2's bar ends where the grey does | T113 |

### w10-equations.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| E1 | HA1 → HE1, paragraph → unnumbered equation | Q, C | Q 25.08; C 25.08 (M) | Q: 14.88 body line + 10.20 max(P, 6); C under M, the math line taking the body's box | R13 3.22 (a) only | C 24.20; Q 24.85 | T113 |
| E2 | HE1 → HB1, unnumbered equation → paragraph | Q, C | 20.88 (M) | Q: the equation's box + 6 (max(6, 0)); under M 14.88 + 6. Record the box: Q - 6 | – | C 19.00; Q 18.00 | T113 |
| E3 | HB1 → HE2, paragraph → numbered equation (a table) | Q, C | 31.08 | 14.88 body line + 10.20 P + 6 the cell's before: no collapse at a table edge (C the same under M) | – | C 31.80; Q 32.90 | T113 |
| E4 | HE2 → HC1, numbered equation → paragraph | Q, C | 20.88 (M) | the row's height (6 + box + 6, the taller of the equation and the (1) cell) less the cell's before, paragraph before 0 | – | C 20.20; Q 19.20 | T113 |
| E5 | HC1 → HE3, paragraph → fraction equation | Q | 25.08 | 14.88 + 10.20, whatever the equation's box | – | C 23.00; Q 25.45 | T113 |
| E6 | HE3 → HD1, fraction equation → paragraph | Q | box + 6 | record the fraction's box (Q - 6); no model value | – | C 32.20; Q 29.80 | T113 |

### w11-tables.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| T1 | HA1 → HB1, paragraph → header row | C, Q | 27.88 | 4.18 below + 10.20 P + 1.00 top rule + 1.80 cell before + 10.70 above | R12 §8 Word 27.67 (other cells); R13 4.21: the paragraph's after | C 28.00; Q 27.95 | T114 |
| T2 | HB1 → HC1, header row → row | C, Q | 18.98 | 4.18 below + 1.80 cell after + 0.50 header rule + 1.80 cell before + 10.70 above | – | C 18.80; Q 18.60 | T114 |
| T3 | HC1 → HD1, row → row | C, Q | 18.48 | 4.18 below + 1.80 cell after + 1.80 cell before + 10.70 above | R13 4.6 (a) only | C 18.40; Q 18.60 | T114 |
| T4 | HD1 → HE1, last row → paragraph | C, Q | 17.68 | 4.18 below + 1.80 cell after + 1.00 bottom rule + 10.70 above | R12 §8 Word 18.67 (other cells); R13 4.22 (b): 0 pt before | C 17.60; Q 17.40 | T114 |
| T5 | HG1 → HH1, two tables, today's separator | C, Q | 45.56 | 4.18 below + 1.80 cell after + 1.00 rule + 14.88 `<w:p/>` line + 10.20 its after (docDefaults) + 1.00 rule + 1.80 cell before + 10.70 above | R13 M10: about 14.8 pt line | C 45.60; Q 45.90 | T114 |
| T6 | HN1 → HP1, two tables, M10's 0.7 pt separator | C, Q | 30.68 | 4.18 below + 1.80 cell after + 1.00 rule + 9.50 before + 0.70 exact line + 1.00 rule + 1.80 cell before + 10.70 above | R13 M10 | C 30.80; Q 31.00 | T114 |
| T7 | HR1 → HS1, paragraph → 3 pt top rule | C, Q | 29.88 | 4.18 below + 10.20 P + 3.00 top rule + 1.80 cell before + 10.70 above | R13 §3.3 rule 3: T1 + 2 | C 30.00; Q 30.45 | T114 |
| T8 | HS1 → HT1, 1.5 pt header rule | C, Q | 19.98 | 4.18 below + 1.80 cell after + 1.50 header rule + 1.80 cell before + 10.70 above | R13 §3.3 rule 3: T2 + 1 | C 20.00; Q 19.85 | T114 |
| T9 | HU1 → HV1, 3 pt bottom rule → paragraph | C, Q | 19.68 | 4.18 below + 1.80 cell after + 3.00 bottom rule + 10.70 above | R13 §3.3 rule 3: T4 + 2 | C 19.60; Q 19.25 | T114 |
| T10 | HX1 → HY1, last row → paragraph with before 10.2 | C, Q | 27.88; larger of: 26.08 | 4.18 below + 1.80 cell after + 1.00 bottom rule + 10.20 direct before + 10.70 above; larger of: 4.18 below + 10.20 max(1.8, P) + 1.00 bottom rule + 10.70 above | R13 M10 | C 28.00; Q 27.35 | T114 |

### w12-footnotes.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| N1 | HN2 → HN3, line pitch in a note | C | 12.18 | 12.18 9 pt at w:line 228 | R12 §8: 12.15 (computed); R13 4.28 (a) only | C 12.40 | T115 |
| N2 | HN3 → HP2, note → note (one note line between) | C | 27.35 | 3.42 below + 3.00 note after + 12.18 HP1 line + 8.76 above | R13 4.29: 3 pt | C 27.20 | T115 |
| N3 | HP3's baseline from the page's top edge | C | 753.43 or 750.43 | the text area ends at 756.85; the last note's box ends there, or 3 pt higher if Word keeps its space after | – | C 750.40 | T115 |
| N4 | Note 1's top → note 2's top (footnote snippet) | F | 39.53 | 3 × 12.18 + 3 | R13 4.29 | C 39.60 (HN2 → HP2; F not run) | T115 |
| N5 | Separator line (wordcap's lower edge) → HN2 baseline | C | record | Word's built-in separator in a Normal paragraph (14.88 line, 10.20 after from docDefaults); where Word draws the line in it is not in the model | R13 4.26 (u) | C 28.00 | T115 |

### w13-captions.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| C1 | HA1 → figure line, line tops | Q | 25.08 | 14.88 + 10.20 max(P, 6) | R13 1.37 (a) only | Q 24.85 | T110 |
| C2 | figure line → caption, line tops | Q | box + 3 | the 72 pt image's line box + 3 (3 after, 3 before): record the box (Q - 3); no model value | R13 1.35 (a): 3 pt | Q 74.45 (box 71.45) | T110 |
| C3 | caption → HB1, line tops | Q | 19.53 | 13.53 caption line (10 pt) + 6 max(6, 0) | R13 1.35 (a): 6 pt | Q 19.25 | T110 |
| C4 | HB1 → table caption, line tops | Q | 25.08 | 14.88 + 10.20 max(P, 3) | – | Q 25.45 | T110 |
| C5 | table caption → HS1, line tops | Q | 22.33; larger of: 20.53 | 13.53 + 6 caption after + 1 top rule + 1.8 cell before; larger of: 13.53 + 6 max(6, 1.8) + 1 top rule | R13 4.20: 6 pt, the larger of 6 and 1.8 | Q 22.35 | T110, T114 |
| C6 | HT1 → HC1, table → paragraph (as T4) | C, Q | 17.68 | 4.18 below + 1.80 cell after + 1.00 bottom rule + 10.70 above | R13 4.22 (b): 0 pt before | C 17.60; Q 18.00 | T110 |

### w14-defaults.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| D1 | HA1 → HA2, body line pitch | C, Q | 14.77 | 14.77 Calibri 11 pt at w:line 264 | R13 0.4: 14.77 (u) | C 14.80; Q 14.30 | T108 |
| D2 | HA2 → HB1, paragraph → paragraph | C, Q | 20.77 | 4.30 below + 6.00 6 + 6 → 6 + 10.47 above | R13 0.5: 6 pt (u) | C 20.80; Q 21.10 | T108 |
| D3 | HB1 → HC1, body → Heading 1 | C, Q | 39.44 (Q 32.77) | 4.30 below + 18.00 H1 before + 17.14 H1 above (18 pt); Q: 14.77 body line + 18.00 H1 before | R13 1.5: about 39.4 (u) | C 39.62; Q 32.25 | T109 |
| D4 | HC1 → HD1, Heading 1 → body | C, Q | 23.50 (Q 30.17) | 7.03 H1 below + 6.00 6 + 6 → 6 + 10.47 above; Q: 24.17 H1 line + 6.00 6 + 6 → 6 | R13 1.6: 6 pt | C 23.18; Q 30.45 | T109 |
| D5 | HD1 → HE1, paragraph → tight list | C, Q | 20.77 | 4.30 below + 6.00 max(6, 1.8) + 10.47 above | R13 2.2: 20.77 (u) | C 21.40; Q 21.10 | T112 |
| D6 | HE1 → HE2, line pitch in an item | C, Q | 14.77 | 14.77 w:line 264 | R13 2.0: 14.77 (u) | C 14.80; Q 15.50 | T112 |
| D7 | HE2 → HE3, tight item → item | C, Q | 16.57 | 4.30 below + 1.80 Compact + 10.47 above | R13 2.1: 1.8 pt | C 17.20; Q 16.15 | T112 |
| D8 | HE3 → HF1, tight list → paragraph | C, Q | 20.77 | 4.30 below + 6.00 max(1.8, 6) + 10.47 above | R13 2.3 (a): 20.77 (u) | C 20.80; Q 21.70 | T112 |
| D9 | HF1 → HG1, paragraph → loose item | C, Q | 20.77 | 4.30 below + 6.00 6 + 10.47 above | – | C 21.40; Q 20.50 | T112 |
| D10 | HG1 → HG2, loose item → item | C, Q | 20.77 | 4.30 below + 6.00 6 + 10.47 above | R13 2.4 (a): 20.77 (u) | C 21.20; Q 21.70 | T112 |
| D11 | HG2 → HG3, paragraphs in one item | C, Q | 20.77 | 4.30 below + 6.00 6 + 10.47 above | R13 2.5: 20.77 (u) | C 20.80; Q 21.10 | T112 |
| D12 | HK1 → HL1, paragraph → term | C, Q | 20.77 | 4.30 below + 6.00 max(6, 6) + 10.47 above | – | C 20.80; Q 21.10 | T112 |
| D13 | HL1 → HM1, term → definition | C, Q | 14.77 | 14.77 line; 0 after, 0 before | – | C 14.80; Q 14.90 | T112 |
| D14 | HM1 → HN1, definition → paragraph | C, Q | 20.77 | 4.30 below + 6.00 max(6, 6) + 10.47 above | – | C 20.60; Q 20.50 | T112 |
| D15 | HN1 → HP1, paragraph → quote | Q | 20.77 | 4.30 below + 6.00 max(6, 5) + 10.47 above | R13 2.25 (a): 20.77 (u) | C 20.81; Q 21.10 | T112 |
| D16 | HP1 → HP2, inside the quote | Q | 19.77 | 4.30 below + 5.00 5 + 10.47 above | R13 2.26: 19.77 (u) | C 19.80; Q 19.25 | T112 |
| D17 | HP2 → HQ1, quote → paragraph | Q | 20.77 | 4.30 below + 6.00 max(5, 6) + 10.47 above | R13 2.25 (a): 20.77 (u) | C 20.79; Q 21.10 | T112 |
| D18 | HQ1 → HR1, paragraph, rule, paragraph | Q | 43.29 | 4.30 below + 6.00 max(6, 6) + 14.77 rule's line + 1.00 border space + 0.75 border + 6.00 max(6, 6) + 10.47 above | R13 2.31: about 43.3 (u) | C 43.40; Q 43.45 | T112 |
| D19 | HR1 → HS1, paragraph → code | C, Q | 19.43 (Q 20.77) | 4.30 below + 6.00 max(6, 6) + 9.14 code above; Q: 14.77 body line + 6.00 space | R13 3.12: 6 pt | C 19.39; Q 20.45 | T113 |
| D20 | HS1 → HS2, code line pitch | C, Q | 12.88 | 12.88 Consolas 10 pt at w:line 264 | R13 3.7: about 12.9 (u) | C 12.80; Q 13.05 | T113 |
| D21 | HS2 → HT1, code → paragraph | C, Q | 20.22 (Q 18.88) | 3.74 code below + 6.00 max(6, 6) + 10.47 above; Q: 12.88 code line + 6.00 space | R13 3.12: 6 pt | C 20.21; Q 18.60 | T113 |
| D22 | HT1 → HX1, paragraph → equation | Q | 20.77 | 14.77 + 6 max(6, 6) | R13 3.22: 6 pt | C 20.99; Q 21.10 | T113 |
| D23 | HX1 → HU1, equation → paragraph | Q | 20.77 (M) | the equation's box + 6; under M the body's box | R13 3.22: 6 pt | C 20.01; Q 19.90 | T113 |
| D24 | HN2 → HN3, line pitch in a note | C | 12.08 | 12.08 9 pt at w:line 264 | R13 4.28: about 12.1 (u) | C 12.20 | T115 |
| D25 | HN3 → HO2, note → note (one note line between) | C | 27.17 | 3.52 below + 3.00 note after + 12.08 HO1 line + 8.57 above | R13 4.29: 3 pt | C 27.00 | T115 |

### w15-defaults-blocks.docx

| # | Read | Method | Predicted (pt) | From the model | R13, R12 | Word | Task |
|---|---|---|---|---|---|---|---|
| D26 | HU1 → HV1, paragraph → header row | C, Q | 23.57 | 4.30 below + 6.00 after + 1.00 top rule + 1.80 cell before + 10.47 above | R13 4.21: the paragraph's 6 pt after | C 23.60; Q 23.60 | T114 |
| D27 | HV1 → HW1, header row → row | C, Q | 18.87 | 4.30 below + 1.80 after + 0.50 header rule + 1.80 before + 10.47 above | – | C 19.00; Q 18.60 | T114 |
| D28 | HW1 → HY1, row → row | C, Q | 18.37 | 4.30 below + 1.80 after + 1.80 before + 10.47 above | R13 4.6: about 18.4 (u) | C 18.20; Q 18.65 | T114 |
| D29 | HY1 → HZ1, last row → paragraph | C, Q | 23.57; larger of: 21.77 | 4.30 below + 1.80 cell after + 1.00 bottom rule + 6.00 paragraph before + 10.47 above; larger of: 4.30 below + 6.00 max(1.8, 6) + 1.00 bottom rule + 10.47 above | R13 4.22 (a): the paragraph's 6 pt before | C 23.60; Q 23.55 | T114 |
| D30 | HZ1 → figure line, line tops | Q | 20.77 | 14.77 + 6 max(6, 6) | R13 1.37: 6 pt | Q 20.50 | T110 |
| D31 | figure line → caption, line tops | Q | box + 3 | record the image line's box (Q - 3) | R13 1.35: 3 pt | Q 76.35 (box 73.35) | T110 |
| D32 | caption → HZ2, line tops | Q | 19.43 | 13.43 caption line + 6 | R13 1.35: 6 pt | Q 19.25 | T110 |
<!-- sheet:end -->

## Rebuilding

`sh build.sh [path/to/writer]` rebuilds every DOCX from design/ and
default/ in a temporary folder (default writer: target/release/writer). It
copies Source Sans 3 from `$WORD_RECORD_FONTS` (default ~/Library/Fonts)
into the design project, since writer must read the font to write
`w:line` 228, and stops if it did not. Two builds give identical files.

`python3 predict.py` prints the sheet, `python3 predict.py --write`
rewrites it above, and `python3 predict.py --fonts` checks the metrics
against the font files.

## T112 Word record

T112 (lists, quotes, rules and definitions in writer's built-in design)
was read in Word on 2026-11-26 (Word 16.115.2, macOS 26.7 (25G229)):
docs/dev/docx-validation.md's "T112 Word record" lists the readings and
flags; t112/readings.json holds every one next to its prediction. These
inputs are built, not committed:

| File | Source | Design | What it probes | Task |
|---|---|---|---|---|
| case-e.docx | tests/xfmt/case-e.md, case-e.toml | built-in | tight, nested, ordered, loose and task lists | T112 |
| case-f.docx | tests/xfmt/case-f.md, case-f.toml | built-in | definitions, quote, nested quote, rule, a list in a definition | T112 |
| t112-lists.docx | t112/t112-lists.md, t112/writer.toml | built-in | three levels of bullets, numbers and tasks; a bullet and a numbered list inside a quote | T112 |
| t112-variant.docx | t112-lists.docx through t112/variant.py | built-in (raw OpenXML) | the second level's numbers left-aligned, the third's centred; left borders with `w:space` 0, 4, 14 and `w:sz` 4, 12 | T112 |

```sh
cargo build --release
S=$TMPDIR/t112w
R=docs/dev/word-record
for c in case-e case-f; do
    target/release/writer --quiet build --config tests/xfmt/$c.toml \
        tests/xfmt/$c.md --to docx -o $S/$c/$c.docx
done
target/release/writer --quiet build --config $R/t112/writer.toml \
    $R/t112/t112-lists.md --to docx -o $S/t112-lists/t112-lists.docx
python3 $R/t112/variant.py $S/t112-lists/t112-lists.docx \
    $S/t112-variant/t112-variant.docx
python3 $R/tools/wordx.py read $S/case-e/case-e.docx $S/read-e --embed \
    --captures 7 --step 8
python3 $R/tools/wordink.py $S/read-e $S/case-e/case-e.docx \
    --json $S/read-e/ink.json
# the same for case-f (7 captures), t112-lists and t112-variant (8), then
python3 $R/t112/record.py $R/t112/readings.json --date 2026-11-26 \
    case-e.docx $S/read-e $S/case-e/case-e.docx \
    case-f.docx $S/read-f $S/case-f/case-f.docx \
    t112-lists.docx $S/read-p $S/t112-lists/t112-lists.docx \
    t112-variant.docx $S/read-v $S/t112-variant/t112-variant.docx
```

- **The font.** The built-in design sets Libertinus Serif, which this Mac
  does not have installed; Word would set a substitute and every line
  would move. `--embed` (tools/wordembed.py) writes the scratch copy with
  the vendored Libertinus Serif Regular and Bold embedded (obfuscated as
  ECMA-376 Part 1 §17.8.1 says) under a family of its own, "T112
  Libertinus Serif", which the copy's runs name. No other open document
  asks for that family, nothing is installed, and the font box on a body
  line shows it. The task boxes are in Segoe UI Symbol, which Word ships
  (DFonts/seguisym.ttf).
- **tools/wordx.py** drives Word by the copy's name only (`document
  "<name>"`, `window 1 of document "<name>"`), never the active document
  or window, so other open documents are neither read nor moved: it opens
  the copy (`~/Documents/writer-spacing-scratch/t112-<time>-<stem>.docx`,
  without `w:updateFields`), sets Print Layout at 0.2 pt per pixel (500 %
  on a 1× display), reads Q (word.json: text, list string, style, line
  top), captures the copy's window only (`screencapture -l`) at the top
  and after every `--step` small scrolls, and closes the copy by its name
  without saving, then deletes it. Every osascript call has a timeout and
  none is retried.
- **tools/wordink.py** reads each line from the captures: the baseline
  and the text start from the left stem of its first capital (E, F or H),
  both edges of the ink left of the text (marker or task box) and of the
  columns inked on every row of the line (a left border). A stem is not
  the glyph's ink edge: Libertinus's E, F and H have serifs 1.02 pt (at
  11 pt) left of the stem, so the text start is the stem less its offset
  from the glyph's origin (`mid` in tools/glyphbox.swift), not less the
  lsb. x is read from the page's 1 px outline and set so that the first
  paragraph's text is at 0; that correction is −0.10 or −0.11 pt, under
  a pixel. Word's own `horizontal position relative to page` is no use
  for x: list, quote and definition paragraphs report the margin or
  values that do not follow the indents.
- **t112/record.py** pairs the readings with predictions from the DOCX
  (scripts/xfmt/word.py's model for baselines; the indents, numbering
  levels, tab stops and borders for x) and writes t112/readings.json.
  A marker's reading is its ink edge plus the glyph's side bearing
  (glyphbox.swift): its advance edge, where Word ends (right-aligned),
  starts (left) or centres (center) the number.

### Round 2

Read again on 2026-11-26 after T112's second review round:
docs/dev/docx-validation.md's "Round 2" under the T112 Word record lists
the readings; t112/readings-round2.json holds each next to round 2's
predictions. Two more inputs, built, not committed:

| File | Source | Design | What it probes | Task |
|---|---|---|---|---|
| case-h.docx | tests/xfmt/case-h.md, case-h.toml | built-in | round 2's rows: a loose list in a tight item, a one-item loose list, a rule before a heading (top level and at an item's end), a heading before a rule, a rule between a quote and a list | T112 |
| t112-right-variant.docx | t112/t112-right.md through t112/right.py | built-in (raw OpenXML) | right borders with `w:space` 0, 4, 14 and `w:sz` 4, 12, text areas ending 70 pt from the margin; Block Text's left and right border (`w:space` 12); a text start at 70 pt | T112 |

```sh
cargo build --release
S=$TMPDIR/t112w2
R=docs/dev/word-record
for c in case-e case-f case-h; do
    target/release/writer --quiet build --config tests/xfmt/$c.toml \
        tests/xfmt/$c.md --to docx -o $S/$c/$c.docx
done
for p in t112-lists t112-right; do
    target/release/writer --quiet build --config $R/t112/writer.toml \
        $R/t112/$p.md --to docx -o $S/$p/$p.docx
done
mkdir -p $S/t112-variant $S/t112-right-variant
python3 $R/t112/variant.py $S/t112-lists/t112-lists.docx \
    $S/t112-variant/t112-variant.docx
python3 $R/t112/right.py $S/t112-right/t112-right.docx \
    $S/t112-right-variant/t112-right-variant.docx
python3 $R/tools/wordx.py read $S/case-e/case-e.docx $S/read-e --embed \
    --zoom 500 --captures 7 --step 8
python3 $R/tools/wordink.py $S/read-e $S/case-e/case-e.docx \
    --json $S/read-e/ink.json
# the same for case-f and case-h (7 captures), t112-lists and
# t112-variant (8) and t112-right-variant (3), then
python3 $R/t112/record2.py $R/t112/readings-round2.json --date 2026-11-26 \
    case-e.docx $S/read-e $S/case-e/case-e.docx \
    case-f.docx $S/read-f $S/case-f/case-f.docx \
    case-h.docx $S/read-h $S/case-h/case-h.docx \
    t112-lists.docx $S/read-p $S/t112-lists/t112-lists.docx \
    t112-variant.docx $S/read-v $S/t112-variant/t112-variant.docx \
    t112-right-variant.docx $S/read-r \
    $S/t112-right-variant/t112-right-variant.docx
```

- **The display.** This Mac's display was 2× in round 2 (1× in round
  1). wordx.py's default zoom keeps 0.2 pt per pixel, which is 250 %
  here, where Word lays lines and strokes on whole screen points of
  0.4 pt; `--zoom 500` gives 0.1 pt per pixel with Word's points at
  0.2 pt, as round 1 had them. A capture then shows about 160 pt of the
  page, and round 1's capture counts still end before the scroll does:
  wordink.py places a capture by the expected scroll, and one taken at
  the scroll's end sits short of it (case-f's seventh capture at 250 %,
  8.8 pt), so keep the last capture above the document's end.
- **Right borders.** wordink.py reads a right border where the DOCX gives
  one, directly or through the style: the columns inked on every row
  from 3 pt before to 25 pt past the text area's right edge (the page's
  width less both margins and the right indent). The text must end before
  that, hence right.py's 70 pt text areas; at 500 % the right margin is
  out of the window. Its JSON also keeps each capture's page top
  (`capture_tops_px`).
- **t112/record2.py** runs record.py's pairing and adds round 2's
  predictions: `border_word` (the first-line indent less `w:space` less
  `WORD_BORDER_OFFSET`, read from src/docx/design.rs), `border_d26` (a
  Block Text paragraph's bar where HTML and the PDF draw it, the outer
  edge at its quote's indent), `right_border_word` and
  `right_border_space` (with and without the offset), each with its
  reading minus prediction (`*_diff`) and the offsets read
  (`border_offset`, `right_border_offset`); and `rules`, where each
  Horizontal Rule's top border starts against its indent (`left_diff`)
  and the 1.4 model (`left_word_diff`). A heading's x is not read (the
  stem offsets are the 11 pt body's).

## T113 Word record

T113 (code, callouts, notebook cells and math in writer's built-in
design) was read in Word on 2026-11-27 (Word 16.115.2, macOS 26.7
(25G229)): docs/dev/docx-validation.md's "T113 Word record" lists the
readings and flags; t113/readings.json holds every one next to its
prediction. The math reading was not taken: Word quit (below); the
second reading (below) took it and read the callouts again. These
inputs are built, not committed:

| File | Source | Design | What it probes | Task |
|---|---|---|---|---|
| case-l.docx | tests/xfmt/case-l.md, case-l.toml | built-in | code boxes, numbered and highlighted lines, inline code, code as a list item's block and in a quote | T113 |
| case-n.docx, case-n2.docx | tests/xfmt/case-n*.md, *.toml | built-in | callouts: a note, a warning, a tip, two adjacent, after a heading, a caption and code, nested | T113 |
| case-o.docx, case-o2.docx | tests/xfmt/case-o*.md, *.toml | built-in | notebook cells: prompts, code, outputs, a stream on stderr and an error | T113 |
| p7.docx | tests/xfmt/r12/p7.md, r12/writer.toml | p7's | a code block among lists, quotes and a table (C30) | T113 |
| case-d.docx | tests/xfmt/case-d.md, case-d.toml | built-in | a listing after a table (C30) | T113 |
| case-i.docx, case-j.docx, case-k.docx | tests/xfmt/case-i.md ... | built-in | T112's rows, against the model | T113 |
| case-m.docx | tests/xfmt/case-m.md, case-m.toml | built-in | equations: display, numbered, inline (second reading) | T113 |
| t113-math.docx | t113/t113-math.md, tests/xfmt/case-m.toml | built-in | an inline fraction, a display sum with limits over a fraction (second reading) | T113 |

```sh
cargo build --release
S=$TMPDIR/t113read
R=docs/dev/word-record
for c in case-l case-n case-n2 case-o case-o2 case-d case-i case-j \
        case-k case-m; do
    target/release/writer --quiet build --config tests/xfmt/$c.toml \
        tests/xfmt/$c.md --to docx -o $S/$c/$c.docx
done
target/release/writer --quiet build --config tests/xfmt/r12/writer.toml \
    tests/xfmt/r12/p7.md --to docx -o $S/p7/p7.docx
F="Libertinus Serif,DejaVu Sans Mono"
python3 $R/tools/wordx.py read $S/case-l/case-l.docx $S/read-l \
    --families "$F" --tag t113 --zoom 500 --captures 7 --step 8 --right
# the same for case-o (5 captures), case-o2 and case-d (7), with --right;
# case-n (6), case-n2, case-i, case-j and case-k (7) without; p7 (7,
# --right) with --families "DejaVu Sans Mono", its body being Source
# Sans 3, which is installed; then
python3 $R/t113/read.py $R/t113/readings.json --date 2026-11-27 \
    case-l $S/read-l $S/case-l/case-l.docx \
    case-n $S/read-n $S/case-n/case-n.docx \
    case-n2 $S/read-n2 $S/case-n2/case-n2.docx \
    case-o $S/read-o $S/case-o/case-o.docx \
    case-o2 $S/read-o2 $S/case-o2/case-o2.docx \
    p7 $S/read-p7 $S/p7/p7.docx \
    case-d $S/read-d $S/case-d/case-d.docx \
    case-i $S/read-i $S/case-i/case-i.docx \
    case-j $S/read-j $S/case-j/case-j.docx \
    case-k $S/read-k $S/case-k/case-k.docx
```

- **The fonts.** Neither Libertinus Serif nor DejaVu Sans Mono is
  installed here. `--families` (tools/wordembed.py's `families_copy`)
  embeds each family named, in the faces FACES lists, under a family of
  its own ("T113 Libertinus Serif", "T113 DejaVu Sans Mono"), which the
  copy's runs and styles name; the renaming goes by name ID, so the
  embedded fonts' full and PostScript names follow. `--fonts` (wordx.py)
  also writes the font Word sets each paragraph's first character in, to
  see a substitution.
- **The display** was 1× (wordx.py's `scale`): 500 % gives 0.2 pt per
  pixel, and Word draws strokes and lines on that grid, as in T112's
  round 1.
- **`--right`** (wordx.py) takes a second capture at each height,
  scrolled fully right with small scrolls (Word 16.115.2 neither moves
  nor reports `horizontal percent scrolled`): r0.png, r1.png, ... A code
  box's right edge is read there against the page's right outline,
  placed at 595.3 pt.
- **The colours.** Word showed its dark page: paper grey 34, a code box
  48 (rgb 48, 47, 41), the highlight bar rgb 64, 48, 0, the error fill
  red 59. t113/read.py reads boxes in the red channel, which parts the
  paper, the box and the bar; a callout's bar ends are walked in colour
  (rgb within half the bar's distance from the paper), since two
  adjacent callouts' bars join and the note's and the tip's are the same
  grey (165).
- **t113/read.py** pairs Word's paragraphs, the DOCX's and the model's
  lines by their text and reads every line's baseline and text start
  from the left stem of its first flat-footed capital (as T112's
  record.py did; a list item's text starts at `w:left`, after its
  label's tab; a heading's x is not read). Its docstring lists the
  code's own readings (box edges, highlight, line numbers, inline-code
  band, callout bar, error rule) and their predictions. A gap is read
  baseline to baseline, so the captures' common offset (the first
  baseline reads 0.28 pt above the model, p7's 0.05) drops out.
  tools/wordink.py's `stem` now takes the stem's first column when its
  middle row never crosses half the stem's strength (one of case-j's
  lines stopped the script there).
- **The math reading.** Word 16.115.2 quit (osascript error -609,
  "Connection is invalid") while opening case-m's scratch copy with New
  Computer Modern Math's Book face embedded under its installed name
  beside the two text families (`--families "Libertinus Serif,DejaVu
  Sans Mono,NewComputerModernMath" --fonts`). The close call that
  followed found Word relaunched and the copy gone from it; the copy was
  deleted. Under the task's stop rule Word was not opened again, so the
  copy without the math font embedded (what Word substitutes) and the
  copy naming Cambria Math (t113/mathfont.py: `mathfont.py <in.docx>
  <out.docx> "Cambria Math"` replaces the one `m:mathFont` in
  word/settings.xml) were not read. writer embeds no math font, so the
  crash belongs to the probe, not to writer's output.

### Second reading

Taken on 2026-11-27 in the same Word, macOS and display, after the
callouts' spaces moved to their neighbours (docx-validation.md's "T113
Word record", "Second reading", lists the readings and flags;
t113/readings-round2.json holds them). Each copy was opened alone under
a name starting t113b-, read, closed by its name without saving and
deleted; no math font was embedded.

```sh
cargo build --release
S=$TMPDIR/t113b
R=docs/dev/word-record
for c in case-n case-n2 case-m; do
    target/release/writer --quiet build --config tests/xfmt/$c.toml \
        tests/xfmt/$c.md --to docx -o $S/$c/$c.docx
done
target/release/writer --quiet build --config tests/xfmt/case-m.toml \
    $R/t113/t113-math.md --to docx -o $S/t113-math/t113-math.docx
mkdir -p $S/case-m-cambria $S/t113-math-cambria
python3 $R/t113/mathfont.py $S/case-m/case-m.docx \
    $S/case-m-cambria/case-m-cambria.docx "Cambria Math" --runs
python3 $R/t113/mathfont.py $S/t113-math/t113-math.docx \
    $S/t113-math-cambria/t113-math-cambria.docx "Cambria Math" --runs
F="Libertinus Serif,DejaVu Sans Mono"
python3 $R/tools/wordx.py read $S/case-n/case-n.docx $S/read-n \
    --families "$F" --tag t113b --zoom 500 --captures 6 --step 8 --fonts
python3 $R/tools/wordx.py read $S/case-n2/case-n2.docx $S/read-n2 \
    --families "$F" --tag t113b --zoom 500 --captures 16 --step 8
python3 $R/tools/wordx.py read $S/case-m/case-m.docx $S/read-ma \
    --families "$F" --tag t113b --zoom 500 --captures 4 --step 8 \
    --fonts --charfonts "MB1,MD1,ME1" --select MB1
# the same for case-m-cambria (read-mb); t113-math (read-pa) and
# t113-math-cambria (read-pb) with --charfonts "PB1,PD1" --select PD1
python3 scripts/xfmt/run.py --out $S/xfmt case-m case-n case-n2
python3 scripts/xfmt/run.py --out $S/xfmt-math \
    --doc $R/t113/t113-math.md --config tests/xfmt/case-m.toml
for d in xfmt/case-n xfmt/case-n2 xfmt/case-m xfmt-math/t113-math; do
    python3 $R/t113/ends.py $S/$d $S/ends-$(basename $d).json
done
python3 $R/t113/read.py $S/callouts.json --date 2026-11-27 \
    case-n $S/read-n $S/case-n/case-n.docx \
    case-n2 $S/read-n2 $S/case-n2/case-n2.docx \
    case-n2@2 $S/read-n2 $S/case-n2/case-n2.docx
python3 $R/t113/read2.py $R/t113/readings-round2.json \
    --date 2026-11-27 --callouts $S/callouts.json \
    case-n=$S/ends-case-n.json case-n2=$S/ends-case-n2.json \
    --math case-m $S/read-ma $S/case-m/case-m.docx $S/ends-case-m.json \
    case-m-cambria $S/read-mb $S/case-m-cambria/case-m-cambria.docx \
    $S/ends-case-m.json \
    t113-math $S/read-pa $S/t113-math/t113-math.docx \
    $S/ends-t113-math.json \
    t113-math-cambria $S/read-pb \
    $S/t113-math-cambria/t113-math-cambria.docx $S/ends-t113-math.json
```

- **The stop rule** (tools/wordx.py). Every osascript call first checks
  `pgrep -x "Microsoft Word"`, so that no call launches Word, and none
  follows an osascript timeout or error -609, -600 or -1712; `close`
  then leaves the copy and says so rather than asking a Word that has
  gone. No call stopped this time.
- **Fonts after the captures** (wordx.py's `fonts` step, run by `read`
  when any of its options is given): `--fonts` writes the font of each
  paragraph's first character, `--charfonts MB1,MD1` every character's
  of the paragraphs starting with a prefix, and `--select MB1` puts the
  cursor on that paragraph's first character and captures the window
  (sel.png: the Home tab's font box). They moved out of `open`, so that
  the captures come first.
- **Page 2** (t113/read.py). `case-n2@2` reads the second page: its top
  is the first paper row below the canvas between the pages, in the
  first capture after c0 whose probe column (12 px into the page) runs
  from paper through the canvas (c8 for case-n2); the captures before
  and after are placed from it.
- **HTML and the PDF** (t113/ends.py, new). From run.py's outputs: the
  PDF rendered at 720 dpi, a callout's bar read down the column at its
  middle (saturation, half-coverage ends), an equation's ink as the band
  of inked rows between the text lines; HTML's lines.js rows and the
  `.callout`, `.equation` and `math` boxes from one headless Chrome
  (cdp-eval.mjs) with print media emulated at 605 px, as run.py lays
  out its screen column.
- **The math lines** (t113/read2.py, new). A text line's baseline from
  its first capital's stem (wordink.stem); an equation's ink from the
  band between the text lines around it and its baseline from its first
  glyph's stem (an upright M or P); the captures placed by the lines two
  of them share (each move was 0 px). It also sets each Word bar from
  read.py beside the PDF's and HTML's, all against their own baselines,
  HTML's after its residual c (2.17 pt).
- **The Cambria Math copy** (t113/mathfont.py `--runs`). Besides the one
  `m:mathFont`, each math run (`m:r`) gets a `w:rPr` with `w:rFonts`
  naming the font (ascii and hAnsi) after its `m:rPr`, as Word writes
  the runs of an equation typed in it (9 runs in case-m, 13 in
  t113-math).

## T114 Word record

T114 (tables in writer's built-in design: rows, rules, cell margins,
the automatic column split, tables in items, quotes, callouts, divs and
notebook outputs) was read in Word on 2026-11-28 (Word 16.115.2, macOS
26.7 (25G229)): docs/dev/docx-validation.md's "T114 Word record" lists
the readings and flags; t114/readings.json holds every one next to its
prediction. t114/t114-probe.md is the task's scratch probe (built with
tests/xfmt/case-p.toml). These inputs are built, not committed:

| File | Source | Design | What it probes | Task |
|---|---|---|---|---|
| case-p.docx | tests/xfmt/case-p.md, case-p.toml | built-in | rows after a paragraph and a heading, two tables through the separator, a captioned table, a table ending the body | T114 |
| case-q.docx | tests/xfmt/case-q.md, case-q.toml | built-in | a table as a list item's block, in a quote, ending a callout and in a div; on page 2 a table between two callouts | T114 |
| case-r.docx | tests/xfmt/case-r.md, case-r.toml | built-in | notebook outputs: an HTML table with a line break in a cell, a DataFrame with row headers, Markdown tables round a paragraph | T114 |
| p10.docx | tests/xfmt/r12-vocab/p10.md, r12-vocab/writer.toml | p10's | two tables, one captioned, in a declared design (Source Sans 3, 481.9 pt text width) | T114 |
| t114-probe.docx | t114/t114-probe.md, tests/xfmt/case-p.toml | built-in | D30's split, C40's marker paragraph, a head-only table, a table first on page 2, a table ending the body | T114 |

```sh
cargo build --release
S=$TMPDIR/t114w
R=docs/dev/word-record
for c in case-p case-q case-r; do
    target/release/writer --quiet build --config tests/xfmt/$c.toml \
        tests/xfmt/$c.md --to docx -o $S/$c/$c.docx
done
target/release/writer --quiet build \
    --config tests/xfmt/r12-vocab/writer.toml \
    tests/xfmt/r12-vocab/p10.md --to docx -o $S/p10/p10.docx
target/release/writer --quiet build --config tests/xfmt/case-p.toml \
    $R/t114/t114-probe.md --to docx -o $S/t114-probe/t114-probe.docx
F="Libertinus Serif,DejaVu Sans Mono"
python3 $R/tools/wordx.py read $S/case-p/case-p.docx $S/read-p \
    --families "$F" --tag t114 --zoom 500 --captures 9 --step 8 \
    --right --fonts
# the same for case-q (read-q, 14 captures), case-r (read-r, 7) and
# t114-probe (read-t, 12), with --right and without --fonts; p10
# (read-p10, 8 captures, --right --fonts) with --families
# "DejaVu Sans Mono", its body being Source Sans 3, which is installed;
# then
python3 scripts/xfmt/run.py --out $S/xfmt case-p case-q case-r p10
python3 scripts/xfmt/run.py --out $S/xfmt-probe \
    --doc $R/t114/t114-probe.md --config tests/xfmt/case-p.toml
for d in xfmt/case-p xfmt/case-q xfmt/case-r xfmt/p10 \
        xfmt-probe/t114-probe; do
    python3 $R/t114/ends.py $S/$d $S/ends-$(basename $d).json
done
python3 $R/t114/read.py $R/t114/readings.json --date 2026-11-28 \
    case-p $S/read-p $S/case-p/case-p.docx $S/ends-case-p.json \
    case-q $S/read-q $S/case-q/case-q.docx $S/ends-case-q.json \
    case-q@2 $S/read-q $S/case-q/case-q.docx $S/ends-case-q.json \
    case-r $S/read-r $S/case-r/case-r.docx $S/ends-case-r.json \
    p10 $S/read-p10 $S/p10/p10.docx $S/ends-p10.json \
    t114-probe $S/read-t $S/t114-probe/t114-probe.docx \
    $S/ends-t114-probe.json \
    t114-probe@2 $S/read-t $S/t114-probe/t114-probe.docx \
    $S/ends-t114-probe.json
```

- **The display** was 2× (wordx.py's `scale`): 500 % gives 0.1 pt per
  pixel, and Word draws text and lines on whole screen points of
  0.2 pt. Word showed its dark page (paper 38, canvas 26), the rules
  drawn light.
- **The fonts.** `--families` embeds Libertinus Serif and DejaVu Sans
  Mono under families of their own, as in T113; no math font was
  embedded. Word draws the embedded family's bold (the Table style's
  `firstRow` bold, a DataFrame's `th`) synthesised from the embedded
  Regular: the Bold face is in the font table but unused. The glyphs
  are Regular's, each widened by about 0.1 pt on both sides with about
  0.2 pt more advance (QC1 EFH's ink 43.0 pt wide, the Regular model
  41.57, the Bold 45.25). p10's Source Sans 3 is installed and Word uses
  its real bold. A reading that needs a bold's widths in Word wants the
  family installed, or the embedding checked for why Word passes over
  its Bold. Checked afterwards without Word: the copy's Bold keeps the
  original's family and style bits under the new name (name IDs 1 and
  2 "T113 Libertinus Serif" and "Bold", no 16 or 17; OS/2
  `fsSelection` 0x00A0, `usWeightClass` 700, `head.macStyle` 1) and
  stands as `w:embedBold` after `w:embedRegular` in the font table, so
  the cause is not in the names; the next reading could embed the Bold
  as a second family's Regular to tell Word's loading from its matching.
- **t114/ends.py** (new) reads HTML's and the PDF's tables from
  run.py's outputs: the PDF at 720 dpi, a rule as a band of rows whose
  mean ink stands out, its ends along its middle row, text from
  txtwrite; HTML's table and cell boxes, borders and text starts from
  one headless Chrome (cdp-eval.mjs) with print media at 605 px, as
  run.py lays out its screen column, and the list markers' baselines
  from run.py's print.pdf. t113/ends.py's callout bars come along.
- **t114/read.py** (new) pairs Word's lines with the model's
  (t113/read.py's `read_lines`), a table's row standing for its cells,
  and reads each rule's top, bottom, thickness and ends, each cell's
  text start, the list markers, a row at a page top, the body's end
  after a table and the callout bars beside tables; its docstring lists
  each reading and its prediction. A cell beyond the c captures (the
  probe's second column at 394 pt) is read in the r captures, placed
  by the page's right outline. A cell after bold text is read from its
  first glyph's ink (`ink_start`) rather than its stem, since the model
  does not know the synthetic bold's advances (the stems read the head
  rows 0.39–0.96 pt left). The PDF's rules are matched at the model's
  places less the model's lead over the PDF at the table's first row
  (26.4 pt below the probe's C40 marker paragraph, where the nearest
  rule was the wrong one).
- **p10** (t114/read.py's `Reader`). Word scrolled p10's first capture
  to the centred title and the others to the left edge, so the frame
  comes from c1 and c0 is shifted by the first text line's offset
  between the two (828 px). A TOC entry is not matched to the PDF's
  lines (its text repeats a heading's).
- **Copies and cleanup.** Each copy was opened alone under a name
  starting t114- (t114-152813-case-p.docx, t114-152915-case-q.docx,
  t114-153005-case-r.docx, t114-153035-p10.docx,
  t114-153111-t114-probe.docx), read, closed by its name without saving
  and deleted, under T113's stop rule (wordx.py). No call stopped; Word
  stayed running throughout.

## T115 Word record

T115 (footnotes and the bibliography in writer's built-in design: the
note marks, the separator, the note numbers and their text, D33's
paragraphs and a quote in a note, the bibliography's label column and
hanging indent, and the citations' links) was read in Word on
2026-11-28 (Word 16.115.2, macOS 26.7 (25G229)):
docs/dev/docx-validation.md's "T115 Word record" lists the readings and
flags; t115/readings.json holds every one (1196) next to its
prediction. t115-foot.md, t115-split.md and t115-bib.md (with
t115-bib.toml and t115-bib.bib) are the task's scratch probes. These
inputs are built, not committed:

| File | Source | Design | What it probes | Task |
|---|---|---|---|---|
| case-t.docx | tests/xfmt/case-t.md, case-t.toml | built-in | five marks, a two-paragraph note (D33), a quote in a note (C52), the separator | T115 |
| case-t2.docx | tests/xfmt/case-t2.md, case-t2.toml | built-in | notes holding a bullet list nested to a second level and a numbered list, each followed by a paragraph | T115 |
| case-u.docx | tests/xfmt/case-u.md, case-u.toml, case-u.bib | built-in | an IEEE bibliography of 11 entries ([3]'s title wraps), citations with a locator | T115 |
| case-v.docx | tests/xfmt/case-v.md, case-v.toml, case-v.bib | built-in | an author-date (apa) bibliography of 4 entries (Vc's title wraps) | T115 |
| t115-foot.docx | t115/t115-foot.md, tests/xfmt/case-t.toml | built-in | page 1: notes that fill the foot; page 2: thirteen one-line notes numbered 10 to 22 | T115 |
| t115-split.docx | t115/t115-split.md, tests/xfmt/case-t.toml | built-in | a 28-line note that does not fit below its reference: the continued note and the continuation separator | T115 |
| t115-bib.docx | t115/t115-bib.md, t115-bib.toml, t115-bib.bib | built-in | an IEEE bibliography of 101 entries: [100] and [101], wider than the label column (exception 29), [100]'s title wrapping | T115 |
| case-t-raise.docx | case-t.docx through t115/variant.py `compat` | built-in | `w:noSpaceRaiseLower` in `w:compat` | T115 |
| case-t-sup.docx | case-t.docx through t115/variant.py `superscript 26` | built-in | the marks as `w:vertAlign` superscript at 13 pt, no `w:position` | T115 |
| case-t-fnpr.docx | case-t.docx through t115/variant.py `footnotepr` | built-in | settings.xml's `w:footnotePr` naming separators −1 and 0 (opened, not captured) | T115 |

```sh
cargo build --release
S=$TMPDIR/t115read
R=docs/dev/word-record
python3 scripts/xfmt/run.py --out $S/xfmt case-t case-t2 case-u case-v
python3 scripts/xfmt/run.py --out $S/xfmt-foot --doc $R/t115/t115-foot.md \
    --config tests/xfmt/case-t.toml
python3 scripts/xfmt/run.py --out $S/xfmt-split \
    --doc $R/t115/t115-split.md --config tests/xfmt/case-t.toml
python3 scripts/xfmt/run.py --out $S/xfmt-bib --doc $R/t115/t115-bib.md \
    --config $R/t115/t115-bib.toml
mkdir -p $S/variant
python3 $R/t115/variant.py $S/xfmt/case-t/case-t.docx \
    $S/variant/case-t-raise.docx compat
python3 $R/t115/variant.py $S/xfmt/case-t/case-t.docx \
    $S/variant/case-t-sup.docx superscript 26
F="Libertinus Serif,DejaVu Sans Mono"
python3 $R/tools/wordx.py read $S/xfmt/case-t/case-t.docx $S/read-t \
    --families "$F" --tag t115 --zoom 500 --captures 9 --step 8 --fonts
# the same, without --fonts, for case-t2 (read-t2, 9 captures), case-u
# (read-u, 7, --links), case-v (read-v, 5, --links), t115-foot
# (read-foot, 19), t115-split (read-split, 19), t115-bib (read-bib, 8,
# --skip 213: its fourth page), case-t-raise (read-raise, 9) and
# case-t-sup (read-sup, 9); then
python3 $R/t115/read.py $R/t115/readings.json --date 2026-11-28 \
    case-t $S/read-t $S/xfmt/case-t case-t2 $S/read-t2 $S/xfmt/case-t2 \
    case-u $S/read-u $S/xfmt/case-u case-v $S/read-v $S/xfmt/case-v \
    t115-foot $S/read-foot $S/xfmt-foot/t115-foot \
    t115-split $S/read-split $S/xfmt-split/t115-split \
    t115-bib $S/read-bib $S/xfmt-bib/t115-bib \
    case-t-raise $S/read-raise $S/xfmt/case-t \
    case-t-sup $S/read-sup $S/xfmt/case-t
```

- **The display** was 2× (wordx.py's `scale`): 500 % gives 0.1 pt per
  pixel, and Word draws text and lines on whole screen points of
  0.2 pt. Word showed its dark page, the separator and the quote's bar
  drawn light.
- **The fonts.** `--families` embeds Libertinus Serif and DejaVu Sans
  Mono under families of their own, as in T113 and T114; no math font
  was embedded. Word draws the embedded family's italic (the
  bibliography's titles) synthesised from the embedded Regular, as it
  draws the bold (T114): the italic runs set at Regular's advances (a
  P after an italic title reads −0.17..−0.26 against its place at
  Regular's advances, about 1.8 pt left at the Italic's) and a later
  line's B with Regular's side bearing and bottom. read.py therefore
  measures along a line with Regular's advances. Ink heights carry no
  bloat: a T's stem 7.16 pt tall (the font's 7.183), an N's 6.51
  (6.47).
- **Captures at the document's end.** Word stops scrolling at the
  document's end, so the last capture moves less than the step: case-t,
  case-t2, case-t-raise and case-t-sup's c8 274 px, t115-split's c17
  162 px and c18 0 px. read.py places each capture by the overlap with
  the one before it (`check_scroll`: the best shift near the step, and
  over the whole range when that fails) and records the moves.
- **The systematic x.** Text reads 0.17–0.27 pt left of the model's
  margin in every document (Word's 70.75 pt against the DOCX's 70.85,
  with the page outline's convention); x readings are not corrected
  for it, and the flags allow for it.
- **t115/model.py** (new) gathers one built document's predictions
  through run.py: Word's model (scripts/xfmt/word.py's `word_lines` and
  its rules), the PDF's lines, spans and rules (scripts/xfmt/strokes.py)
  and HTML's screen lines. Run on its own, it prints the model's lines
  beside the PDF's, to plan the captures.
- **t115/variant.py** (new) writes a variant of a built DOCX:
  `compat` adds a compatibility option (by default
  `w:noSpaceRaiseLower`), `superscript` gives the Footnote Reference
  style `w:vertAlign` superscript in place of its `w:position`, and
  `footnotepr` adds settings.xml's `w:footnotePr` naming the separator
  footnotes, which writer does not emit (V19). Added after the reading
  (2026-11-29), for the next one: `raise <reference> <number>` sets the
  marks' and the note numbers' `w:position` (the growth's remedy a; 4
  and 2 by Word's model at the defaults' sizes), `exact <twips> [<note
  twips>]` sets the document defaults' line, and Footnote Text's, to an
  exact height (remedy b), and `numgap <hex> <twips>` drops the number
  run's `w:spacing` and puts a run holding the character U+<hex> with
  that spacing after each note's number (candidates for the 0.05 em
  gap: `200B 10`, `200A 5`, `20 -40`); design.md exceptions 35 and 36.
- **t115/read.py** (new) reads the captures: body baselines and marks
  (size and raise from the digits' ink against the line's baseline),
  note lines per page (bands of ink below the separator, each line's
  baseline and start from its first N or M's stem, a first line's
  number from its digits), the separator (its row band's centre,
  thickness, ends and screen colour), a quote's bar in a note, the
  bibliography (a P's stem or an initial A's foot for an entry's
  baseline, the first ink for its start, a B's foot for a later line)
  and the links from wordx.py's `links`. Its docstring lists each
  reading and its prediction. A page whose foot the captures do not
  reach (t115-foot's page 3) is counted, not read.
- **tools/wordx.py** gains `links` (and `read --links`): Word's
  hyperlinks with each one's sub address, text, range, font colour and
  underline, the bookmarks the DOCX's anchors name (whether Word has
  each, and where it starts) and the field codes, each query in its own
  `try`, nothing clicked. `shoot --skip S` starts the captures S small
  scrolls below the document's top (t115-bib's page 4).
- **Copies and cleanup.** Each copy was opened alone under a name
  starting t115- (t115-222433-case-t.docx, t115-222512-case-t2.docx,
  t115-222529-case-u.docx, whose links query failed and which was read
  again as t115-222602-case-u.docx, t115-222623-case-v.docx,
  t115-222637-t115-foot.docx, t115-222723-t115-split.docx,
  t115-222817-t115-bib.docx, t115-223244-case-t-raise.docx,
  t115-223343-case-t-sup.docx, t115-225711-case-t-fnpr.docx), read,
  closed by its name without saving and deleted, under T113's stop rule
  (wordx.py). t115-225711-case-t-fnpr.docx was opened, but its capture
  failed ("could not create image from window": the display had gone to
  sleep and the screen was locked); it was closed by its name, Word
  confirmed it no longer open, its copy was gone, and it was not tried
  again. Word stayed running throughout.

## T115 follow-up Word record

T115's follow-up (D36's marks, settings.xml's `w:footnotePr` and the note
number's gap, before any product code changes) was read in Word on
2026-11-29 (Word 16.115.2, macOS 26.7 (25G229)): docs/dev/docx-validation.md's
"T115 follow-up Word record" lists the readings, flags, answers and
recommendations; t115b/readings.json holds every one (1002) next to its
prediction. The inputs are variants of T115's built case-t, case-t2 and
t115-split (built by this branch's release binary, v0.3.1-47-gffc9e0ae),
written by t115/variant.py; t115b/case-t-d36.toml builds the same
sources with Footnote Reference at 7 pt, whose PDF gives the note text's
x after a 7 pt number. None is committed:

| File | Source | t115/variant.py modes | What it probes | Task |
|---|---|---|---|---|
| case-t-g1.docx | case-t.docx | `mark 14 6 5 + footnotepr + numgap 200B 10` | D36's marks, footnotes.xml's separator, a zero-width space with 0.5 pt after the number | T115b |
| case-t-g2.docx | case-t.docx | `mark 14 6 5 + footnotepr + numgap 200A 5` | a hair space with 0.25 pt | T115b |
| case-t-g3.docx | case-t.docx | `mark 14 6 5 + footnotepr + numgap 20 -40` | a space with −2.0 pt | T115b |
| case-t2-d36.docx | case-t2.docx | `mark 14 6 5 + footnotepr` | D36 in notes holding lists; the number run's `w:spacing` as writer writes it | T115b |
| t115-split-d36.docx | t115-split.docx | `mark 14 6 5 + footnotepr` | D36 and the separators with a continued note | T115b |
| case-t-h.docx | case-t.docx | `mark 14 6 5 + footnotepr + sepafter 0 + numgap 200A 5` | the separator's `w:after` 0 with the hair-space gap | T115b |
| t115-split-h.docx | t115-split.docx | the same as case-t-h | the same with a continued note | T115b |
| t115-split-k.docx | t115-split.docx | `mark 14 6 5 + footnotepr + sepafter 0 220 + numgap 200A 5 + sepright - 3078` | which separator Word draws above a continued note (the continuation separator 299.7 pt long, 11 pt after) | T115b |

```sh
cargo build --release
S=$TMPDIR/t115b
R=docs/dev/word-record
python3 scripts/xfmt/run.py --out $S/xfmt case-t case-t2
python3 scripts/xfmt/run.py --out $S/xfmt-split \
    --doc $R/t115/t115-split.md --config tests/xfmt/case-t.toml
for doc in tests/xfmt/case-t.md tests/xfmt/case-t2.md \
        $R/t115/t115-split.md; do
    python3 scripts/xfmt/run.py --out $S/xfmt-d36 --doc $doc \
        --config $R/t115b/case-t-d36.toml
done
mkdir -p $S/variant
python3 $R/t115/variant.py $S/xfmt/case-t/case-t.docx \
    $S/variant/case-t-g1.docx mark 14 6 5 + footnotepr + numgap 200B 10
# likewise case-t-g2 (numgap 200A 5), case-t-g3 (numgap 20 -40),
# case-t2-d36 and t115-split-d36 (no more modes), case-t-h and
# t115-split-h (+ sepafter 0 + numgap 200A 5) and t115-split-k
# (+ sepafter 0 220 + numgap 200A 5 + sepright - 3078).
# Word's model of each variant: run.py's folder with the variant in place
# of the built DOCX (model-g1/case-t, model-d36/case-t2, ...):
mkdir -p $S/model-g1
cp -R $S/xfmt/case-t $S/model-g1/case-t
cp $S/variant/case-t-g1.docx $S/model-g1/case-t/case-t.docx
python3 $R/t115/model.py $S/model-g1/case-t   # plans the captures
F="Libertinus Serif,DejaVu Sans Mono"
python3 $R/tools/wordx.py read $S/variant/case-t-g1.docx $S/read-g1 \
    --families "$F" --tag t115b --zoom 500 --captures 9 --step 8 --fonts
# the same without --fonts for case-t-g2 (read-g2), case-t-g3 (read-g3),
# case-t2-d36 (read-t2) and case-t-h (read-h), 9 captures, and for
# t115-split-d36 (read-split), t115-split-h (read-hs) and t115-split-k
# (read-ks), 19 captures; then
python3 $R/t115b/read.py $R/t115b/readings.json --date 2026-11-29 \
    case-t-g1 $S/read-g1 $S/model-g1/case-t $S/xfmt-d36/case-t \
    case-t-g2 $S/read-g2 $S/model-g2/case-t $S/xfmt-d36/case-t \
    case-t-g3 $S/read-g3 $S/model-g3/case-t $S/xfmt-d36/case-t \
    case-t2 $S/read-t2 $S/model-d36/case-t2 $S/xfmt-d36/case-t2 \
    t115-split $S/read-split $S/model-d36s/t115-split \
    $S/xfmt-d36/t115-split \
    case-t-h $S/read-h $S/model-h/case-t $S/xfmt-d36/case-t \
    t115-split-h $S/read-hs $S/model-hs/t115-split \
    $S/xfmt-d36/t115-split \
    t115-split-k $S/read-ks $S/model-ks/t115-split \
    $S/xfmt-d36/t115-split
```

- **The display** was 2× (500 % gives 0.1 pt per pixel; Word draws on
  0.2 pt), Word's dark page as in T115. The fonts were embedded as in
  T115 (no math font); case-t-g1's first characters read in "T113
  Libertinus Serif".
- **t115/variant.py** gains `mark <half-points> <reference> <number>`
  (the Footnote Reference style's size and `w:position` and the note
  numbers' `w:position`: D36's 14, 6 and 5), `sepafter <twips>
  [<continuation twips>]` (the separator footnotes' paragraph
  `w:after`), `sepright` (their right indent: a continuation separator
  of another length shows which of the two Word draws; `-` leaves the
  separator's alone) and chaining: modes follow one another in one
  output, each after a `+`.
- **t115b/read.py** (new) reads the captures with t115/read.py's
  readers and adds: D36's values from each variant DOCX (the marks' and
  numbers' size and raise, the `numgap` run's character and spacing, the
  separators' space after and length, `w:footnotePr`), the note's first
  line against the gap (`note gap after N`: the text's x less the
  number's x and its advance) and the ink between the number and the
  text, the model's lines without the `numgap` character, and a
  continued page's separator predicted with that page's own offset
  (word.py's continuation separator; t115-split-k's 20.19). Its
  docstring lists the rows.
- **t115b/case-t-d36.toml** (new): tests/xfmt/case-t.toml with
  `[design.styles."Footnote Reference"] size = "7pt"`; only the PDF's x
  rows use its build (the PDF's raise there is still Typst's).
- **tools/wordx.py**: a capture that fails is tried again after a
  minute, at most twice, and then stops the reading (`shoot_one`); none
  failed in this reading.
- **Copies and cleanup.** Each copy was opened alone under a name
  starting t115b- (t115b-112956-case-t-g1.docx,
  t115b-113025-case-t-g2.docx, t115b-113042-case-t-g3.docx,
  t115b-113059-case-t2-d36.docx, t115b-113118-t115-split-d36.docx,
  t115b-113946-case-t-h.docx, t115b-114010-t115-split-h.docx,
  t115b-114359-t115-split-k.docx), read, closed by its name without
  saving and deleted, under T113's stop rule (wordx.py). No call
  stopped; Word stayed running throughout.

Acted on (2026-11-29, T115's follow-up; docs/dev/docx-validation.md,
"T115 follow-up Word record", gives the list): writer now writes D36's
marks, `w:footnotePr`, the separators' `w:after` 0 and a U+200A run
after a note's number with 0.05 em less its advance (the `mark 14 6 5 +
footnotepr + sepafter 0 + numgap 200A 5` of case-t-h, the hair space's
spacing from the note font's metrics), so a DOCX built today needs no
variant for these. scripts/xfmt/word.py now adds the separator's space
after to the first note's space before, draws footnote −1 above a
continued note and puts the gap run in `text_x`. t115b/read.py and
readings.json keep the model as it was read (`text_x` without a gap,
the continuation separator above NC4); run against today's word.py,
read.py's model columns would move by those changes.

Confirmed (2026-11-29, after those changes): writer's own build of
case-t, case-t2, case-u, t115-split and t115-foot, read unpatched in
Word 16.115.2 (macOS 26.7 (25G229)) by the release binary with the
follow-up uncommitted (v0.3.1-47-gffc9e0ae-dirty).
docs/dev/docx-validation.md's "T115 follow-up Word record" (its
"Confirmed" part) gives the readings, flags and answers;
t115b/confirmed.json holds every reading (826) next to Word's model
(today's word.py on the same DOCX) and the PDF of the same build. No
build is committed:

```sh
cargo build --release
S=$TMPDIR/t115c
R=docs/dev/word-record
python3 -B scripts/xfmt/run.py --out $S/xfmt case-t case-t2 case-u
python3 -B scripts/xfmt/run.py --out $S/xfmt-split \
    --doc $R/t115/t115-split.md --config tests/xfmt/case-t.toml
python3 -B scripts/xfmt/run.py --out $S/xfmt-foot \
    --doc $R/t115/t115-foot.md --config tests/xfmt/case-t.toml
python3 -B $R/t115/model.py $S/xfmt-foot/t115-foot $R/t115  # plans
F="Libertinus Serif,DejaVu Sans Mono"
python3 -B $R/tools/wordx.py read $S/xfmt/case-t/case-t.docx $S/read-t \
    --families "$F" --tag t115b --zoom 500 --captures 9 --step 8 --fonts
# the same without --fonts for case-t2 (read-t2, 9 captures), case-u
# (read-u, 7, --links), t115-split (read-split, 19) and t115-foot
# (read-foot, 27: the last reaches page 3's foot); then
python3 -B $R/t115b/confirm.py $R/t115b/confirmed.json --date 2026-11-29 \
    case-t $S/read-t $S/xfmt/case-t \
    case-t2 $S/read-t2 $S/xfmt/case-t2 \
    case-u $S/read-u $S/xfmt/case-u \
    t115-split $S/read-split $S/xfmt-split/t115-split \
    t115-foot $S/read-foot $S/xfmt-foot/t115-foot
```

- **t115b/confirm.py** (new) runs t115b/read.py's readers, and so
  t115/read.py's, on a DOCX as writer builds it, with two replaced: a
  body mark's size, raise and x against the DOCX's values and the PDF's
  span (the PDF now raises by D36's 3.0, so its raise column is filled),
  and a note's first line, whose number's x, size and raise and text's x
  stand against today's word.py (`text_x` holds the gap run) and the
  PDF's number and text spans, with the gap and the ink between. Each
  DOCX's own values (t115b/read.py's `docx_values`) set the marks' size
  and raise; the model's lines lose the gap character; above a continued
  note the model's rule is word.py's footnote −1 at that page's own
  offset (9.19). Its docstring lists the rows; it writes the JSON its
  first argument names.
- **t115-foot** took 27 captures at step 8 (T115's 19 left page 3's foot
  unread); the last moved 50 px at the document's end, which the scroll
  check finds (0 px everywhere else).
- **Copies and cleanup.** Each copy was opened alone under a name
  starting t115b- (t115b-133145-case-t.docx, t115b-133203-case-t2.docx,
  t115b-133219-case-u.docx, t115b-133236-t115-split.docx,
  t115b-133304-t115-foot.docx), read, closed by its name without saving
  and deleted, under T113's stop rule (wordx.py). No call stopped and no
  capture failed; Word stayed running throughout.

Acted on (2026-11-29, after the confirming reading): in the docs alone
(design.md exceptions 32, 35 and 36; docx-validation.md's "Acted on"
after "Confirmed" gives the list); nothing in src/, scripts/xfmt or the
expected tables changed. The early page end (t115-split's 21/7,
t115-foot's FR1) is to be probed before word.py models it:
t115/variant.py gains `after <tag> <twips>`, a direct `w:spacing
w:after` on the paragraph whose text starts with the tag. Word's model
of each probe is that of its build (22/6; FR1 on page 1), so a reading
that agrees with it shows the reference paragraph's space after is the
cause. Not read yet:

```sh
S=$TMPDIR/t115d
R=docs/dev/word-record
# the builds as for "Confirmed" (run.py --out $S/xfmt-split, $S/xfmt-foot)
mkdir -p $S/variant
python3 -B $R/t115/variant.py $S/xfmt-split/t115-split/t115-split.docx \
    $S/variant/t115-split-a.docx after SM1 0 + sepright 6104 6104
python3 -B $R/t115/variant.py $S/xfmt-foot/t115-foot/t115-foot.docx \
    $S/variant/t115-foot-a.docx after FR1 0
```

`sepright 6104 6104` (both separators' right indent 26 twips wider than
layer 0's 6078; the model's rule 148.40 pt) asks on the same copy
whether the rule then reads 149.70 in Word (it read 151.00 against
149.70).

## T116 Word record

T116 (the page furniture in writer's built-in design: the page number,
headers and footers with their offsets, rules and pictures, a footer
taller than its margin, and the page colour) was read in Word on
2026-11-29 (Word 16.115.2, macOS 26.7 (25G229), display scale 2, zoom
500 %): docs/dev/docx-validation.md's "T116 Word record" lists the
readings, flags and answers; t116/readings.json holds every one (381)
next to its predictions (Word's model through t115/model.py, and the
PDF). t116-fill.md, t116-fillz.toml, t116-tall.toml and t116-bg.toml are
the task's scratch probes. These inputs are built, not committed:

| File | Source | What it probes | Task |
|---|---|---|---|
| case-w.docx | tests/xfmt/case-w.md, case-w.toml | layer 0's page number on pages 1 and 2; F9 (`--update-fields`) | T116 |
| case-x.docx | tests/xfmt/case-x.md, case-x.toml | a header on pages 2 and 3 only (empty `first`), a two-line footer, explicit offsets | T116 |
| case-x2.docx | tests/xfmt/case-x2.md, case-x2.toml | a header rule at C62's `w:space` 2 | T116 |
| case-x2-s1.docx | case-x2.docx through t116/variant.py `rulespace 1` | the same rule at `w:space` 1 | T116 |
| case-x3.docx | tests/xfmt/case-x3.md, case-x3.toml, case-x3/logo.png | a header line under a 40 mm image and a 3 mm gap | T116 |
| case-x4.docx | tests/xfmt/case-x4.md, case-x4.toml | 9 pt header and 7 pt footer lines with right columns (C63), both rules | T116 |
| case-z.docx | tests/xfmt/case-z.md, case-z.toml | the number under a 1 cm bottom margin | T116 |
| p10.docx | tests/xfmt/r12-vocab/p10.md, r12-vocab/writer.toml | Figure 1 at the foot of page 1 above the number | T116 |
| t116-fill.docx (fillz) | t116/t116-fill.md, t116/t116-fillz.toml | the control: case-z's footer, 40 lines under a 22 mm top margin | T116 |
| t116-fill.docx (tall) | t116/t116-fill.md, t116/t116-tall.toml | a two-line 9 pt footer 5 mm from the edge under a 10 mm margin (exception 37) | T116 |
| case-w.docx (bg) | tests/xfmt/case-w.md, t116/t116-bg.toml | `colors.background` and a `[page.background]` logo on page 1 | T116 |
| letter.docx | examples/letter | built, not read | T116 |

```sh
cargo build --release
S=$TMPDIR/t116w
R=docs/dev/word-record
python3 -B scripts/xfmt/run.py --check --out $S/xfmt case-w case-x \
    case-x2 case-x3 case-x4 case-z p10
python3 -B scripts/xfmt/run.py --out $S/xfmt-fillz \
    --doc $R/t116/t116-fill.md --config $R/t116/t116-fillz.toml
python3 -B scripts/xfmt/run.py --out $S/xfmt-tall \
    --doc $R/t116/t116-fill.md --config $R/t116/t116-tall.toml
python3 -B scripts/xfmt/run.py --out $S/xfmt-bg --doc tests/xfmt/case-w.md \
    --config $R/t116/t116-bg.toml
python3 -B scripts/xfmt/run.py --out $S/xfmt-letter \
    --doc examples/letter/letter.md --config examples/letter/writer.toml
mkdir -p $S/variant $S/variant-built/case-x2
python3 -B $R/t116/variant.py $S/xfmt/case-x2/case-x2.docx \
    $S/variant/case-x2-s1.docx rulespace 1
# case-x2's folder (PDF, HTML, screen.json, print.pdf, .typ, assets)
# copied to $S/variant-built/case-x2, with the variant as case-x2.docx
F="Libertinus Serif,DejaVu Sans Mono"
python3 -B $R/tools/wordx.py read $S/xfmt/case-w/case-w.docx $S/read-w \
    --families "$F" --tag t116 --zoom 500 --captures 18 --step 8 \
    --furniture --update-fields --fonts
# the same with --furniture --fonts (no --update-fields) for case-x
# (read-x), case-z (read-z) and case-x3 (read-x3), 18 captures; with
# --right for case-x2 (read-x2, 18), case-x2-s1 (read-x2s1, 6) and
# case-x4 (read-x4, 18); p10 (read-p10, 18) with --families "DejaVu
# Sans Mono"; the fill probes (read-fillz, read-tall) with --captures 12
# --skip 56 and no --fonts; t116-bg (read-bg, 18) with --right --pdf;
# then
python3 -B $R/t116/read.py $R/t116/readings.json --date 2026-11-29 \
    case-w $S/read-w $S/xfmt/case-w case-x $S/read-x $S/xfmt/case-x \
    case-x2 $S/read-x2 $S/xfmt/case-x2 \
    case-x2-s1 $S/read-x2s1 $S/variant-built/case-x2 \
    case-x3 $S/read-x3 $S/xfmt/case-x3 case-x4 $S/read-x4 $S/xfmt/case-x4 \
    case-z $S/read-z $S/xfmt/case-z \
    t116-fillz $S/read-fillz $S/xfmt-fillz/t116-fill \
    t116-tall $S/read-tall $S/xfmt-tall/t116-fill \
    p10 $S/read-p10 $S/xfmt/p10 t116-bg $S/read-bg $S/xfmt-bg/case-w
```

- **The display** was 2× (wordx.py's `scale`): 500 % gives 0.1 pt per
  pixel. Word showed its dark page with the text drawn light, and dims
  header and footer content by about half toward white on screen (the
  rule's 366B76 shows as (96, 120, 125), the page colour's #f3eee0 as
  (249, 247, 241)), so colours come from Word's object model.
- **Scrolled windows.** Word kept case-x's and p10's windows scrolled
  right, so their captures show no left page outline: read.py places
  the page by a body line at the margin (`Doc.anchor`: WA1's first ink
  less its side bearing; `Doc.anchor_stem`: E's stem in p10's "HA1
  EFH", whose start is out of view), and their x readings are relative
  to the body's text start.
- **The page outline** is 2 px of grey 198 on the page's outermost
  pixels (t116-bg's page 1 spans 841.8 pt between its outer rows); the
  page colour starts at the first pixel inside it.
- **A coloured page** (t116-bg) defeats the scroll check, which
  compares rows with plain paper: page 2's top one page pitch (8528 px)
  below page 1's stands for it, and the last capture (moved 162 px at
  the document's end) is placed by page 2's bottom outline
  (`Doc.unclip_end`).
- **The fill probes** need the 22 mm top margin: under case-z's 25 mm
  one, both probes end page 1 at the same line and do not tell Word's
  footer limit from the margin.
- **t116/read.py** (new) reads the furniture lines (split at their tabs
  into segments placed from the fonts' advances; a capital's stem or a
  number's digits for each segment's baseline, size and start), Word's
  own page setup and line tops (wordx.py `furniture`), the rules (band
  centre, thickness, both ends, the right one in the r captures), the
  header picture (in Word and in the PDF rendered at 720 dpi), body
  lines and p10's figure, and t116-bg's page colour (an inward scan at
  each edge, the logo's bottom, the text over both). Its docstring
  lists the readings.
- **t116/variant.py** (new, a copy of t115/variant.py) adds
  `rulespace <points>`: every header and footer paragraph border's
  `w:space`. After the reading it gained `ruleind <twips>`, not yet
  read: each bordered header and footer paragraph indented by that much
  on both sides (`ruleind 31` asks whether Word then draws the rules
  from 0 to the text width instead of 1.55 pt past each end; Word's
  model gives 0.00 and 453.60 on case-x2).
- **After the reading** (no Word): writer writes `w:jc="left"` on every
  line of a slot with a right column (design.md §9.5), so case-x4's HL2
  is predicted at 0.00 now; word.py gives each furniture rule its ends,
  1.55 pt past the text (`OVERHANG`; design.md exception 22), and
  t116/read.py predicts those ends from it. readings.json keeps the
  predictions it was read against.
- **tools/wordx.py** gains `furniture` (and `read --furniture`): each
  section's page setup, each header and footer paragraph's text, line
  top, start, font, size and colour, and the parts' shapes (size,
  place, frame, z order, wrap); `--update-fields` updates the primary
  footers' fields (F9, in memory only) and reads them again. `savepdf`
  (and `read --pdf`) saves the copy as PDF into the scratch folder by an
  HFS path and moves it to the reading's folder.
- **The stop.** t116-bg's `savepdf` got "AppleEvent timed out (-1712)"
  from Word. Under the stop rule no further call followed, so its copy
  was not closed, examples/letter was not read, and no PDF appeared in
  the scratch folder.
- **Copies and cleanup.** Each copy was opened alone under a name
  starting t116- (t116-184010-case-w.docx, t116-184210-case-x.docx,
  t116-184240-case-x2.docx, t116-184339-case-x2-s1.docx,
  t116-184403-case-x3.docx, t116-184433-case-x4.docx,
  t116-184532-case-z.docx, t116-184601-t116-fill.docx (fillz),
  t116-184626-t116-fill.docx (tall), t116-184652-p10.docx), read,
  closed by its name without saving and deleted. t116-184736-case-w.docx
  (t116-bg) stays open in Word and, with its lock file, in
  ~/Documents/writer-spacing-scratch: close it without saving and
  delete both. Word stayed running; no other document was touched.

## T118 Word record

T118 (writer's built-in typography: right-to-left text, kerning,
ligatures, hyphenation, widow control, raised and lowered scripts,
highlight, small caps, the author lines and T117's SemiBold face) was
read in Word on 2026-12-03 under D63 (Word 16.115.3, macOS 26.7
(25G229), zoom 500 %, display scale 2 or 1 per document, as below):
docs/dev/docx-validation.md's "T118 Word record" lists the readings,
flags and answers; t118/readings.json holds every row (2 072, in the
sections kern, pages, scripts, marks, stems, bands, breaks, widows
and sides) next to its predictions (Word's model through t115/model.py
where it has one, the PDF, and the printed HTML in a row's note). The
probes in t118 are the task's own; these inputs are built, not
committed:

| File | Source | What it probes | Scale |
|---|---|---|---|
| t118-ar.docx | t118/t118-ar.md, t118-ar.toml | p2's ar: heading, wrapped paragraph, lists, quote, definitions, table (`w:bidiVisual`), code, inline code and OMML, a note, the contents, a header aligned left, footer lines with right_lines | 1 |
| t118-ar-rtl.docx | t118-ar through t118/variant.py `rtl` | rPrDefault's `w:rtl` | 1 |
| t118-ar-fix.docx | `rtl + codeltr + barswap + furnswap + fieldltr + tocnum` | rPrDefault's `w:rtl` with LTR inline code and fields, the bars and the furniture swapped | 2 |
| t118-ar-ltrf.docx | `furnltr + tocnum` | LTR furniture paragraphs (`w:bidi` 0) | 2 |
| t118-ar-split.docx | `split + barswap + furnswap + tocnum` | run-level `w:rtl` at each change of strong direction | 2 |
| t118-ar-res.docx | `resolve + barswap + furnswap + tocnum` | run-level `w:rtl` with the neutrals resolved, inline code Latin | 2 |
| case-t.docx | tests/xfmt/case-t.md, case-t.toml | TA1's note mark after a kerned T–A | 2 |
| case-t-nokern.docx | case-t through `nokern` | the same without `w:kern` | 2 |
| t115-foot.docx | t115/t115-foot.md, tests/xfmt/case-t.toml | FA1's mark after F–A; 22 notes | 2 |
| t118-in.docx | t118/t118-in.md, t118-in.toml | kerned pairs (HK1, HK2), ligatures (HL1–HL3), the authors' email and id lines (D57), a centred list (exception 39) | 2 |
| t118-in-nolig.docx, t118-in-nokern.docx | t118-in through `nolig`, `nokern` | the same without `w14:ligatures`, without `w:kern` | 1 |
| t118-de.docx | t118/t118-de.md with t118-de.toml, t118-de-h.toml, t118-de-j.toml | German compounds, a list, a table, inline code, a code block: layer 0 (no hyphenation), `text.hyphenate`, `text.justify` | 1 |
| t118-de-hDE.docx, t118-de-hDEn.docx | the t118-de-h.toml build through `lang de de-DE` (and `+ codenoproof`) | `w:lang` de-DE; `w:noProof` on Verbatim Char | 2 |
| w02-widows.docx, w02-widows-0.docx | committed here; the second through `widow0` | `w:widowControl w:val="0"` in pPrDefault (W1, W2) | 2 |
| l2.docx, l3.docx, l3b.docx | tests/xfmt/t118 | scripts in body, H1, H2, quote, cell and note; widows and orphans (l1 built, not read) | 2 |
| k1, k2, k4, k5b, k12e, k16 (.docx) | tests/xfmt/keep | D53's page placements (k8 built, not read) | 2 |
| t118-hl.docx | t118/t118-hl.typ with t118-in.toml | highlight shading (D55) on one line and over two; small caps | 2 |
| t118-semi.docx | t118/t118-semi.md, t118-semi.toml | a Semi style at weight 600 (Source Sans 3 SemiBold, `w:b` 0), Strong inside it, a header line at semibold | 2 |

```sh
cargo build --release
S=$TMPDIR/t118-impl-e
R=docs/dev/word-record
T=$R/t118
python3 -B scripts/xfmt/run.py --out $S/xfmt case-t l1 l2 l3 l3b \
    k1 k2 k4 k5b k12e k16 k8
python3 -B scripts/xfmt/run.py --out $S/xfmt-foot \
    --doc $R/t115/t115-foot.md --config tests/xfmt/case-t.toml
# the same with --doc $T/<name>.md --config $T/<config>.toml into
# $S/xfmt-<config> for t118-in, t118-semi, t118-ar and t118-de (with
# t118-de.toml, t118-de-h.toml and t118-de-j.toml); t118-hl is Typst,
# which run.py does not take:
mkdir -p $S/hl
for t in docx pdf html; do
    target/release/writer --quiet build --config $T/t118-in.toml \
        $T/t118-hl.typ --to $t -o $S/hl/t118-hl.$t
done
# its printed HTML: run.run_chrome([{html: $S/hl/t118-hl.html, lines:
# $S/hl-print/screen.json, pdf: $S/hl-print/print.pdf, media: "print",
# root: run.DEFAULT_ROOT, width: text_width / run.PT_PER_PX}])
mkdir -p $S/var
A=$S/xfmt-t118-ar/t118-ar/t118-ar.docx
python3 -B $T/variant.py $A $S/var/t118-ar-rtl.docx rtl
python3 -B $T/variant.py $A $S/var/t118-ar-fix.docx \
    rtl + codeltr + barswap + furnswap + fieldltr + tocnum
python3 -B $T/variant.py $A $S/var/t118-ar-ltrf.docx furnltr + tocnum
python3 -B $T/variant.py $A $S/var/t118-ar-split.docx \
    split + barswap + furnswap + tocnum
python3 -B $T/variant.py $A $S/var/t118-ar-res.docx \
    resolve + barswap + furnswap + tocnum
python3 -B $T/variant.py $S/xfmt-t118-in/t118-in/t118-in.docx \
    $S/var/t118-in-nolig.docx nolig
python3 -B $T/variant.py $S/xfmt-t118-in/t118-in/t118-in.docx \
    $S/var/t118-in-nokern.docx nokern
python3 -B $T/variant.py $S/xfmt/case-t/case-t.docx \
    $S/var/case-t-nokern.docx nokern
python3 -B $T/variant.py $R/w02-widows.docx $S/var/w02-widows-0.docx widow0
python3 -B $T/variant.py $S/xfmt-t118-de-h/t118-de/t118-de.docx \
    $S/var/t118-de-hDE.docx lang de de-DE
python3 -B $T/variant.py $S/xfmt-t118-de-h/t118-de/t118-de.docx \
    $S/var/t118-de-hDEn.docx lang de de-DE + codenoproof
F="Libertinus Serif,DejaVu Sans Mono"
python3 -B $R/tools/wordx.py read $A $S/read-ar --families "$F" \
    --tag t118 --zoom 500 --captures 18 --step 8 --right --fonts \
    --furniture --format --charpos "هذه,الماء,الدالة,print,المصطلح,تعريف"
# every reading: pgrep -x "Microsoft Word" first, --families "$F" --tag
# t118 --zoom 500 --step 8, and
#   ar-rtl: --captures 18 --right --format --furniture;
#   ar-fix, ar-split, ar-res: --captures 18 --right (ar-ltrf 9);
#   case-t (read-t): --captures 9 --fonts; case-t-nokern: --captures 9;
#   t115-foot (read-foot): --captures 27;
#   t118-in and its variants: --captures 9 --right --fonts --format
#     --charpos HK1,HK2,HL1,HL2,HL3,HC1,HC2,HI1,HI2;
#   t118-de (read-de, read-de-h, read-de-j): --captures 6 --right --format
#     --charpos "Die,Grund,Haft,Lebens,Zust,Absatz,x =,Text,Eine";
#     de-hDE: --captures 3 ... --charpos "Die,Grund,Absatz,x ="; de-hDEn:
#     --captures 3 ... --charpos "Die,Absatz";
#   w02-widows, w02-widows-0: no --families, --captures 0 --format
#     --charpos HB1,HD1,HF1,HK1,HM1,HP1;
#   l3, l3b: --captures 0 --charpos PA1,PB1,PC1,PD1; the k files:
#     --captures 0 --charpos KA1,LA01,KC1;
#   l2: --captures 9;
#   t118-hl: --captures 6 --right --format --fonts --charpos
#     HH1,HH2,HS1,HS2;
#   t118-semi: no --families, --captures 4 --right --fonts --charfonts
#     HB1,HM1 --format --furniture --charpos HR1,HB1,HM1
mkdir -p $S/bands $S/var-built
python3 -B $T/bands.py $S/read-in $S/bands/in.json \
    --pdf pdf=$S/xfmt-t118-in/t118-in/t118-in.pdf \
    --pdf html=$S/xfmt-t118-in/t118-in/print.pdf
python3 -B $T/bands.py $S/read-in-nolig $S/bands/in-nolig.json \
    --pages 1 --gap 2.0
python3 -B $T/bands.py $S/read-in-nokern $S/bands/in-nokern.json \
    --pages 1 --gap 2.0
B=$S/xfmt-t118-ar/t118-ar
python3 -B $T/bands.py $S/read-ar-res $S/bands/ar-res-p.json \
    --pdf pdf=$B/t118-ar.pdf --pdf print=$B/print.pdf --pages 1 --gap 4.5
python3 -B $T/bands.py $S/read-l2 $S/bands/l2.json \
    --pdf pdf=$S/xfmt/l2/l2.pdf --pages 1 --gap 4.5
python3 -B $T/bands.py $S/read-hl $S/bands/hl.json \
    --pdf pdf=$S/hl/t118-hl.pdf --pdf print=$S/hl-print/print.pdf \
    --pages 1 --gap 1.5
X=$S/xfmt-t118-semi/t118-semi
python3 -B $T/bands.py $S/read-semi $S/bands/semi.json \
    --pdf pdf=$X/t118-semi.pdf --pdf print=$X/print.pdf --pages 1 --gap 1.5
# case-t's folder copied to $S/var-built/case-t with the nokern variant
# as case-t.docx; then, each into readings.json:
J="$T/readings.json --date 2026-12-03"
python3 -B $T/read.py $J kern case-t $S/read-t $S/xfmt/case-t \
    t115-foot $S/read-foot $S/xfmt-foot/t115-foot \
    --plain case-t-nokern $S/read-t-nokern $S/var-built/case-t
python3 -B $T/read.py $J pages --source tests/xfmt/t118 \
    l3 $S/read-l3 $S/xfmt/l3 l3b $S/read-l3b $S/xfmt/l3b \
    --source tests/xfmt/keep k1 $S/read-k1 $S/xfmt/k1 \
    k2 $S/read-k2 $S/xfmt/k2 k4 $S/read-k4 $S/xfmt/k4 \
    k5b $S/read-k5b $S/xfmt/k5b k12e $S/read-k12e $S/xfmt/k12e \
    k16 $S/read-k16 $S/xfmt/k16
python3 -B $T/read.py $J scripts l2 $S/read-l2 $S/xfmt/l2 tests/xfmt/t118
python3 -B $T/read.py $J marks t118-hl $S/read-hl $S/hl/t118-hl.pdf \
    $S/hl-print/print.pdf $S/hl/t118-hl.docx
python3 -B $T/read.py $J stems t118-semi $S/read-semi $X/t118-semi.pdf \
    $X/print.pdf
python3 -B $T/read.py $J bands t118-in $S/bands/in.json \
    t118-in-nolig $S/bands/in-nolig.json:$S/bands/in.json \
    t118-in-nokern $S/bands/in-nokern.json:$S/bands/in.json \
    t118-ar-res $S/bands/ar-res-p.json l2 $S/bands/l2.json \
    t118-hl $S/bands/hl.json t118-semi $S/bands/semi.json
python3 -B $T/read.py $J breaks --source $T \
    de-false $S/read-de $S/xfmt-t118-de/t118-de \
    de-true $S/read-de-h $S/xfmt-t118-de-h/t118-de \
    de-DE $S/read-de-hDE $S/xfmt-t118-de-h/t118-de \
    de-DE-noproof $S/read-de-hDEn $S/xfmt-t118-de-h/t118-de \
    de-justify $S/read-de-j $S/xfmt-t118-de-j/t118-de
python3 -B $T/read.py $J widows w02-widows $S/read-w02 \
    w02-widows-0 $S/read-w02-0
python3 -B $T/read.py $J sides t118-ar $S/read-ar t118-ar-rtl $S/read-ar-rtl \
    t118-ar-fix $S/read-ar-fix t118-ar-ltrf $S/read-ar-ltrf \
    t118-ar-split $S/read-ar-split t118-ar-res $S/read-ar-res
```

- **The display** changed between documents (wordx.py's `scale`: 2 for
  most, 1 for t118-ar, t118-ar-rtl, the three t118-de builds and
  t118-in's two variants), so 500 % gives 0.1 or 0.2 pt per pixel.
  Word showed its dark page (paper grey 38, text light) and dims header
  and footer content. A first case-t reading at scale 1
  (t118-094700-case-t) failed sheet.py's overlap check ("capture c6: no
  overlap found") and was read again at scale 2.
- **Scrolling.** Word kept centred and right-to-left documents scrolled
  right, so the c captures missed the page's left outline: wordx.py now
  scrolls fully left before each c capture. t118-ar-res's first capture
  still starts at x 149, so its page 1 header is not in the captures.
  l2 was read without `--right`: its captures end at x 366, so its full
  width rules read 159.2 short (bands rows, not a Word difference).
- **Squiggles.** Word's spelling and grammar marks ("EFH EFH", "hefh")
  draw under words in the captures, so a line's ink bottom reads up to
  1.3 low where they show; the stems read a row a quarter of the cap
  height above the baseline and the words come from the PDF's segments.
- **Synthetic bold.** As in T115 and T116, the embedded Libertinus Serif
  is Regular only, so Word emboldens titles, author names and headings
  itself: they read narrower than the PDF's real bold (the title +3.06
  at its left end and −3.78 at its right, author names +1.1 and −1.49,
  script glyphs in headings x −4.6..−7.7, heights +0.3..+0.4). A test
  artefact, not flagged as a finding.
- **t118/read.py** (new) holds one section per question, each storing its
  rows under its own key in readings.json: `kern` (t115b/confirm.py's
  rows with word.py's pair model for a mark's x; `--plain` keeps a
  variant's model unkerned), `pages`, `scripts` (raises and heights of
  script glyphs, baselines and pitches; Word's lines pair with the
  PDF's in order by their left ink edge), `marks` (shading runs down a
  column, small caps), `stems` (half-peak stem widths along one row),
  `bands`, `breaks` (line counts and line ends of the --charpos
  paragraphs against the PDF's lines), `widows` and `sides`. Its
  docstring lists each.
- **t118/bands.py** (new) prints a reading's ink lines and their
  segments, and those of PDFs rendered at the same scale, as JSON;
  **t118/sheet.py** (new) stitches wordx.py's captures into pages and
  renders PDFs by Ghostscript, its cache keyed by the PDF's path and
  change time (two builds' print.pdf share a stem).
- **t118/variant.py** (new) builds the variants above; its docstring
  lists the modes (rtl, nolig, nokern, widow0, hyphen, codeltr, barswap,
  furnswap, furnltr, fieldltr, tocnum, split, resolve, lang,
  codenoproof), which combine with `+`.
- **tools/wordx.py** gains `read --charpos P1,P2` (each character's line
  top, x and page in the paragraphs starting with those prefixes: line
  ends, sides and order), `format` (and `read --format`: each
  paragraph's alignment, indents, widow control and hyphenation, the
  document's automatic hyphenation, the first character's
  complex-script font and kerning, into word.json's `format`),
  `--captures 0` (the object model only), and scrolls fully left after
  its "small scroll up" before each c capture.
- **Not read:** C38's separator (low priority), l1 and k8 (built).
- **Copies and cleanup.** Each copy was opened alone under a name
  starting t118- in ~/Documents/writer-spacing-scratch, read, closed by
  its name without saving and deleted: t118-091413-t118-ar,
  t118-092026-t118-ar-rtl, t118-093249-t118-ar-fix,
  t118-093346-t118-ar-ltrf, t118-093806-t118-ar-split,
  t118-094233-t118-ar-res, t118-094700-case-t, t118-094713-t115-foot,
  t118-094752-case-t-nokern, t118-094859-case-t, t118-095015-t118-in,
  t118-095037-t118-in-nolig, t118-095054-t118-in-nokern,
  t118-095214-t118-in, t118-095253-t118-in-nolig,
  t118-095323-t118-in-nokern, t118-095656-t118-de (layer 0),
  t118-095811-t118-de (hyphenate), t118-095926-t118-de (justify),
  t118-100334-t118-de-hDE, t118-100514-t118-de-hDEn,
  t118-100644-w02-widows, t118-100652-w02-widows-0,
  t118-100712-w02-widows, t118-100729-w02-widows-0, t118-100814-l3,
  t118-100832-l3b, t118-100927-k1, t118-100938-k2, t118-100948-k4,
  t118-100957-k5b, t118-101010-k12e, t118-101022-k16, t118-101110-l2,
  t118-101839-t118-hl and t118-102419-t118-semi (all .docx). No t118-
  file is left in the folder. Word stayed running; t116-184736-case-w
  and the other documents open in Word were not touched.
