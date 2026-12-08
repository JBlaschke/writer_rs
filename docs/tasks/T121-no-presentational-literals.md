# T121 — Guard test: no presentational literals

**Status: done (branch `claude/m9-defaults`, 2026-12-04).** Size S.
`tests/no_presentational_literals.rs` scans each backend's presentational code and assets (the
list at the end) for colour and length literals, with comments blanked, and compares them with
that backend's allowlist: a const table of (file, key, count) rows, each group under a comment
that says why its literals stay (an R12 constant; a design.md §0.4 exception by number, or its
"Colour literals that stay"; a fallback for a design built without layer 0; a unit conversion;
structure; a spec constant, naming the choice that fixed it, a reason the owner signed as D69
on 2026-12-06; or `open (point N)` for design.md's open points 19–25). A failure names the file, the lines
and the key with the row to add, or says that a count rose or fell, or that a row names a file
the test does not scan. It reads lengths with a CSS, Typst or TeX unit in any case and
percentages (not zero, an unsigned `100%`, or a unit of one beside `*` or `/`), bare decimals,
`#rgb` hex, colour functions with a literal first argument, CSS's 148 named colours and Typst's
`eastern`, TeX colour models, mixes and relative lengths; in Rust, floats that are no unit
factor (`UNIT_FACTORS`) or are the whole argument of `Pt(..)`, `Color([..])`, six-hex strings
and integer `const`s other than EMU factors. Word XML attributes are keyed by element
(`w:spacing w:after=120`), and Word's Rust also yields attribute pairs on one line, a `w:val`
whose element an earlier string opened, tags across `concat!` pieces and every integer from 10
up that is no unit factor. `currentColor`, `transparent` and Word's `auto` are keywords. Code
after a Rust file's first column-0 `#[cfg(test)]` is not read, and only test modules may follow
it. Eight tests: one per backend (HTML, the PDF, Word, LaTeX, the shared design),
`every_scanned_set_is_non_empty`, `the_matchers_catch_each_kind_of_literal` (ten cases over
every kind of text) and `code_after_the_tests_fails`. The allowlist's 298 rows hold R12's
constants (the 0.8/0.2 split: design.typ's `0.8pt` and `-0.2pt`, lib.typ's 0.8 and 0.2,
`src/html/design.rs`'s 0.8; `DEFAULT_SINGLE_LINE`, now `src/docx/lines.rs:32`; design.typ's
0.65, `0.65em`, `1.2em`, `0.5em`, `5pt` twice and 0.85) and the dark, ANSI and LaTeX
highlighting colours, so this test is the complete list; `tests/palette_literals.rs` stays and
checks the palette by meaning. One genuine violation was fixed (C116, the coordinator's, open to
the owner's veto): `picture_run` (`src/docx/images.rs`) scaled Word's equation picture by
Normal's size over 11 pt, though `render.rs` already sets a declared design's rendition at its
`text.size`, so a 12 pt design's equations came out 12/11 too large; it now scales by Normal's
size over the rendition's (math.md §5), the same at layer 0's 11 pt (no snapshot or harness
table moved), and the unit test `picture_run_scales_from_the_rendition_s_size` checks a 12 pt
design in a 12 pt Normal. Seven others would change a snapshot, `writer init`'s project, layer
0's output or the resolve order, so they stay allowlisted as open points 19–25. A literal added
to each kind of file (theme.css, the scaffold's custom.css, a template's `style`,
`src/html/design.rs`, lib.typ, numbering.typ, `src/typst/emit.rs`, styles.xml,
`src/docx/body.rs`, writer-template.tex, `src/latex/emit/block.rs`, `src/design/resolve.rs`) and
a second copy of an allowed one each failed with its file, line and key; every file was restored
byte for byte. Review fixes (2026-12-04): the integers in Word's Rust (the 1440 margins, paper
sizes in twips, the border range, weights, numbering ids), the cut at a column-0 `#[cfg(test)]`
only, all 148 named colours in any case, CSS rule bodies in Rust strings (`.dim{opacity:.7}`),
and regrouped reasons for callout.typ, natural_size.rs, images.rs and columns.rs
(`DEFAULT_GAP`'s 720 twips, a §7.5 spec constant). Gates: `cargo fmt --check` and clippy with
`-D warnings` clean; `cargo test --test no_presentational_literals`: 8 passed.

| | |
|---|---|
| Milestone | M9 |
| Size | S |
| Depends on | T119, T120 |
| Parallel-safe with | T122 (wave 40; no shared file) |
| Files you own | `tests/no_presentational_literals.rs` (new) |

## Goal
A test that keeps the single source single: it fails when a colour or length literal appears in
a backend's presentational code or assets outside the built-in defaults and an allowlist.

## Read first
- `docs/spec/design.md` §0.4 (the exceptions)
- `docs/research/R13-single-source-defaults.md` §5, §6.1, §6.2 (T121)

## API to implement
None: an integration test.

## Steps
1. List the files the test scans (the coordinator's list).
2. Match colour and length literals; compare with the allowlist.
3. Check that the test fails on an added literal, then remove it.

## Acceptance criteria
1. The test passes on main after T119 and T120.
2. It fails when a colour or length literal is added outside the defaults and the allowlist.
3. The allowlist includes R12's constants: the 0.8/0.2 exact-pitch split, the Calibri fallback
   for a family no table or file resolves, and the Typst measures that R12's `spacing-model` and
   `cell-inset` (design.typ) keep for an unset key: `0.65em`, `1.2em`, `0.5em`, `5pt`, and the
   0.85 note size if T115 keeps it as the unset fallback.
4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- Removing the literals it finds: those belong to the domain tasks, reopened by the coordinator.

## Hints (verified)
- The exact-pitch split is stated in design.md §0.3 and in `design.typ` (spacing-model): an
  exact pitch `h` puts `0.8 h` above the baseline and `0.2 h` below it.
- The Calibri fallback is `DEFAULT_SINGLE_LINE` (2500/2048 em) in `src/docx/lines.rs:22`.

## From T113 (2026-11-27)
- The allowlist needs T113's literals: `assets/typst/writer-doc/writer.tmTheme` (the syntax theme's colours), `callout.typ`'s `white` under a callout tint when `colors.background` is unset and its earlier box's `lighten(94%)` for a design without `[design.callout]`, the LaTeX template's callout `!5!white` and white title (C28), and `DIGIT_ADVANCE` (1233/2048 em, DejaVu Sans Mono's digit) in `src/docx/code.rs`; a non-default `[design.code] theme` reaches HTML and Word only (`code.theme_source` is not written, design.md exception 16).

## From T114 (2026-11-28)
- `theme.css` keeps no table literal: the rules, padding, alignment, weight, `tabular-nums` and the `tfoot` divider are gone (`table_rules`, `src/html/design.rs`); it keeps `th > :last-child, td > :last-child { margin-bottom: 0 }`, the `.align-*` classes and `.kind-table`, which are structure, not presentation. `styles.xml`'s `Table` style names no rule or colour (`tests/palette_literals.rs`), and `Normal Table` keeps Word's own 108-twip cell margins for an equation's frame and a `custom-style` table. For the allowlist: the separator paragraph's 14-twip exact line (`SEPARATOR_LINE`, Word's least, `src/docx/body.rs`), Word's border range `w:sz` 2 to 96 (`TableLook::of`), Normal Table's 216 twips of margins for a `custom-style` table's cell width (`src/docx/tables.rs`), and `table-spec`'s fallbacks for a design without `[design.table]`: Typst's `5pt` inset and `text.fill` for an unset rule colour (`design.typ`).

## From T115 (2026-11-28)
- `footnotes.xml` and `styles.xml` name no colour the palette holds (`tests/palette_literals.rs`): the separator's colour is `[design.footnotes] separator.color`, Footnote Reference has none (C44). For the allowlist: the separator paragraph's 14-twip exact line (`SEPARATOR_LINE`, reused by `footnotes::separator`) and its one-point mark (`w:sz` 2); the border range `w:sz` 2 to 96; `NUMBER_SPACE` (0.05 em after a note's number, Typst's, `src/docx/footnotes.rs`) and the run that carries it in Word (`footnotes::number_gap`: a U+200A hair space whose `w:spacing` is `NUMBER_SPACE` less `metrics.toml`'s `hair_space` for the note's family); the raise's 0.5 pt grid, which matches Word's half-point `w:position` (D36: `Raise::at` in `src/design/elements.rs` and `note-raise`'s `0.5pt` in design.typ). The raise itself is `[design.footnotes] raise` (layer 0, 0.25em), not a literal; `footnote-entry`'s fallbacks for a design without `[design.footnotes]` (Typst's `0.05em` stroke and `30%` length, design.typ) and `spacing-model`'s `0.85` without `Footnote Text`; HTML's `line-height:0` on the marks and back-links (the mark's `vertical-align` is now the design's raise, from `note_rules`; the browser's `super`, and Typst's superscript offset in `lib.typ`, remain only for a design without `[design.footnotes] raise`); `theme.css`'s `.footnote-back { white-space: nowrap }` and `.citation, .ref { font-variant-numeric: tabular-nums }`, kept as structure.

## From T116 (2026-11-29)
- Literals T116 leaves, for the allowlist or a key: `src/docx/reference.rs`'s `builtin_section` (`w:pgMar` 1440 twips, header and footer 720, `w:cols` 720) and `footer_xml` (a bare `PAGE` field) serve only a design built without layer 0 (`Design::default()`) or one with no footer slot; `lib.typ`'s `text(size: 0.75em)` in `furniture-slot` for a footer variant without a size (a template's own design), and the rule's `0.3em` gap (`furniture-rule`); `src/design/resolve.rs`'s slot defaults (a header at 1.0 and a footer at 0.75 of `text.size`; a header in `colors.text`, a footer in `colors.muted`, else `colors.text`) and `rule()`'s fallbacks (0.5 pt, `colors.accent`, else `colors.text`, else black `Color([0; 3])`).
- Word: `src/docx/furniture.rs`'s C62 rule space, round(0.3 · size − 1 − w/2) clamped to 0..31 (`w:space` holds whole points up to 31), the slot size fallback (1.0 or 0.75 of the body size), `w:b` from weight 600, and `solid_png`'s 1×1 8-bit RGB PNG with an sRGB chunk (C61; its colour is `colors.background`, and `Color([255; 3])`, white, draws none).
- HTML: `src/html/design.rs`'s `BOX_SLACK` (1 pt) and the rule padding's 0.3em, and `line_shift`'s fallback to Calibri's metrics. The 0.3em of a rule's gap is one value in all three (Typst's `0.3em`, HTML's padding, Word's `0.3 · size`); a design key would have to reach all three.

## From T117 (2026-12-02)
- Word: `FaceQuery::stronger` looks Strong up 300 heavier, up to 900, as Typst's `strong`
  adds 300 (C78), and `face_weight`'s table of weight names (thin 100 to black 900; any other
  word names no weight), both in `src/docx/lines.rs`; `w:b` from 600 for a family with no
  readable file, or a variable one, stays (D52). `assets/docx/styles.xml`'s `Footer` lost its
  `w:jc` (D51).
- HTML: `webfonts::Face::semibold` serves Libertinus Serif's two Semibold faces when weight 600
  applies to text set in that family (C79); `NOTE_DIV` and `NOTE_FLOW` (`src/html/design.rs`)
  are selectors, not values (C75); `print.css`'s `break-inside: avoid` on
  `figure.kind-image`, `figure.kind-other` and `.equation` and `break-after: avoid` on
  `.callout-title`, `.cell-prompt`, `figcaption:first-child` and `thead` (D45) are structure,
  and `p { orphans: 3; widows: 3; }` is T118's.
- PDF: `text(overhang: false)` in `writer-doc` (`lib.typ:1404`, C73), `show raw.where(block:
  true): set align(start)` (`lib.typ:1072`, C68), `kept-block` in design.typ (C71) and the
  callout's top and bottom inset moved into `v(weak: false)` (callout.typ, D46) carry no
  design value.

## From T118 (2026-12-03)
- HTML (`src/html/design.rs`):
  - `direction_rules` (C83) always writes `pre,code{-webkit-hyphens:manual;hyphens:manual}` and
    `pre,code,.katex{direction:ltr;unicode-bidi:isolate}`.
  - `FURNITURE_GRID` gains `direction:ltr` and `[dir=rtl] .w-furniture>*{direction:rtl}`.
  - `script_rules` (C87) writes `@property --_script-base` (initial `0px`),
    `*{--_script-base:1em}` and `:is(sup,sub){--_script-base:inherit;line-height:0}`. Its lengths
    are `round(calc(f * var(--_script-base) + 0.001pt), calc(1rem/2s))`, falling back to a
    `0.5pt` step without `text.size`. The `0.001pt` nudge makes a tie in points round up, as
    `Raise::at` rounds it.
  - The printed margin boxes add `font-kerning:inherit` and `font-variant-ligatures:inherit`
    after their `font` shorthand.
  - `typography_rules`' keywords (`manual`/`auto`, `normal`/`none`,
    `common-ligatures`/`no-common-ligatures`) map booleans; they are not literals.
  - `theme.css`'s `.smallcaps { font-variant-caps: small-caps; }` replaced the `font-variant`
    shorthand, which reset the ligatures. The template writes `dir="rtl"` only for a
    right-to-left `lang`.
- The right-to-left languages: Typst's list (ar, dv, fa, he, ks, pa, ps, sd, ug, ur, yi). It is
  written out in `design.typ`'s `rtl-languages`; `LangTag::is_rtl` (`src/resolve/l10n.rs`) reads
  it through typst-library's `Lang::dir`. The unit test
  `the_packages_right_to_left_list_is_typsts` (`l10n.rs`) keeps the two equal.
- PDF:
  - `typography` (`lib.typ`) gives `costs` of 100 % for 2 lines and 0 % for 1.
  - `inline-layout` (`lib.typ`) sets `super` and `sub` with `typographic: false`.
  - `show overline` measures the ascender of an "x".
  - `show raw: set text(hyphenate: false)`.
  - `raise-at`'s `0.5pt` grid (design.typ) is T115's, now also the scripts'.
- Word:
  - `w:kern w:val="2"` (kern from 1 pt) and `w14:ligatures w14:val="standardContextual"` in
    `rPrDefault` (`src/docx/design.rs`).
  - `WORD_LANGUAGES`, 35 region-qualified tags for a bare `lang` (`de` → `de-DE`;
    `src/docx/mod.rs`).
  - The highlight's run shading `w:val="clear" w:color="auto"` (`src/docx/inline.rs`; its fill
    is `colors.highlight`).
  - `src/docx/bidi.rs`'s strong right-to-left ranges (U+0590–U+08FF, U+FB1D–U+FDFF,
    U+FE70–U+FEFF) and its neutral rules.
  - `assets/docx/styles.xml`'s `Source Code` `w:suppressAutoHyphens` and `Verbatim Char`
    `w:noProof`. `Source Code`'s `w:bidi w:val="0"` and its left `w:jc` under `justify` are
    structure.
- `print.css`'s `p { orphans: 3; widows: 3; }` is gone.

## From T119 (2026-12-03)
- No new presentational literal. `print.css`'s new rule (C94) sets `margin-top: 0` on the
  blocks after a forced break; its selectors (`:is(.page-break, :has(> .page-break:last-child))`
  with `:not(.no-print)`, an element list, `.columns > .column > :first-child`) are structure,
  not values, and `0` is no length to allowlist. The printed `.cell-prompt`'s `text-align`
  became the keyword `start` (C95; `left` before). `src/html/design.rs` is unchanged: no shift,
  no page-origin length (C93); a static page-origin offset such as `top: 0.366pt` would have
  been a length literal.
- `notebook.css`'s screen prompt keeps its physical `right` and `text-align: right` / `left`
  (not T119's: print only).

## From the T118/T119 follow-up (2026-12-03)
- No new presentational literal. HTML's new values are keywords: the headings' and the
  contents' `text-align: var(--_heading-align, start)` with `start`, `center` and `end` on an
  aligned container (D64), and `a{-webkit-hyphens:manual;hyphens:manual}` (D65, C100); the
  opening caption's and term's `margin-top: 0` (C106) is no length to allowlist.
- Word's `w:noProof` on `Hyperlink` and on other link runs, `w:suppressAutoHyphens` on
  `toc 1`–`6` (`assets/docx/styles.xml`, `src/docx/inline.rs`) and `w:jc` `left` on the headings
  and `toc 1`–`6` under `justify` (`paint_heading`, `src/docx/design.rs`) are structure, as
  `Source Code`'s and `Verbatim Char`'s are.
- The PDF's `show heading: set par(justify: false)` and the `hyphenate: false` rules on `link`,
  `ref` and `outline.entry` (lib.typ) are structure; design.typ's `caption-top-space` and
  `caption-bottom-space` and lib.typ's `above-terms` read the design's styles and hold no value.

## Files scanned (as built)
- HTML: every `.css` and `.html` under `assets/themes/` (a template's lengths and colours, and
  its `style` attributes read as CSS), the `.css` under `assets/scaffold/` (`writer init`'s
  `custom.css`), and the strings of `src/html/**/*.rs`, read as CSS.
- PDF: every `.typ` under `assets/typst/writer-doc/` and `assets/scaffold/` (`writer init`'s
  `document.typ`), and the strings of `src/typst/**/*.rs` (the emitter, the frontend and
  `html.rs`), read as Typst.
- Word: `assets/docx/*.xml` (`styles.xml`, `numbering.xml`, `settings.xml`) and every file of
  `src/docx/`, its strings read as Word XML and its integers from 10 up as lengths, except in
  `package.rs` and `validate.rs`, which write no layout.
- LaTeX: `assets/latex/writer-template.tex`, with its minijinja tags blanked, and the strings
  of `src/latex/**/*.rs`, read as TeX.
- Shared: `src/design/**/*.rs` and `src/assets/natural_size.rs`, read as plain text.
- In every scanned Rust file, also the code's floats and integer `const`s, up to its first
  column-0 `#[cfg(test)]`.
- Not scanned: `src/design/defaults/*.toml` (the source), JavaScript, and the other Rust
  sources, such as serve's pages and the notebook's ANSI table; `tests/palette_literals.rs`
  still checks every Rust source's hex colours.

## From D70 (2026-12-06)
design.md §0.4's "One value, written once" settled open points 19–25, removed the rows of
points 19–22, 24 and 25, and the rows of the literals that C122–C124 took out of the code:
- HTML: `custom.css`'s `46rem`; `theme.css`'s narrow-screen `2em` and `.math-source`'s `.9em`;
  `notebook.css`'s `.subcaption` `.85em`; `src/html/design.rs`'s furniture `0.75` and `0.75em`,
  its image gap's `1em`, its `1.2` line height and gap fallbacks, and the paper's `841.89` and
  `595.28`.
- PDF: `lib.typ`'s footer `0.75em`, `callout.typ`'s earlier box (`94%`, `0.8em`, `2pt` twice)
  and `src/typst/emit.rs`'s subcaption `0.85em`.
- Word: `furniture.rs`'s `0.75`, `images.rs`'s `152_400.0`, `columns.rs`'s `720` and
  `design.rs`'s `w:cols w:space=720`, `code.rs`'s `9.5`, `design.rs`'s four margin `1440`s, and
  the two four-paper tables' twips in `design.rs` and `reference.rs`.
- Shared: `resolve.rs`'s footer `0.75` and `natural_size.rs`'s `96.0` (`DEFAULT_DPI`); a row for
  `COLUMN_GAP`'s `36.0` in `src/design/mod.rs` joined, a spec constant (§7.5).
- The LaTeX template's `3pt`, `6pt`, `2mm` and `0.5em` now stand under exception 56, and the
  rows of Word's path for a design without layer 0 under open point 26.
