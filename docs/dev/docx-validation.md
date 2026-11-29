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

## T113 Word record

Taken on 2026-11-27 in Word for Mac 16.115.2 on macOS 26.7 (25G229), in
Print Layout with Word's dark page at 500 % on a 1× display (0.2 pt per
pixel). Inputs: tests/xfmt case-l, case-n, case-n2, case-o, case-o2, p7
(r12) and case-d for the code, callouts and cells, and T112's case-i,
case-j and case-k for their rows, all built by this branch's release
binary (writer 0.3.1, v0.3.1-44-ge22e52fc-dirty) and opened as scratch
copies with Libertinus Serif and DejaVu Sans Mono embedded under
families of their own (neither is installed here; p7's Source Sans 3
is). docs/dev/word-record's README ("T113 Word record") gives the
commands and tools; t113/readings.json holds every reading next to its
prediction (scripts/xfmt/word.py's model for rows; the DOCX's indents,
borders and spacing for x and the boxes).

- C: baselines, text starts, box, bar and band edges from window
  captures, the boxes in the red channel (paper 34, code box 48,
  highlight 64, error fill 59). x is set so that the first paragraph's
  text is at 0 (a correction of −0.30 to −0.37 pt). The first baseline
  reads 0.28 pt above the model (p7's 0.05); gaps, baseline to
  baseline, do not carry it.

Readings, in pt from the left margin and the page's top, the prediction
in brackets (Word's model, then HTML's and the PDF's where they differ);
a difference is reading minus prediction.

- **Rows** (C30). Every code, callout and cell gap within −0.24..+0.27
  of the model (case-l, case-n, case-n2, case-o, case-o2), p7's within
  −0.09..+0.16, case-d's within −0.15..+0.29. p7: 32.61 (32.70), 14.40
  (14.24), 35.79 (35.82); case-d's listing: 31.21 (31.34), 43.99
  (44.00); a paragraph to code 39.01 four times and 38.81 in a quote
  (38.74); code to a paragraph 37.39 and 37.19 (37.40); around a
  callout 43.40 and 43.60 (43.46); a title to its body 22.00 (22.01); a
  callout to a callout 52.80 (52.81); a cell's input to its output
  45.80 to 46.00 (45.89). The first line of every code box reads about
  0.26 pt lower than its neighbours, so the first pitch reads 14.00 and
  the next 14.20 (14.24); the box's total and Word's own line tops agree
  with the model, so this is where the screen puts the line.
- **Code x.** Code text at 9.41 (9.50); 15.23 for OB1's B (15.22);
  35.21 after line numbers (35.25); 39.61 as a list item's block
  (39.75); 25.21 in a quote (25.25). Line numbers: the digit's origin
  20.77–20.78 (20.94), its advance edge 26.69–26.70 (26.66). Prompts:
  `In [1]:` at 0.06 (0), `Out [1]:`'s 1 at 25.47 (25.59); output text
  −0.16..−0.06.
- **The box** (C14, case-l, case-o, case-o2, p7, case-d). Top +0.10 or
  +0.11 and bottom −0.13 against the line boxes plus the borders, which
  HTML's and the PDF's padding equal (both 9.5): LB1–LB3 101.20..162.40
  (101.09..162.53). Left 0.04–0.10 (Word −0.15, the fill-coloured
  border's outer edge; HTML 0), as a list item's block 30.25 (30.10;
  30.25); right 454.05 (453.75; 453.60), p7 482.20 (482.05; 481.90).
  The first and last rows start at the same column as the rest: square
  corners.
- **Highlight** (case-l LF2). 319.60..333.80 (the line's box,
  319.59..333.83), across the box's whole width, 0.05..454.05.
- **Code in a quote** (C20, case-l LP1). The quote's bar 0.45..1.85
  (0.35..1.85; HTML 0..1.50); the fill starts at 15.85, 9.40 left of
  the text as for any code box, not at the bar (predicted 1.85; HTML
  15.75).
- **Inline code** (C15, case-l LH1). The shading's band 400.60..413.20
  covers the line's tallest ascent and descent (Libertinus 11 pt:
  400.57..413.11), not the run's own (DejaVu 10 pt: 401.12..412.76); x
  21.85..39.85 (21.70..39.77).
- **Error output** (case-o2 OF1, OG1). The rule 0.30..1.71 (0.10..1.60;
  HTML 0..1.50), the fill from 1.78, the text at 16.63 (16.72).
- **Callouts** (C21, case-n, case-n2). Text at 15.40 (15.40), the
  title's 15.21–15.33. The bar at 0.47–0.48..3.07–3.08 (0.25..3.00;
  HTML 0..2.75), 2.6 wide on the grid. Its ends do not follow C21: Word
  draws the bar through the paragraphs' spacing, from the title's line
  top less its space before beyond the previous paragraph's space
  after, to the last line's bottom plus the last paragraph's whole
  space after, whatever the next paragraph's space before. That rule
  predicts all 16 ends within 0.11 pt:

  | Callout | Before | Top | C21 | HTML | Bottom | C21 | HTML |
  |---|---|---|---|---|---|---|---|
  | NB1 (note) | paragraph | 101.08 | 114.17 | 104.82 | 209.72 | 183.97 | 193.32 |
  | NE1 (warning) | paragraph | 240.07 | 253.37 | 244.02 | 348.93 | 323.17 | 332.52 |
  | Tip | rule | 411.47 | 420.77 | 411.42 | 486.13 | 460.37 | 469.72 |
  | RB1 (note) | paragraph | 101.08 | 114.17 | 104.82 | 179.58 | 153.78 | 163.13 |
  | RD1 (tip) | callout | 179.62 | 188.97 | 179.62 | 254.33 | 228.58 | 237.93 |
  | RG1 (note) | heading | 317.88 | 330.37 | 321.02 | 395.72 | 369.98 | 379.33 |
  | RK1 (note) | caption | 514.88 | 524.17 | 514.82 | 589.52 | 563.78 | 573.13 |
  | RN1 (warning) | code | 635.47 | 648.57 | 639.22 | 714.13 | 688.18 | 697.53 |

  So Word's bar is longer than HTML's and the PDF's: by 3.74 at the top
  after a paragraph or code (the title's 25.85 before against their
  12.65 after) and 3.14 after a heading, by 0 after a callout, a caption
  or a rule (writer's before already exceeds their after by the 9.35
  padding there), and by 16.4–16.6 at every bottom; two adjacent
  callouts' bars join (RB1's ends at 179.58 where RD1's starts,
  179.62), where HTML and the PDF leave 16.5 pt between them.
- **T112's rows** (case-i, case-j, case-k). Every gap within −0.27..+0.30
  of the model; text starts within −0.14..+0.02 (headings not read).
- **Tables** (p7, case-d; no Word prediction, T114). p7's table to its
  rows and on: 27.80, 19.00, 18.40, 17.80 (PDF 26.64, 17.26, 17.26,
  25.88); case-d: 25.60, 21.80, 39.40 (PDF 25.24, 20.01, 36.85).
- **Math** (C19). Not read. Word quit (Connection is invalid, −609)
  while opening case-m's copy with New Computer Modern Math's Book face
  embedded under its installed name; under the task's stop rule Word was
  not opened again, so neither the copy with the font installed nowhere
  nor the Cambria Math copy was read. writer embeds no math font.

Flags (over 0.3 pt in y, 0.5 in x, against Word's prediction): every
callout bar end (top −9.29 to −13.29, bottom +25.75 to +25.95 against
C21; the spacing rule above predicts them); LP1's fill left (+14.00
against a prediction at the bar; +0.10 against HTML); case-i's IH1 → II1,
67.40 (67.10), +0.30 at the grid's edge (IH1's baseline −0.29, II1's
+0.01: two rounded lines). Against HTML and the PDF, beyond the bars'
ends: the box's right edge +0.45, the quote's bar +0.45 / +0.35 and the
callout's +0.48 / +0.33, all under 0.5.

Acted on, the same day (design.md §0.4 and exceptions 6, 7, 23;
docx-output.md §4.6, §4.7): writer now gives the spaces around a
callout to its neighbours (`callout_gap`, `last_in_flow` in
`src/docx/body.rs`). The paragraph before a callout holds `Callout`'s
space before as its space after where its own is smaller (NA1, ND1, RA1,
RF1's heading, RM1's code, RR1: `w:after` 330), and the callout's last
paragraph keeps the bottom padding alone (`w:after` 187; 374 under a
nested callout; also at the end of the body or a footnote), the next
paragraph's `w:before` holding the gap (517, 704 after a nested one). Every harness row is unchanged (Word keeps the
larger space). The rule above then puts every end in the table at
HTML's, but RB1's bottom, which stays at 179.58: RB1's last paragraph
keeps its 517 before RD1, a callout, so the two bars still meet. Not
read yet: case-n and case-n2 again, to confirm the ends; and case-m
twice for C19, once with New Computer Modern Math installed nowhere and
not embedded (what Word substitutes), once with t113/mathfont.py's
Cambria Math copy (the display, numbered and inline equations' line
heights and gaps). Until then `m:mathFont` follows `fonts.math`, with
Cambria Math as C19's fallback.

### Second reading

Taken on 2026-11-27, after the spaces moved, in the same Word (16.115.2),
macOS (26.7, 25G229), display (1×), zoom (500 %, 0.2 pt per pixel) and
dark page, from the same release binary (writer 0.3.1,
v0.3.1-44-ge22e52fc-dirty). Inputs: case-n and case-n2 (both pages) for
the callouts; case-m and docs/dev/word-record/t113/t113-math.md (an
inline fraction and a display sum with limits over a fraction, built
with case-m.toml) for C19, each read twice: (a) as writer writes it,
`m:mathFont` NewComputerModernMath, a font neither installed here nor
embedded; (b) t113/mathfont.py's copy naming Cambria Math in
`m:mathFont` and in every math run's `w:rFonts`. Libertinus Serif and
DejaVu Sans Mono were embedded as before; no math font was. HTML's and
the PDF's bars, baselines and equation ink come from scripts/xfmt/run.py's
outputs (t113/ends.py: the PDF at 720 dpi; HTML in run.py's layout over
the DevTools protocol); t113/read2.py sets them beside Word's in
t113/readings-round2.json. The word-record README ("Second reading")
gives the commands.

- **Callout bars** (C21, exception 23). Each end against its own line's
  baseline (the bar's top less the title's baseline, its bottom less the
  last line's), Word / PDF / HTML after c. HTML's bar spans the CSS line
  boxes, whose baseline Chrome hangs 12.00 pt below the box's top where
  Word and the PDF hang it 9.83 (R13 §3.2), so HTML's own ends read
  2.17 higher at both ends (−21.34 and +14.94); its length is the PDF's
  within 0.06.

  | Callout | Top | Bottom | Word − PDF |
  |---|---|---|---|
  | NB1 (note) | −19.12 / −19.17 / −19.17 | 17.12 / 17.16 / 17.11 | +0.05, −0.04 |
  | NE1 (warning) | −19.13 / −19.18 / −19.17 | 17.13 / 17.15 / 17.11 | +0.05, −0.02 |
  | Tip (after a rule) | −19.13 / −19.18 / −19.17 | 16.93 / 17.16 / 17.11 | +0.05, −0.23 |
  | RB1 (before a tip) | −19.12 / −19.17 / −19.17 | 33.58 / 17.15 / 17.11 | +0.05, +16.43 |
  | RD1 (after a note) | −19.18 / −19.17 / −19.17 | 16.93 / 17.15 / 17.11 | −0.01, −0.22 |
  | RG1 (after a heading) | −19.12 / −19.18 / −19.17 | 17.12 / 17.14 / 17.11 | +0.06, −0.02 |
  | RK1 (after a caption) | −19.12 / −19.20 / −19.17 | 16.92 / 17.14 / 17.11 | +0.08, −0.22 |
  | RN1 (after code) | −19.13 / −19.19 / −19.17 | 17.13 / 17.13 / 17.11 | +0.06, 0.00 |
  | RS1 (outer, p. 2) | −19.12 / −19.17 / −19.17 | 24.12 / 91.95 / 91.88 (below RT1) | +0.05, −67.83 |
  | RU1 (nested in RS1's) | −19.13 / −19.18 / −19.17 | 26.33 / 17.16 / 17.11 | +0.05, +9.17 |
  | RX1 (outer, p. 2) | −19.12 / −19.17 / −19.17 | 24.32 / 91.95 / 91.88 (below RY1) | +0.05, −67.63 |
  | RZ1 (nested in RX1's) | −19.13 / −19.18 / −19.17 | 26.33 / 17.16 / 17.11 | +0.05, +9.17 |

  Every top within −0.01..+0.08 of the PDF and −0.01..+0.05 of HTML
  after c; every bottom beside a paragraph, heading, caption, code or
  rule within −0.23..0.00 of the PDF and −0.19..+0.02 of HTML after c.
  Word's own rule (read.py's `*_space`) predicts all 24 ends within
  −0.20..+0.06. The bar at 0.47–0.48..3.07–3.08 (0.25..3.00; HTML
  0..2.75), a nested one's at 15.87..18.47 (15.65..18.40; HTML
  15.40..18.15); text at 15.40, titles 15.21–15.33. Rows: every callout
  gap within −0.21..+0.14 of the model, as in the first reading
  (RN1 → RP1 and RX1 → RY1 21.80, 22.01).
- **The math font** (C19). In both copies Word sets every math character
  in Cambria Math: the object model's font for each (wordx.py
  `--charfonts`), and the Home tab's font box ("Cambria M…", 11) beside
  the Equation tab with the cursor in MB1 (sel.png). Word shows no
  substitution notice for (a), and the font box does not name
  NewComputerModernMath. The captures of (a) and (b) are identical pixel
  for pixel in the document view (all four of case-m and of t113-math),
  and so are Word's line tops: with the named font missing, Word's
  equations are exactly Cambria Math's.
- **Equations** (the same in (a) and (b)). Baselines, an equation's from
  its first capital's left stem (upright M, P); Word / PDF / HTML and
  Word less each:

  | Gap | Word | PDF | HTML | − PDF | − HTML |
  |---|---|---|---|---|---|
  | MA1 → MB1 (display) | 38.60 | 31.78 | 29.60 | +6.82 | +9.00 |
  | MB1 → MC1 | 25.00 | 26.33 | 28.50 | −1.33 | −3.50 |
  | MA1 → MC1, across | 63.60 | 58.11 | 58.10 | +5.49 | +5.50 |
  | MC1 → MD1 (numbered) | 37.20 | 34.10 | 34.65 | +3.10 | +2.55 |
  | MD1 → ME1 | 31.60 | 34.10 | 33.55 | −2.50 | −1.95 |
  | MC1 → ME1, across | 68.80 | 68.20 | 68.20 | +0.60 | +0.60 |
  | ME1 → MG1 (ME1 holds 𝑥) | 30.40 | 30.25 | 30.25 | +0.15 | +0.15 |
  | PA1 → PB1 (PB1 holds a/b) | 32.60 | 30.25 | 30.25 | +2.35 | +2.35 |
  | PB1 → PC1 | 33.20 | 30.25 | 30.25 | +2.95 | +2.95 |
  | PC1 → PD1 (display sum) | 50.20 | 40.39 | 38.13 | +9.81 | +12.07 |
  | PD1 → PE1 | 36.60 | 38.31 | 40.39 | −1.71 | −3.79 |
  | PC1 → PE1, across | 86.80 | 78.70 | 78.52 | +8.10 | +8.28 |

  Ink (rows inked at half the band's peak): MB1 and MD1 7.56 tall, all
  above the baseline (the PDF 7.52; HTML's `math` box, which holds the
  ink, 7.50); PD1 34.56, 20.51 above the baseline and 14.05 below (the
  PDF 28.08, HTML 27.93): Cambria Math's sum and limits stand further
  out than New Computer Modern's. From the text lines' boxes (Word's and
  the PDF's 9.83 above a baseline and 7.77 below, HTML's 12.00 and
  5.60) to the ink: Word 23.27 above MB1 and 15.17 below it, 21.91
  above PD1 and 12.71 below; the PDF and HTML 16.48–16.53 on each side
  of both, `Equation`'s 1.5em. Around the numbered equation (a table row
  in Word): Word 21.87 and 21.77, HTML 21.54 and 21.55, the PDF 18.80
  and 24.28. Word's OMML line, read where the row bounds it (the row
  starts at MC1's box plus its 12.65 after, the cell's line 3.85 below
  that; the row ends at ME1's box less its 16.5 before): 18.2–18.3 pt
  for single-spaced 11 pt capitals, the baseline 12.9–13.05 below its
  top; Word reports an equation paragraph's top about 2.5 inside it.
  Were MB1's line the same, Word would leave 17.8 above it and 9.9
  below where the paragraphs ask 16.5 and 16.5. The inline fraction
  makes PB1's `auto`-spaced line 22.75 tall (Word's tops; a plain line
  17.6–17.75), its baseline 11.85 below its top (plain 9.55–9.95),
  where Typst and CSS keep the 30.25 pitch; the inline 𝑥 leaves ME1's
  line alone. MB1 is centred: ink 199.13..253.72, its middle 226.75
  with the captures' x offset (−0.32) taken out, the text width's
  226.78.

Flags (over 0.3 pt in y, 0.5 in x): against Word's rule, none. Against
HTML and the PDF: RB1's bottom (+16.43; it meets RD1's top, 179.58 and
179.62, exception 23); both nested pairs: Word draws one left border per
paragraph, so the outer note's bar covers its own paragraphs only and
stops where the inner tip's starts (170.12 and 170.27; 353.92 and
354.07), 67.6–67.8 short of the PDF's and HTML's outer ends, and the
inner tip's bar, 15.40 in, runs through both bottom paddings to 0.17
above where the PDF's outer bar ends (+9.17 past the PDF's inner end).
In Word a nested callout's bar steps in, where HTML and the PDF draw a
bar beside a bar. Every gap at a display or numbered equation and at
the inline fraction's line (the table above): Word's own OMML layout,
the same under both names, with more room above a display equation's
ink and less below than 1.5em, a taller sum in Cambria Math, and an
`auto`-spaced line that grows round an inline fraction; the numbered
equation's total is within 0.6.

C19 from this reading: `m:mathFont` keeps `fonts.math`
(NewComputerModernMath at layer 0). With the font missing, Word draws
exactly what the Cambria Math copy draws and says nothing, so naming
the design's font costs nothing there and gives the font where it is
installed; the differences above are Word's and stay under Cambria
Math. Not read: a machine with New Computer Modern Math installed,
where Word would set the equations in it.

Acted on, the same day: C19 is settled as above, with no Cambria Math
exception (design.md §0.4 "Display math", exceptions 5 and 24;
docx-output.md §6.4), and exception 23 and docx-output.md §4.7 carry
the callout readings, the nested bars included. No code, snapshot or
harness row changed. Not tested: whether `m:mathPr`'s `m:dispDef` or an
explicit `m:preSp` and `m:postSp` would give Word `Equation`'s 1.5em
round a display equation (a t113-math-style copy read with wordx.py
first).

## T114 Word record

Taken on 2026-11-28 in Word for Mac 16.115.2 on macOS 26.7 (25G229), in
Print Layout with Word's dark page at 500 % on a 2× display (0.1 pt per
pixel; Word draws text and lines on whole screen points of 0.2 pt).
Inputs: tests/xfmt case-p, case-q (both pages), case-r and p10
(r12-vocab), and the task's probe, docs/dev/word-record/t114/
t114-probe.md (page 1: D30's split, a table that starts a list item, a
head-only table; page 2: a table first on the page after a forced break
and one that ends the body), all built by this branch's release binary
(writer 0.3.1, v0.3.1-45-g71ea3899-dirty) and opened as scratch copies
with Libertinus Serif and DejaVu Sans Mono embedded under families of
their own (p10: DejaVu Sans Mono only, its Source Sans 3 being
installed); no math font was embedded. docs/dev/word-record's README
("T114 Word record") gives the commands and tools; t114/readings.json
holds every reading next to its prediction: scripts/xfmt/word.py's
model for the rows and rules (y), the DOCX's `w:tblInd`, `w:tblW` and
cell margins for x, and HTML's table edges and the PDF's rule ends and
text starts (t114/ends.py, from run.py's outputs) for the rules' ends
and the automatic columns.

- C: baselines and text starts from the left stem of each line's first
  flat-footed capital; a rule's top and bottom from a 5 px column
  150 pt into the table at half its peak (Word's dark page draws the
  rules light), its ends in captures scrolled fully left and fully
  right. x is set so that the first body paragraph's text is at its
  DOCX x (a correction of −0.17 to −0.25 pt). The first baseline reads
  0.18 pt above the model (80.50 against 80.68); gaps, baseline to
  baseline, do not carry it.
- **Synthetic bold.** Word draws the embedded family's bold (the Table
  style's `firstRow`, a DataFrame's `th`) synthesised from the embedded
  Regular, with the embedded Bold unused: Regular's glyphs, each widened
  about 0.1 pt on both sides, with about 0.2 pt more advance (QC1 EFH's
  ink 43.0 pt wide; Regular's 41.57, Bold's 45.25). A head cell whose
  first character is not the read capital is therefore read from its
  first glyph's ink, not its stem (the stems read 0.39–0.96 pt left).
  p10's Source Sans 3 is installed and Word sets its real bold.

Readings, in pt from the left margin and the page's top, the prediction
in brackets (Word's model; HTML's and the PDF's where named); a
difference is reading minus prediction. HTML and the PDF give every gap
below within 0.07 of the model, but C40's.

- **Rows** (C31, C36, C38), body tables:

  | Gap | Word | Model | − model |
  |---|---|---|---|
  | paragraph → head row (PA1 → PB1, TA1 → TB1) | 41.40 | 41.11 | +0.29 |
  | paragraph → head row (PE1 → PF1, PT1 → PU1, TL1 → TM1, TR1 → TS1) | 41.20 | 41.11 | +0.09 |
  | head row → row (18 tables) | 29.40 | 29.36 | +0.04 |
  | row → row (PC → PD, TC → TD) | 28.40 | 28.61 | −0.21 |
  | last row → paragraph (PD1 → PE1) | 41.20 | 41.11 | +0.09 |
  | last row → paragraph (PN1 → PP1, TD1 → TE1, TQ1 → TR1) | 41.00 | 41.11 | −0.11 |
  | head-only table → paragraph (TM1 → TN1) | 41.00 | 41.11 | −0.11 |
  | table → table through the separator (PG1 → PH1) | 48.00 | 48.11 | −0.11 |
  | table → heading (PK1 → PL1) | 61.00 | 61.08 | −0.08 |
  | heading → table (PL1 → PM1) | 39.00 | 39.02 | −0.02 |
  | paragraph → caption (PP1 → PQ1) | 36.00 | 35.96 | +0.04 |
  | caption → first row (PQ1 → PR1) | 30.00 | 29.85 | +0.15 |
  | captioned last row → paragraph (PS1 → PT1) | 43.60 | 43.86 | −0.26 |

  In containers and notebook cells (into the table, within it, out of
  it; Word with the model in brackets):

  | Table | Into | Within | Out of |
  |---|---|---|---|
  | list item (QB1 → QC1 … QE1) | 41.20 (41.11) | 29.40 (29.36) | 41.00 (41.11) |
  | quote (QF1 → QG1 … QK1) | 37.40 (37.26) | 29.40 (29.36) | 37.00 (37.26) |
  | ending a callout (QL1 → QM1 … QP1) | 41.40 (41.11) | 29.40 (29.36) | 50.20 (50.46) |
  | design div (QP1 → QS1 … QU1) | 41.40 (41.11) | 29.40 (29.36) | 40.80 (41.11) |
  | between callouts, p. 2 (QW1 → QX1 … title) | 50.60 (50.46) | 29.40 (29.36) | 50.20 (50.46) |
  | output table (RA1 → RB1 … RF1) | 37.60 (37.26) | 28.60, 17.60, 28.60 (28.61, 17.61, 28.61) | 37.00 (37.26) |
  | DataFrame (RF1 → RG2 … RM1) | 37.40 (37.26) | 29.40, 28.40 (29.36, 28.61) | 37.20 (37.26) |
  | Markdown output, first (RM1 → RN1 … RQ1) | 37.60 (37.26) | 29.40 (29.36) | 41.00 (41.11) |
  | Markdown output, second (RQ1 → RS1 … RL1) | 41.20 (41.11) | 29.40 (29.36) | 36.80 (37.26) |
  | p10 (HG1 → HH1 … HP1) | 34.60 (34.52) | 19.60, 38.00 (19.74, 37.99) | 35.40 (35.35) |
  | p10 captioned (caption → HS1 … HU1) | 23.22 (23.08) | 19.60 (19.74) | 38.00 (38.10) |

  RC2 → RD1 is a line break in a cell. Around the callouts: the title
  43.60 below the paragraph before (43.46), the body 21.80 and 22.00
  below the title (22.01), QZ1 → QZ2 43.60 (43.46); p10's HP1 to its
  caption 31.78 (31.84).

  Into a table (20 gaps): −0.02..+0.34, mean +0.17; out of one (19):
  −0.46..+0.09, mean −0.16; within one (28): −0.21..+0.04. Across a
  table, from the paragraph before to the one after: −0.09..+0.21, but
  case-r's RM1 → RQ1 (+0.27) and RQ1 → RL1 (−0.33), which together
  read −0.06. A row's baselines read +0.09 against the model on
  average, a body line's −0.10 (case-p, case-q, case-r, the probe):
  Word puts a row's text about 0.2 pt lower against the body than the
  model, on its 0.2 pt grid, while the tables' heights hold.
- **Rules** (C35, C36): 64 in 22 tables. Tops within −0.17..+0.13 of
  the model, middles −0.22..+0.05 (mean −0.08). Thickness: the 1.5 pt
  outer rules read 1.4 (40 rules) or 1.2 (four bottom rules: case-q's
  div table, case-r's last table and both of p10's, each with its top
  +0.12..+0.13 and its bottom −0.17..−0.18), the 0.75 pt header rules
  0.6 (all 20): Word draws them on its 0.2 pt grid; the DOCX writes
  `w:sz` 12 and 6, and the PDF's same rules read 1.52–1.54 and
  0.77–0.78. Ends: the left at `w:tblInd` within −0.03..+0.10 (at the
  margin 0.02–0.10; in an item 30.22–30.27 (30.25), in a quote 15.27
  (15.25), in a callout 15.47 (15.40)); the right at 453.75 against
  `w:tblInd` + `w:tblW`'s 453.60 (+0.15) and HTML's 453.75 (0.00), in
  the callout 441.15 (440.95; HTML 441.11), in p10 482.10 (481.90).
  The PDF's rules overhang by half their thickness (exception 26):
  −0.77..454.31 for the outer rules, −0.39..453.93 for the header rule.
  The head-only table (probe TM, C36) has its top rule
  (443.50..444.90; 443.64..445.14) and the 1.5 pt bottom rule
  (473.70..475.10; 473.75..475.25) and no header rule, as the PDF has
  (1.52).
- **Cell text x** (C33, C39; the cell margin 7.15). Column 1: body rows
  7.19–7.25 (7.15; HTML and the PDF 7.15) in every table at the margin;
  head rows 6.97 from the stem where the cell starts with the read
  capital (case-p, case-r: the synthetic bold's 0.1 pt widening and its
  lsb), 7.07 in the probe, 7.11 and 7.14 from the ink (case-q's div and
  page-2 tables). In a list item 37.40–37.41 (37.40; HTML 37.39, the PDF
  37.40), its head row 37.31 (ink) and the probe's 37.27; in a quote
  22.41 (22.40), its head 22.31; in a callout 22.51–22.62 (22.55).
  Column 2 of the fixed-width tables in containers: item 248.87–249.01
  (249.05; HTML 249.14, the PDF 249.04), quote 241.51–241.61 (241.55;
  241.64, 241.54), callout 235.11–235.22 (235.30; 235.39, 235.29).
  Every cell with a prediction within −0.19..+0.10; a cell read in both
  the left and the right captures within 0.13 of itself.
- **Column split** (D30; Word's autofit at `w:tblW` 5000 pct, no
  `tblLayout`). Column 2's text start:

  | Table | Word | HTML | PDF |
  |---|---|---|---|
  | two short columns (case-p, case-q's div and p. 2, case-r's Markdown tables, probe TM, TP, TS) | 233.77–234.05 | 234.02 | 233.92 |
  | case-r's output table (RB…RE) | 232.80 | 232.79 | 232.68 |
  | case-r's DataFrame (RG…RK) | 234.77–235.00 | 235.77 | 235.66 |
  | p10 (both) | 247.99–248.00 | not compared | 248.10 |
  | probe TB–TD (a long text column, a short numeric one) | 394.59–394.73 | 394.62 | 394.45 |

  The probe's split follows the columns' widest unbroken lines with
  their margins (302.94 and 51.79 pt), which put column 2's text at
  394.53; an even split would put it at 233.95. Word's own split agrees
  with HTML's and the PDF's within 0.28 wherever no cell wraps and the
  fonts are the same (the DataFrame below). The harness lays HTML out
  at 453.75 pt, so p10's (481.9 pt text) is not compared.
- **Markers** (C40). The bullets of QB1 and QE1 at 18.83..21.38
  (18.82..21.33), their baselines −0.05 and −0.03; the probe's TF1 and
  TK1 18.79..21.34, −0.23 and −0.02. C40's empty marker paragraph: its
  bullet at 18.79..21.34 on a baseline at 281.29 (281.38), TG1's row
  37.41 below it (37.26), and TF1 → TG1 67.80 (67.52) where HTML and
  the PDF give 41.10, so Word's table and everything after it sit 26.44
  lower than the PDF's (TK1 389.10 against 362.65). The PDF's bullet
  stands 7.00 above the first row's baseline (x 18.14), printed HTML's
  5.25 below it.
- **Page top** (the probe's page 2, after `:::pagebreak`). TP1's row at
  87.70 (87.68 keeping the cells' space before, 82.18 dropping it):
  Word keeps a cell's space before at the top of a page.
- **A table that ends the body** (C38). The probe's separator paragraph
  after its last table at 243.30 (243.39), page 2 of 2; case-p's at
  763.45 (763.64), page 1 of 1: no blank page. case-q's last paragraph
  332.05 (332.06), case-r's 567.95 (568.12).
- **Callouts beside tables** (exception 23, case-q). The bar at
  0.47–0.50..3.07–3.10 (0.25..3.00; HTML 0..2.75). A table ending a
  callout (QL1, then QM–QN): the top at 380.94 (HTML 380.92, the
  spacing rule 380.92); the bar ends at 446.26, the end of QL1's whole
  space after (446.17), where the table's top rule starts (446.30): no
  bar beside the table, where the PDF's runs on to 24.16 below QN1's
  baseline, 70.59 beyond Word's. A callout before a table (QW1, p. 2):
  top 104.94 (104.92), bottom 179.69 (the rule 179.72), meeting the
  table's top rule (179.70), 16.44 longer than the PDF's (33.59 below
  QW1's baseline against 17.15). A callout after a table (QZ1): top
  240.71 (the rule 240.62), at the table's bottom rule (240.70), 16.40
  above HTML's and the PDF's (257.12); its bottom 315.46, the PDF's
  within 0.01 and HTML's 315.42.

Flags (over 0.3 pt in y, 0.5 in x, against Word's prediction; read.py):

- case-q QT1 → QU1, out of the div's table: 40.80 (41.11), −0.31.
- case-r RA1 → RB1 and RM1 → RN1, into output tables: 37.60 (37.26),
  +0.34; RT1 → RL1, out of one: 36.80 (37.26), −0.46. These and
  QT1 → QU1 are the ends of the into/out pattern above: each table's
  gaps sum to −0.09..+0.21 across it (−0.06 over RM1 → RL1), the PDF
  and HTML give the model's values within 0.02, and the difference is
  where Word's screen puts a row's text on its 0.2 pt grid against the
  body's (rows +0.09, body −0.10 on average). No model change.
- case-r's DataFrame column split (RG2, RH2, RK2): 234.77–235.00 against
  HTML's 235.77 and the PDF's 235.66 (−0.66..−1.00). Column 1's widest
  lines are its bold row headers (`th`), which Word measures in its
  synthetic bold, narrower than Libertinus Serif Bold: the split from
  the synthetic bold's advances puts column 2 at 234.93, from the real
  Bold's at 235.69. An artefact of the reading's embedded fonts, not of
  writer.
- case-r's last bottom rule 1.2 (1.5), −0.30: the screen grid (above);
  case-q's div table and p10's two read the same 1.2 at the threshold
  (unflagged); every other 1.5 pt rule reads 1.4.

Against HTML and the PDF, beyond Word's model: the probe's split
within 0.28 of both; the callout bars beside tables (above, exception
23); C40's marker paragraph (+26.70 against both, exception 28); the
PDF's rule ends beyond Word's (exception 26): the outer rules' by
0.75–0.81 on the left and 0.56 on the right, the header rule's by 0.41
and 0.18.

Out of T114's scope: Word moves p10's Figure 1 (HV1's 57.83 pt image
and its caption) to page 2, where the model keeps it on page 1 (its
caption's baseline at 806.25 against the 813.54 limit), so p10's last
paragraph, HR1, sits at 175.05 on page 2 against the model's 80.41.
Not a table. Checked from the DOCX afterwards (not read): p10's 9 pt
page-number footer stands 720 twips (36 pt) above the page's edge under
a 1 cm bottom margin, so its 12.18 pt line's top is at 793.72 pt, and
Word ends the body there, above the margin's 813.54, which word.py does
not model. The caption's line (8.41 pt above its baseline, 3.28 below)
no longer fits, and the picture paragraph, Captioned Figure with
`keepNext`, follows it; the picture's own line (57.83 pt, L = 1) is
modelled right: with the figure first on page 2 the model's lines after
it move 94.72 pt, Word's 94.64. T116 (one footer offset rule in the
three formats) owns the fix; xfmt-harness.md records the model limit.

Not read: cells that wrap (where D30's formats part), a `width =
"content"` table, a table that crosses a page and a quote's bar beside
a table. Nothing was acted on in this reading: no code, snapshot,
harness row or expected file changed.

Acted on (2026-11-28, T114's integration): design.md's §0.4 T114
paragraph, D30 and exceptions 7, 12, 23, 26 and 28 and docx-output.md
§4.12 carry the readings; R13's D30 and the T114 brief note them;
xfmt-harness.md notes the rows' screen offset and the footer above,
word.py's docstring the footer, and T116's brief the footer's offset.
No code, snapshot, harness row or expected file changed. The synthetic bold was checked in wordembed.py's copy without
Word: the renamed Libertinus Serif Bold has name IDs 1 "T113 Libertinus
Serif", 2 "Bold", 4 "T113 Libertinus Serif Bold" and 6
"T113LibertinusS-Bold" (no 16 or 17, as in the original), OS/2
`fsSelection` 0x00A0 (bold, typo metrics), `usWeightClass` 700 and
`head.macStyle` 1, the same family and bits as the original's, and the
font table lists it as `w:embedBold` in CT_Font's order after
`w:embedRegular`; the cause is not in the copy's names or style bits
and wants a Word reading (for example a copy that embeds the Bold as a
family's Regular).

## T115 Word record

Taken on 2026-11-28 in Word for Mac 16.115.2 on macOS 26.7 (25G229), in
Print Layout with Word's dark page at 500 % on a 2× display (0.1 pt per
pixel; Word draws text and lines on whole screen points of 0.2 pt).
Inputs: tests/xfmt case-t, case-t2, case-u and case-v; the task's
probes in docs/dev/word-record/t115: t115-foot.md (page 1: notes that
fill the foot; page 2: thirteen one-line notes numbered 10 to 22),
t115-split.md (a 28-line note that does not fit below its reference)
and t115-bib.md (an IEEE bibliography of 101 entries, read on its
fourth page, [78] to [101]); and two variants of case-t
(t115/variant.py: `w:noSpaceRaiseLower` in `w:compat`, and the marks
as `w:vertAlign` superscript in place of `w:position`). All were built
by this branch's release binary (writer 0.3.1,
v0.3.1-46-gca689fc1-dirty) and opened as scratch copies with
Libertinus Serif and DejaVu Sans Mono embedded under families of their
own; no math font was embedded. docs/dev/word-record's README ("T115
Word record") gives the commands and tools; t115/readings.json holds
every reading (1196) next to its prediction: scripts/xfmt/word.py's
model for y, the marks and the separator, D32's and the PDF's for the
note text's x, the PDF's for a list item's, and the model's, the PDF's
and HTML's for the bibliography (t115/model.py, from run.py's
outputs).

- C: baselines and starts from the left stem of a line's first
  flat-footed capital (T, N, M, U, V, S, the P of "Pub"; an initial A's
  foot or a B's foot where an entry has none); a mark's or a number's
  size and raise from its digits' ink against its line's baseline; the
  separator and the quote's bar from their bands of rows. x is not
  corrected: every document's text reads 0.17–0.27 pt left of the
  margin (T114 corrected the same offset), and the flags allow for it.
  Each capture is placed by its overlap with the one before; Word stops
  scrolling at the document's end (case-t's last capture moved 274 px
  of 960, t115-split's last two 162 and 0 px).
- **Synthetic italic.** Word draws the embedded family's italic (the
  bibliography's titles) synthesised from the embedded Regular, as it
  draws the bold (T114): an italic run sets at Regular's advances. A P
  after an italic title reads −0.17..−0.26 against its place at
  Regular's advances (about 1.8 pt off its place at the Italic's),
  so places along a line are taken at Regular's advances. An artefact
  of the reading's embedded fonts, not of writer.
- Ink carries no bloat: a T's stem reads 7.16 pt tall (the font's
  7.183), an N's 6.51 (6.47).

Readings, in pt from the left margin and the page's top, the prediction
in brackets (Word's model; the PDF's and HTML's where named); a
difference is reading minus prediction. The PDF and HTML give the
model's gaps within 0.05 (the T115 brief's status note).

- **Body and marks** (C44, C45). Word grows every line that holds a
  mark:

  | Reading | Word | Model | − model |
  |---|---|---|---|
  | pitch into a line without a mark (29) | 30.20–30.40 | 30.26 | −0.06..+0.14 |
  | pitch into a line holding a mark (20) | 32.00–32.20 | 30.26 | +1.74..+1.94 |
  | line break into a line holding a mark (FE1 → FE2, FL1 → FL2) | 19.40 | 17.61 | +1.79 |
  | first baseline holding a mark (TA1, FA1) | 82.30 | 80.68 | +1.62 |
  | first baseline without one (UA1, VA1, SA1) | 80.50 | 80.68 | −0.18 |
  | mark size (30) | 8.67–8.70 | 8.50 (PDF 8.50) | +0.17..+0.20 |
  | mark raise (30) | 3.99–4.01 | 4.00 (PDF 3.85) | −0.01..+0.01 |
  | mark x after its text (30) | | the line's start plus its advances | −0.09..+0.16 |

  The growth is Word's: a line holding a raised run is as tall above
  its baseline as the run's raise plus its ascent (Libertinus Serif's
  0.894 em): 4.0 + 0.894 × 8.5 = 11.60 against the body's 9.83, so
  1.77 more (read 1.74–1.94 on the 0.2 pt grid). The variants:
  `w:noSpaceRaiseLower` changes nothing (case-t's readings repeat to the
  0.01 pt); `w:vertAlign` superscript at 13 pt grows the lines more
  (pitches 31.60–33.60, note pitches up to 26.20), with marks 8.06–8.10
  pt raised 4.60.
- **Notes** (D32, D33, C52):

  | Reading | Word | Prediction | − prediction |
  |---|---|---|---|
  | number x (28) | 9.82–9.83 | 10.00 | −0.17..−0.18 |
  | number size | 8.67–8.70 | 8.50 | +0.17..+0.20 |
  | number raise | 3.59–3.61 | 3.50 | +0.09..+0.11 |
  | text after one digit (1 to 9) | 13.82 | 14.45 (PDF 14.45) | −0.63 |
  | text after two digits (10 to 20, t115-foot) | 17.81 | 18.91 (PDF 18.40) | −1.09 (PDF −0.59) |
  | a later line's and a later paragraph's x | −0.17 | 0.00 | −0.17 |
  | a quote's lines in a note (NQ1, NQ2) | 15.03 | 15.25 | −0.23 |
  | list text in a note (case-t2, levels 1 and 2) | 30.03, 60.33 | PDF 30.25, 60.50 | −0.23, −0.18 |
  | pitch into a note's first line (23) | 23.60–23.80 | 21.51 | +2.09..+2.29 |
  | paragraph → paragraph, list or quote in a note, D33 (8) | 21.40–21.60 | 21.51 | −0.11..+0.09 |
  | pitch within a paragraph (30) | 16.00–16.20 | 16.01 | −0.01..+0.19 |
  | list item → item (case-t2) | 18.60, 18.80 | 18.76 | −0.16, +0.04 |
  | last note line on each page (6) | 763.90–764.10 | 763.98 | −0.08..+0.12 |
  | quote bar in a note: left edge, width (case-t) | 0.25, 1.40 | width 1.50 | width −0.10 |

  A note's first line grows as a mark's: its number raised 3.5 pt at
  8.5 pt reaches 3.5 + 7.60 = 11.10 above the baseline against the
  note text's 8.94 (2.16; read 2.09–2.29). Stacked up from the last
  line with the model's gaps, the notes' first lines therefore read
  above the model by the growth of the numbered lines below them
  (case-t's first, 1NA1, 588.70 against 597.42, −8.72). The number's
  text sits at the number's advance: 13.82 − 9.83 = 3.99 for one digit
  and 7.98 for two, the digits' 3.95 and 7.91 plus 0.04–0.08: Word
  applies none of the number run's `w:spacing` 10, neither after it
  (D32's 0.5 pt) nor after each digit (exception 35).
- **The separator** (C49, exception 32). Word draws its own default
  separator, not footnotes.xml's paragraph:

  | Reading | Word | Model | − model |
  |---|---|---|---|
  | length (every page, 7) | 144.00 | 149.70 (PDF 149.67) | −5.70 |
  | thickness | 0.40 | 0.50 (PDF 0.50) | −0.10 |
  | left end | −0.15 | 0.00 | −0.15 |
  | screen colour | (218, 220, 224), the text's | C8C9C3's (94, 95, 89), the quote bar's | |
  | centre → the first note line under it (case-t, case-t2, t115-foot pp. 1–2, t115-split p. 1) | 22.00 | 14.69 (PDF 14.44) | +7.31 |
  | centre → a continued note (t115-split p. 2, NC4) | 14.40 | 14.69 | −0.29 |
  | centre, case-t and case-t2 | 566.70, 573.30 | 582.73 (PDF 583.02) | −16.03, −9.43 |
  | body's last baseline → centre (t115-foot pp. 1, 2; t115-split p. 1) | 35.40, 47.00, 36.80 | | |

  144 pt (2 in), 0.4 pt and the text's colour are Word's built-in
  separator; the page with the continued note shows the same 144 pt
  line (Word's continuation separator, not a full-width one). The
  separator paragraphs in footnotes.xml (bottom border `w:sz` 4
  C8C9C3, `w:before` 196, `w:after` 110, `w:line` 14 exact, right
  indent 6078) are not used: settings.xml names no separator footnotes
  (no `w:footnotePr`, docx-output.md V19). 22.00 is the continued
  note's 14.40 plus the first note's 5.50 space before (Footnote
  Text's `w:before`, the gap, which Word keeps below its own
  separator) plus its numbered line's growth (2.09); case-t's centre
  stands 16.03 higher: those 7.31 and the notes' growth of 8.72.
- **The continued note** (t115-split). Word, as the PDF, keeps SM1
  and its reference on page 1 (384.90; PDF 383.20) and splits the
  note: NA1 … NC3, 21 lines, on page 1 (443.70–763.90), NC4 … ND1,
  7 lines, on page 2 (667.90–763.90) under the continuation separator,
  with no space before. The model moves SM1 to page 2 (its notes never
  split), so Word's page-2 lines read 30.44–30.48 above the model's
  (SN1 80.50 against 110.94). Each part's lines read within 0.16 of the model's
  gaps stacked on Word's page.
- **The full foot** (t115-foot). Word moves FR1, the last line the
  model keeps on page 1, to page 2, and GN1, GS1 and GZ1 to page 3
  (model: page 2); page 2's notes numbered 10 to 20 were read, page 3's
  foot (21, 22) is below the last capture. The line growth (body and
  notes) makes page 1's lines taller than the model's, so the probe's
  clearance test is confounded.
- **Bibliography** (C50, exception 29), case-u ([1] to [11]), case-v
  (apa) and t115-bib ([78] to [101]):

  | Reading | Word | Prediction | − prediction |
  |---|---|---|---|
  | entry baselines (39) | | model | −0.19..+0.01 |
  | step between one-line entries | 24.59–24.80 | 24.71 (PDF 24.67) | −0.12..+0.09 |
  | step after a two-line entry ([3], Vc, [100]) | 41.41–41.61 | 41.52 (PDF 41.48) | −0.11..+0.09 |
  | pitch within an entry ([3], Vc, [100]) | 16.80 | 16.81 (PDF 16.80) | −0.01 |
  | start x (the label's "[", apa's first capital) | −0.15..−0.17 | 0.00 | −0.15..−0.17 |
  | text x after [1] … [99] | 20.84 | 21.00 (PDF, HTML 21.00) | −0.16 |
  | text x after [100], [101] | 35.84 | 36.00 (PDF 22.12, HTML 22.11) | −0.16 |
  | a later line's x ([3], Vc, [100]) | 20.89 | 21.00 (PDF, HTML 21.00) | −0.11 |
  | the P of "Pub" against its place at Regular's advances | −0.17..−0.26 | 0.00 | −0.17..−0.26 |

  Exception 29 holds: [100]'s text moves to the 36 pt default tab stop
  and its later line stays at 21 pt. Against the PDF, t115-bib's
  baselines drift from −0.15 at [78] to +0.72 at [101]: the PDF's step
  is 24.67 against Word's and the model's 24.71.
- **Citations** (D34). case-u has 11 hyperlinks and case-v 4, as
  the DOCX writes them; each one's sub address is its `w:anchor`, Word
  has every bookmark, each starting at its entry's first character,
  and every field code is a `HYPERLINK \l` to its anchor. Each link's
  text is in the text colour (16-bit 8995, 9766, 11051: #23262B, every
  paragraph's first character's too) with no underline. Read through
  AppleScript; nothing was clicked.

Flags (over 0.3 pt in y, 0.5 in x, against Word's model unless named):

- The line growth beside marks: every body pitch into a line holding a
  mark +1.74..+1.94 (20), the line breaks +1.79, TA1 and FA1 +1.62;
  every pitch into a note's first line +2.09..+2.29 (23); case-t's notes
  stacked above the model by up to 8.72. Cause: Word grows a line to a
  raised run's raise plus its ascent; C44/C45's "raised without growing
  a line" does not hold in Word, and neither `w:noSpaceRaiseLower` nor
  `w:vertAlign` superscript keeps the pitch.
- The separator: 144.00 long (−5.70), the first note line 22.00 below
  it (+7.31), case-t's centre 566.70 (−16.03), case-t2's 573.30
  (−9.43). Cause: Word's built-in separator, footnotes.xml's being
  unused without settings.xml's `w:footnotePr`; the first note's space
  before kept under it; and the growth above. Its 0.40 thickness
  (−0.10) and colour come from the same cause (unflagged by size).
- The note text: −0.63 after one digit, −1.09 after two (PDF −0.59).
  Cause: Word applies no `w:spacing` on the note number's run (the
  text follows the digits' advance plus 0.04–0.08), against D32 and
  exception 35.
- t115-split's page-2 lines (−30.44..−30.48) and t115-foot's FR1, GN1,
  GS1 and GZ1 on later pages than the model's. Cause: the model never
  splits a note, where Word and the PDF do; on t115-foot, the growth.
- t115-bib's [100] and [101] text x 35.84 against the PDF's 22.12
  (+13.72): exception 29, as designed.
- Unflagged but systematic: x −0.17..−0.27 (Word's text against the
  margin, T114's offset); mark and number sizes +0.17..+0.20; the
  number's raise +0.09..+0.11; the PDF's mark raise 3.85 against Word's
  4.00 (+0.15).

Against HTML and the PDF, beyond Word's model: the note text's x
(above, PDF 14.45 and 18.40); the separator's length, place and colour;
the line growth (the PDF's and HTML's lines keep the model's pitch);
the bibliography's [100] (exception 29) and its PDF drift (above).

Not read: page 3 of t115-foot (notes 21 and 22: two-digit numbers on a
third page); the `w:footnotePr` variant (case-t-fnpr: opened, but the
capture failed with the display asleep and the screen locked, and was
not retried), so whether Word then draws footnotes.xml's separator is
open. Nothing was acted on in this reading: no code, snapshot, harness
row or expected file changed.

Acted on (2026-11-29), in scripts/xfmt and the docs; the DOCX is as
read:

- **The line growth.** scripts/xfmt/word.py grows a line that holds a
  run raised by `w:position` (a mark, a note's number, raised text)
  until the run's raise plus its ascent fits above the baseline, in
  the body, in table cells and in notes, and records the growth as
  `lift`, which run.py's HTML residual c leaves out (the PDF's and
  HTML's lines do not grow). design.md exception 36 states it and
  C44/C45's wording is corrected; the remedy (a lower raise in all
  three formats, an exact line, or the exception as it stands) is the
  owner's.
- **The split.** word.py splits the last note a line references when
  the whole note does not fit below it: the line stays with as many
  note lines as fit (one at least), the page takes no more body lines,
  and the rest opens the next page's notes under footnotes.xml's
  continuation separator with no space before.
- **The note text.** word.py places a note's text at its number's own
  advance (`text_x`, no character spacing), and run.py adds two x rows
  per note, `x: … (number)` and `x: … (text)`, Word's model against
  the PDF. design.md's D32 and exception 35 are corrected;
  src/docx/footnotes.rs keeps the number run's `w:spacing` (its comment
  corrected) until a form Word honours is read.
- t115/variant.py gains `raise`, `exact` and `numgap`, the variants of
  the growth's remedies and of the number gap, for the next reading.

Rechecked against this record (the model's baselines against each
"baseline" and "note baseline" reading, on the same page): case-t 15
within 0.19, case-t2 12 within 0.23, case-u 5 within 0.18, case-v 4
within 0.18, t115-foot 53 within 0.23 on Word's pages (FR1 on page 2;
GN1, GS1 and GZ1 on page 3). t115-split: the model splits the note
22/6 where Word splits it 21/7, Word's built-in separator standing a
line taller than footnotes.xml's (exception 32): page 1's note lines
read 15.85–16.04 below the model's and NC4 stands on page 2; its other
25 baselines read within 0.3. case-t's and case-t2's expected tables
now hold Word's faults: W+1.75 at the first line, W+1.77 into each line
with a mark, W+2.17 into each numbered note line, the rule W−11.09 and
W−4.61, the first note W−17.52 and W−5.73, and W−0.50 at each note's
text. Not acted on: the separator (footnotes.xml's stays in the DOCX
and in the model until the footnotepr variant is read, before
settings.xml gains `w:footnotePr` and V19 is relaxed); t115-foot is to
be read again once the growth's remedy is chosen.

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
