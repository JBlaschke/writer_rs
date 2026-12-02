# T118 — Language, hyphenation, widows and inline details

**Status: brief, not ready for hand-off.** T103's widow reading and probe p2 come first (see
"Before hand-off").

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
- `assets/docx/settings.xml` at main has no `w:autoHyphenation`; `src/docx/mod.rs:693` already
  lists it in the settings element order, and :581-598 list `w:widowControl`, `w:bidi`,
  `w:kern` and `w:rtl` in the property orders.
- `src/html/emit.rs:876` passes a `dir` attribute through.
- `theme.css:264`: `span.overline { text-decoration: overline; }`; print.css:7 sets
  `orphans: 3; widows: 3` for `p`.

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
