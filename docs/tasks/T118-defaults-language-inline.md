# T118 — Language, hyphenation, widows and inline details

**Status: done (branch `claude/m9-defaults`, 2026-12-03).** Built as D54–D63 (the owner chose
D54, D57 with D58, D60 and D63; D55, D56, D59, D61 and D62 were taken as recommended, and the
owner may veto them) and the coordinator's C82–C92 (design.md §0.4, T118's paragraph; R13 §2.9
rows 811–820): `APPLIED` gains `TYPOGRAPHY`, the last group, so it equals `Domains::ALL`, and
layer 0's `[design.text]` `hyphenate = false`, `widows = 2`, `orphans = 2`, `kerning = true`,
`ligatures = true`, `script_size = "0.65em"`, `superscript_raise = "0.25em"` and
`subscript_lower = "0.15em"` are written explicitly in Word, the PDF and HTML. Scripts take D36's
route (D54): 7.0 pt, +3.0 / −1.5 in the body, each rounded half up to 0.5 pt (`Raise::at`),
through `show super` and `show sub` with `typographic: false` in the PDF, a length
`vertical-align` on a registered `--_script-base` in HTML (C87) and `w:sz` with `w:position` in
Word, never `w:vertAlign`. `colors.highlight` fills the highlight in all three, as run shading in
Word (D55); the PDF draws the overline at the ascender (D56); each author's affiliation, email
and id stand on lines of their own in the contact look, HTML stacks the authors, the PDF's title
block guards each field's type (C89) and LaTeX adds the email and id to `\author` (D57, D58,
C88). Widows and orphans are 1 or 2, anything else an error: Typst's `costs`, one `html{}` rule
(C84) and Word's one `w:widowControl` switch (exception 46); print.css's three lines are gone
(D59). Hyphenation is its own key, off at layer 0, and code is exempt in all three (Word's inline
code by `w:noProof`, exception 47); Word reads `w:autoHyphenation` from settings.xml, where a
reference document's own value wins and `writer check` reports it (C85), and hyphenates under a
region-qualified `w:lang` (`de-DE`) (D60). Kerning and ligatures are one switch each (Word's
`w:kern` and `w14:ligatures` in `rPrDefault`). Direction follows `lang` alone (D61, C82, C86):
`LangTag::is_rtl` with Typst's list, HTML's `dir="rtl"`, Word's `w:bidi`, `w:bidiVisual` and
run-level `w:rtl` (`src/docx/bidi.rs`), code and KaTeX isolated left to right in HTML (C83); a
style's sides are logical, page geometry and the furniture physical (D62). C91 keeps a kept block
with the next when its last heading sticks; C92 keeps emphasis inside italic text italic in the
PDF and retires exception 45. The harness reads kerning pairs and ligatures, and Word's `w:kern`,
`w14:ligatures` and small caps, with the cases t118/l1, l2, l3 and l3b (C90). Measured with
`scripts/xfmt/run.py` (64 tables, 1845 lines, 1638 rows, 24 outside tolerance: l2's nine Word
rows of exception 36 and the 15 recorded before T118; no earlier table moved), PDF / print:
p2-ar's text starts 0.00 / −0.36 pt from the right margin and its bullet 18.14 / 17.77; p2-de has
no hyphenated line end at layer 0, and 6 / 3 with `text.hyphenate`; l2's scripts are within 0.01
pt of the values above, at the plain pitch (30.25 / 30.00, where print gave 33.08); l3 and l3b
place PA3, PB5, PC1 and PD6 alike in every format. The Word reading (D63;
docs/dev/docx-validation.md, "T118 Word record") put the sides under `w:bidi` where the PDF has
them once run-level `w:rtl`, the bars at `w:pBdr`'s right and the furniture's swap went in; the
kerned marks read −0.17 and −0.23 pt against the PDF (+0.43 and +0.57 before), ligatures within
0.1 pt, hyphenation only under `de-DE` and in inline code until `w:noProof`, `w:widowControl` 0
as off, every raise as `w:position`, a lowered run growing its line (exception 36), the highlight
12.6 pt high, small caps synthetic and the author lines within 0.2 pt; it also answered D53. A
review then fixed: emphasis nested in emphasis from Markdown, which the PDF had set upright (the
emitter writes the inner one as `#emph[..]`, and strong in strong as `#strong[..]`); an aligned
Markdown column in a right-to-left Word document (the cell's `w:jc` swaps, so `:---` stays at the
physical left as in the PDF and HTML); the Typst dialect's `#align(left)` and `#align(right)` and a
table's `start` and `end` in a right-to-left source (Typst's own sides); `authors: none` or `auto`,
which only the PDF had rejected (no authors now, as in HTML); §5.2's token table, which the
typography paragraph had split; word.py's docstrings; a test that keeps design.typ's
`rtl-languages` equal to `Lang::dir`; and layer 0's widows read without a literal in Word. Left
open: exceptions 46–49; Word's side of the swapped column alignment (not read); design.md open
point 17 (the headings under `justify`, a PDF↔HTML question); the period before a note mark in
right-to-left text; a `w:cs` font for Arabic (exception 48); code inside a right-to-left quote;
ar's table column (−2.4 pt in Word); C38's separator; l1 in Word; and `text.measure` and
`text.screen_scale`, which stay T122's.

**Follow-up (2026-12-03).** Two of this task's premises were wrong and were fixed after it
(design.md §0.4, "Follow-up to T118 and T119"). Open point 17 is resolved by D64 (C103, C104,
C110): the PDF did justify a wrapped heading, to its widest line, so headings and the contents
are now never justified in any format and follow a container aligned left, centre or right. D65
refines D60: T118's `show link: set text(hyphenate: true)` is gone, since Typst 0.15.1's own
no-hyphenation default for links never applied, and links, references and contents entries
never hyphenate (`show link`, `show ref`, `show outline.entry` in the PDF, `a{hyphens:manual}` in
HTML, `w:noProof` on Hyperlink and other link runs and `w:suppressAutoHyphens` on the contents in
Word, not read in Word yet: exception 47). The harness adds t118/j1.

| | |
|---|---|
| Milestone | M9 |
| Size | M |
| Depends on | T103, T117 |
| Parallel-safe with | nothing: the only task of wave 38 |
| Files you own | the `hyphenate`, `widows`, `orphans`, `kerning` and `ligatures` keys (`src/design/`), their defaults in `src/design/defaults/text.toml` and their bits; direction from `lang` (`dir` in HTML, `text(dir:)` in Typst, `w:bidi` and `w:rtl` in Word); `assets/docx/settings.xml` (`autoHyphenation`); Word's `w:kern`, `w14:ligatures` and `w:widowControl`; the superscript and subscript model; highlight and overline; author email and id rendering; the snapshots that change |

## Goal
Language-driven and inline typography agree in all three formats: the text direction follows
`lang`, hyphenation is off by default and on with the key, widows and orphans, kerning and
ligatures have one setting each, and superscript, subscript, highlight and overline render at
the same sizes and in the same colours.

## Read first
- `docs/spec/design.md` §0.4
- `docs/research/R13-single-source-defaults.md` §2.9 (inventory), §4.2, §4.3 (row Inline)

## API to implement
Set at hand-off: `hyphenate`, `widows`, `orphans`, `kerning`, `ligatures` (R13 §4.2).

## Steps
1. Add the keys and defaults; switch their bits on.
2. Direction and hyphenation in the three formats; `autoHyphenation` in `settings.xml`.
3. Widows, orphans, kerning and ligatures in Word's styles.
4. Superscript, subscript, highlight, overline, and the author's email and id.
5. Accept the snapshots after reading them.

## Acceptance criteria
1. Probe p2's `ar` is right to left in all three.
2. German hyphenation is off by default in all three and on with the key (`hyphens: auto` in
   HTML).
3. Superscript and subscript sizes are equal in all three.
4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- Each engine's own bidi details (design.md §0.4, exception 14); overline in Word, which has
  no run property for it (exception 8).
- LaTeX, unless the coordinator adds it at hand-off (T120 maps only T108's domains and
  `lang`).

## Hints (verified)
Line numbers as of T117's commit (`62d7502d`); T118 has since moved or removed them.
- `assets/docx/settings.xml` has no `w:autoHyphenation`; `src/docx/mod.rs:716` already lists it
  in the settings element order, and :602-623 list `w:widowControl`, `w:bidi`, `w:kern` and
  `w:rtl` in the property orders. (T118 writes it from `src/docx/reference.rs`.)
- `src/html/emit.rs:924` passes a `dir` attribute through.
- `theme.css:135`: `span.overline { text-decoration: overline; }`; print.css:6 sets
  `orphans: 3; widows: 3` for `p` (T118 removed it).

## Wave 26's results (coordinator, 2026-11-22)

- T105 added the typography keys `text.hyphenate`, `widows`, `orphans`, `kerning` and
  `ligatures` to the schema and to layer 0 (`src/design/defaults/text.toml`), so step 1 only
  switches `TYPOGRAPHY` on.
- R13 gives no value for superscripts and subscripts; settle them with the owner before
  hand-off.

## From T115 (2026-11-28)
- The citation locale: writer renders citations and the bibliography with its own CSL engine for all three formats, and the PDF shows that text (`writer-cite`, `writer-bib-entry`, lib.typ). The PDF sets `[references] locale` on both through the package's `citation-locale` state; the bibliography's title is `reference-section-title`, else `Term::Bibliography` in the document's language (`lang`), in all three (`src/typst/emit.rs` `bibliography`, html-output.md §1.12, docx-output.md §4.14). Typst's own `#bibliography` and its `cite` text no longer reach a document's PDF; `.typ` inputs, fragments and `writer-doc.with(bibliography:)` keep them (design.md exception 31).
- Superscripts (revised by T115's follow-up, D36, 2026-11-29): the footnote marks and a note's own number are `Footnote Reference` (0.65em, 7 pt at layer 0; D36 revised C45's 0.75em). They rise by `[design.footnotes] raise` (0.25em of the text the mark sits in, rounded to 0.5 pt as Word's half-point `w:position` holds it, round half up: 3 pt in 11 pt body text, 2.5 pt in a 10 pt note or caption, 5 pt in a 20.5 pt Heading 1). The PDF does this with `super(typographic: false, size:, baseline: -raise)` at the surrounding text's size (`note-raise`, design.typ; lib.typ's note-layout), not the font's superscript offset. Word does it with `w:position` from `design::note_raise` (6 on Footnote Reference, 5 on a note's number, and the raise at the paragraph style's size on a mark in text of another size, written on the run by `mark_raise` in src/docx/footnotes.rs), not `w:vertAlign`. HTML does it with `.footnote-ref`'s `vertical-align` as a length at the size of the text around the mark (0.2727rem in body text; per-place rules for headings, the title, captions, quotes, table cells and notes, `mark_raise_rules` in src/html/design.rs) with `line-height: 0`. Word grows a line whenever raise + ascent × run size exceeds ascent × text size (ascent 0.894 for Libertinus Serif; design.md exception 36, which T115's 8.5 pt / 4.0 pt marks hit). D36's values stay inside that limit at layer 0's sizes (9.26 against 9.83 in the body, 8.76 against 8.94 in a note), though the 0.5 pt rounding takes a note's number past it at some other sizes (exception 36). T118's superscript and subscript sizes and raises should take the same route (an explicit size and baseline in the PDF, `w:position` in Word, a length `vertical-align` in HTML, with the Word limit checked) or say why not.
- Kerning (T115's follow-up, confirming Word reading, 2026-11-29; docs/dev/docx-validation.md, "T115 follow-up Word record"): Word does not kern, since writer writes no `w:kern` and `text.kerning` (layer 0's `true`) reaches the PDF alone. At the start of t115-foot's FA1 and case-t's TA1 the PDF kerns F–A and T–A, so the footnote mark after that line's text stands +0.57 pt (FA1) and +0.43 pt (TA1) further right in Word than in the PDF, against −0.29..−0.08 on the other 27 marks read (Word's systematic offset in x). `w:kern` in Word's styles from `text.kerning` (step 3) should bring these to the PDF's, and every other kerned pair with them. `scripts/xfmt/word.py` measures with unkerned advances (its model − PDF is +0.46 and +0.37 on those two lines), so its x model then needs the font's kerning pairs too, or Word's reading will move away from it.

## From T116 (2026-11-29)
- Header and footer lines are paragraphs in Word's header and footer parts with direct run properties (size, font, colour, C63, and a paragraph mark's `rPr`), and margin boxes or fixed boxes in printed HTML. `w:kern`, `w14:ligatures` and the direction reach them only through the `Header` and `Footer` styles (or the document defaults), so check a footer on p2's `ar` and a kerned pair in a footer line. What `align = "left"`, `"right"` and `right_lines` mean in a right-to-left document was not decided or measured in any format.
- `{date}` is filled as written in the front matter (D38, `src/design/document_keys.rs`): no locale formatting, in every format. The page number is Arabic digits in all three (`numbering: "1"` in the PDF, `PAGE` in Word, `counter(page)` in HTML); no format follows `lang` for it.
- The harness compares the furniture's baselines only (`scripts/xfmt/run.py`), not its x, so a kerning change in a footer line will not show there.

## From T117 (2026-12-02)
- `print.css` keeps `p { orphans: 3; widows: 3; }` (now line 6) as the default theme's literal:
  T117 replaced the print sheet's other keep rules (D45) and left this one for the `widows` and
  `orphans` keys. With it, printed HTML keeps three lines at a break where the PDF and Word's
  widow control keep two; `scripts/xfmt/word.py` takes Word's widow control as on unless
  `w:widowControl` turns it off. Word's code lines still keep lines 1 and n − 1 with the next
  (C26).
- `span.overline` (now `theme.css:135`) is the theme's last span rule: D50 removed `.small` and
  `.large`, so a `<span class="small">` in raw HTML is plain in every format.
- `writer-doc` sets `text(overhang: false)` (`lib.typ:1404`, C73): Typst no longer hangs a final
  stop or comma past the line's end, as HTML and Word do not. If `justify` or hyphenation changes
  the PDF's line ends, this stays off.

## Before hand-off
- T103's widow reading in.
- The coordinator names the files for direction, the inline model and the author's
  email and id: R13 names the keys and Word properties, not the files.
- The coordinator runs probe p2 (R13 §0.1: the draft critic's probes, `lang` de and ar).
