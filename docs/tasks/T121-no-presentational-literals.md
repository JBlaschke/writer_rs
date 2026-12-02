# T121 — Guard test: no presentational literals

**Status: brief, not ready for hand-off.** The list of literals left after T119 and T120 comes
first (see "Before hand-off").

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

## Before hand-off
- The coordinator lists the literals left after T119 and T120, and the files to scan.
