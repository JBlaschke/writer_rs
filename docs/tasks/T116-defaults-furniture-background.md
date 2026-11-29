# T116 — Furniture, page numbers and page background

**Status: brief, not ready for hand-off.** Decision D6 and a prototype of Word's page background
come first (see "Before hand-off").

| | |
|---|---|
| Milestone | M9 |
| Size | M |
| Depends on | T115 (and decision D6) |
| Parallel-safe with | nothing: the only task of wave 36 |
| Files you own | the default page-number slot in `src/design/defaults/page.toml` and its bit in `APPLIED`; `src/html/design.rs` (`furniture_html`, `furniture_css`, `background_css`); `assets/themes/default/styles/print.css:1-2`; `lib.typ`'s `furniture-background`; `src/docx/furniture.rs`; `src/docx/design.rs` (header and footer offsets); the snapshots that change |

## Goal
Every format numbers pages the same way by default (D6), puts headers and footers at the same
offsets, and fills the page with `colors.background`. In Word the background is a page-sized
picture behind the text, through the existing background-image path, not `w:background`
(R13 §3.4 M8).

## Read first
- `docs/spec/design.md` §0.4, §9 (page furniture; §9.6 page background)
- `docs/research/R13-single-source-defaults.md` §2.8 (rows 5.20–5.22, 5.28, 5.31), §3.4 M8,
  §4.3 (row Page)

## API to implement
None beyond the built-in slot: the page number uses the slot keys of design.md §4.

## Steps
1. Add the default page-number slot and switch its bit on.
2. One header and footer offset rule in the three formats.
3. Word: the background colour as a 1 × 1 PNG stretched behind the text.
4. Remove the duplicated page-number rules from `print.css`.
5. Accept the snapshots after reading them.

## Acceptance criteria
1. Page-number baselines: Word (u) ↔ PDF within 0.3 pt; printed HTML within 0.5 pt (T102's
   harness).
2. A 12 mm `header_offset` gives the same page-2 baseline in Word (u) and the PDF within 0.3 pt.
3. `colors.background` fills the page in all three.
4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- Dark mode (design.md §0.4, exception 2).
- LaTeX, unless the coordinator adds it at hand-off (T120 maps only T108's domains).

## Hints (verified)
- `print.css` at main: `@page` A4, `20mm 18mm`, a bottom-centre page counter in 9 pt
  `system-ui` (:1); none on the first page (:2).
- `lib.typ` at main: `furniture-background` (:342); without an offset, the header sits at
  `margin.top * 0.3` and the footer at `margin.bottom * 0.3`, in 0.75em when the slot has no
  size (:376-393).
- `src/docx/design.rs:442-443`: header and footer offsets default to 720 twips.
- `src/docx/furniture.rs` at main: `generate` (:42), `background_run` (:506), `with_anchor`
  (:581), `AnchoredDrawing` (:609-634; `relativeHeight="0"` and `behindDoc="1"`, relative to
  the page).
- `src/html/design.rs` at main: `furniture_html` (:400), `furniture_css` (:536),
  `background_css` (:654).

## Wave 26's results (coordinator, 2026-11-22)

- T105 put `page.header_offset`, `page.footer_offset` and `page.print` in `PAGE_NUMBERS` with
  the footer slot and the Header and Footer styles: only the furniture code reads them.
- When `PAGE_NUMBERS` is applied, a user's footer that sets `lines` but no `align` inherits
  layer 0's `center`; an explicitly empty `[page.footer]` still clears it. D6 settles this.
- T102 re-measured the HTML furniture rows; R13 §2.8 gives the 0.5.0 PDF values. The Word
  values of 5.20, 5.21, 5.28 and 5.31 still use the old line rule, because T102's Word model
  reads no headers or footers. Row 5.31's HTML value is 0.27 mm off with a recreated logo.png.
- In printed HTML the footer's page number is 9 pt at 831.00 pt; the PDF's is 11 pt at
  832.73 pt (T102, p5 and p6).

## From T114 (2026-11-28)
- Word ends a page's body above a footer that reaches over the bottom margin. p10
  (`tests/xfmt/r12-vocab`) has a 1 cm bottom margin and the default 720-twip footer offset, so
  its 9 pt page-number line (12.18 pt high) has its top at 793.72 pt, 19.8 pt above the
  margin's 813.54; the PDF's page number sits inside the margin (832.73). T114's Word reading
  (docs/dev/docx-validation.md, "T114 Word record") found Word moving p10's Figure 1 to page 2
  where the PDF and the harness's Word model keep it on page 1: its caption no longer fits above
  the footer and the picture follows it by `Captioned Figure`'s `keepNext` (checked from the
  DOCX: the lines after it move 94.72 pt in the model's terms, Word's 94.64). One offset rule
  that keeps the footer inside the bottom margin, as the PDF's is, puts the figure back;
  `scripts/xfmt/word.py` models no footer (docs/dev/xfmt-harness.md), so a footer that still
  reaches over the margin needs the model's page bottom moved up with it.

## From T115 (2026-11-28)
- A page's notes end on the bottom margin in the PDF and Word: case-t's last note baseline is 763.96 pt in the PDF and 763.98 in the Word model, its separator's rule 583.02 / 582.73 (`tests/xfmt/case-t.md`). Word stacks its notes above the footer's area only where the footer reaches over the margin, as p10's does (T114's note above); a furniture change that moves the body's bottom moves the notes with it in Word, not in the PDF.
- Word's separator is 33 % of the first section's text (or column) width (`footnotes::separator`, design.md exception 32): a later section with other margins, columns or orientation keeps it. Typst draws it per page from that page's column.

## Before hand-off
- D6 decided (is page 1 numbered).
- The coordinator prototypes the background picture and recomputes rows 5.20–5.22, 5.28 and
  5.31.
