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
- [ ] Ordered lists restart correctly; task boxes and Symbol/Courier New/
      Wingdings bullets display correctly.
- [ ] Adjacent callout paragraphs form one box. Code token colours and line
      numbers are readable, including in the style showcase.
- [ ] Eject a reference, change Heading 1 colour and Callout Note fill in Word,
      rebuild with that reference, and confirm the changes carry through.
      Check retained header/footer content and page size too.
- [ ] The generated files also open in LibreOffice and Google Docs.

Do not automate Word through osascript: previous research found that path hangs.
Structural checks, text imports, thumbnail generation and independent reading
remain separate evidence from these manual rendering and interaction checks.
