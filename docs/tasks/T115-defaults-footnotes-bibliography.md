# T115 — Footnotes and bibliography

**Status: done (branch `claude/m9-defaults`, 2026-11-28).** Built as the owner's D32–D35 and the
coordinator's C44–C57 set it out (design.md §0.4, T115's paragraph): `[design.footnotes]` and the
`Footnote Text`, `Footnote Reference` and `Bibliography` styles in all three formats, with the
indent keys `first_line` and `hanging` for every paragraph style; the PDF's notes from the design
(`note-layout`, `footnote-entry`) and its bibliography as writer's own content
(`writer-cite`, `writer-bib-entry`, `writer-bibliography`); Word's separator paragraph, note
number run and bibliography indent; HTML's `note_rules` and `bibliography_rules`; every cited
item a link to its entry in all three formats (D34), never inside or around another link;
`W-TYP-RAW-CITE` for raw Typst that cites without its own bibliography. Measured with
`scripts/xfmt/run.py` on case-t, case-t2, case-u and case-v, Word model / PDF / HTML after c /
print: note pitch 16.01 / 16.00 / 15.98 / 15.75, note → note and paragraph → paragraph within a
note 21.51 / 21.50 / 21.48 / 21.75, the separator 149.70 / 149.67 pt long with its rule 0.28 pt
apart (design.md exception 32), the bibliography's label column and hanging indent 21.00 pt in
all three (print 20.63), entry step 24.71 / 24.67 / 24.66 / 24.75 and pitch within an entry
16.81 / 16.80 / 16.79 / 16.50; every row within tolerance but HTML's endnote after a note that
ends in a quote (exception 1). Word itself is read by a later stage (D35). Word was read on
2026-11-28 (docx-validation.md, "T115 Word record"): the bibliography, the note pitches within a
paragraph, the last note line, the marks' raise and the citations' links agree with the model,
while Word grows each line holding a mark or a note number (+1.74..+1.94 body, +2.09..+2.29
notes), draws its own 144 pt separator in place of footnotes.xml's, applies no `w:spacing` after a
note's number (−0.63) and, as the PDF, splits a note the model kept whole. Acted on 2026-11-29
(docx-validation.md, "Acted on"): `scripts/xfmt/word.py` grows a line under a raised run, splits a
note that does not fit and places a note's text at its number's advance, `run.py` compares the
notes' number and text x and leaves the growth out of HTML's c, and the model's baselines read
within 0.23 pt of Word's on case-t, case-t2, case-u, case-v and t115-foot; design.md corrects C44,
C45 and D32's Word part, exceptions 1, 32 and 35, and adds exception 36 (Word's line growth); the
expected tables of case-t and case-t2 hold Word's faults (W+1.77 and W+2.17 into lines with marks
and numbers, the rule, the first note, W−0.50 at each note's text). Open: the growth's remedy (the
owner's), the separator (the `footnotepr` variant to be read) and a number gap Word honours
(`variant.py numgap`); the DOCX did not change.

**Follow-up (2026-11-29).** A second Word reading (docx-validation.md, "T115 follow-up Word record")
settled the three open points and was acted on in every format. D36: `Footnote Reference` is 0.65em
(7.0 pt) and `[design.footnotes] raise = "0.25em"`, of the text the mark sits in, rounded to 0.5 pt:
3.0 pt in the body (Word's `w:position` 6), 2.5 pt on a note's number and in a caption (`w:position`
5), the PDF's `super(.., baseline:)` and HTML's `vertical-align` (0.2727rem in body text, with a
rule for each place whose size gives another raise: 0.4545rem in Heading 1, 0.2273rem in a caption).
settings.xml names the separators (`w:footnotePr`, before `w:compat`; V19 allows exactly that form)
and both separator paragraphs have `w:after` 0; a note's number run loses its `w:spacing` and a
U+200A run follows it with 0.05 em less the hair space's advance (5 twips at 10 pt in Libertinus
Serif; `metrics.toml` gains `hair_space`). `word.py` adds the separator's space after to the first
note's space before, draws footnote −1 above a continued note and puts the gap in `text_x` (`lift`
stays, 0 at D36's values). Every row of case-t and case-t2 is within 0.3 pt (body 30.26 / 30.25,
note → note 21.51 / 21.50, within a note 16.01 / 16.00, number x 10.00 / 10.00, text x 13.77 /
13.75, the rule 582.73 / 583.02 and 149.70 / 149.67 long); both tables are recorded again and the
harness is back to its 12 earlier checks outside tolerance. design.md resolves exceptions 35 and 36
(by D36, at layer 0's sizes) and keeps in exception 32 what Word still does beyond the model, the
rule 151.00 pt long and the 21/7 split (22/6 in the model and the PDF), and a continued note 9.20 pt
below the rule in Word (the model 9.19, the PDF 14.44). A last reading of writer's own build,
unpatched (the record's "Confirmed" part: case-t, case-t2, case-u, t115-split and t115-foot, page 3
included), confirmed the follow-up: no line grows (body 30.20–30.40, notes 21.40–21.60 and 16.00),
the rule is on every page (14.80 pt above a new note, 9.20 above a continued one), the gap reads
0.44–0.46 pt after one digit and 0.38 after two, and the bibliography and its links read as in T115.
Acted on in the docs alone: exception 32 adds t115-foot's FR1, which Word moves to page 2 with 1.4
pt to spare in the model (a second case of the early page end, likely the reference paragraph's
space after kept above the notes; not proved), and the rule's offset measured with thirteen note
lines (the model 0.32 pt above the PDF's, Word 0.42); T118's brief takes the marks' x after a kerned
pair (FA1 +0.57 pt, Word without `w:kern`). `docs/dev/word-record/t115/variant.py` gains `after`,
the probe of the early page end; it and the rule's length (`sepright`) are still to be read.

| | |
|---|---|
| Milestone | M9 |
| Size | L |
| Depends on | T103, T114 |
| Parallel-safe with | nothing: the only task of wave 35 |
| Files you own | `src/design/defaults/footnotes.toml` and the `Footnote Text` and `Bibliography` styles of `src/design/defaults/styles.toml`, with their bits in `APPLIED`; `assets/themes/default/styles/theme.css:145-158`; `lib.typ`'s `footnote.entry` rules; `assets/typst/writer-doc/design.typ` (`spacing-model`'s note size: the literal 0.85 becomes the design's footnote size); `src/typst/emit.rs` (`bibliography` and `citation`, whose `#cite(<key>)` needs a target once the bibliography is content); `src/cite/render.rs` only if the IR needs a label; `assets/docx/styles.xml` (`Bibliography`, `Footnote Text`, `Footnote Block Text`, `Footnote Reference`); `src/docx/mod.rs` (the `footnotes.xml` separator); the snapshots that change. Added by C53: `scripts/xfmt/` (Word's notes and the bibliography's x) |
| Files changed | `src/design/defaults/{footnotes.toml,styles.toml,mod.rs}`, `src/design/{mod,resolve}.rs`, `assets/typst/writer-doc/{writer-defaults.json,design.typ,lib.typ,oracle.typ}`; `src/typst/emit.rs`, `src/typst/frontend/{calls,literals,metadata}.rs`, `src/check/targets.rs`; `src/cite/render.rs`; `assets/docx/styles.xml`, `src/docx/{mod,body,design,footnotes,inline,toc,validate}.rs`; `assets/themes/default/styles/theme.css`, `src/html/{design,emit}.rs`; `scripts/xfmt/{run,word,baselines,metrics,strokes}.py`, `scripts/xfmt/{lines.js,test_word.py}`; `docs/dev/word-record/t115/` (the Word record's probes and tools, `variant.py`'s modes); `tests/{typst,docx,html}_notes.rs` (new) and the tests and snapshots the change moved; `tests/xfmt/case-{t,t2,u,v}.*` and their expected tables |

## Goal
Footnotes and the bibliography look alike in all three formats: note size, line pitch, gap and
separator follow R13 §3.4 M12 (HTML's endnotes stay exception 1), and the bibliography's label
column and hanging indent come from the built-in `Bibliography` style. In the PDF the
bibliography is writer's own formatted list, as in HTML and Word, in place of Typst's
`#bibliography(..)`.

## Read first
- `docs/spec/design.md` §0.4 (exception 1)
- `docs/spec/typst-dialect.md` §10 (exports and eject)
- `docs/research/R13-single-source-defaults.md` §2.7 (inventory), §3.4 M12, §4.3 (rows
  Footnotes, Bibliography)

## API to implement
Set at hand-off: the `[design.footnotes]` keys of R13 §4.2.

## Steps
1. Add the defaults and switch their bits on.
2. Typst: the `footnote.entry` size (with the line-box edges) and separator, and the design's
   gap and clearance in place of R12's `note-gap` (design.typ `spacing-model`, whose 0.85 note
   size becomes the design's); R12's `set par(leading: 0pt)` stays; the bibliography as content
   with its links.
3. Word: the separator paragraph's border in `footnotes.xml`; the styles' values.
4. Remove the duplicated values from `theme.css`.
5. Accept the snapshots after reading them.

## Acceptance criteria
1. Note size, pitch and gap: Word (u) ↔ PDF within 0.3 pt (T102's harness).
2. The bibliography's label column and hanging indent are equal in all three.
3. Citation links still reach their entries in the PDF.
4. `#cite(<key>)` and `writer export --to typst` still compile, or the prototype records the
   change in `docs/spec/typst-dialect.md` §10 at hand-off.
5. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- HTML's endnotes (exception 1); CSL styles other than the default.
- LaTeX, unless the coordinator adds it at hand-off (T120 maps only T108's domains).

## Hints (verified)
- Typst's footnote entry has a built-in show-set of `leading: 0.5em` and `size: 0.85em` that
  document-level set rules cannot reach (typst-library 0.15.1 `src/model/footnote.rs:324-331`).
  R12's 0.5.0 adds `show footnote.entry: set par(leading: 0pt)` and
  `set footnote.entry(gap: ..)` in `lib.typ`'s `paragraph-layout` (spacing-model).
- Typst's bibliography is a grid with a 0.65em column gutter (typst-layout 0.15.1
  `src/rules.rs:453`, layout :465-494).
- R12's `spacing-model` (design.typ, spacing-model) computes the note gap with Typst's 0.85
  note size: `0.85 * (height - cap)`, or `height - 0.85 * cap` for an exact pitch.
- `src/typst/emit.rs` at T114's commit (ca689fc1): `bibliography` (:1055-1080) writes
  `#bibliography(..)`; `citation` (:1458) writes `#cite(<key>)` (:1500), which needs it.
- `src/cite/render.rs` has no Typst output at ca689fc1: `render` (:35) returns the citations and
  the bibliography as IR (`CiteOutput`, :27-32).
- `src/docx/mod.rs:416` (ca689fc1) writes `footnotes.xml` with a bare separator and
  continuation separator.
- `styles.xml` at ca689fc1: `Bibliography` :14, `Footnote Text` :30, `Footnote Block Text` :31,
  `Footnote Reference` :52.
- `theme.css` at ca689fc1: footnotes :145-148, references and CSL entries :150-158.
- `design.typ` at ca689fc1: `spacing-model`'s 0.85 note size at :197; `lib.typ`'s
  `footnote.entry` rules at :1110-1111.

## From T111 (2026-11-26)
- The footnote separator lines keep each backend's own colour: Typst's default `footnote.entry` separator (black; 0.55 pt wide in T111's probe PDF), Word's separator footnotes (`auto`); HTML's endnotes open with an `<hr>`, whose rule is `--w-border`.

## From T112 (2026-11-26)
- Quotes in notes keep Word's `Footnote Block Text` (480 twips each side, no border), while the PDF's and HTML's quotes in notes take Block Text's muted colour and border box (D26) at the note's size. HTML's endnotes `<hr>` is the design's `Horizontal Rule` since T112 (0.75 pt in `colors.border`, 2em above and below).

## From T113 (2026-11-27)
- Code blocks, inline code, callouts and quotes in footnotes are not measured: T113 sizes `Source Code`, `Verbatim Char` and the code box in points from `text.size` (9.5 pt, 10 pt, 9.5 pt padding), not from `Footnote Text`, in all three formats.

## From T114 (2026-11-28)
- A footnote (or a table cell, through raw OpenXML) that ends in a table gets a separator paragraph after the table in Word: `w:before` 0 and an exact 14-twip line (0.7 pt, Word's least) with a 1 pt paragraph mark (`separator(0)` from `finish_block_sequence`, `src/docx/body.rs`; C38), so no space runs past the note's end. A table in a note takes `[design.table]`'s spaces (1.5em of `text.size`, not of `Footnote Text`), `Compact`'s 0.5em inset and the body's x inset in all three; none of it was measured in a note. The PDF's and HTML's tables in notes are the design's `writer-table` and `table_rules` like any other.

## Before hand-off
- The coordinator prototypes the PDF bibliography as content, with links, checks `#cite` and the
  Typst export, and measures the footnote pitch.
- T103's footnote readings in.
