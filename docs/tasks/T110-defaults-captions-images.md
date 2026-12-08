# T110 — Captions, figures and images

**Status: done (branch `claude/m9-defaults`, 2026-11-26).** Decided by the coordinator: the
natural size lives in `src/assets/natural_size.rs` and every backend writes it for an image that
sets neither a width nor a height (design.md §4.5; HTML `width` in px, Typst `std.layout(region
=> image(.., width: calc.min(W, region.width, region.height * W / H)))`, Word's extent, LaTeX
`\ifdim` against `\linewidth`; header and footer images too, backgrounds not); `Caption` is
0.9em, muted, upright and left, `Image Caption` centred, `Table Caption` left, a listing's caption
`Caption` and a sub-figure group's `Image Caption` everywhere; the label is bold through the new
`[design.caption] label_weight`; layer 0's `Figure` holds 1.75em around every figure, table and
listing and the captions the 5.94 pt gaps inside (design.md §0.4, §8.5, §8.7, §8.8). Probe (d)
is `tests/xfmt/case-d.md`: the gaps around image and table captions are within 0.3 pt in Word,
the PDF and HTML (body → image caption 116.91/116.90/116.88 pt, caption → body
36.15/36.14/36.12 pt, body → table caption and listing caption 35.96/35.95/35.95 pt for
Word/PDF/HTML after c). Outside it: listing caption → code (22.30/20.87/31.60) and code → body
(36.15/35.30/43.16), the plain code block's look (T113), and table caption → table (PDF 25.24,
HTML 29.66; Word has no table model), the table's inset (T114). Additions: `Caption`'s space after is `0.594em`, the same
5.94 pt in its own 10 pt; Word's `Figure` paragraphs are single spaced so a picture's line is its
height (readings C2, D31); the spaces after a table and after a listing's code are direct
formatting in Word; a numbered figure without a caption writes `caption: []` in Typst; the
typst frontend reads `std.layout(region => image(..))` back; `scripts/xfmt/word.py` models a
paragraph that holds one inline picture. LaTeX's captions keep the article class's look (README
log, 2026-11-23 (coordinator); T120).

| | |
|---|---|
| Milestone | M9 |
| Size | M |
| Depends on | T109, T120 |
| Parallel-safe with | nothing: the only task of wave 30 |
| Files you own | `src/assets/natural_size.rs` (new; moved out of `src/docx/images.rs`), `src/design/defaults/caption.toml` (new), `image.toml` and the `Figure` and caption styles of `src/design/defaults/styles.toml`, with `CAPTIONS` and `IMAGES` in `APPLIED` (`src/design/defaults/mod.rs`); `[design.caption]` in `src/design/{mod,elements,resolve}.rs`; `assets/themes/default/styles/theme.css` (figures and captions) and its README; `assets/typst/writer-doc/design.typ` (`figure-layout`, `caption-label`) and `lib.typ` (furniture image width); `assets/typst/writer-doc/writer-defaults.json`; `assets/docx/styles.xml` (Caption, Image Caption, Figure); `src/docx/{images,fields,design,body,furniture}.rs`; `src/html/{emit,design}.rs`; `src/typst/emit.rs`, `src/typst/world.rs` and the frontend's `std.layout` (`src/typst/frontend/{calls,literals,walker}.rs`); `src/latex/{mod,emit}.rs` and `src/latex/emit/figure.rs` (the image width); `scripts/xfmt/word.py`, `tests/xfmt/case-d*`, `tests/xfmt/expected/{case-d,p10}.txt`, `tests/xfmt/xfmt.toml`; `tests/{design_defaults,docx_images,html_design,typst_frontend,typst_package,guide}.rs`; the snapshots that change |

## Goal
An image has one natural size in every format: the file's DPI, else 96 dpi, computed once by the
function writer already has for Word and written out explicitly by each backend (R13 §3.4 M6):
HTML in px (inches × 96, `max-width: 100%`), Typst as the smaller of the natural width and the
region's (`layout(region => image(.., width: calc.min(W, region.width)))` for a block image, the
same inside the inline box), Word in EMU as today, LaTeX as the smaller of the natural width and
`\linewidth`. Typst clamps an image to its region only when the width is auto, so an explicit
`image(width: W)` wider than the text would overflow the page; the other formats already clamp. Captions take
size, colour, label weight, alignment and spacing from the built-in caption styles.

## Read first
- `docs/spec/design.md` §0.4, §8.7 (captions)
- `docs/research/R13-single-source-defaults.md` §2.3, §3.4 M6, §4.3 (rows Caption, Figure,
  Image)

## API to implement
Set at hand-off: the module's path and its function's signature come from the coordinator's
prototype of the move.

## Steps
1. Move the size function out of `src/docx` and call it from the four backends.
2. Add the image and caption defaults and switch their bits on.
3. Remove the duplicated values from `theme.css` and the package.
4. Accept the snapshots after reading them.

## Acceptance criteria
1. An untagged 400 × 200 px image is 300 pt wide in all three formats; a 600 × 300 px PNG with
   pHYs at 300 dpi is 144 pt wide.
2. An image wider than the text block fills the text width in all four formats.
3. Caption size, colour and alignment are equal in all three; PDF table captions are
   left-aligned.
4. Body → caption and caption → body: Word ↔ PDF within 0.3 pt (T102's harness).
5. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- EXIF: writer reads none today and Typst does; reading it would be new (R13 §3.4 M6).
- The LaTeX template and the rest of `src/latex/` (T120).

## Hints (verified)
- `src/docx/images.rs` at main: `pixel_size` (:336), `valid_dpi` (:363; x and y separately,
  10 to 2400 dpi), `png_dpi` (:371), `jpeg_dpi` (:398-438).
- Typst takes the DPI from EXIF first, then JPEG or PNG metadata (`determine_dpi`, typst-library
  0.15.1 `src/visualize/image/raster.rs:366-374`), else `Image::DEFAULT_DPI` = 72
  (`src/visualize/image/mod.rs:406`).
- `src/html/emit.rs`: `image` (:607-633) writes a `style` width or height only from the image's
  own attributes. `src/typst/emit.rs`: `image` (:1386-1406) writes `image(..)`, and :1156-1160
  wrap an inline one in `#box(..)`. `src/latex/emit/figure.rs:247` writes `\includegraphics`.
- Word clamps to the text width already (`src/docx/images.rs:51`, :55, :168); HTML through
  `max-width: 100%`.
- `theme.css` at main: `img` :64-67, figures and captions :171-176 (`figcaption` .9em at :175).
- `styles.xml` at main: Caption :33, Table Caption :34, Image Caption :35, Captioned Figure :37.

## Before hand-off
- The coordinator moves the size function in a prototype, chooses the module's path, and
  measures the caption gaps.
- T103's caption readings are in (this task does not depend on T103; the coordinator checks).
