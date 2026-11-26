# DOCX validation

Writer checks the generated package structurally and reads it with an independent
DOCX library. Platform imports and thumbnails add useful evidence. Rendering and
interaction in Word still require the manual release checks below.

## Automated checks

The mandatory tests run offline on every supported operating system. They need
no Word, Typst executable, installed fonts, browser, TeX or network:

- `docx::validate` checks V01–V20: deterministic ZIP metadata, XML, parts and
  relationships, child order, sections, bookmarks, fields, unique drawing IDs,
  notes, list definitions, style references, table grids, preserved whitespace,
  media signatures and timestamps.
- `docx-rs` independently opens generated files with image previews disabled.
  Snapshots record paragraph, style, abstract-number and image counts. The
  showcase smoke test also compares its counts with separately counted XML
  elements and media parts.
- Reference tests preserve the original style definitions and copied header,
  theme and transitive media relationships. Localized style IDs resolve by
  their style names. Copied drawing/bookmark IDs remain disjoint from body IDs.
- The built-in style showcase contains every vocabulary style and exercises
  every reachable style. Exemptions are the documented eight token styles
  without an emitting scope and pure style base/link targets. Its registered
  grey PNG is fixed at 64×32. Its numbered equation is editable OMML.
- The ejected reference is deterministic and has no created/modified timestamp.
  CLI tests check usable TOML guidance, quiet mode, unusual UTF-8 paths,
  configuration/environment independence, no-clobber races and preservation
  of existing destinations, including symlinks.

Run the focused suites from the repository root:

```sh
cargo test --locked --offline --test docx_showcase --test docx_reference
cargo test --locked --offline --test docx_smoke -- --nocapture
cargo test --locked --offline --test cli_eject_docx
```

The shared DOCX package, snapshots, fields, tables, images, math and pipeline
tests remain part of the complete debug/release suites. XML/read-back success
does not establish page layout, field updates or Word's editing behaviour.

## Optional imports and thumbnails

`tests/docx_smoke.rs` detects each executable and module separately. It prints
`skipping` with the actual reason when the capability is unavailable. It never
installs Python packages and never starts Word or uses osascript.

Each subprocess has a 30-second deadline, drains stdout/stderr while running,
and is killed and reaped on expiry. A missing tool/module is a skip. An actual
DOCX import failure is a test failure. QuickLook failures are skipped only when
the captured message identifies an unavailable desktop, broker or permission
capability; other failures require investigation.

The tests exercise these commands against the generated showcase:

```sh
textutil -convert txt -stdout showcase.docx
python3 -I -c 'import docx,sys; d=docx.Document(sys.argv[1]); print(len(d.paragraphs), len(d.tables), len(d.inline_shapes))' showcase.docx
qlmanage -t -s 1000 -o ARTIFACT_DIRECTORY showcase.docx
```

The Python check first probes the isolated `docx` import. Set
`WRITER_DOCX_PYTHON` to an existing virtual environment's Python executable when
needed. The process still uses `-I`; no `PYTHONPATH` workaround or automatic
installation is used. The expected paragraph/table/inline-drawing triple is
fixed in the test after reviewing the showcase, rather than inferred from a
successful Python result.

Artifacts are retained under
`target/task-prep/crash-recovery/t43/smoke/<tool>-<process-id>/`. Each case saves
`showcase.docx`, separate stdout/stderr/status files, and any QuickLook PNG.
The status records timeouts separately from exit status. A retained thumbnail
confirms thumbnail generation; it does not establish a Word layout pass.

The reference suite may additionally generate Pandoc's default reference at
test time, use it to style the showcase, validate the result and read it back.
Pandoc's GPL reference is never committed or used as Writer's fixture source.

## T43 validation record

Checked locally on 2026-10-28 on macOS 26.7 (25G229), with its system
textutil/QuickLook, Pandoc 3.12.1 and python-docx 1.2.0. These checks do not
replace the manual Word checks in the following section.

| Check | Evidence |
|---|---|
| Style inventory and actual use | All 101 built-ins present; all 82 reachable required styles used, plus the semantic Callout Example style. Only the agreed base/link and eight token exemptions apply. |
| Reference/CLI/showcase | 22 focused tests pass, including no-clobber races, directory/symlink refusal, TOML guidance and deterministic config/environment-independent bytes. |
| Hand-written fixtures | Both reproducible binaries regenerated; red heading/callout/A5/header behavior, theme/header image closure, copied IDs and localized berschrift1 pass. |
| Independent read-back | 81 top-level paragraphs, 102 styles, 2 abstract numbering definitions, 1 shared media part. XML and python-docx agree on 81 paragraphs, 2 tables and 2 inline drawings. |
| textutil | Actual `/usr/bin/textutil -convert txt -stdout` succeeds and retains all 12 showcase headings. |
| Python-docx | Bundled isolated Python with python-docx 1.2.0 successfully reads the actual file; reviewed counts are `(81, 2, 2)`. The default Python still lacks the module. |
| QuickLook | Actual `/usr/bin/qlmanage -t -s 1000` succeeds; retained first-page PNG was viewed and its title, TOC and heading samples are legible. |
| Pandoc reference | Actual Pandoc 3.12.1 default reference ZIP was captured from stdout into a temporary file; the complete showcase merges, validates and reads back. No Pandoc reference is committed. |
| Complete suites | 1,529 debug and 1,528 release tests pass; formatting, all-target/all-feature Clippy and denied-warning default/feature rustdoc pass. |
| Word, LibreOffice, Google Docs | Manual checks below have not been performed. |

The focused smoke run used `WRITER_DOCX_PYTHON` pointing to the bundled runtime
reported by the Codex dependency tool. No Python package was installed. All four
smoke tests passed with actual tool capabilities, including the Python import
and QuickLook preview; none of these local smoke checks was skipped.

Retained local evidence is under:

- `target/task-prep/crash-recovery/t43/smoke/reviewed-jtttk9gy/`: actual ejected
  reference, TOML guidance and independent Python/XML count record.
- `target/task-prep/crash-recovery/t43/smoke/textutil-76250/`: source document,
  command status/stdout/stderr and imported text.
- `target/task-prep/crash-recovery/t43/smoke/python-docx-76250/`: isolated module
  version and read-back output/status.
- `target/task-prep/crash-recovery/t43/smoke/quicklook-76250/showcase.docx.png`:
  inspected first-page thumbnail, alongside command evidence and source file.

Later full-suite runs may create additional per-process directories. These
artifacts are ignored local evidence; commands above reproduce them on another
machine. A QuickLook thumbnail does not establish Word pagination, field-update
interaction, editable-math behavior or the baseline of an equation picture.

## M8 page furniture validation record

Checked on 2026-11-01 in Word for Mac 16.114.3 on macOS 26.7
(25G229). Built the two-page `examples/letter/letter.md` staged for T89
with `writer build --to docx`, without a reference document. Opened the
result through Word's file picker and inspected both pages in Print Layout.

- The file opened without a repair prompt.
- Page one showed the inline neutral logo and centred institute name.
  Page two showed the compact correspondence header.
- Both pages showed the copper rule, legal lines and right-aligned phone
  and email column. Nothing overlapped the body.
- Word displayed the actual fields as “Page 1 of 2” and “Page 2 of 2”.

The automated furniture suite also validates and independently reads the
package, snapshots the parts and relationships, checks explicit empty slots,
and preserves reference-owned furniture. Tests cover first/default aliases,
retained even-page settings, shared media and reference Normal font sizes.
This scoped Mac check does not complete the broader release checklist or
establish rendering in Word for Windows, LibreOffice or Google Docs.

## T91 page background validation record

Checked on 2026-11-02 in Word for Mac 16.114.3 on macOS 26.7 (25G229) with
a release build of the T91 branch. The EIT controlled-document project, a
design-only theme with no reference document, received a temporary
`[design.page.background]` table naming its 873 × 1238 px `cover.jpg` with
`fit = "cover"` and `pages = "first"`. The project was built with its
`build.sh`, and the theme was then restored. The DOCX, with
`w:updateFields` removed, was opened from Word's container folder and saved
as PDF through AppleScript.

- The file opened without a repair prompt. Its first-page header held only
  the anchored picture, with a full A4 extent and a 0.136 % top and bottom
  crop. The continuation header kept the logo and rule without a picture.
- The photograph filled page one to all four paper edges, behind the title,
  document code, author and date lines.
- At 30 dpi, pages two to four were pixel-identical to a Word export of the
  same build without the background, and both exports had four pages.
- Page one's text positions matched that export, apart from the empty header
  paragraph's baseline.

The automated suite validates and independently reads the package. It
snapshots the first-page header and checks the cover and contain geometry,
the split of a shared slot, a picture-only part, `pages = "all"` and US
Letter. Word for Windows, LibreOffice and Google Docs were not checked.

## Furniture paragraph and body spacing validation record

Checked on 2026-11-04 in Word for Mac 16.114.3 on macOS 26.7 (25G229).
Three projects were built with `main` (ee0a57d) and with this change, each
DOCX had `w:updateFields` removed, and each was opened from Word's container
folder and saved as PDF through AppleScript. The PDFs were measured from
300 dpi rasters; positions are ink tops from the paper's top edge.

- EIT controlled document (design-only theme), page two: the grey rule now
  sits 1.6 mm below the last header line (9.3 mm before; the reference
  document's export, 1.3 mm). The logo top moved from 17.3 to 16.0 mm, its
  `header_offset`. The body no longer starts below the header. Its first
  heading moved up from 54.5 to 42.2 mm, under the 40 mm top margin.
- The same document, with the theme's `[design.styles.footer]` size and
  colour removed: Word's recomputed page number changed from the footer
  style's grey 9 pt to the line's copper 10 pt.
- The same document's contents list: `toc 1` entries now get their 6 pt
  before and after, since a built-in style no longer receives
  `w:contextualSpacing`. Their 7.3 mm pitch equals the reference export's.
  The last entry moved to page three. Both exports have four pages.
- Letters (design-only theme): the copper footer rule now sits 1.7 mm above
  the company lines (12.4 mm before; the reference document's export,
  2.8 mm). Body paragraphs are 3.6 mm apart, the theme's
  `paragraph_spacing`; Body Text's own 6 pt applied before. Word placed the
  larger of space after and space before between paragraphs. The letter
  stays one page.
- §11 example letter: the institute line's capitals sit 1.5 mm below the
  logo gap's end (3.4 mm before; PDF 0 mm). The continuation header line
  moved up 2.1 mm. The footer rule sits 1.6 mm above the first line
  (12.3 mm before; PDF 0.6 mm).

The example letter's four footer lines remain 8.7 mm apart in Word, against
3.2 mm in the PDF. The `footer` style inherits the paragraph spacing and line
height unless the design sets `[design.styles.footer]`, which this change
leaves as it was.

The automated suite checks the rule and image paragraph properties, field
run properties, Body Text spacing and the contextual spacing rule, and
snapshots the parts. Word for Windows, LibreOffice and Google Docs were not
checked.

## T103 Word record

Taken on 2026-11-23 in Word for Mac 16.115.1 on macOS 26.7 (25G229), from
the fifteen inputs in docs/dev/word-record (built with writer 0.3.1,
ead21e88), in Print Layout with Word's dark page. The sheet in that
folder's README holds every reading next to its prediction;
tools/wordread.py took them and tools/wordsheet.py derives the sheet's
values.

- C: baselines from window captures at 0.2 pt per pixel (500 % on a 1×
  display for w01 to w04, w07, w10, w13 to w15; 250 % on the Retina display
  for w05, w08, w09, w11, w12; w06 at 0.5 pt per pixel). Baselines snap to
  whole pixels, so one gap reads to ±0.2 pt. Captures at 250 % put the
  first baseline 0.4 pt lower under the page's top edge than at 500 %
  (39.60 against 39.20 for the same line); gaps do not change.
- Q: Word's own line tops jitter by up to 0.6 pt (D1: 14.30 against C's
  14.80), so they decide only the rows between lines of unequal boxes
  (equations, images, captions).
- F (footnote tops) was not run: Word's scripting stopped answering after
  the captures. N4 is taken from C instead.

Findings by task; a difference is reading minus prediction.

- **T106.** An `atLeast` line puts its extra above the text (A1 28.00,
  A3 14.20; hypothesis H1 28.02 and 14.08). Calibri, Calibri Light and
  Consolas match s and A from their win metrics within 0.1 pt at 24 pt
  (F1 to F9). **Flag:** Word sets Cambria Math on Cambria's lines, not on
  its own tall win metrics: F10 28.50, F11 28.00, F12 29.50 at 0.5 pt per
  pixel, against 134.59 and 133.92 from the win metrics and 28.80, 28.14
  and 29.33 from Cambria's.
- **T118.** Without `w:widowControl` Word keeps widow control on (W1 HB1,
  W2 HD4 open pages 2 and 4); the four controls land as predicted.
- **T112.** Probe-design lists, definitions, quotes and rules are within
  0.3 pt (L1 to L18, Q1 to Q6); M4's item style gives 17.60 against 17.63.
  **Flag:** in the default design every list line sits lower than the
  model: paragraph → tight item +0.63 (D5), item → item +0.63 (D7),
  paragraph → loose item +0.63 (D9), loose item → item +0.43 (D10); the
  gap after a list matches (D8). The bullet's line box is taller than
  Calibri's.
- **T109.** **Flag:** Heading 1 → body reads 23.18 against 23.50 (−0.32,
  D4); body → Heading 1 reads 39.62 against 39.44 (D3).
- **T113.** **Flag:** code lines sit 0.3 to 0.5 pt higher than the model
  in every form: the gap into a block is 0.26 to 0.32 short (K1, K4, K7,
  K12), the gap out of it 0.45 to 0.52 long (K6, K9, K14), and a block's
  total matches (HC1 → HE1 64.40 against 64.45). Pitches alternate 10.80
  and 11.20 for 11.12 (K5, K8, K11 −0.32); K10 reads 16.80 against 17.12.
  **Flag:** an equation's line is not the body's box (the (M) guess):
  Q gives 12.00 pt for HE1 (E2, Q 18.00 − 6), 13.90 pt for the default
  design's HX1 (D23, Q 19.90 − 6) and 23.80 pt for the fraction (E6); E3,
  into the numbered equation's table, reads Q 32.90 against 31.08. The
  shading holds (K15).
- **T114.** Nothing collapses at a table's edge: T10 28.00 (27.88 adding,
  26.08 collapsing), D29 23.60 (23.57 and 21.77). Rules add their width
  (T7 to T9 within 0.12); today's separator gives 45.60 (T5), M10's
  30.80 (T6). All T and D26 to D29 rows are within 0.15 pt.
- **T110.** The caption rows read from Q are within Q's jitter except C4
  (paragraph → table caption, Q 25.45 against 25.08, **flag** +0.37);
  C5 reads 22.35, the adding value (22.33, collapsing 20.53). The image
  lines' boxes are 71.45 (w13) and 73.35 pt (w15) for 72 pt images.
- **T115.** Note pitch 12.40 (N1, 12.18), note → note 27.20 (N2, 27.35),
  default design 12.20 and 27.00 (D24, D25). The last note's baseline is
  750.40 (N3, from a 250 % capture: to about 0.4 pt): Word keeps the last
  note's 3 pt after (750.43; 753.43 without it). The separator's lower edge sits 28.00 pt above the first
  full note line (N5); note 1's top → note 2's top is 39.60 by C (N4,
  39.53).

## T112 Word record

Taken on 2026-11-26 in Word for Mac 16.115.2 on macOS 26.7 (25G229), in
Print Layout with Word's dark page at 500 % on a 1× display (0.2 pt per
pixel). Inputs: tests/xfmt case-e and case-f, and two probes in
docs/dev/word-record/t112: t112-lists.md (three levels of bullets,
numbers and tasks; a bullet and a numbered list inside a quote) and
t112-variant.docx (the same through variant.py: the second level's
numbers left-aligned, the third's centred, and left borders with
`w:space` 0, 4 and 14 and `w:sz` 4 and 12). All were built by this
branch's release binary (writer 0.3.1, v0.3.1-43-g8a1c9986-dirty) and
opened as scratch copies with Libertinus Serif embedded under a family of
their own, since the font is not installed here; the task boxes are in
Segoe UI Symbol, which Word ships. docs/dev/word-record's README ("T112
Word record") gives the commands and tools; t112/readings.json holds
every reading next to its prediction.

- C: baselines and x from window captures. A text start is the left
  stem of the line's first capital less the stem's offset from the
  glyph's origin (1.16 pt at 11 pt: Libertinus's serifs reach 1.02 pt
  past the stem); a marker's position is its ink edge plus the glyph's
  side bearing. x is read from the page's left edge and set so that the
  first paragraph's text is at 0, a correction of −0.10 pt, under a
  pixel. Text starts read about 0.17 % short of the indents (−0.05 pt per
  level). Word's own `horizontal position relative to page` is no use
  for x: for list, quote and definition paragraphs it gives the margin
  or values that do not follow the indents.
- Q: Word's own line tops (`vertical position relative to page`). Every
  line here has the same box, so Q's gaps should equal C's; they jitter
  by up to 0.74 pt (T103 saw 0.6) and decide nothing.
- V: the quotes looked at in the captures.

Readings, in pt from the margin, the prediction in brackets; a
difference is reading minus prediction.

- **Lists** (case-e; the probe). Text at 30.20 / 60.40 / 90.60 per level
  (30.25 / 60.50 / 90.75). Right-aligned bullets end at 21.95–21.96 /
  52.18–52.19 / 82.37 and numbers at 21.91–21.92 / 52.31–52.32 / 82.51
  (22.00 / 52.25 / 82.50): the marker's right edge 8.25 pt before the
  text, within 0.13 pt. Task boxes end at 22.06–22.07 / 52.26 / 82.46,
  at their right tab (22.00 / 52.25 / 82.50). In the variant a
  left-aligned level starts at 52.20 (◦) and 52.23–52.24 (numbers), and
  a centred one is centred at 82.47–82.49 (52.25, 82.50): Word anchors
  the marker at `w:left` − `w:hanging` for every `w:lvlJc`.
- **Lists in a quote** (probe). Text at 45.40 / 75.60 (45.50 / 75.75);
  bullets end at 37.15 / 67.58 and numbers at 37.31 (37.25 / 67.50).
- **Definitions** (case-f). Term at −0.06 (0), description at 16.40
  (16.50); a list in a definition (FG1, FG2): text 46.60 (46.75), bullet
  38.56 (38.50).
- **Quote** (case-f EP1 to EP3, the probe's HQ1). Text at 15.20 (15.25),
  border −1.54..−0.14 and −1.55..−0.15 (−0.25..1.25). Nested quote
  (EQ1): text 30.40 (30.50), border 13.86..15.26 (15.00..16.50).
- **Borders** (variant; text at 15.20 for 15.25). `w:space` 0:
  12.45..13.85 (13.75..15.25); 4: 8.45..9.85 (9.75..11.25); 14:
  −1.55..−0.15 (−0.25..1.25); 14 at `w:sz` 4: −0.55..−0.15 (0.75..1.25).
- **Rule** (case-f, between ER1 and ES1). Its top border starts at −1.24;
  not predicted (HTML and the PDF start it at 0).
- **Vertical.** Every row of case-e (21 lines), case-f (20) and both
  probes (27 each) is within 0.16 pt of scripts/xfmt/word.py's model:
  the first baseline 80.60 (80.68); paragraph ↔ list, loose items, quote
  and definition rows 30.20–30.40 (30.26); item → item, term →
  description and a list in a definition 20.20–20.40 (20.36); paragraph,
  rule, paragraph 62.40 (62.36). Q's gaps on the same rows read 19.85 to
  31.00 (case-f FD2 31.00 against 30.26, ES1 62.05 against 62.36; case-e
  and the probes within 0.51): Q's jitter, since C reads those rows
  within 0.16. T103's flag on list lines (D5, D7, D9, D10, +0.43 to
  +0.63 with the bullet's line box taller than the body's) does not
  recur; the bullets are now in the paragraph's font (C2).

Flags (over 0.5 pt in x, 0.3 pt in y; none in y by C, and Q's larger
gaps are its jitter):

- **Left borders stand 1.25–1.40 pt further out than `w:space` puts
  them.** Every left border's inner edge reads 1.25–1.40 pt left of the
  paragraph's first-line indent less `w:space` (the outer edge 1.15–1.30),
  for `w:space` 0, 4 and 14 and for `w:sz` 4 and 12 alike, so it is a
  fixed amount in Word's border placement, not the whole-point
  `w:space` nor the width; the rule's top border starts 1.24 pt left of
  the margin too. The quote's border reads −1.54..−0.14 against
  −0.25..1.25 and the nested quote's 13.86..15.26 against 15.00..16.50;
  the text keeps its place. With the measured offset, `w:space` 13 would
  put the quote's inner edge at about 0.9.
- **The quote's border jogs at lists and nested quotes.** Word draws a
  paragraph's left border from its own first-line indent. The list items
  in the quote, which carry direct indents (C10: `w:left` 910 and 1515,
  hanging 165), put it at 20.45..21.85 and 50.85..52.25, 22.00 and
  52.40 pt right of the quote's −1.55..−0.15. The nested quote's
  paragraph has only its own border, at 13.86..15.26, and the outer one
  breaks beside it (V), where HTML and the PDF run the outer bar along
  the whole quote.

Acted on in T112's second review round: writer now writes a left or
right border's `w:space` as the gap less 1.4 pt (the inner-edge offset's
median here) in whole points, so layer 0's quote has `w:space` 12 and a
predicted inner edge of about 1.86 against HTML's and the PDF's 1.5
(design.md §0.4, D26 and exception 18). The jogs stay (exception 7); a
term, a description, code or a heading in a quote now carries the quote's
border too. The rule's start at −1.24 stays (exception 22). Read in
Word again after that round: Round 2 below.

### Round 2

Taken on 2026-11-26 after T112's second review round, in Word for Mac
16.115.2 on macOS 26.7 (25G229), from this branch's release binary
(writer 0.3.1, v0.3.1-43-g8a1c9986-dirty, which holds round 3's fixes
too). The display was 2× this time: at 250 % Word lays lines and strokes
on whole screen points of 0.4 pt (a trial read of case-f gave every
baseline as a multiple of 0.4), so every document was read at 500 %,
0.1 pt per pixel, where Word draws on 0.2 pt as in round 1. Inputs: round
1's four, rebuilt; tests/xfmt/case-h, where round 2 put its new rows; and
t112-right-variant.docx (t112/t112-right.md through t112/right.py: right
borders with `w:space` 0, 4 and 14 at `w:sz` 12 and 14 at `w:sz` 4, a
line with Block Text's left and right border, `w:space` 12, each text
area ending 70 pt from the margin, and a line whose text starts at 70 pt,
which reads 70.00). tools/wordink.py now reads right borders too;
t112/record2.py pairs every reading with round 2's predictions in
t112/readings-round2.json. x is corrected as in round 1 (−0.09 pt). A
left border is given outer..inner, a right one inner..outer.

- **Vertical (regression).** Every baseline of case-e (21 lines),
  case-f (20) and both probes (27 each) reads as in round 1 to 0.01 pt,
  every gap within 0.16 pt of scripts/xfmt/word.py's model; text starts
  are within 0.09 pt of the indents and markers within 0.04 pt.
- **Round 2's rows** (case-h, 15 lines; C against the model, then the
  PDF and HTML after c from tests/xfmt/expected/case-h.txt). A tight item
  into a loose nested list 20.20 (20.36; 20.35, 20.34), inside it 30.40
  and out to the next outer item 30.20 (30.26; 30.25); the one-item loose
  list's second paragraph 30.20 (30.26; 30.25, 30.25); paragraph, rule,
  Heading 1 90.00 (89.85; 89.84, 89.83) and an item that ends in a rule,
  then Heading 1, 89.80 (89.85), where round 1's model read 90.85;
  Heading 1 → item 30.40 (30.47; 30.46, 30.45); Heading 1, rule, quote
  61.80 (61.87; 61.89, 61.87); quote, rule, list 62.40 (62.36; 62.35,
  62.34). Every row is within 0.16 pt of the model; Word ↔ PDF and
  Word ↔ HTML after c are within 0.17 pt.
- **Left borders, Word's model**: the first-line indent less `w:space`
  less `WORD_BORDER_OFFSET` (1.4) for the inner edge. The quote, now
  `w:space` 12, reads 0.44..1.84 (0.35..1.85) on case-f's EP1 to EP3, the
  probes' HQ1 and case-h's HJ1, as does the right variant's HF1 with the
  same border. The variant's raw borders: `w:space` 0 12.44..13.84, 4
  8.44..9.84, 14 −1.56..−0.16, and 14 at `w:sz` 4 −0.56..−0.16, each
  +0.09 / −0.01 off and within 0.01 pt of round 1. The nested quote
  (EQ1) reads 15.84..17.24
  (15.60..17.10) and the second-level item in a quote (HS1) 52.84..54.24
  (52.60..54.10), +0.24 / +0.14: round 1's 1.24–1.25 lines again.
- **Right borders**: the text area's right edge plus `w:space` plus 1.4,
  round 2's mirror. `w:space` 0 reads 71.44..72.84 (71.40..72.90), 4
  75.44..76.84, 14 85.44..86.84, 14 at `w:sz` 4 85.44..85.84 and HF1's
  83.44..84.84, each +0.04 / −0.06. Word draws a right border 1.44 pt
  further out than `w:space` says, for every space and width, where the
  left reads 1.41: the offset mirrors, and round 2's right-side
  `w:space` stands.
- **The grid.** Every stroke edge, left, right and the rule's, reads on
  one 0.2 pt grid from the page's edge: at 500 % Word draws strokes on
  whole screen points (1.5 pt as 1.4, 0.5 pt as 0.4, the rule's 0.75 pt
  as 0.6). The offsets 1.41, 1.26 and 1.44 are one offset seen through
  that grid: text at a quarter point (15.25, 37.25) gives 1.41, at a half
  (30.50, 67.50) 1.26. Rounded to the nearest point, every edge fits one
  offset of 1.34–1.36 pt measured from the text, or 1.40–1.45 pt from the
  page's edge (the two frames are the x correction apart).
  `WORD_BORDER_OFFSET` 1.4 predicts every edge within 0.15 pt, and the
  quote's `w:space` 12 holds for any offset from 1.26 to 2.25 pt.
- **Against HTML and the PDF** (D26: the bar's outer edge at its quote's
  indent). Layer 0's quote reads 0.44..1.84 against 0..1.50, +0.44 /
  +0.34, as design.md's D26 text expects (about 0.45 and 0.36; round 1,
  at `w:space` 14: −1.54 / −1.64). The nested quote reads 15.84..17.24
  against 15.25..16.75, +0.59 / +0.49 (round 1: −1.39 / −1.49): 0.35 from
  `w:space`'s whole point, 0.14 from the grid and, on the outer edge, the
  stroke's 0.10. Beside the lists in the quote the bar steps in, as
  exception 7 says: 22.44..23.84 (HR1, HR2, HT1, HT2) and 52.84..54.24
  (HS1); beside the nested quote the outer bar breaks (V).
- **The rule** (exception 22). Its top border starts at −1.36 at the
  top level (case-f; case-h after a paragraph, a heading and a quote) and
  at 28.84 in an item (case-h, `w:ind` 30.25): Word's left offset again,
  1.36–1.41 pt before the indent (−1.40 and 28.85 by the 1.4 model).
  Round 1 read −1.24 on the 1× display.

Flags: none against Word's model (gaps within 0.16 pt, text, markers and
borders within 0.24 pt in x). Against HTML and the PDF, the nested
quote's bar is 0.59 / 0.49 pt off and the bar steps in beside the lists
in a quote (exception 7); record2.py lists these as `bar`.

## Manual release checklist

These checks are **not performed by the automated tests**. Before each release,
complete them in Word for Mac and Word for Windows. Use the examples, the style
showcase and `tests/fixtures/md/numbering.md`; record the application versions,
operating systems, date, files and outcomes alongside the release evidence.

- [ ] Every document opens without a repair prompt.
- [ ] With `[docx] update_fields = true`, Word gives one update-fields prompt.
      Accepting it populates the TOC and page-reference values. With `false`,
      no prompt appears.
- [ ] The updated TOC excludes abstract headings and every `notoc` heading.
- [ ] Figure, table, listing and equation numbers remain equal to their cached
      values after updates under document numbering and section numbering.
- [ ] Section numbering with headings disabled uses document numbering.
      Sub-figures and figures after unnumbered and numbered-`notoc` level-one
      headings keep the expected numbers.
- [ ] Repeated-note NOTEREF fields remain superscript; hoisted nested notes
      keep their numbers. Footnote links and backlinks behave correctly.
- [ ] Cross-reference links, internal links and TOC links jump to the correct
      target. Number bookmarks exclude surrounding equation parentheses.
- [ ] SVG figures remain sharp. An older viewer displays their PNG fallback.
- [ ] OMML equations can be edited as Word math. With `[docx] math = "image"`,
      inline equation pictures sit on the surrounding text baseline. The
      implemented descent formula still needs this visual verification.
- [ ] Ordered lists restart correctly. Task boxes (☐, ☒) sit where a bullet
      sits, right-aligned G before the text (D25); the bullets are the
      design's • ◦ ‣ (D24) in the paragraph's font, with no level `w:rPr`
      (C2).
- [ ] Adjacent callout paragraphs form one box. Code token colours and line
      numbers are readable, including in the style showcase.
- [ ] Eject a reference, change Heading 1 colour and Callout Note fill in Word,
      rebuild with that reference, and confirm the changes carry through.
      Check retained header/footer content and page size too.
- [ ] The generated files also open in LibreOffice and Google Docs.

Do not automate Word through osascript: previous research found that path hangs.
Structural checks, text imports, thumbnail generation and independent reading
remain separate evidence from these manual rendering and interaction checks.
