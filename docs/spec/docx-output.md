# Spec: DOCX output

**Status:** contract. Implemented by T04 (§1 package and the §1.1 cross-file stubs, §2 styles, §3
numbering, §5 ordered builders, §6 reference merging, §7.1 validator, §7.2 read-back helper), T40
(§4.1–4.9 body, inlines, footnotes, bookmarks and internal links, code, callouts, cells), T41
(§4.10–4.14 figures, captions and fields, tables, TOC, bibliography, images; `src/pipeline/docx.rs`),
T42 (§4.15 math incl. the numbered-equation frame: `src/docx/math.rs`, and `src/math/omml.rs`
whose MathML→OMML mapping is math.md's), T43 (§6.5 eject, §7.3–7.4 smoke tests and
`docs/dev/docx-validation.md`, `src/docx/custom_style.rs`). Consumers: T16 (the `docx` arm of
`pipeline/mod.rs`), T71 (`check --target docx`), T72 (`eject docx-reference` wiring), T74 (guide).

Design rules: hand-written OOXML (no docx-rs at run time, R3 §0); styles looked up **by name** in
pandoc's vocabulary, so pandoc reference documents work; property elements written through ordered
builders (§5); byte-identical output for identical inputs (§1.5); every number and reference text
from the resolved IR (ir.md, references.md), with field instructions whose recomputation by Word agrees (§4.11).

## 1. Package — T04 (`src/docx/{mod,package}.rs`)

### 1.1 Entry points
```rust
// src/docx/mod.rs (T04). The inline module `docx::xml` (escape, ordered builders §5, `field` §4.11) lives in this file too.
pub struct Picture { pub png: Vec<u8>, pub svg: Option<Vec<u8>>, pub width_pt: f64, pub height_pt: f64, pub baseline_pt: f64 }
/// Implemented over `typst::render::{equation, image}` and `typst::html::equation_mathml` by
/// `pipeline::docx::WorldRenderer<'a>` (T41; `pub struct WorldRenderer<'a> { /* private */ }`,
/// `WorldRenderer::new(config: &'a Config, world: &'a mut WriterWorld) -> WorldRenderer<'a>`, like html-output.md §1.8's
/// `MathRenderer`): it borrows the session's World (see `build` below) and never creates one; tests use a fake.
pub trait Renderer {
    /// `source` as the typst emitter writes it: LaTeX → `latex_source::for_typst(src, &macros).0` (math.md §3.4).
    fn equation(&mut self, source: &str, dialect: MathDialect, display: bool) -> Result<Picture>;
    /// `width_pt: Some(w)` renders at that display width (PNG at 2 px/pt); `None` at natural size.
    /// An SVG's text that names no family the world has is set in `family` (`Sizing::family`,
    /// design.md §4.5), as in the PDF.
    fn image(&mut self, bytes: &[u8], mime: &str, width_pt: Option<f64>, family: Option<&str>)
        -> Result<Picture>;
    fn typst_mathml(&mut self, source: &str, display: bool) -> Result<String>;   // typst::html::equation_mathml
}
/// `reference`: absolute (config.md §3 rules); `source_date_epoch`: the env value, read by the pipeline;
/// `all_styles`: every §2.3 style goes into styles.xml (true only in `reference_docx`, §6.5).
pub struct DocxOptions<'a> { pub config: &'a Config, pub reference: Option<&'a Path>, pub source_date_epoch: Option<String>, pub all_styles: bool }
pub struct DocxOutput { pub bytes: Vec<u8>, pub diagnostics: Diagnostics }
/// Never fails on content. Errors: bad reference, its ZIP errors included (`Error::Resource { what: "reference document", .. }`),
/// unknown `asset:` id, invalid `[pdf] timestamp` (§1.4), I/O; ZIP write errors → `Error::Io` via `.map_err(std::io::Error::from)`.
pub fn write(doc: &Document, assets: &AssetRegistry, renderer: &mut dyn Renderer, opts: &DocxOptions) -> Result<DocxOutput>;
/// Shared state; body.rs, inline.rs, footnotes.rs (T40), tables.rs, images.rs, fields.rs, toc.rs (T41), math.rs (T42) add `impl Emitter` blocks.
/// `lang` = `resolve::LangTag::effective(&doc.meta, config)`, `None` → `en`; `body`/`notes` = the XML being built for
/// `w:body` and `footnotes.xml` (`part` says which one receives output).
pub struct Emitter<'a> { pub doc: &'a Document, pub config: &'a Config, pub assets: &'a AssetRegistry,
    pub renderer: &'a mut dyn Renderer, pub styles: StyleTable, pub numbering: Numbering, pub layout: PageLayout,
    pub package: Package, pub ids: Ids, pub diagnostics: Diagnostics, pub containers: Vec<Container>, pub part: Part,
    pub lang: LangTag, pub body: String, pub notes: String }
pub struct PageLayout { pub sect_pr: String, pub text_width_twips: u32, pub text_height_twips: u32 }
pub struct Ids { pub bookmark: u32, pub doc_pr: u32, pub footnote: u32 }   // start at 1, or above the copied parts' ids (§6.2); +1 on use
pub enum Part { Document, Footnotes }                                        // which rels table links/images go to
/// §4.1's container stack. `Style` holds a resolved paragraph style id.
pub enum Container { Style(String), TightList, TableCell, CellOutput, Footnote }
/// Generated parts (path → bytes, content type), copied reference parts, `Rels` for document and footnotes, media.
pub struct Package { /* BTreeMap<String, (Vec<u8>, String)>, doc_rels: Rels, note_rels: Rels, media: Media */ }
// Cross-file entry points, fixed signatures. T04 writes each as a stub in its owner's file that emits the plain text
// (`ir::plain_text`) and pushes `unsupported-construct` naming the owner task; the owner replaces the body (PLAN §6.5).
impl Emitter<'_> {
    pub(crate) fn image_run(&mut self, url: &str, alt: &Inlines, title: Option<&str>, attrs: &Attrs); // images.rs, T41 (§4.16)
    pub(crate) fn figure(&mut self, b: &Block);                          // fields.rs, T41 (§4.10)
    pub(crate) fn table(&mut self, b: &Block, figure: Option<&Block>);   // tables.rs, T41; `figure` = the enclosing Figure{kind: Table}
    pub(crate) fn toc(&mut self, depth: u8);                             // toc.rs, T41 (§4.13)
    pub(crate) fn bibliography(&mut self);                               // toc.rs, T41 (§4.14)
    pub(crate) fn math_inline(&mut self, source: &str, dialect: MathDialect);  // math.rs, T42 (§4.15)
    pub(crate) fn math_block(&mut self, b: &Block);                      // math.rs, T42 (§4.15, numbered frame included)
}
```
> **Coordinator clarification (2026-10-27):** `Emitter` additionally holds
> crate-private content state for the bookmark/note prepass and paragraph/list
> context. Construct it through `write`; cross-file renderers share that state.
> Deferred note bodies retain borrowed IR, preserving first logical bookmark
> ownership across parts. T04's whole-IR asset validation remains independent
> of the emitted-content prepass.

`pipeline/docx.rs` (T41): `pub fn build(doc: &Document, assets: &AssetRegistry, config: &Config, out: &Path, world: &mut WriterWorld) -> Result<Diagnostics>`
writes `<stem>.docx` (cli.md) through `WorldRenderer::new(config, world)`. `world` is the build session's `WriterWorld`
(one per session, typst-dialect.md §6.1): T16's `build_targets` gets it from `WorldSlot::get` and `reset()`s it after
its prepare, and every target of a `build --to pdf,docx,…` shares it (live-reload.md §5.2–§5.3). `pipeline/docx.rs`
never creates a World. `check --target docx` (T71) passes its check session's World the same way (one `WorldSlot::get`
and `reset()` after its prepare, shared by every target it checks), calls `write` with a `WorldRenderer` over it and
discards the bytes.

### 1.2 Parts (generated unless marked copied, §6)
| part | when | content type (Override unless "Default") |
|---|---|---|
| `[Content_Types].xml` | always | — |
| `_rels/.rels` | always | Default `rels` = `application/vnd.openxmlformats-package.relationships+xml` |
| `docProps/core.xml` | always | `application/vnd.openxmlformats-package.core-properties+xml` |
| `docProps/app.xml` | always | `application/vnd.openxmlformats-officedocument.extended-properties+xml` |
| `word/document.xml` | always | `application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml` |
| `word/_rels/document.xml.rels` | always | Default `rels` |
| `word/styles.xml` / `numbering.xml` / `settings.xml` | always | `…wordprocessingml.styles+xml` / `…numbering+xml` / `…settings+xml` |
| `word/footnotes.xml` (+ `word/_rels/footnotes.xml.rels` when it has rels) | ≥ 1 footnote | `…wordprocessingml.footnotes+xml` |
| `word/footer{k}.xml` (k = 1 unless a copied part has that name, §6.2) | the built-in sectPr is used (§6.3) | `…wordprocessingml.footer+xml` |
| `word/media/w<n>.<png\|jpeg\|svg>` | per image (§4.16) | Default by extension: `image/png`, `image/jpeg`, `image/svg+xml` |
| theme, fontTable, webSettings, headers/footers, their rels, fonts, media | copied from a reference (§6.2) | the reference's own Override/Default for that part |

No `comments.xml`, no `docProps/custom.xml`. Defaults (`rels`, `xml` = `application/xml`, one per
media extension) sorted by `Extension`, then Overrides sorted by `PartName`. `_rels/.rels` is exactly
`rId1` officeDocument → `word/document.xml`, `rId2` core-properties → `docProps/core.xml`, `rId3`
extended-properties → `docProps/app.xml` (type URIs as R3 §2.3). `document.xml.rels`: rels copied
from a reference keep their `Id`; writer's get `rId<k>`, k from 1 + the largest numeric suffix of
kept `rId\d+` ids, in order styles, numbering, settings, footnotes, the footer (when present), then
images and external hyperlinks in first-use order (one rel per distinct target and part;
hyperlinks `TargetMode="External"`); `footnotes.xml.rels` the same from `rId1`. Every XML part is
`<?xml version="1.0" encoding="UTF-8" standalone="yes"?>` + the root (no newline); `document.xml`
and `footnotes.xml` roots declare pandoc's namespaces `w`, `m`, `r`, `o`, `v`, `w10`, `a`, `pic`,
`wp` (URIs as R3 §2.6). Text goes through the lifted `escape`/`clean` (`& < > "`, non-XML-1.0
characters dropped); every `w:t`, `w:instrText` and `m:t` has `xml:space="preserve"`.

> **Contract change (coordinator, 2026-11-01):** with a declared `[design.page] header`/`footer`
> slot and no reference `sectPr`, writer generates `word/header<k>.xml` / `word/footer<k>.xml` parts
> (one per distinct furniture, `first`/`default` references, `w:titlePg`), their `_rels` and
> `word/media/` images (design.md §7.2, §9.5); a declared footer slot replaces the built-in `PAGE`
> footer. `DocxOptions` gains `design: &Design` (T83, T87).

> **Contract change (T116, 2026-11-29; R13 D37–D39, C61–C63; design.md §0.4, §9.5, §9.6).** Layer 0
> declares the footer slot (`{page}`, centred, 8.5 pt, `colors.muted`, every page), so every document
> without a reference `sectPr` gets a generated `word/footer<k>.xml` with a `PAGE` field, and the
> plain built-in footer of §6.3 serves only a design without a footer slot (one built by hand). A
> `colors.background` other than white adds a `word/media/` PNG of one pixel to every header part the
> section references, and a `word/header<k>.xml` holding only that picture when no header slot is
> declared (design.md §9.6). Layer 0's `Header` style is written only when a header slot exists.

### 1.3 `docProps/core.xml` and `app.xml`
`<cp:coreProperties>` with the five namespace declarations of R3 §2.5 and, in this order, only
non-empty children: `dc:title` (meta.title), `dc:creator` (author names joined `"; "`),
`cp:keywords` (keywords joined `", "`), `dc:description` (meta.description), `dc:language`
(effective lang: `meta.lang`, else `config.document.lang`), `dcterms:created` and
`dcterms:modified` (`xsi:type="dcterms:W3CDTF"`, same value, §1.4). `app.xml` is always writer's:
`<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><Application>writer</Application></Properties>`.

### 1.4 Timestamp (the PDF policy, config.md `[pdf] timestamp`, with "omit" instead of "now")
`pub fn core_timestamp(pdf_timestamp: &str, meta_date: Option<&str>, source_date_epoch: Option<&str>) -> Result<Option<String>>`
follows typst-dialect.md §8.4 exactly and returns `YYYY-MM-DDTHH:MM:SSZ`: (1) a non-empty `[pdf]
timestamp` must be RFC 3339 (`YYYY-MM-DDTHH:MM:SS[.frac](Z|±HH:MM)`, converted to UTC, fraction
dropped), else `Error::Config` with the PDF's message; else (2) `meta.date` matching
`^\d{4}-\d{2}-\d{2}$` → `T00:00:00Z` (any other date is ignored); else (3) `SOURCE_DATE_EPOCH`
matching `^\d+$` (seconds since 1970 UTC); else `Ok(None)` and both dcterms elements are omitted
(only this last step differs from the PDF's "now"). Civil-date conversion is Howard Hinnant's
`days_from_civil`/`civil_from_days` (no date crate). T41 (both exist by its wave) adds a test that
runs the same inputs through `core_timestamp` and `pdf_timestamp`: same instant or same error.

> **Contract change (coordinator, 2026-10-26):** DOCX timestamps require a
> four-digit UTC year (0000–9999). A valid explicit RFC 3339 timestamp that
> converts outside that range returns `Error::Config("[pdf] timestamp is outside
> the DOCX date range")`; for example, `0000-01-01T00:00:00+01:00` converts to a
> negative UTC year. This representability check is specific to DOCX. Explicit
> parse and UTC conversion failures otherwise keep T03's existing messages.

### 1.5 ZIP (zip `=9.0.5`, `default-features = false, features = ["deflate"]`: vendored-assets.md §7.1; level 6 goes through flate2/zlib-rs)
Entry options: `last_modified_time(DateTime::default())` (1980-01-01 00:00:00),
`system(System::Unix)`, `unix_permissions(0o644)`; PNG/JPEG media `Stored` with
`compression_level(None)` (a level with `Stored` is the error "Unsupported compression level",
verified), everything else `Deflated` level 6. Entry order: `[Content_Types].xml`, `_rels/.rels`,
`docProps/core.xml`, `docProps/app.xml`, `word/document.xml`, `word/_rels/document.xml.rels`,
`word/styles.xml`, `word/numbering.xml`, `word/settings.xml`, `word/footnotes.xml`,
`word/_rels/footnotes.xml.rels`, `word/footer{k}.xml`, then copied reference parts sorted by path,
then `word/media/w<n>.*` by n. No directory entries. Determinism tests (T04, T41): `write` twice →
identical bytes, with and without the reference fixture; ids (rels, bookmarks, docPr, footnotes,
numIds, media `n`) follow emission order; "version made by" is `0x14 0x03` for Deflated entries
and `0x0A 0x03` for Stored (PNG/JPEG) entries on every OS (zip writes the entry's version-needed,
`write.rs:709`; the high byte 3 is `System::Unix`);
`SOURCE_DATE_EPOCH=0` gives `1970-01-01T00:00:00Z`, nothing set gives no dcterms.

## 2. Styles — T04 (`src/docx/styles.rs`, `assets/docx/styles.xml`)

### 2.1 API (name-keyed; names compare case-insensitively, as pandoc's `hasStyleName`)
```rust
pub enum StyleKind { Paragraph, Character, Table }
pub struct StyleTable { /* (kind, lowercase name) → id; ids in use; appended <w:style> XML; the source styles.xml */ }
impl StyleTable {
    pub fn builtin() -> StyleTable;                                    // assets/docx/styles.xml (all of §2.3)
    pub fn from_reference(styles_xml: &str) -> Result<StyleTable>;     // the reference's styles; builtin definitions as the fallback source
    pub fn id_for(&self, name: &str, kind: StyleKind) -> Option<&str>; // pure lookup
    /// §2.3 names: the id, appending writer's definition (+ those its basedOn/next/link name) when missing.
    pub fn ensure(&mut self, name: &str, kind: StyleKind) -> String;
    /// User names (`custom-style`, custom callout kinds): the id, else a new definition basedOn `based_on`,
    /// default "Body Text" / "Body Text Char" / "Table" by kind (pandoc's rule for paragraph and character styles;
    /// Table is writer's). `ensure` of an unknown name → this.
    pub fn custom(&mut self, name: &str, kind: StyleKind, based_on: Option<&str>) -> String;
    pub fn set_lang(&mut self, lang: &str);                            // w:lang w:val (Word's language, §6.3) in w:docDefaults/w:rPrDefault/w:rPr; RTL also bidi (§6.3)
    pub fn to_xml(&self) -> String;
}
```
Emitters never write a style id literal: every `w:pStyle`/`w:rStyle`/`w:tblStyle` value comes from
`ensure` or `custom`. Appended built-in definitions keep their §2.3 id; a `custom` style's id is its
name without characters outside `[A-Za-z0-9]` (`"Callout Danger"` → `CalloutDanger`; empty → `Style`);
a taken id gets `1`, `2`, … appended. When
a name exists in the table with another kind, writer adds its own under `"<name> Paragraph"` /
`"<name> Char"` / `"<name> Table"` and warns `docx-style-kind-mismatch`. Appended definitions have
their `basedOn`/`next`/`link` rewritten from writer's ids to the table's ids for those names.
`from_reference` also appends writer's definition of every §2.3 id that a reference style's
`basedOn`/`next`/`link` names but the reference lacks (pandoc's default reference: `Table` basedOn
the missing `TableNormal`), and an appended definition never carries `w:default="1"` when the
table already has a default style of that type (V14).

> **Contract change (coordinator, 2026-11-01):** `builtin()` becomes `generated(&Design::default())`
> and must stay byte-identical to `assets/docx/styles.xml` (a test; since T111 it keeps the asset's bytes except
> the palette properties of design.md §7.1's `PALETTE` table (src/docx/design.rs), which an undeclared design takes
> from layer 0; since D72, C131, `builtin()` is `generated(defaults::builtin())`, layer 0's edits of the asset, and
> no build keeps the asset's bytes); `StyleTable::generated(design:
> &Design)` applies design.md §7.1's edits and appends `[design.styles]` definitions (design.md §8.5),
> which `custom(name, Paragraph, None)` then finds by name (T83, T85). A design style named after a
> §2.3 paragraph style restyles that definition in place instead (design.md §8.1, T92).

### 2.2 Built-in `styles.xml`: explicit fonts and hex colours, no theme attributes
No `asciiTheme`/`hAnsiTheme`/`eastAsiaTheme`/`cstheme`/`themeColor`/`themeShade`/`themeTint`/`themeFill*`
(V17), no theme part. `rPrDefault` = `<w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:cs="Calibri"/><w:sz w:val="22"/><w:szCs w:val="22"/><w:lang w:val="{lang}"/>`,
`pPrDefault` = `<w:spacing w:after="0" w:line="264" w:lineRule="auto"/>`; fonts H = `Calibri Light`, M =
`Consolas` (`ascii`/`hAnsi`/`cs`); one `w:default="1"` per type (Normal, Default Paragraph Font, Normal Table).
The root binds `w14` and `mc` with `mc:Ignorable="w14"` (T118). A declared design's `rPrDefault` gains
`<w:kern w:val="2"/>` from `text.kerning` and `<w14:ligatures w14:val="standardContextual"/>` from
`text.ligatures`, each dropped when the key is false, and `pPrDefault` gains `<w:widowControl/>`, or
`<w:widowControl w:val="0"/>` when `text.widows` and `text.orphans` are both 1: Word has one switch,
which keeps two lines at either end (T118, D59, design.md exception 46). Source Code's `pPr` has
`<w:suppressAutoHyphens/>` and Verbatim Char's `rPr` `<w:noProof/>`: code never hyphenates (D60; T118's
Word record found that Word hyphenates inline code without `w:noProof`). Under `text.justify`, Source
Code's `pPr` also has `<w:jc w:val="left"/>`, so that Word does not justify a wrapped code line, as the
PDF's raw and HTML's `pre` do not (T118's Word record). Headings and the contents are never justified
(design.md D64, C103, C104): under `text.justify`, `Heading 1`–`6` whose design style sets no `align`
and `toc 1`–`6` get `<w:jc w:val="left"/>` too (`Heading N Unlisted` and `TOC Heading` inherit it
through `basedOn`), and a heading in a container takes the innermost container's direct `w:jc` that is
not `both`, its own only when its design style sets `align` (C69's contract change below). Links never
hyphenate (D65): Hyperlink's `rPr` has `<w:noProof/>` (C101), a link's run in another character style
(the author email, a cited entry) a direct `<w:noProof/>`, and `toc 1`–`6`'s `pPr`
`<w:suppressAutoHyphens/>` (C102). Word has not read these yet (design.md exception 47).

> **Contract change (coordinator, 2026-11-01):** design tokens edit the built-in XML, not replace
> it: `rPrDefault` fonts/size/colour, `pPrDefault` spacing and justification, the heading and code
> fonts, the Hyperlink colour (design.md §7.1, table). A `[design.styles]` name equal to a §2.3
> paragraph name restyles that definition in place: its id and references stay, and the design's
> keys are laid over its `pPr`/`rPr` child by child, `w:spacing` attribute by attribute, so
> `outlineLvl`, `ind` and `tabs` survive (design.md §8.1, §8.5; T92 replaced the earlier
> wholesale `pPr`/`rPr` replacement).

> **Contract change (D72, C131, 2026-12-06; design.md §0.4, §7.1).** Word always draws from layer 0:
> `docx::write` reads `design::defaults::effective(design, config)`, so a build without `[design]` writes
> layer 0's styles, page and furniture, the same bytes as a design that restates layer 0 (test
> `an_undeclared_design_writes_layer_zero_byte_for_byte`, tests/docx_design.rs). The asset names no face,
> size, space, line or border width of its own: `rPrDefault` holds only `w:lang`, `pPrDefault` only
> `<w:spacing w:after="0"/>`, and Body Text, Compact, List Item, Footnote Text, Definition, Source Code,
> footer, Verbatim Char, Horizontal Rule and Cell Prompt lose their Calibri, Consolas, `w:sz`, `w:spacing`,
> `w:ind` and border `w:sz` values; the design writes each. Since C140 no style holds a weight, keep,
> space or alignment that layer 0's style of the same name sets: Heading 1–6 keep only `outlineLvl`,
> Definition Term only `<w:spacing w:before="0"/>`, Definition and Callout Title nothing of their own,
> and the design writes `w:keepLines` for `keep_with_next` as well as `keep_together` (TOC Heading gains
> it). The skeleton stays: names, ids, `basedOn`, `next`, `link`, the `keepNext` and `keepLines` no
> layer-0 key sets (Title, Subtitle, Author, Abstract Title, Table Caption, Captioned Figure, Cell
> Prompt), `outlineLvl`, `wordWrap`, `noProof`, the border and shading carriers, Normal Table's
> 108-twip cell margins (an equation's frame and a `custom-style` table), Figure's and Equation's
> centring, Equation's single line, Definition Term's zero space before, and Horizontal Rule's exact
> 1 pt line at `sz` 2, which carries its stroke. §2.2's `rPrDefault`, `pPrDefault`, fonts H
> and M, and §2.3's sizes, spaces and fonts record pandoc's look, which the asset held until D72, and
> its headings', Definition Term's, Definition's and Callout Title's keeps, weights and spaces, which
> it held until C140. A reference document's own styles and section still win (§6.3, design.md §7.3).
>
> The values the spec fixes for every format, `design::CONSTANTS` (D72, C134; design.md §3.3), are
> read in twips and half points where Word held its own literals: a border's unset width
> (`design.rs`), the error output's rule and tint and the line-number column's digits and gap
> (`code.rs`), and the furniture rule's gap (`furniture.rs`). The output is the same bytes.

### 2.3 Vocabulary (pandoc's names; writer's own marked †). `sp a/b` = `w:spacing before/after` (twips), `sz` half-points
| w:name | styleId | type | basedOn | next | link | custom | pPr / rPr / tblPr |
|---|---|---|---|---|---|---|---|
| Normal | Normal | p | — | — | — | | default, qFormat |
| Body Text | BodyText | p | Normal | — | BodyTextChar | | sp 120/120; qFormat |
| First Paragraph | FirstParagraph | p | BodyText | BodyText | — | ✓ | qFormat |
| Compact | Compact | p | BodyText | — | — | ✓ | sp 36/36 (the design's since T114: sp 110/110 from `[design.styles.Compact] space_before`/`space_after` 0.5em, the cells' y inset, and jc left, C33: a table cell's paragraph, design.md §0.4) |
| List Item † | ListItem | p | BodyText | — | — | ✓ | sp 0/55; `w:after` written from `[design.lists] tight_spacing` (T112, design.md §0.4) |
| Title | Title | p | Normal | BodyText | TitleChar | | keepNext keepLines, jc center, sp 240/120; font H, sz 52 (colour: the document default's `colors.text`) |
| Subtitle | Subtitle | p | Title | BodyText | SubtitleChar | | sp 0/120; sz 30 |
| Author | Author | p | Title | BodyText | — | ✓ | sp 0/0; Calibri, sz 24 |
| Date | Date | p | Title | BodyText | — | | sp 0/240; Calibri, sz 22 |
| Abstract Title | AbstractTitle | p | Normal | Abstract | — | ✓ | keepNext, jc center, sp 240/60; b bCs, sz 20 |
| Abstract | Abstract | p | Normal | BodyText | — | ✓ | ind left 720 right 720, sp 60/120; sz 20 |
| Bibliography | Bibliography | p | Normal | Bibliography | — | | sp 0/120 (the design's since T115: sz 21, sp after 158 from `[design.styles.Bibliography]` 0.95em and 0.75em, the line inherited; its `indent.hanging`, 420 twips, is each entry's direct `w:ind` and label tab, §4.14) |
| heading 1 … heading 6 | Heading1 … Heading6 | p | Normal | BodyText | Heading*N*Char | | keepNext keepLines, outlineLvl N−1, sp 360/120, 280/80, 240/60, 200/40 (4–6); b bCs (3–6); font H (1–2) else Calibri; sz 36, 30, 26, 24, 22, 22; uiPriority 9, qFormat; jc left under `text.justify` where the design's style sets no `align` (D64, C104) |
| Title Char, Subtitle Char, Heading 1 Char … Heading 6 Char | TitleChar, SubtitleChar, Heading1Char … | c | Default Paragraph Font | — | the paragraph style | | the paragraph style's rPr |
| Block Text | BlockText | p | BodyText | BodyText | — | | pBdr left single sz 18 space 8 color `border`; color `muted` (the design's since T112: sz 12 space 12, the 13.75 pt gap less Word's 1.4 pt border offset in whole points, ind left 305 right 0, design.md §0.4 D26) |
| Footnote Text | FootnoteText | p | Normal | FootnoteText | — | | sp 0/60; sz 18 szCs 18 (the design's since T115, C49: sz 20 from 0.9em, sp before 110 = `[design.footnotes] gap`, after 0, no `w:line`; its `indent.first_line` is the first paragraph's direct `w:firstLine`, §4.8) |
| Footnote Block Text | FootnoteBlockText | p | FootnoteText | FootnoteText | — | | ind left 480 right 480 (the design's since T115, C52: Block Text's border, colour and side indents at Footnote Text's size) |
| Definition Term | DefinitionTerm | p | Normal | Definition | — | ✓ | keepNext keepLines, sp 0/0; b bCs |
| Definition | Definition | p | Normal | — | — | ✓ | ind left 360, sp before 0 (the design's since T112: ind left 330, sp before 55) |
| Caption | Caption | p | Normal | — | — | | — (the design's since T110, design.md §8.5; until then sp 60/120; i iCs, sz 20, color 59636E) |
| Table Caption / Image Caption | TableCaption / ImageCaption | p | Caption | — | — | ✓ | keepNext / — (the design's centring since T110) |
| Figure / Captioned Figure | Figure / CaptionedFigure | p | Normal / Figure | — | — | ✓ | jc center (spaces and single line spacing the design's since T110) / keepNext |
| TOC Heading | TOCHeading | p | Heading1 | BodyText | — | | outlineLvl 9 |
| toc 1 … toc 6 | TOC1 … TOC6 | p | Normal | BodyText | — | | ind left (N−1)×240, sp 0/60; suppressAutoHyphens (C102); uiPriority 39; jc left under `text.justify` (C103) |
| Source Code | SourceCode | p | Normal | — | — | ✓ | wordWrap off; font M, sz 20 (the design's since T113, design.md §0.4: pBdr left and right single sz 2 space 8 and shd clear, both in `[design.code] background`, sp 0/253 line 309 auto, ind left 190 right 190; DejaVu Sans Mono sz 19; the box's top and bottom are direct, §4.6) |
| footer | Footer | p | Normal | — | — | | sz 18, color `muted` (no `jc` since T117, D51: the furniture's lines write their own) |
| Default Paragraph Font | DefaultParagraphFont | c | — | — | — | | default, semiHidden, unhideWhenUsed, uiPriority 1 |
| Body Text Char | BodyTextChar | c | DefaultParagraphFont | — | BodyText | | — |
| Verbatim Char | VerbatimChar | c | DefaultParagraphFont | — | — | ✓ | font M, noProof (T118), sz 20 szCs 20, shd clear (the design's: fill `[design.code] background`, T113 C15; no padding, square; Word shades the line's tallest ascent to its deepest descent, Libertinus Serif 11 pt's on a body line, not the run's own: case-l's LH1 400.60..413.20 against DejaVu Sans Mono 10 pt's 401.12..412.76, T113's Word record) |
| Section Number | SectionNumber | c | BodyTextChar | — | — | ✓ | — |
| Footnote Reference | FootnoteReference | c | BodyTextChar | — | — | | vertAlign superscript (the design's since T115, C45, D36: sz 14 from 0.65em and a `w:position` raise, `[design.footnotes] raise` at the body's size, 6 half points at 11 pt, in place of `vertAlign`, which would shrink the run again; no colour, C44) |
| Subcaption † | Subcaption | c | DefaultParagraphFont | — | — | ✓ | none in the asset; a notebook panel's subcaption run (a `subcaption` span), its look `[design.styles.Subcaption]`'s (0.85em, 9.5 pt at 11 pt; design.md §0.4, D70) |
| Hyperlink | Hyperlink | c | BodyTextChar | — | — | | noProof (C101, D65), color `link`, u single while `links.underline` |
| Normal Table | TableNormal | t | — | — | — | | default, semiHidden, unhideWhenUsed, uiPriority 99; tblInd 0 dxa; tblCellMar top 0, left 108, bottom 0, right 108 (dxa; kept by T114: an equation's numbered frame, §4.10, and a `custom-style` table use it) |
| Table | Table | t | TableNormal | — | — | | qFormat; until T114 tblBorders top + bottom single sz 8 color `text`; tblStylePr firstRow: rPr b bCs, tcPr tcBorders bottom single sz 4 color `text`, vAlign bottom. Since T114 the asset holds the name alone and `paint_table` (src/docx/design.rs) writes `[design.table]` (`TableLook`, src/docx/tables.rs; layer 0's where the design sets none): tblBorders top + bottom single sz 12 (`rules.outer` 1.5 pt) color `rule_color` (`text`), tblCellMar top 0, left 143, bottom 0, right 143 (`inset_x` 0.65em; the y inset is Compact's spaces), tblStylePr firstRow: rPr b bCs (`header_weight` 600 and up), tcPr tcBorders bottom single sz 6 (`rules.header` 0.75 pt), shd clear of `header_fill` when set; no vAlign (C32: header cells top-aligned) |
| 31 token styles | = name | c | DefaultParagraphFont | — | — | ✓ | none in the asset; the design's syntax theme gives each the look of one scope (§2.4, T113) |
| Callout † | Callout | p | BodyText | — | — | ✓ | pBdr left single (the design's since T113: sz 22 space 11 color `callout.other`, from `[design.callout] border_width` and the side padding less Word's 1.4 pt, ind left 308 right 253; the spaces are direct, §4.7) |
| Callout Note/Tip/Important/Warning/Caution † | CalloutNote … | p | Callout | — | — | ✓ | pBdr left single (the design's: Callout's, color `callout.<kind>`; with `[design.callout] fill` above 0 shd clear of that tint of the kind's colour over `background`; none at layer 0) |
| Callout Title † | CalloutTitle | c | DefaultParagraphFont | — | — | ✓ | b bCs (the design's: font H; its space after is the title paragraph's direct `w:after`, §4.7) |
| Equation † | Equation | p | Normal | — | — | ✓ | jc center, line 240 auto (the design's since T113: sp 330/330) |
| Horizontal Rule † | HorizontalRule | p | Normal | — | — | ✓ | pBdr top single sz 6 space 0 color `border`, sp 120/100 line 20 exact; sz 2 (T112: an exact 1 pt line under the stroke; the design writes sp 440/420, its space after less the line) |
| Cell Prompt † | CellPrompt | p | Normal | — | — | ✓ | keepNext; font M, sz 18, color `muted` (the design's since T113: sp 0/253, line 330 auto, the body's 1.6 over DejaVu Sans Mono's single line; DejaVu Sans Mono sz 17) |
| Cell Output † | CellOutput | p | SourceCode | — | — | ✓ | — (Source Code's box; an error or stderr output's box is direct, §4.7) |
| Code Line Number † | CodeLineNumber | c | DefaultParagraphFont | — | — | ✓ | — (the design's: color `muted`; the code's font and size from the paragraph) |
| Heading 1 Unlisted … Heading 6 Unlisted † | Heading1Unlisted … Heading6Unlisted | p | Heading*N* | BodyText | — | ✓ | outlineLvl 9 (body text: out of Word's TOC, §4.4) |

`custom ✓` = `w:customStyle="1"`. Borders: `w:val`, `w:sz` (eighths of a point), `w:space`, `w:color`; shading `<w:shd w:val="clear" w:color="auto" w:fill="…"/>`.
A colour in backticks is a `[design.colors]` token (T111, R13 §3.4 M8, §4.2): the asset names no palette colour, and
`docx::design`'s `PALETTE` table writes each (style, property) from the design, layer 0's for an undeclared design
(design.md §7.1). Since T113 no colour stays literal: the token styles' looks come from the design's syntax theme (§2.4),
the callouts have no fill unless `[design.callout] fill` is above 0, and the code box's colours are `[design.code] background`,
`highlight` and `error` (§4.6, §4.7).

### 2.4 Token styles (T04) and the syntect mapping (T40; `src/docx/code.rs` since T113)
The 31 ids (pandoc's vocabulary): KeywordTok, DataTypeTok, DecValTok, BaseNTok, FloatTok,
ConstantTok, CharTok, SpecialCharTok, StringTok, VerbatimStringTok, SpecialStringTok, ImportTok,
CommentTok, DocumentationTok, AnnotationTok, CommentVarTok, InformationTok, WarningTok, OtherTok,
FunctionTok, VariableTok, ControlFlowTok, OperatorTok, BuiltInTok, ExtensionTok, PreprocessorTok,
AttributeTok, RegionMarkerTok, AlertTok, ErrorTok, NormalTok. The asset gives them no `w:rPr`
(T113, C18; pandoc's literal colours until then). A style is written when a run uses it, and its
`w:rPr` is the look (`w:color`, `w:b`, `w:i`, `w:u`) that the design's syntax theme
(`[design.code] theme`, layer 0's InspiredGitHub, `src/syntax.rs`; design.md §0.4) gives one
representative scope, `TOKEN_LOOKS` in `src/docx/code.rs`: KeywordTok `keyword`, ControlFlowTok
`keyword.control`, OperatorTok `keyword.operator`, ImportTok `keyword.control.import`, DataTypeTok
`storage.type`, FunctionTok `entity.name.function`, BuiltInTok `support.function.builtin`,
AttributeTok `entity.other.attribute-name`, ConstantTok `constant.language`, DecValTok, BaseNTok
and FloatTok `constant.numeric`, CharTok `constant.character`, SpecialCharTok
`constant.character.escape`, StringTok, SpecialStringTok and VerbatimStringTok `string`,
CommentTok, DocumentationTok, CommentVarTok, InformationTok and WarningTok `comment`, ErrorTok and
AlertTok `invalid`; AnnotationTok, PreprocessorTok, VariableTok, OtherTok, ExtensionTok,
RegionMarkerTok and NormalTok none (the code's own look). A foreground equal to the theme's own is
no colour: the run keeps `colors.text`, as Typst leaves such a token uncoloured (C17). A run whose
own scope stack looks different from its style's carries the difference as direct `w:color`,
`w:b`/`w:b w:val="0"`, `w:i`/`w:i w:val="0"` or `w:u` (C18), so that every run has the look HTML
and the PDF give it.

Syntax = `html::highlight::resolve_syntax(lang, plain)` over `html::highlight::SYNTAXES`
(html-output.md §1.5: aliases; `None`, `.plain`, `text|plain|txt|none|output|ps1|powershell` →
`Plain`; `syntax::alias` first, design.md §0.4); `Plain`, `Unknown` and a design whose
`[design.code] theme` is `"none"` → §4.6's unhighlighted form, no diagnostic. With `Syntax(s)`: per
line (`LinesWithEndings`) `ParseState::parse_line` → `ScopeRegionIterator`, one `ScopeStack`
carried across lines. A region's style: walk its stack from the innermost scope outwards; the
first scope that some row's prefix matches (`Scope::is_prefix_of`, rows tried in order) decides; no
match → NormalTok. A parse error on any line → the whole block unhighlighted, as in HTML.
`SCOPE_TOKENS` lives in `src/docx/code.rs` (T40; `src/docx/body.rs` until T113):
```rust
pub const SCOPE_TOKENS: &[(&str, &str)] = &[("comment.block.documentation","DocumentationTok"),("comment.line.documentation","DocumentationTok"),
 ("comment","CommentTok"),("string.regexp","SpecialStringTok"),("constant.character.escape","SpecialCharTok"),("constant.character","CharTok"),
 ("string","StringTok"),("constant.numeric.float","FloatTok"),("constant.numeric.integer.hexadecimal","BaseNTok"),("constant.numeric.integer.octal","BaseNTok"),
 ("constant.numeric.integer.binary","BaseNTok"),("constant.numeric","DecValTok"),("constant","ConstantTok"),("keyword.control.import","ImportTok"),
 ("keyword.control.include","ImportTok"),("meta.import","ImportTok"),("meta.preprocessor","PreprocessorTok"),("keyword.control.directive","PreprocessorTok"),
 ("keyword.control","ControlFlowTok"),("keyword.operator","OperatorTok"),("keyword","KeywordTok"),("storage.modifier","KeywordTok"),("entity.name.tag","KeywordTok"),
 ("meta.annotation","AnnotationTok"),("meta.decorator","AnnotationTok"),("storage.type.annotation","AnnotationTok"),("storage.type","DataTypeTok"),
 ("entity.name.type","DataTypeTok"),("entity.name.class","DataTypeTok"),("support.type","DataTypeTok"),("support.class","DataTypeTok"),
 ("support.function.builtin","BuiltInTok"),("support.function","FunctionTok"),("entity.name.function","FunctionTok"),
 ("entity.other.attribute-name","AttributeTok"),("variable","VariableTok"),("invalid","ErrorTok")];
```

## 3. Numbering — T04 (`src/docx/numbering.rs`, `assets/docx/numbering.xml`)
Two abstract definitions, both `<w:multiLevelType w:val="multilevel"/>`. The asset holds their
shells; since T112 the nine levels `ilvl` 0–8 are generated from `[design.lists]` (design.md §0.4,
R13 §3.4 M11; `ListGeometry`, I = `indent`, G = `marker_gap` in twips, an unset key layer 0's):
`<w:lvlJc w:val="right"/>`, `<w:pPr><w:tabs><w:tab w:val="num" w:pos="{I×(ilvl+1)}"/></w:tabs><w:ind
w:left="{I×(ilvl+1)}" w:hanging="{G}"/></w:pPr>`, `<w:suff w:val="nothing"/>` when G is 0, and no
`w:rPr`, so the marker is in the paragraph's font (C2). At layer 0 I = 605 and G = 165.
- `w:abstractNumId="991"`, `<w:nsid w:val="0000A991"/>`, bullets: `numFmt bullet`, `lvlText` the
  design's bullet for `ilvl`, cycling (•, ◦, ‣ at layer 0; D24).
- `w:abstractNumId="99411"`, `<w:nsid w:val="00A99411"/>`, `<w:start w:val="1"/>`, `numFmt decimal`, `lvlText` `%{ilvl+1}.`.
```rust
pub struct Numbering { /* reference XML kept, next numId, writer's <w:num>s, the geometry */ }
impl Numbering { pub fn builtin(lists: &Lists) -> Numbering;
    pub fn from_reference(numbering_xml: Option<&str>, lists: &Lists) -> Result<Numbering>;
    pub fn geometry(&self) -> &ListGeometry;
    pub fn bullet(&mut self) -> u32;  pub fn ordered(&mut self, start: u64) -> u32;  pub fn to_xml(&self) -> String; }
```
numIds count from 1001, one per `Block::List` (nested lists get their own), in emission order;
`bullet` points at 991; `ordered` at 99411 with `<w:lvlOverride w:ilvl="L"><w:startOverride
w:val="{start}"/></w:lvlOverride>` for L = 0…8. With a reference: its `numbering.xml` root start tag and every child are kept
verbatim except `w:abstractNum` with `abstractNumId ≥ 990` and `w:num` with `numId ≥ 1000`
(pandoc's filter); output order is `numPicBullet*`, kept abstractNums, writer's two, kept nums,
writer's nums, `numIdMacAtCleanup?`. No reference numbering → writer's root with `xmlns:w` only.
`numbering.xml` is always written (with no `w:num` when there are no lists).

## 4. Body mapping — T40, T41, T42

### 4.1 Paragraph styles by context (T40)
Within one block sequence (document body, list item, quote, callout, div, footnote, cell, abstract),
ignoring `Raw` blocks, a `Paragraph` is **First Paragraph** when it has no preceding sibling or that
sibling is not a `Paragraph`, else **Body Text**. The container stack (§1.1) decides first, walked
from the innermost entry outwards: `Style(id)` → that style; `Footnote` → Footnote Text;
`TableCell` → **Compact**; `TightList` and `LooseList` are skipped, and when the walk ends
without a decision a list it passed gives **List Item** when the innermost of them is a
`TightList` (T112; **Compact** until then; a tight list inside a callout keeps the callout
style); a loose list's paragraphs, in a tight item too, are First Paragraph and Body Text. `Style`
entries: `BlockQuote` → Block Text (Footnote Block Text inside a footnote); abstract → Abstract;
`Callout` → `Callout <Kind>`; `Div` with `custom-style` → that style (`custom(name, Paragraph,
None)`); definition bodies → Definition; bibliography → Bibliography.
Headings, code, captions, figures, equations and cells keep their own styles. Empty paragraphs
(no inlines) are not emitted. A paragraph whose only inline is `Math` gets a trailing run
`U+200B` (pandoc #11674). Between two sibling `w:tbl` elements an empty `<w:p/>` is emitted; a
body, footnote or cell whose last element would be a `w:tbl` gets a trailing `<w:p/>`. Since T114
(C38) that paragraph is a separator: `<w:p><w:pPr><w:spacing w:before="{space − 14}" w:after="0"
w:line="14" w:lineRule="exact"/><w:rPr><w:sz w:val="2"/><w:szCs w:val="2"/></w:rPr></w:pPr></w:p>`,
Word's least exact line (0.7 pt) under a space before that make up `space` twips together: the larger
of the two tables' spaces (`[design.table] space_after` and `space_before`, 330 twips at layer 0)
between two tables, 0 (the line alone) at the end of a body, footnote or cell (§4.12). A table that
opens the document gets one before it too, holding its space before (design.md §0.3 "Page tops"):
`space_before`, or the space before of the design div that the table opens; none when that space is
0 (a quote's).

> **Contract change (coordinator, 2026-11-01):** the `Div` entry becomes: `Div` for which
> design.md §8.2's `style_for` selects a design style → that style (`custom(name, Paragraph,
> None)`, which finds the generated definition), by `custom-style` **or** by class; otherwise a
> `Div` with `custom-style` → that style as today (T85).
>
> **Element styles (D72, C133; design.md §8.1, §8.2).** Neither path takes one of
> `design::ELEMENT_STYLES` (`Source Code`, `Verbatim Char`, `Cell Prompt`, `Equation`, `Callout`,
> `Callout Title`, `Footnote Text`, `Footnote Reference`, `Bibliography`, `Subcaption`): `style_for`
> skips them and the `custom-style` path reads `design::custom_style`, so such a div's paragraphs
> are body paragraphs and Word writes no `… Paragraph` twin of a character style for it, as HTML
> and the PDF do; `writer check` warns (`design-style-reserved`).

> **Contract change (T117, 2026-12-02; R13 D44–D52, C69, C70, C74, C77, C78; design.md §0.4, §7.4, §8.2, §8.5).**
> - **Div classes.** Layer 0's `center`, `left`, `right`, `small` and `large` are design styles (custom paragraph
>   styles of `w:jc` or `w:sz` alone), so `::: center` selects `center` by class as above; a div takes one style, the
>   first that names one (D49).
> - **Inherited alignment and size (C69).** `BodyState` keeps a stack (`looks`) of the `w:jc` and half-point size
>   that the open design divs and quotes set. A paragraph whose own style chain, short of `Normal`, `Body Text` and
>   `Footnote Text`, sets no `jc` gets the innermost container's as a direct `w:jc`, code (`Source Code` and `Cell
>   Output`) excepted; a heading (`Heading 1`–`6`, their Unlisted variants, `TOC Heading`) counts its own `jc` only
>   when its design style sets `align`, and takes the innermost container's that is not `both`, so it follows a
>   centred or right-aligned div and is never justified (follow-up to T118 and T119, D64, C104); a table cell keeps
>   its column's `jc` and takes the size. One whose chain sets no size gets the
>   size on its mark `w:rPr` and on each run whose character style sets none. In a note, a div whose style only
>   aligns or sizes keeps `Footnote Text` and takes both as direct formatting. No other text key is inherited
>   (design.md exception 43); OMML runs and a footnote mark's `w:position` keep the body's size. A display equation
>   in a div of layer 0's classes keeps `Equation` as its style, with its spaces, and takes the stack's alignment and
>   size where `Equation` sets none; only a `custom-style` div that names no design style, or a spaced design div,
>   gives it the div's style (T42, C74).
> - **Edges of a spaced div (C74).** A heading, a rule or code that opens or closes a design div with a space key
>   takes the div's space as a direct `w:before` or `w:after`, as a quote's do (§4.3; `quote_top`, `quote_bottom`
>   for every styled div), and the div's first or last own paragraph after or before it takes the space between.
>   Since D73 so does a figure's caption, image or code, a callout, a term or display math that opens it at any
>   depth (C147; §4.3's container row).
> - **Keeps (D44, D47, C70).** A design div style's definition carries no `w:keepNext` or `w:keepLines` (other
>   vocabulary styles keep theirs). While a block whose style has a keep key is open (a div, a quote or a callout; `keeps`
>   frames, innermost last), every paragraph that starts gets `w:keepLines` and `w:keepNext` in its `w:pPr`,
>   whatever its style and depth; when the outermost frame closes, its last paragraph, or every paragraph of its last
>   table row, loses its direct `w:keepNext` unless that block keeps with the next (a heading's style keeps its own,
>   so a block that ends with a heading stays with the next). `Block Text` and `Callout` carry no keep in their
>   definitions either: their keep keys are the quote's or the callout's. Table rows written inside a frame get
>   `<w:trPr><w:cantSplit/></w:trPr>`, and a head row `w:keepNext` on its paragraphs when a row follows; a listing
>   figure's caption gets `w:keepNext` (a table's caption has it from `Table Caption`), and an equation inside a
>   frame keeps with the next.
> - **Faces (C77, C78, D52).** Every style, run and furniture line that sets a weight is looked up among the family's
>   readable faces (design.md §7.4 "Faces"): `w:rFonts` names the design's family, or the face's own name ID 1 where it
>   is not the regular face's (Source Sans 3 at 600: "Source Sans 3 SemiBold"), and `w:b`/`w:i` are the face's own
>   bits, `<w:b w:val="0"/>` included. It reaches the title block's name, the caption label, the head rows and
>   header cells (§4.12), Strong inside a looked-up face, at 300 heavier (C78), and Emph inside it, at the same weight
>   in italic, named where `w:i` on the face around cannot reach that italic face. A family without a readable file,
>   or a variable face, keeps the family name and `w:b` from 600 (D52).

### 4.2 Inlines → runs (T40, `src/docx/inline.rs`)
| Inline | XML |
|---|---|
| `Text` | `<w:r>[rPr]<w:t xml:space="preserve">…</w:t></w:r>`; `\t` → `<w:tab/>`, `\n` → space; adjacent runs with identical rPr merge |
| `Emph`/`Strong`/`Strikeout`/`Underline`/`SmallCaps`/`Subscript`/`Superscript` | rPr `i iCs` / `b bCs` / `strike` / `u single` / `smallCaps` / `sz szCs` and `position`, accumulated through nesting. A script (T118, D54) takes `text.script_size` of the size of the text around it (the run's own, its character style's, its container's, else its paragraph style's: Compact in a table cell) and moves up by `text.superscript_raise` or down by `text.subscript_lower` of that size, each rounded half up to 0.5 pt (`Raise::at`, `design::script`); never `w:vertAlign`, which would set the font's own script size and offset. At layer 0's sizes: body, quote and cell 14 / +6 / −3 half points, Heading 1 27 / +10 / −6, Heading 2 21 / +8 / −5, Heading 3 17 / +7 / −4, a note 13 / +5 / −3 |
| `Code` · `Math` | rStyle Verbatim Char (text as `Text`) · §4.15 |
| `Link` (url not `#…`) | `<w:hyperlink r:id="{rel}" [w:tooltip="{title}"] w:history="1">` + runs with rStyle Hyperlink |
| `Link` (`#x`) | `<w:hyperlink w:anchor="{resolve::anchor(x)}" w:history="1">` + runs in rStyle Hyperlink; no bookmark → §4.9 |
| `Image` · `FootnoteRef` · `Ref`, `Cite` | `image_run` (§4.16) · `NOTEREF` field (§4.8) · §4.9 |
| `Footnote` | `<w:r><w:rPr><w:rStyle w:val="{Footnote Reference}"/></w:rPr><w:footnoteReference w:id="{id}"/></w:r>` (§4.8; nested in a footnote: hoisted, §4.8) |
| `LineBreak` / `SoftBreak` | `<w:r><w:br/></w:r>` / a space |
| `Span` | `custom-style` pair → rStyle `custom(name, Character, None)`; class `highlight` → run shading `<w:shd w:val="clear" w:color="auto" w:fill="{colors.highlight}"/>` (T118, D55); `id` → bookmark around its runs (so do `Code`, `Link`, `Image` with an `id`, §4.9) |
| `Raw { format: "openxml" }` | inserted verbatim inside the paragraph (§4.7 check); other formats dropped |

The innermost character style wins (Code → Verbatim Char, Link → Hyperlink, Span, Callout Title);
direct flags accumulate.

### 4.3 Blocks (T40 unless noted)
| Block | DOCX |
|---|---|
| `Heading` · `Paragraph` · `List`, `DefinitionList` · `CodeBlock` · `Callout`, `Cell` | §4.4 · §4.1 · §4.5 · §4.6 · §4.7 |
| `Figure` · `Table` · `Toc` · `Bibliography` (T41) · `Math` (T42) | §4.10 · §4.12 · §4.13 · §4.14 · §4.15 |
| `BlockQuote`, `Div` | children in the §4.1 container (a quote is a div of Block Text, so its style's spaces are its outer spaces, design.md §8.5; T112, C9; a heading or a rule that is a quote's first block gets a direct `w:before` of Block Text's space before, and one that is its last block a direct `w:after` of Block Text's space after, less a rule's exact line, in place of its own style's, as HTML's `blockquote > :first-child` and `:last-child` and the PDF's block drop a child's spaces at the quote's edges; since D73 whatever else opens a quote or a spaced design div at any depth with a paragraph of its own style or a callout (a figure's caption, image or code, a callout's title, a definition list's first term, display math) takes the container's space before in place of its own, the outermost container's where several open together, and a div that writes nothing (`design::holds_nothing`, a raw block for another format included) is no first or last block (`first_leaf`, `top_block`, C141, C147; design.md exception 52 retired); since D71 any other last block of a quote or a spaced design div, at any depth (a list's or a definition list's last paragraph, an image figure's caption, a nested container's last), ends with the container's space after as a direct `w:after` where its own differs, a callout's last paragraph with its bottom padding plus that space, a rule at any depth with that space less its exact line (C137), and after a table the next paragraph holds it (`container_bottom`, C129, design.md §0.3); a quote in a quote has a direct `w:ind` left one Block Text inset further, 610 twips at layer 0, C5); a `Div`/`Callout`/`Cell`/`CodeBlock`/bare `Table` with `attrs.id` gets a block-level bookmark (`w:bookmarkStart` before its first element, `w:bookmarkEnd` after its last; pandoc's `wrapBookmark`) |
| `Raw` | `openxml`: verbatim at block level (§4.7); others dropped (`check` reports `raw-skipped`) |
| `ThematicBreak` | `<w:p><w:pPr><w:pStyle w:val="{Horizontal Rule}"/></w:pPr></w:p>`; when the style has an exact line (`w:lineRule="exact"`) and the next paragraph's space before (direct, else its style's) is larger than the rule style's space after, that paragraph gets a direct `w:before` of its space before less the line, at least the rule's space after: Word adds the line to the larger of the two spaces (design.md §0.4, Rules; T112). The rule's space after is its direct one where it has one (a quote it ends), and the paragraph's space before is, after a design div's first paragraph, the div's inner one (`space_div`); a div paragraph whose only direct spacing is that `w:before` stays one of the div's paragraphs, which `space_div` spaces and which keeps that `w:before`. A table, a raw block or the end of the block sequence after the rule clears it |
| `PageBreak` | A break with no rendered block after it, or inside a list item, a quote, a callout, a figure, a definition list, a footnote, the abstract or a div the PDF makes a block, never reaches the writer: the pipeline removes it (`page-break-trailing`, `page-break-in-container`; design.md D66, D67). A break whose remaining siblings are only divs written beside the title (§8.6) writes nothing (C99). A break that opens the body, with nothing written before it (no title block, and no block shown, an empty contents included, design.md D68), is the break paragraph below, which makes a blank first page as the PDF and HTML do (design.md C114): `w:pageBreakBefore` on the first paragraph would be ignored. Otherwise, before a non-empty `Paragraph` or a `Heading` (`Raw` blocks of other formats in between write nothing and are skipped, as are divs written beside the title, design.md §8.6): `<w:pageBreakBefore/>` in that paragraph's `w:pPr`, which Word ignores when the paragraph already starts a page; before anything else, or at the end of a block sequence: `<w:p><w:r><w:br w:type="page"/></w:r></w:p>`. Word renders a break paragraph that lands at the top of a page as a blank page, so a break after content that exactly fills its page, such as a TOC, must not be a paragraph |

### 4.4 Title block and headings
Before the body, from `DocMeta` (plain text runs; DocMeta strings are not Markdown): `Title`,
`Subtitle`, one `Author` paragraph per author (`name`, then `<w:br/>` + affiliation, then
`<w:br/>` + email as a `mailto:` hyperlink without the Hyperlink style, so it keeps the line's look (T111,
R13 D20), then `<w:br/>` + id as plain text (T118, D57), each when present; the affiliation, the email and
the id take the contact look, `affiliation_size` and `affiliation_color`, and so does the paragraph mark
when any of them ends the paragraph), `Date`, then, when `abstract_` is
`Some`, an `Abstract Title` paragraph (`meta.vars["abstract-title"]` when a string, else
`term(&lang, Term::Abstract)`, html-output.md §1.3) and the abstract's blocks in the Abstract container.
When there is a `Title`, each top-level body `Div` whose design style has a frame with
`anchor = "title"`, written by writer rather than taken from a reference document, is written
right after it, before `Subtitle`, and not again in the body (design.md §8.6; the style's
`w:framePr` floats it beside the title). Its footnotes are numbered before the abstract's and the
body's (§4.8).
A `Heading` is `<w:p>` with pStyle `heading N`, except a heading that `resolved.toc` omits (inside
`meta.abstract_`, or class `notoc`/`unlisted`; references.md §4.8), which uses pStyle
`ensure("Heading N Unlisted", Paragraph)` (§2.3): the TOC field's `\o` lists only the built-in
heading styles and `\u` only outline levels 1–9, so Word's update leaves it out as the pre-rendered
entries do (§4.13; LaTeX `\writernotoc`, typst `outlined: false`). Test (T40, `blocks.json`): a
`notoc` level-2 heading and an abstract heading get `Heading2Unlisted` / `Heading{N}Unlisted`.
Inside the heading paragraph, in this order: the label bookmark start
(§4.9; resolve gives every heading an `attrs.id`, which the TOC links to, §4.13), when `number` is
`Some` a run with rStyle Section Number holding the number and a `<w:r><w:tab/></w:r>`, the inline
runs, then the bookmark end.

### 4.5 Lists
Each `List` takes a new numId (`bullet()` / `ordered(start)`); `ilvl` = number of enclosing lists
(capped at 8, deeper → `unsupported-construct`). An item's first `w:p` carries `<w:numPr><w:ilvl
w:val="{ilvl}"/><w:numId w:val="{numId}"/></w:numPr>` (an item starting with a table, or empty, gets
an empty marker paragraph first); its later paragraphs without own numPr get `<w:ind
w:left="{L}" w:firstLine="0"/>`, L = I×(ilvl+1) (§3). A task item (`checked: Some(_)`) has no numPr
(D25): its first paragraph gets `<w:tabs><w:tab w:val="right" w:pos="{L − G}"/></w:tabs>` (L − 1
when G is 0, so that the tab after the box still ends at L) and `<w:ind w:left="{L}"
w:hanging="{I}"/>`, so its first line starts at L − I, the parent's text; inside a style container
L is the container's left plus I×(ilvl+1). It starts with `<w:r><w:tab/></w:r>`, a run `☐` (U+2610)
or `☒` (U+2612) in `<w:rFonts w:ascii="Segoe UI Symbol" w:hAnsi="Segoe UI Symbol"/>` at 4/5 of
the text size (Segoe UI Symbol's line box is taller than the body fonts'; at that size it adds
nothing to Word's), then `<w:r><w:tab/></w:r>`: the box right-aligned G before the text, where a
bullet would be. In an ordered list the item after a task item takes a new `ordered(start + index)`
numId, so it and the items after it keep their own ordinals.

Spaces (T112; design.md §0.4 M4): a tight list's paragraphs take List Item (0, S). The last
paragraph of a tight list at the top level or in a loose list's item gets a direct `w:after` of
P: Body Text's, or the space after of the style container it is in, P itself where P is below S;
the last paragraph of a tight list in a tight item keeps S. A loose list in a tight item keeps
its body paragraphs, so its last one keeps P before the next outer item. Inside a style container (a quote, a
definition, a div, a callout) a list's paragraphs get their spaces as direct formatting and their
numbered paragraphs a direct `w:ind` left of the container's left plus L, hanging G, with a `num`
tab there and the level's own tab cleared (C10). Inside a div of D1's spacing (design.md §8.5) a
tight item keeps List Item's spaces, the list's last item P. A paragraph of another style in a
style container (a term, a description, a rule, code) keeps its style and gets the container's
left as a direct `w:ind` left added to its style's own. Inside a quote (Block Text, Footnote
Block Text; not across a table cell or a cell output), such a paragraph whose style has no
`w:pBdr` along its `basedOn` chain also gets the quote style's `w:left` border as a direct
`w:pBdr`, so Word draws the quote's bar beside it at its own indent; a rule keeps its own top
border and none on the left (design.md §0.4, exception 7).
`DefinitionList`: per item a Definition Term paragraph, then each definition in the Definition container.
Where a block other than a paragraph opens the item's first definition (a quote, a div, a callout, a
list, code, a figure, a heading), the term's `w:after` rises to Definition's space before where its own
is less, as Word has no paragraph of Definition's style there to stand it: the PDF's separator and
HTML's `dd` margin collapse with the description's top (`definitions`, design.md C158).
The last paragraph of a loose list's item or of a definition, the list's last aside, takes at least P, or
Definition's space after, as a direct `w:after` where its own is less (a div that ends the item, C129),
as the PDF's item spacing and HTML's loose `li+li` give the larger; not in a note or a cell
(`item_bottom`, design.md C136). Since D73 whatever block ends it (C151): after a callout the next
paragraph stands the callout's bottom padding and the larger space, after a table the next paragraph
holds it (C38), and a rule's `w:after` is the space less its exact line (C8).

### 4.6 Code blocks (T113: `src/docx/body.rs` `code_block`, `code_lines`; `src/docx/code.rs`)
`code = CodeAttrs::from_attrs(&attrs)` (markdown-dialect.md §4.6); `CodeAttrs` carries no language
(html-output.md Deviations): `lang` = `CodeBlock.lang` (for a cell input, `Some(&cell.language)` when non-empty, else
`None`, as html-output.md §1.9). One paragraph per line (the trailing newline dropped; an empty
block is one empty line), pStyle Source Code (Cell Output inside cell outputs), each with direct
properties that draw `[design.code]`'s box (`CodeBox`, layer 0's value for an unset key; C12,
C14; until T113 one paragraph with `<w:r><w:br/></w:r>` between the lines):
- `w:pBdr`: on every line a left and a right hair line (single, sz 2) in the box's fill, whose
  `w:space` is that side's padding less Word's 1.4 pt border offset in whole points (8 for
  9.5 pt, D26), so that the shading reaches the padding; on the first line `w:top` and on the
  last `w:bottom`, single in the fill, `w:space` = ⌊padding − 0.25⌋ and the rest of the padding
  the stroke's width (9.5 pt: space 9, sz 4). Direct borders on every line keep a block and
  its neighbour out of one Word border group; two adjacent one-line boxes would still have
  equal borders, which Word joins into one box (ECMA-376 §17.3.1.24), so every other box (code,
  a cell's input and outputs, an equation shown as source; `Emitter::alternate_code_box`)
  splits its top and bottom the other way: one point moves from the space to the stroke (9.5 pt:
  space 8, sz 12), the same 9.5 pt outside the text in the fill colour; where the padding is
  under 1.25 pt the right hair line is sz 3 instead. Corners are square (design.md exception 6).
- `w:ind` left and right the side paddings (190 twips at layer 0) inside the text the block
  belongs to; inside a quote or callout the container's bar is the left border instead of the
  hair line, its `w:space` grown by the padding in whole points and the indent with it (C20,
  design.md exception 7). Word still fills the line from 9.40 pt left of the text, as in any
  code box, not from the bar, whatever the bar's `w:space` (case-l's LP1 at `w:space` 22: the
  fill from 15.85 pt, HTML's box from 15.75; docs/dev/docx-validation.md, "T113 Word record").
- `w:spacing w:after="0"` on every line but the last, which keeps the style's (P); a listing
  figure's caption gap and figure spaces on the first and last line (T110).
- `w:keepNext` on line 1 and on line n − 1 of an n-line block (n > 1), so that the first two and
  the last two lines stay together (C26).
- The fill is the style's shading. A block with the class `output-stream-stderr` or
  `output-error` takes the error box (C23): a direct `w:shd` of `colors.error` at 7% over
  `colors.background` (`FBEDED` at layer 0) and, as its left border, a 1.5 pt rule (sz 12) in
  `colors.error` with the side padding's space; the text is 1.5 pt further in.

Runs: one run per token region (§2.4) when §2.4's `resolve_syntax(lang.as_deref(),
code.plain)` is `Syntax`, the design's theme is not `"none"` and the block has none of the
classes `output-text`, `output-stream-*`, `output-error`, `output-json` (notebook outputs are
never highlighted); else one run per line without a character style. An `ansi` pair
(notebook-mapping.md §5) gives the runs its colours and effects, without a character style.
Tabs become spaces to stops every 4 columns (`code::expand_tabs`, C25). `.numbered`: `w:ind`
left = the padding + the number column, `w:hanging` = the column, (max(3, digits) + 1.5) ×
DejaVu Sans Mono's digit advance (1233/2048 em) × the code's size, and a left tab at the text;
each line starts with a run in rStyle Code Line Number holding the line number (`start` + index)
right-aligned with spaces to max(3, digits) characters, then `<w:r><w:tab/></w:r>`. `highlight`
lines: the line's shading and side hair lines in `colors.highlight`, a bar across the box (T113;
run shading until then, in FFF3BF before T111).

### 4.7 Callouts, cells, raw XML
`Callout`: Kind = `kind` with its first character uppercased; title = `title` inlines, else
`term(&lang, Term::Note|Tip|Important|Warning|Caution)` for the five kinds, else Kind
(html-output.md §1.4); style `Callout <Kind>` (`ensure` for the five, else `custom(name, Paragraph, Some("Callout"))`). Output: a title paragraph (container style +
`<w:keepNext/>`, runs in rStyle Callout Title), then the blocks in that container. The
paragraphs share the kind style's left border, which Word draws as one bar through their
spacing: from a paragraph's space before less the previous paragraph's space after (none when
that is larger) to the end of its whole space after, whatever the next paragraph's space before
(docs/dev/docx-validation.md, "T113 Word record"). The box's top and bottom padding are direct
spacing (T113, C21), and the spaces around the callout go to its neighbours so that the bar runs
along the padding, as in HTML and the PDF:
- Above: the title's `w:before` is the top padding plus the larger of Callout's space before and
  the previous paragraph's space after (plus a rule's exact line after a horizontal rule, C8),
  its `w:after` Callout Title's space after. A previous paragraph whose space after is smaller
  than Callout's space before takes that as its `w:after` (not after a rule, whose line
  `rule_line_space` shares out, nor across a table: `last_in_flow`). At the top of a quote or
  a spaced design div the container's space before stands in place of Callout's (C147).
- Below: the last paragraph's `w:after` is the bottom padding plus Callout's space after until
  the next paragraph starts; that paragraph then takes the larger of this and its own space before
  (the latter plus the bottom padding where larger than Callout's space after) as its `w:before`,
  and the last paragraph keeps the bottom padding alone (`callout_gap`). Word keeps the larger of
  the two, so the gap is unchanged. A neighbour's own spaces are those it has where it stands:
  inside a spaced design div the div's inner spaces, not its style's outer ones (`own_spacing`,
  design.md C138), once a paragraph or a table has begun the div (C152): a paragraph before the
  div is outside it, and the div's first paragraph keeps the style's space before. A callout that
  ends the body or a footnote keeps the bottom padding alone (`end_callout_space`, from
  `finish_block_sequence`). Before a table, a
  numbered equation's frame or another callout the last paragraph keeps the whole space, and
  the bar runs through it: two adjacent callouts' bars meet (design.md exception 23).

Word's second reading (docx-validation.md, "T113 Word record") puts every bar end beside a
paragraph, a heading, a caption, code or a rule within 0.23 pt of the PDF's and of HTML's after
c (design.md exception 11).

A callout whose last block is a callout keeps the inner bottom padding: the shared last
paragraph's `w:after` is both paddings (plus the outer Callout's space after until the next
paragraph takes it), and a larger space before after it adds both paddings (one per level of
nesting). The inner bar, 15.40 pt in, then runs through both paddings, and the outer bar, a
border of the outer callout's own paragraphs, stops where the inner callout's starts. At the
top of a later page Word drops the title's `w:before`, padding included (design.md exception
23); a `fill` was not read in Word. A code block in the callout draws the
bar as its own left border (§4.6). A list item that starts or ends with a callout carries the
callout's spaces out of the item (C22).
`Cell` (D29, C22): if `show_input` — with `config.notebook.show_prompts` a Cell Prompt paragraph
`In [n]:` (`In [ ]:` without a count) — then the source as a code block in `language`; if
`show_output`, per output (a Cell Prompt `Out [n]:` first for a `Result` with an
`execution_count`, with prompts on) the blocks of `output.pick("docx")`, code blocks in Cell
Output style. Each part is a block P above the next: Cell Prompt has no space before and P after,
and keeps with the next; a code box has P after (§4.6). A stderr stream or an error output is
§4.6's error box (C23). Raw `openxml` (block/inline) must parse as
`<w:body {§1.2 namespaces}>{text}</w:body>` (inline: `<w:p …>`), else it is dropped with `docx-raw-invalid`.

### 4.8 Footnotes (T40, `src/docx/footnotes.rs`)
`word/footnotes.xml` = root (§1.2 namespaces), `<w:footnote w:type="separator" w:id="-1"><w:p><w:r><w:separator/></w:r></w:p></w:footnote>`,
`<w:footnote w:type="continuationSeparator" w:id="0"><w:p><w:r><w:continuationSeparator/></w:r></w:p></w:footnote>`,
then one `<w:footnote w:id="{id}">` per `Inline::Footnote`, ids (`ids.footnote` from 1) in the order
of the `footnoteReference` runs in `document.xml`; Word numbers notes by that order, so `Footnote.number`
is not written. Blocks in the Footnote Text container, the first paragraph starting with
`<w:r><w:rPr><w:rStyle w:val="{Footnote Reference}"/></w:rPr><w:footnoteRef/></w:r><w:r><w:t xml:space="preserve"> </w:t></w:r>`
(an empty Footnote Text paragraph is inserted first when the first block is no paragraph). A
`Footnote` nested in a footnote (e.g. a note citation inside a note, references.md §5.5) is
**hoisted**, since Word cannot nest notes: its `footnoteReference` run goes into `document.xml`
right after its parent's (recursively, in document order), and the parent's text keeps, at its
position, a run in rStyle Footnote Reference holding the nested note's id. Word's numbers then equal
the ids and resolve's `Footnote.number` (cells: when `pick("docx")` is `candidates[0]`); no
diagnostic. A footnote whose `label` is a label (references.md §1.2), or that a `FootnoteRef`
targets, has its reference run wrapped in a bookmark: `resolve::anchor(label)`, else `_Fn{id:06}`. A
`FootnoteRef` (in any part) → the field `NOTEREF {that bookmark} \f \h` whose cached result is one
run in rStyle Footnote Reference holding the target's id (target = the `Inline::Footnote` with the
same `number`; `\f` keeps that style when Word updates the field). Images and links in notes use `footnotes.xml.rels`.

> **Contract change (T115, 2026-11-28; R13 §3.4 M12, D32, D33, C45, C49, C52; its follow-up, 2026-11-29, D36;
> `footnotes::separator`).** The
> separator and the continuation separator are one paragraph each, of the same `w:pPr`, in place of the
> `w:separator` and `w:continuationSeparator` runs: a bottom border of `[design.footnotes] separator`'s width
> (`w:sz` in eighths, 4 at layer 0) and colour (`C8C9C3`, `colors.border`), `w:space` 0; `w:before` = twips of
> `clearance` − 14 − twips of the stroke (196) and `w:after` 0; an exact 14-twip line (Word's
> least) with a one-point mark (`w:rPr` `w:sz` 2); and `w:ind w:right` = the text width − `length` of it, from the
> first section's text width or its column width (6078 at layer 0 on A4 with 25 mm margins; later sections keep it,
> design.md exception 32). Word draws these paragraphs only where settings.xml's `w:footnotePr` names footnotes −1
> and 0 (§6.4); without it Word draws its own 144 pt separator (T115's Word reading). Word adds a paragraph's
> space after to the next one's space before here, so the separator has none and the first note's `w:before` (the
> gap) alone stands between them; above a note continued from the page before Word draws footnote −1 with no space
> below it, and draws the rule 151.00 pt long, 1.30 more than the right indent gives (T115's follow-up Word
> readings, exception 32). The note's first paragraph starts with `<w:r><w:rPr><w:rStyle w:val="{Footnote
> Reference}"/><w:position w:val="5"/></w:rPr><w:footnoteRef/></w:r>`, raised by `[design.footnotes] raise` at
> Footnote Text's size (`design::note_raise`, 2.5 pt at a 10 pt note, D36), then the gap run `<w:r><w:rPr><w:spacing
> w:val="5"/></w:rPr><w:t xml:space="preserve">U+200A</w:t></w:r>`: a hair space whose character spacing tops its
> advance up to the PDF's 0.05 em (`footnotes::number_gap`, from `metrics.toml`'s `hair_space` of the note's family,
> 0.026 em in Libertinus Serif; a family without it takes the whole 0.05 em as spacing: Aptos and Georgia among the
> bundled ones, whose U+200A Word takes from another font, not read). Word applies no character spacing to a
> `w:footnoteRef` run (T115's Word reading), and a zero-width space takes none (its follow-up reading, which read
> this gap 0.44–0.46 pt after one digit and 0.38 after two on writer's own build: design.md exception 35,
> resolved). A mark in a paragraph whose style has another size than the
> body's, a caption's or a note's, has its own `w:position`, the raise at that size where it differs
> (`Emitter::mark_raise`; a table cell's is Compact's, since `table` writes its cells' paragraphs itself). It carries Footnote Text's `indent.first_line` as a direct `<w:ind w:firstLine="200"/>` (D32; the note's
> later paragraphs have none). A note's paragraphs are Footnote Text's `w:before` (the gap) apart (D33); a tight list
> in a note has its items List Item's space apart (`w:before` 55, `w:after` 0 on each item after the first, so the
> paragraph before and after the list keeps the gap), a loose list's items the gap; a quote is Footnote Block Text.
> After a note that ends in a table (§4.12's separator paragraph, `w:before` 0), the next note's first paragraph has
> `w:before` = gap − 14.

### 4.9 Bookmarks, internal links, references, citations (T40; caption bookmarks T41, equation T42)
Bookmark names: labels → `resolve::anchor(label)` (references.md §1.4 is its only definition; of
labels sharing an anchor, resolve's `anchor-collision`, only the first in document order gets a
bookmark); the bibliography heading → `_refs` (§4.14); internal `_Fn{n:06}` (§4.8; on a clash with
a label bookmark append `x` until unique). `w:id` from `ids.bookmark`, one counter for all parts;
start and end in the same part. Where: headings inside the paragraph (§4.4); figures, tables,
listings around the caption's supplement + number (§4.10); numbered equations around the number
(§4.15); unnumbered labelled figures around the whole caption paragraph content; labelled figures
without caption paragraph and other labelled blocks block-level (§4.3); inline `Span`, `Code`,
`Link`, `Image` with `attrs.id` around their runs; footnote reference runs (§4.8). A pre-pass over what will be emitted (cells:
`pick("docx")`) collects the bookmark set and the footnote ids, so links are checked before emission.
`Ref` with `resolved: Some(r)`, `A = resolve::anchor(&r.anchor)`: `<w:hyperlink w:anchor="{A}"
w:history="1">` containing the runs of `r.text` in rStyle Hyperlink (T111, R13 D20: a resolved reference
looks like a link, in `colors.link` and underlined while `links.underline`; before T111 it had no style). `RefForm::Page` (typst's "page N"): inside that hyperlink, `Ref.supplement` `Some(E)`
non-empty → E's runs and a run U+00A0, `Some` empty → nothing, `None` → a run `term(&lang,
Term::Page)` and a run U+00A0; then the field `PAGEREF {A} \h` with the cached result run `?`
(§4.11; Word fills in the page). A `Ref` or `#x` `Link` whose anchor is not in the bookmark set (a label inside
an unpicked cell candidate, an unknown `#x`) renders its runs without hyperlink or field (`Page`:
`r.text`); a `Ref` raises `docx-unknown-anchor`, a `Link` only when `x` is a label or `refs` (else
resolve already raised `link-target-missing`). `resolved: None` (unresolved IR only; resolve turns
failures into references.md §4.7's placeholder `Span`) → text `[?{target}]`. The placeholder `Span` (class
`unresolved-reference`) and an unresolved `Ref` or `Cite` write their runs with `<w:color w:val="{colors.error}"/>`
and, while `links.underline`, `<w:u w:val="single"/>` (T111, R13 D21). `Cite` with
`resolved: Some(c)`: the runs of `c.inlines`; a note citation's `Inline::Footnote` inside them is an
ordinary footnote (§4.8); `c.note` is not read and the emitter never makes footnotes of its own
(references.md §5.5). `resolved: None` → text `[?{key1}; {key2}]`, the placeholder's text.

> **Contract change (T115, 2026-11-28; D34).** Each cited item of `c.inlines` (a `csl-item` span,
> `cite::render::item_key`) is its own `<w:hyperlink w:anchor="{entry_anchor(key)}" w:history="1">` around its runs,
> in the citation's own look (no Hyperlink style: a citation keeps its look, D20), with the affixes and delimiters
> outside it. `entry_anchor(key)` = `resolve::anchor("ref-" + key)`, the bookmark around the runs of that entry's
> paragraph (§4.14), one per entry the document writes. An item whose key has no entry, an item inside a link and an
> item that holds a link or a resolved reference is written unlinked (Word cannot nest `w:hyperlink`;
> `cite::render::holds_link`), as HTML and the PDF do. V09 holds: every anchor names an entry's bookmark.

### 4.10 Figures (T41, `src/docx/{fields,images}.rs`)
| kind | layout |
|---|---|
| `Image` | paragraph Captioned Figure (Figure when neither caption nor number) with the drawing, then the caption paragraph (Image Caption) |
| `Table` | caption paragraph (Table Caption) first, then the table with `<w:tblCaption w:val="{plain caption}"/>` |
| `Listing` | caption paragraph (Caption) first, then the code paragraph |
| `Other` | the body blocks (sub-figures are ordinary figures; their SEQ fields precede the parent's, §4.11 `\r`), then the caption paragraph (Image Caption since T110, as in HTML and the PDF; Caption before) |

With `[design.page] columns` above one, a top-level figure is a one-column section of its own between
the body's sections in columns, so it spans them at the text width (design.md §7.5).

Caption paragraph content (html-output.md §1.6's text): when `number` is `Some`: bookmark start (if
labelled), runs `SUP` and U+00A0, the number fields of §4.11, bookmark end, then (if caption) a run
`resolve::caption_separator(&lang)` and the caption runs; when `number` is `Some` and `[design.caption]
label_weight` is 600 or more, the label runs (`SUP` U+00A0, the number and its field runs, and the
separator up to its trailing spaces) carry `<w:b/>` and the trailing spaces a plain run of their own
(design.md §8.5, T110); when `number` is `None`: the caption runs
(bookmark around them if labelled); no caption and no number → no caption paragraph. `SUP` =
`doc.resolved.labels[id].supplement` for a labelled figure, else `resolve::supplement(kind, &lang)`
(`Image`/`Other` → `LabelKind::Figure`, `Table` → `Table`, `Listing` → `Listing`).

### 4.11 Fields (one builder, `docx::xml::field(instr: &str, result_runs: &str) -> String`, T04; no `w:dirty` anywhere)
Every field is the complex form, one element per run: `<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> {INSTR} </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>{result runs}<w:r><w:fldChar w:fldCharType="end"/></w:r>`.

| use | instruction | cached result |
|---|---|---|
| figure (Image, Other), effective policy `document` | `SEQ Figure \* ARABIC` | the number |
| figure, effective policy `section` | run with the chapter part as plain text, run `.`, then `SEQ Figure \* ARABIC \s 1` | the part after the last `.` |
| Table / Listing | as Figure with identifier `Table` / `Listing` | as Figure |
| numbered equation | `SEQ Equation \* ARABIC` (`\s 1` and the literal chapter part under the effective `section`), wrapped in `(` `)` runs | the number |
| TOC | `TOC \o "1-{depth}" \h \z \u` | the pre-rendered entries (§4.13) |
| TOC entry page | `PAGEREF {resolve::anchor(&entry.anchor)} \h` | empty (no result run) |
| page reference (`RefForm::Page`, after the supplement and U+00A0, §4.9) | `PAGEREF {A} \h` | `?` |
| repeated footnote (`FootnoteRef`, §4.8) | `NOTEREF {bookmark} \f \h` | the footnote's id, run in rStyle Footnote Reference |
| built-in footer | `PAGE` | `1` |

The **effective policy** is resolve's (references.md §2.3, equations alike §2.4): `section` iff
`[numbering] figures = "section"` and `[numbering] headings` is not `Off` (an invalid pattern counts
as on: resolve falls back to `"1.1"`); otherwise `document`, so under `figures = "section"` with
heading numbering off (`numbering-section-without-headings`) the `document` rows apply, without
chapter run or `\s 1`. The chapter part of `"1.2"` is `1`, the counter `2` (split at the last `.`). The SEQ identifier
names the counter references.md keeps per kind (images and Other share `Figure`). Literal chapter
numbers instead of `STYLEREF 1 \s`: see Deviations. **Word's recomputation** (`[docx]
update_fields = true` is the default) numbers SEQ fields in emission order and, with `\s 1`, resets
at every `heading 1` paragraph, numbered or not, but not at a `Heading 1 Unlisted` one (§4.4);
resolve numbers sub-figures after their parent (references.md §2.3) and resets at every numbered
level-1 heading, listed or not. So T41 tracks, per SEQ identifier, the
value Word computes in emission order (previous + 1; 0 after each paragraph with the `heading 1`
style while `\s 1` applies); when it differs from `n` (the counter part of `number`), the
instruction gains `\r {n}` (`SEQ Figure \* ARABIC \s 1 \r 3`) and tracking continues from `n`.
Tests: `numbering.md` under `section` (`fig-int` → `\r 3`); `numbering.md` under `(false, section,
labelled)` (resolve's fallback) writes `SEQ Figure \* ARABIC` with no `\s 1` and no literal chapter
run; a `:::figure` with two sub-figures
(document policy: child `\r 2`, parent `\r 1`, the next figure `\r 4`). `update_fields = true` writes
`<w:updateFields w:val="true"/>` into settings (Word asks once on open and recomputes); `false`
omits it and Word shows the cached values.

### 4.12 Tables (T41, `src/docx/tables.rs`; T114)
`tw` = available width in twips (§4.16). Grid: when every `ColumnSpec.width` is `Some(f)`: `s = Σf`,
column i = `round(f_i × min(1, 1/s) × tw)`, `<w:tblW w:w="{round(min(s,1)×5000)}" w:type="pct"/>`,
`<w:tblLayout w:type="fixed"/>`; otherwise every column `tw / n` (the last takes the remainder) and
`<w:tblW w:w="0" w:type="auto"/>`. `tblPr` = tblStyle (`custom-style` pair of `Table.attrs`, else of
the enclosing `Figure{kind: Table}`'s attrs, where Markdown puts it → `custom(name, Table, None)`;
else `ensure("Table")`), tblW, tblLayout, `<w:tblLook w:firstRow="{head?1:0}" w:lastRow="{foot?1:0}"
w:firstColumn="0" w:lastColumn="0" w:noHBand="0" w:noVBand="0" w:val="{hex4(head?0x20:0 | foot?0x40:0)}"/>`
(pandoc's `0020` for head only), tblCaption (in a Figure with a caption). Rows: head rows (with `<w:trPr><w:tblHeader/></w:trPr>`),
body, foot. Rows follow the HTML model (cells covered by a rowspan from above are absent); the
emitter keeps an occupancy grid: a cell takes the next free column, `colspan > 1` →
`<w:gridSpan w:val>`, `rowspan > 1` → `<w:vMerge w:val="restart"/>` and, in each covered row, a
`<w:tc>` with `<w:vMerge/>` (continue), the same gridSpan and an empty paragraph. A row that leaves
grid columns free is padded with empty `w:tc`s (one empty Compact paragraph each); cells beyond the
grid are dropped with `unsupported-construct` (V15 holds for ragged notebook tables). `tcPr` always has
`<w:tcW w:w="{Σ spanned grid}" w:type="dxa"/>`. Cell content: one Compact paragraph with
`<w:jc w:val="left|center|right"/>` from `cell.align`, else the column's, none for `Default`; in a
right-to-left document `left` and `right` swap, so the text keeps the physical side the PDF and
HTML give it (§6.3, design.md D62); `header: true` cells in body rows get direct `b bCs`.

> **Contract change (T114, 2026-11-28; design.md §0.4, D30, D31, C31–C40):** the table takes
> `[design.table]` (`TableLook::of`, each key the design's, else layer 0's) and the Table style
> carries it (§2.3, `paint_table`); a `custom-style` table keeps its own style and Normal Table's
> margins.
>
> - **Grid (D30, C37).** `tw` is the text width less a container's indent (below). Every column
>   with a width: as before, `tblLayout fixed`, the table their sum wide (at most `tw`). Otherwise
>   no `tblLayout` (Word's autofit shares the columns by content; the grid's equal shares of what
>   given columns leave are a start), a given column's cells `tcW` dxa, the others' `<w:tcW w:w="0"
>   w:type="auto"/>`, and `tblW` by `[design.table] width`: `full` (layer 0) `<w:tblW w:w="5000"
>   w:type="pct"/>`, `content` `<w:tblW w:w="0" w:type="auto"/>`. Read in Word
>   (docx-validation.md, "T114 Word record"): autofit's split puts the columns within 0.28 pt of
>   HTML's and the PDF's wherever no cell wraps (column 2's text at 394.59–394.73 pt beside a long
>   text column, HTML 394.62, the PDF 394.45; 233.77–234.05 between two short ones, 234.02 and
>   233.92), and the rules end at the table's edge (`w:tblInd`, and `w:tblInd` + `w:tblW` within
>   0.15 pt).
> - **Containers (C39).** Inside a list item, a quote, a callout or a design div the table starts
>   at the container's text: `<w:tblInd w:w="{text left}" w:type="dxa"/>` (compatibility mode 15
>   measures it to the cell edge, where the PDF's table and HTML's start), and its `tblW` is in
>   dxa (a percentage is of the whole text width). A quoted table has no bar (design.md
>   exception 7). Read in Word: the cell text at 37.40–37.41 pt in an item, 22.41 in a quote
>   and 22.51–22.62 in a callout, against HTML's and the PDF's 37.40, 22.40 and 22.55.
> - **Head rows (D31, C36).** The Table style's `firstRow` makes the first head row bold and draws
>   the header rule under it. With several head rows the first gets a direct `w:bottom nil`, the
>   others direct `b bCs` and `header_fill`'s `w:shd`, and the last a direct bottom border of
>   `rules.header` (`head_rule`); a table of head rows only ends with the outer rule. A `header:
>   true` cell in a body or foot row is bold by `header_weight` (D31; a `custom-style` table: in
>   body rows, as before). No `vAlign` (C32).
> - **Cell text width.** A cell's width less twice `inset_x` (286 twips at layer 0), Normal Table's
>   216 for a `custom-style` table; images in a cell fit it.
> - **Spaces (C31, C38, C40).** A table holds no space, so its neighbours do, by Word's larger-of
>   rule (`separate_table`, `table_after`): the paragraph above takes the larger of its own space
>   after and `[design.table] space_before` (330 twips at layer 0), the paragraph below the larger
>   of its own space before and `space_after`; a table figure's are Figure's, and under a table's
>   caption the caption's space after stands. At a quote's or a design div's edge the container's
>   space holds; a tight list's items keep List Item's (C4). Between two tables, and after a table
>   that ends a body, a footnote or a cell, a separator paragraph (§4.1): the larger of the two
>   spaces, or 0 (read in Word: two tables' rows 48.00 pt apart, the model's 48.11; no blank page
>   after a table that ends the body); before a table that opens the document, one of its space
>   before (316 twips and the line at layer 0), which no paragraph above it can hold. A table
>   that starts a list item follows a marker paragraph of the item's style, which keeps its own
>   spaces (C40; design.md exception 28, read in Word: the table 26.44 pt below the PDF's).

### 4.13 Table of contents (T41, `src/docx/toc.rs`)
`Block::Toc { depth }` → `<w:sdt><w:sdtPr><w:docPartObj><w:docPartGallery w:val="Table of Contents"/>[<w:docPartUnique/>]</w:docPartObj></w:sdtPr><w:sdtContent>…</w:sdtContent></w:sdt>`
(`docPartUnique` on the first TOC written): a TOC Heading paragraph (`meta.vars["toc-title"]` when a
string, else `term(&lang, Term::Contents)`), then per entry of `doc.resolved.toc` with `level ≤
depth` a paragraph, pStyle `toc {level}`, `<w:tabs><w:tab w:val="right" w:leader="dot"
w:pos="{tw}"/></w:tabs>`, holding `<w:hyperlink w:anchor="{B}" w:history="1">` around number +
space (when numbered), the plain text of `entry.inlines` (footnotes already removed; the `refs`
entry: §4.14's heading text; no Hyperlink style, so the entry keeps `toc N`'s text colour without an
underline, R13 D23), `<w:r><w:tab/></w:r>` and the field `PAGEREF {B} \h`. `B` =
`resolve::anchor(&entry.anchor)`: the heading's label bookmark (§4.4) or `_refs` (§4.14); an entry
whose `B` is not in the pre-pass bookmark set (§4.9; a heading in an unpicked cell candidate) is
plain text without hyperlink and field. The TOC field's begin/instruction/separate runs open the first
entry paragraph, its end run closes the last. No entries → nothing (design.md D68, C113):
`pipeline::prepare` removes such a block with the warning `toc-empty`, and `toc()` writes nothing for
one either.
Headings missing from `resolved.toc` carry the `Heading N Unlisted` styles (§4.4), so Word's update
of the field lists the same headings.

### 4.14 Bibliography (T41)
`Block::Bibliography` with `doc.resolved.bibliography = Some(b)`: first a `heading 1` paragraph
without number holding the bookmark `_refs` (`resolve::anchor(resolve::BIBLIOGRAPHY_ANCHOR)`, the
target of `Resolved.toc`'s entry and of `#refs` links; references.md §6) around one run:
`meta.vars["reference-section-title"]` when a string, else `term(&lang, Term::Bibliography)`
(html-output.md §1.12). Then one Bibliography paragraph per entry: with `prefix` → prefix runs,
`<w:r><w:tab/></w:r>`, entry runs, pPr
`<w:tabs><w:tab w:val="left" w:pos="720"/></w:tabs><w:ind w:left="720" w:hanging="720"/>`; else
entry runs, plus that `w:ind` when `b.hanging_indent`. Links are external hyperlinks. `None` → nothing.

> **Contract change (T115, 2026-11-28; C47, C50, D34).** The label column and the hanging indent are the
> Bibliography style's `indent.hanging` (H, 420 twips at layer 0) over its `indent.left` (L, 0): a labelled entry has
> `<w:tabs><w:tab w:val="left" w:pos="{L+H}"/></w:tabs><w:ind w:left="{L+H}" w:hanging="{H}"/>` (no tab stop when H
> is 0), an unlabelled entry of a hanging (author-date) style the same `w:ind` without the tab, and any other entry
> none, or `<w:ind w:left="{L}" w:hanging="0"/>` when a declared Bibliography hangs, so it stays flush. A label wider
> than H (`[100]` at layer 0) pushes the text to Word's next default tab stop (design.md exception 29). Each entry's
> runs, prefix included, sit in the bookmark `entry_anchor(key)` that its citations link to (§4.9).

### 4.15 Math (T42, `src/docx/math.rs`)
Once per document: `macros = math::latex_source::macros_from_config(&config.math.katex_options)`,
and `latex_mathml::macro_diagnostics(&macros)` is pushed (`math-macro-invalid`). `[docx] math =
"omml"`: MathML from LaTeX `latex_mathml::to_mathml(&src, display, &macros)` with `(src, removed) =
latex_source::prepare(source)` (`removed` → `math-tag-ignored`), or from typst
`renderer.typst_mathml(source, display)`; then `math::omml::from_mathml(&mathml)` →
`<m:oMath>…</m:oMath>` (math.md owns the mapping). Every `renderer.equation` call passes `S` =
`latex_source::for_typst(source, &macros).0` for LaTeX, the source for typst (math.md §3.4).
Inline: the `m:oMath` is a sibling of the runs in the paragraph. Display: an Equation paragraph
with `<m:oMathPara><m:oMathParaPr><m:jc m:val="center"/></m:oMathParaPr>{oMath}</m:oMathPara>`;
Equation has the design's 1.5em above and below (330/330 twips at layer 0; T113, C27).
Numbered display (`number: Some`) → a borderless 3-column table, nothing else in the paragraph.
Since Word keeps a paragraph's space after outside a table, the frame's three paragraphs take
`<w:spacing w:before="{max(0, Equation's before − the previous paragraph's after)}"
w:after="0"/>`, and the paragraph after the table Equation's space after (T113, C27):
```xml
<w:tbl><w:tblPr><w:tblStyle w:val="{Normal Table}"/><w:tblW w:w="5000" w:type="pct"/>
  <w:tblBorders><w:top w:val="nil"/><w:left w:val="nil"/><w:bottom w:val="nil"/><w:right w:val="nil"/><w:insideH w:val="nil"/><w:insideV w:val="nil"/></w:tblBorders>
  <w:tblLayout w:type="fixed"/><w:tblLook w:firstRow="0" w:lastRow="0" w:firstColumn="0" w:lastColumn="0" w:noHBand="1" w:noVBand="1" w:val="0600"/></w:tblPr>
 <w:tblGrid><w:gridCol w:w="{tw/10}"/><w:gridCol w:w="{tw−2×(tw/10)}"/><w:gridCol w:w="{tw/10}"/></w:tblGrid>
 <w:tr><w:trPr><w:cantSplit/></w:trPr>
  <w:tc><w:tcPr><w:tcW w:w="500" w:type="pct"/><w:vAlign w:val="center"/></w:tcPr><w:p><w:pPr><w:pStyle w:val="{Compact}"/></w:pPr></w:p></w:tc>
  <w:tc><w:tcPr><w:tcW w:w="4000" w:type="pct"/><w:vAlign w:val="center"/></w:tcPr><w:p><w:pPr><w:pStyle w:val="{Equation}"/></w:pPr>{oMathPara or picture run}</w:p></w:tc>
  <w:tc><w:tcPr><w:tcW w:w="500" w:type="pct"/><w:vAlign w:val="center"/></w:tcPr><w:p><w:pPr><w:pStyle w:val="{Equation}"/><w:jc w:val="right"/></w:pPr>
   <w:r><w:t xml:space="preserve">(</w:t></w:r>{bookmark start}{number runs: under the effective "section" policy the literal chapter part and ".", then the SEQ Equation field (§4.11)}{bookmark end}<w:r><w:t xml:space="preserve">)</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
```
Fallback cascade (math.md §5.3, binding; message = the error, span = the block's): (1) LaTeX
`to_mathml` fails → the source-text form (inline: a run in rStyle Verbatim Char; display: a Source
Code paragraph with `<w:jc w:val="center"/>` and §4.6's box as a one-line block, in the middle cell
when numbered, without the box) + `math-syntax`;
typst `typst_mathml` fails → display: step 2's picture, inline: the source-text run; +
`math-conversion-failed`. (2) `from_mathml` fails → display: `renderer.equation(S, dialect, true)`
as a picture run (§4.16; `descr` = the source) in the Equation paragraph or middle cell; inline: one
plain run of `math::omml::fallback_text(&mathml)`; + `math-conversion-failed`. (3) The picture fails
too → step 1's source-text form + `math-conversion-failed`. `[docx] math = "image"`: every equation
is a picture (display as step 2); an inline picture's run gets `<w:position
w:val="{−round(2 × (height_pt − baseline_pt) × s)}"/>` (half-points, onto the baseline; `s` §4.16);
a renderer error → step 1's form + `math-conversion-failed`.

### 4.16 Images (T41, `src/docx/images.rs`)
Sources: `asset:<id>` → `assets.read(id)` with the asset's MIME; remote/other URLs are never
fetched → a hyperlink run (alt text, or the URL) + `unsupported-construct`. Formats: PNG and JPEG
embedded as is; SVG embedded as is **plus** a PNG fallback from `renderer.image(svg, mime,
Some(display_width_pt), family)` (render error → SVG-only blip, `docx-svg-no-fallback`; `family`
is `Sizing::family`, which the SVG's text takes as in the PDF, design.md §4.5); GIF, WebP and
PDF converted with `renderer.image(…, Some(display_width_pt), family)` and embedded as PNG; any other MIME
→ alt-text run + `unsupported-construct`. An equation `Picture` embeds its PNG (+ `svgBlip` when `svg`
is `Some`) at `width_pt × s × 12 700` by `height_pt × s × 12 700`, clamped as below; `s` = the
Normal style's `w:sz` (else `w:docDefaults`' `w:rPrDefault`, else 22) / 22, i.e. the body size over
the renditions' 11 pt (math.md §5.3; built-in styles: 1). Media parts are deduplicated
by (asset id or content hash, variant) and named `w{n}.{png|jpeg|svg}` in first-use order.
Size (EMU): intrinsic = the natural size of design.md §4.5 (`assets::natural_size`, T110) × 12 700:
pixels (`imagesize::blob_size`) × 914 400 / dpi for PNG, JPEG, GIF and WebP, dpi from PNG `pHYs`
(unit 1: px per metre × 0.0254, rounded) or JPEG JFIF APP0 (units 1 dpi, 2 dpcm × 2.54), else
`[design.image] dpi` (layer 0: 96); one density for both axes, the larger within 10–2400;
the stored pixels, whatever the EXIF Orientation (whether Word turns a JPEG is not verified);
SVG = its own `width`/`height`/
`viewBox` in CSS px × 0.75 pt, or one sized by its content measured with the PDF's fonts (design.md
§4.5); PDF (and an SVG usvg cannot read) = `renderer.image(…, None)`'s
`width_pt/height_pt` × 12 700 (render error: 6 × 4 in). `attrs.pairs` `width`/`height` (markdown-dialect.md grammar): px × 9 525, pt × 12 700,
cm × 360 000, mm × 36 000, in × 914 400, em × the size of the text around the image × 12 700 (its run's or
character style's size, else its paragraph's, else `text.size`; 152 400, 12 pt, until D70, C117), `%` of the available width (width)
or text height (height). One given → the other keeps the aspect ratio; both → that box, the picture
stretched to it, uncropped, as in every backend (design.md §4.5); none → intrinsic. Clamp:
scale both down so width ≤ available width, then so height ≤ text height; round to integers ≥ 1.
Available width = `layout.text_width_twips × 635` EMU, inside a table cell its spanned grid width
minus 216 twips × 635. Drawing (inline only; `{n}` = `ids.doc_pr`, unique across parts):
```xml
<w:r><w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent cx="{cx}" cy="{cy}"/><wp:effectExtent l="0" t="0" r="0" b="0"/>
 <wp:docPr id="{n}" name="Picture {n}" descr="{alt: plain text, whitespace collapsed}"[ title="{title}"]/>
 <wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr>
 <a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic>
  <pic:nvPicPr><pic:cNvPr id="0" name="{media file name}"/><pic:cNvPicPr><a:picLocks noChangeAspect="1" noChangeArrowheads="1"/></pic:cNvPicPr></pic:nvPicPr>
  <pic:blipFill><a:blip r:embed="{png or jpeg rel}">{SVG only: <a:extLst><a:ext uri="{96DAC541-7B7A-43D3-8B79-37D633B846F1}"><asvg:svgBlip xmlns:asvg="http://schemas.microsoft.com/office/drawing/2016/SVG/main" r:embed="{svg rel}"/></a:ext></a:extLst>}</a:blip><a:stretch><a:fillRect/></a:stretch></pic:blipFill>
  <pic:spPr bwMode="auto"><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/><a:ln w="9525"><a:noFill/><a:headEnd/><a:tailEnd/></a:ln></pic:spPr>
 </pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>
```

> **Contract clarification (coordinator, 2026-10-27):** asset-registry read
> failures remain errors, including a file disappearing after registration;
> a private first-error slot defers them through the unit-returning run API
> and `write` returns the error before packaging. Corrupt PNG/JPEG/GIF/WebP
> content and failed GIF/WebP/PDF conversions produce alt text and a located
> `unsupported-construct` warning. SVG retains the natural-size and failed
> PNG-fallback rules above when its first XML element is `svg`, using the
> validator's BOM/declaration/comment/DOCTYPE handling; other bytes produce
> alt text and `unsupported-construct`. No external URL is fetched.

## 5. Child order and ordered builders — T04 (`docx::xml` in `src/docx/mod.rs`)
Source: python-docx 1.2.0 `_tag_seq` (`docx/oxml/{text/parfmt,text/font,table,section,styles,settings}.py`,
read 2026-10-24); `w:lvl`, `w:abstractNum`, `w:numbering`, `wp:inline`, borders and `m:*` from
ECMA-376 Part 1 (§17.9, §20.4, §22.1, recalled), the `m:*Pr` rows cross-checked against the
element emission order of Word's own `mathml2omml.xsl` (in Word.app's Resources).
```rust
pub const PPR: &[&str] = &["w:pStyle","w:keepNext","w:keepLines","w:pageBreakBefore","w:framePr","w:widowControl","w:numPr","w:suppressLineNumbers","w:pBdr","w:shd","w:tabs","w:suppressAutoHyphens","w:kinsoku","w:wordWrap","w:overflowPunct","w:topLinePunct","w:autoSpaceDE","w:autoSpaceDN","w:bidi","w:adjustRightInd","w:snapToGrid","w:spacing","w:ind","w:contextualSpacing","w:mirrorIndents","w:suppressOverlap","w:jc","w:textDirection","w:textAlignment","w:textboxTightWrap","w:outlineLvl","w:divId","w:cnfStyle","w:rPr","w:sectPr","w:pPrChange"];
pub const RPR: &[&str] = &["w:rStyle","w:rFonts","w:b","w:bCs","w:i","w:iCs","w:caps","w:smallCaps","w:strike","w:dstrike","w:outline","w:shadow","w:emboss","w:imprint","w:noProof","w:snapToGrid","w:vanish","w:webHidden","w:color","w:spacing","w:w","w:kern","w:position","w:sz","w:szCs","w:highlight","w:u","w:effect","w:bdr","w:shd","w:fitText","w:vertAlign","w:rtl","w:cs","w:em","w:lang","w:eastAsianLayout","w:specVanish","w:oMath","w14:ligatures"];
pub const TBLPR: &[&str] = &["w:tblStyle","w:tblpPr","w:tblOverlap","w:bidiVisual","w:tblStyleRowBandSize","w:tblStyleColBandSize","w:tblW","w:jc","w:tblCellSpacing","w:tblInd","w:tblBorders","w:shd","w:tblLayout","w:tblCellMar","w:tblLook","w:tblCaption","w:tblDescription","w:tblPrChange"];
pub const TRPR: &[&str] = &["w:cnfStyle","w:divId","w:gridBefore","w:gridAfter","w:wBefore","w:wAfter","w:cantSplit","w:trHeight","w:tblHeader","w:tblCellSpacing","w:jc","w:hidden","w:ins","w:del","w:trPrChange"];
pub const TCPR: &[&str] = &["w:cnfStyle","w:tcW","w:gridSpan","w:hMerge","w:vMerge","w:tcBorders","w:shd","w:noWrap","w:tcMar","w:textDirection","w:tcFitText","w:vAlign","w:hideMark","w:headers","w:cellIns","w:cellDel","w:cellMerge","w:tcPrChange"];
pub const SECTPR: &[&str] = &["w:headerReference","w:footerReference","w:footnotePr","w:endnotePr","w:type","w:pgSz","w:pgMar","w:paperSrc","w:pgBorders","w:lnNumType","w:pgNumType","w:cols","w:formProt","w:vAlign","w:noEndnote","w:titlePg","w:textDirection","w:bidi","w:rtlGutter","w:docGrid","w:printerSettings","w:sectPrChange"];   // header/footerReference repeat, interleaved
pub const STYLE: &[&str] = &["w:name","w:aliases","w:basedOn","w:next","w:link","w:autoRedefine","w:hidden","w:uiPriority","w:semiHidden","w:unhideWhenUsed","w:qFormat","w:locked","w:personal","w:personalCompose","w:personalReply","w:rsid","w:pPr","w:rPr","w:tblPr","w:trPr","w:tcPr","w:tblStylePr"];
pub const LVL: &[&str] = &["w:start","w:numFmt","w:lvlRestart","w:pStyle","w:isLgl","w:suff","w:lvlText","w:lvlPicBulletId","w:legacy","w:lvlJc","w:pPr","w:rPr"];
pub const SETTINGS: &[&str] = &["w:writeProtection","w:view","w:zoom","w:removePersonalInformation","w:removeDateAndTime","w:doNotDisplayPageBoundaries","w:displayBackgroundShape","w:printPostScriptOverText","w:printFractionalCharacterWidth","w:printFormsData","w:embedTrueTypeFonts","w:embedSystemFonts","w:saveSubsetFonts","w:saveFormsData","w:mirrorMargins","w:alignBordersAndEdges","w:bordersDoNotSurroundHeader","w:bordersDoNotSurroundFooter","w:gutterAtTop","w:hideSpellingErrors","w:hideGrammaticalErrors","w:activeWritingStyle","w:proofState","w:formsDesign","w:attachedTemplate","w:linkStyles","w:stylePaneFormatFilter","w:stylePaneSortMethod","w:documentType","w:mailMerge","w:revisionView","w:trackRevisions","w:doNotTrackMoves","w:doNotTrackFormatting","w:documentProtection","w:autoFormatOverride","w:styleLockTheme","w:styleLockQFSet","w:defaultTabStop","w:autoHyphenation","w:consecutiveHyphenLimit","w:hyphenationZone","w:doNotHyphenateCaps","w:showEnvelope","w:summaryLength","w:clickAndTypeStyle","w:defaultTableStyle","w:evenAndOddHeaders","w:bookFoldRevPrinting","w:bookFoldPrinting","w:bookFoldPrintingSheets","w:drawingGridHorizontalSpacing","w:drawingGridVerticalSpacing","w:displayHorizontalDrawingGridEvery","w:displayVerticalDrawingGridEvery","w:doNotUseMarginsForDrawingGridOrigin","w:drawingGridHorizontalOrigin","w:drawingGridVerticalOrigin","w:doNotShadeFormData","w:noPunctuationKerning","w:characterSpacingControl","w:printTwoOnOne","w:strictFirstAndLastChars","w:noLineBreaksAfter","w:noLineBreaksBefore","w:savePreviewPicture","w:doNotValidateAgainstSchema","w:saveInvalidXml","w:ignoreMixedContent","w:alwaysShowPlaceholderText","w:doNotDemarcateInvalidXml","w:saveXmlDataOnly","w:useXSLTWhenSaving","w:saveThroughXslt","w:showXMLTags","w:alwaysMergeEmptyNamespace","w:updateFields","w:hdrShapeDefaults","w:footnotePr","w:endnotePr","w:compat","w:docVars","w:rsids","m:mathPr","w:attachedSchema","w:themeFontLang","w:clrSchemeMapping","w:doNotIncludeSubdocsInStats","w:doNotAutoCompressPictures","w:forceUpgrade","w:captions","w:readModeInkLockDown","w:smartTagType","sl:schemaLibrary","w:shapeDefaults","w:doNotEmbedSmartTags","w:decimalSymbol","w:listSeparator"];
```
Further sequences (`ORDERS`, used by the validator; a child not listed is a violation unless outside `w`/`m`/`wp`/`a`/`pic`;
`w:tbl`, `w:tr`, `w:tc`, `w:p`, `w:r` only fix their properties element first and `w:body` its `w:sectPr` last):
```rust
pub const ORDERS: &[(&str, &[&str])] = &[("w:styles", &["w:docDefaults","w:latentStyles","w:style"]), ("w:docDefaults", &["w:rPrDefault","w:pPrDefault"]),
 ("w:numbering", &["w:numPicBullet","w:abstractNum","w:num","w:numIdMacAtCleanup"]), ("w:abstractNum", &["w:nsid","w:multiLevelType","w:tmpl","w:name","w:styleLink","w:numStyleLink","w:lvl"]),
 ("w:num", &["w:abstractNumId","w:lvlOverride"]), ("w:lvlOverride", &["w:startOverride","w:lvl"]), ("w:numPr", &["w:ilvl","w:numId"]),
 ("w:pBdr", &["w:top","w:left","w:bottom","w:right","w:between","w:bar"]), ("w:tblBorders", &["w:top","w:left","w:bottom","w:right","w:insideH","w:insideV"]),
 ("w:tcBorders", &["w:top","w:left","w:bottom","w:right","w:insideH","w:insideV","w:tl2br","w:tr2bl"]), ("w:tblCellMar", &["w:top","w:left","w:bottom","w:right"]),
 ("w:footnotePr", &["w:pos","w:numFmt","w:numStart","w:numRestart","w:footnote"]), ("w:sdt", &["w:sdtPr","w:sdtEndPr","w:sdtContent"]),
 ("wp:inline", &["wp:extent","wp:effectExtent","wp:docPr","wp:cNvGraphicFramePr","a:graphic"]), ("m:r", &["m:rPr","w:rPr","m:t"]),
 ("m:rPr", &["m:lit","m:nor","m:scr","m:sty","m:brk","m:aln"]), ("m:naryPr", &["m:chr","m:limLoc","m:grow","m:subHide","m:supHide","m:ctrlPr"]),
 ("m:dPr", &["m:begChr","m:sepChr","m:endChr","m:grow","m:shp","m:ctrlPr"]), ("m:mPr", &["m:baseJc","m:plcHide","m:rSpRule","m:cGpRule","m:rSp","m:cSp","m:cGp","m:mcs","m:ctrlPr"]),
 ("m:mcPr", &["m:count","m:mcJc"]), ("m:groupChrPr", &["m:chr","m:pos","m:vertJc","m:ctrlPr"]), ("m:phantPr", &["m:show","m:zeroWid","m:zeroAsc","m:zeroDesc","m:transp","m:ctrlPr"]),
 ("m:borderBoxPr", &["m:hideTop","m:hideBot","m:hideLeft","m:hideRight","m:strikeH","m:strikeV","m:strikeBLTR","m:strikeTLBR","m:ctrlPr"]),
 ("m:fPr", &["m:type","m:ctrlPr"]), ("m:radPr", &["m:degHide","m:ctrlPr"]), ("m:accPr", &["m:chr","m:ctrlPr"]), ("m:barPr", &["m:pos","m:ctrlPr"]),
 ("m:boxPr", &["m:opEmu","m:noBreak","m:diff","m:brk","m:aln","m:ctrlPr"]), ("m:eqArrPr", &["m:baseJc","m:maxDist","m:objDist","m:rSpRule","m:rSp","m:ctrlPr"]),
 ("m:f", &["m:fPr","m:num","m:den"]), ("m:rad", &["m:radPr","m:deg","m:e"]), ("m:nary", &["m:naryPr","m:sub","m:sup","m:e"]), ("m:sSubSup", &["m:sSubSupPr","m:e","m:sub","m:sup"]),
 ("m:sPre", &["m:sPrePr","m:sub","m:sup","m:e"]), ("m:limLow", &["m:limLowPr","m:e","m:lim"]), ("m:limUpp", &["m:limUppPr","m:e","m:lim"]),
 ("m:mathPr", &["m:mathFont","m:brkBin","m:brkBinSub","m:smallFrac","m:dispDef","m:lMargin","m:rMargin","m:defJc","m:preSp","m:postSp","m:interSp","m:intraSp","m:wrapIndent","m:wrapRight","m:intLim","m:naryLim"])];
```
`w:footnotePr` serves both a section's note properties and settings.xml's, whose CT_FtnDocProps ends with the
separators' `w:footnote` ids (§6.4).
```rust
/// Children are kept as (position in `order`, insertion seq, xml) and serialized sorted: call order never matters.
/// A name missing from `order` is a bug: debug_assert!, and the child is dropped with tracing::error!.
pub struct Props { tag: &'static str, attrs: String, order: &'static [&'static str], children: Vec<(usize, usize, String)> }
impl Props { pub fn new(tag: &'static str, order: &'static [&'static str]) -> Props;
    pub fn set(&mut self, name: &'static str, xml: impl Into<String>) -> &mut Self;   // replaces a child of that name
    pub fn push(&mut self, name: &'static str, xml: impl Into<String>) -> &mut Self;  // repeatable children
    pub fn is_empty(&self) -> bool;  pub fn to_xml(&self) -> String; }               // "" when empty
pub struct ParaProps { pub style: Option<String>, pub keep_next: bool, pub num: Option<(u8, u32)>, pub border: Option<String>, pub shading: Option<String>,
    pub tabs: Vec<String>, pub spacing: Option<String>, pub ind: Option<String>, pub jc: Option<&'static str> }          // to_xml via Props("w:pPr", PPR)
pub struct RunProps { pub style: Option<String>, pub fonts: Option<String>, pub bold: bool, pub italic: bool, pub small_caps: bool, pub strike: bool,
    pub color: Option<String>, pub position: Option<i32>, pub underline: bool, pub shading: Option<String>, pub vert_align: Option<&'static str> } // bold → <w:b/><w:bCs/>
// likewise TableProps/RowProps/CellProps (TBLPR/TRPR/TCPR); styles.rs, numbering.rs, reference.rs use Props with STYLE/LVL/SETTINGS/SECTPR.
```

## 6. Reference documents — T04 (`src/docx/reference.rs`), T43 (§6.5)

### 6.1 Reading
`[docx] reference_doc` (`--reference-doc`, front matter `reference_doc`) names a `.docx` that must hold
`[Content_Types].xml`, `word/document.xml`, `word/styles.xml`, `word/_rels/document.xml.rels`; a missing
part, a non-ZIP file, malformed XML, or WordprocessingML/relationships namespaces not bound to `w`/`r`
→ `Error::Resource { what: "reference document", path, message }`. XML is read with quick-xml 0.42 (§9).

### 6.2 Parts copied verbatim vs regenerated
Copied byte-for-byte: the targets of the reference's `document.xml.rels` relationships of types
`…/theme`, `…/fontTable`, `…/webSettings`, `…/header`, `…/footer`; for each copied part
`<dir>/<file>` its relationships part `<dir>/_rels/<file>.rels` when present (OPC; e.g.
`word/theme/_rels/theme1.xml.rels`) and, transitively, the internal targets it names, resolved
relative to `<dir>` (`../media/x.png` from `word/theme/` → `word/media/x.png`): fonts, media, ….
`reference.rs` scans every copied XML part for `wp:docPr/@id` and `w:bookmarkStart/@w:id`;
`Ids.doc_pr` and `Ids.bookmark` start at 1 + the largest value found (1 when none), so V08/V11 hold
with a header picture. The built-in footer is `word/footer{k}.xml`, k the smallest ≥ 1 not taken by
a copied part. The copied rels keep their `Id`s in writer's `document.xml.rels`; content types are taken from the
reference's `[Content_Types].xml` (Override, else Default by extension). Everything else —
`[Content_Types].xml`, `_rels/.rels`, `docProps/*`, `document.xml`, its rels, footnotes, comments,
`customXml`, the reference's body — is regenerated or dropped. `styles.xml`, `numbering.xml` and
`settings.xml` are merged (§6.3, §3, §6.4). No theme relationship → no theme part.

### 6.3 Styles and section
Styles: the reference's root start tag and children verbatim; `set_lang` edits only `w:lang` in
`w:docDefaults/w:rPrDefault/w:rPr` (inserted when absent). Its value is Word's language for the document's
`lang` (`word_language`, `src/docx/mod.rs`): a bare tag in `WORD_LANGUAGES` gains its main region (`de` →
`de-DE`, `en` → `en-US`, `pt` → `pt-BR`), because Word for Mac hyphenates `de-DE` but not `de` (T118's Word
record); a tag with a region or a script, and any other language, stays as written, and `dc:language` keeps
the tag as written. A right-to-left `lang` (`LangTag::is_rtl`,
T118, D61) also sets `w:lang`'s `w:bidi` to it, adds `<w:bidi/>` to `w:pPrDefault/w:pPr` unless it has a
`w:bidi`, and adds `<w:bidi w:val="0"/>` to writer's own Source Code, which stays left to right; no style
gets `w:rtl`. Every table's `tblPr` then has `<w:bidiVisual/>`, the numbered equation's too.

Word reads `w:ind` and `w:jc` in a `w:bidi` paragraph as start and end, but draws `w:pBdr`'s sides where
they say, orders mixed text by the runs' `w:rtl` alone, and mirrors the header and footer (T118's Word
record). So a right-to-left document also gets:
- **Bars at the start.** Every appended style's `w:pBdr` left and right swap (`mirrored_borders`,
  `src/docx/styles.rs`: Block Text's and the callouts' bars), unless the style sets `w:bidi` off, and a
  paragraph that carries a quote's bar as its own (§4.6) gets the right side.
- **Run directions** (`src/docx/bidi.rs`, over the body, the notes and the furniture). In a paragraph whose
  text holds right-to-left letters, each plain text run is split where its resolved direction changes and
  the right-to-left pieces get `<w:rtl/>`: letters are strong; a digit after a Latin letter is Latin, other
  digits and the neutrals take the side of the letters on both sides when those agree and the paragraph's
  otherwise (right to left; Source Code's and Cell Output's left to right); inline code (Verbatim Char) is
  Latin whole. rPrDefault's `w:rtl` would turn inline code and the footer's mixed lines instead.
- **Furniture where the PDF puts it** (D38: physical sides). A line beside a right column keeps `w:jc`
  left (its start) and is written right column, tab, left column; any other line, and a furniture image,
  has its `w:jc` left and right swapped.
- **Table columns where the PDF puts them.** A column aligned `left` or `right` (`:---`, `---:`) is a
  physical side in the PDF and HTML, so its cells' `w:jc` swap (`alignment`, `src/docx/tables.rs`); a
  column without one keeps Compact's start.

These edits are
the same with or without a reference; writer writes no `w14` element into a reference's styles, whose
root is kept as it is. Writer's definitions for vocabulary
names the reference lacks are appended before `</w:styles>`, as are those its styles' basedOn/next/link
name (§2.1). A reference style with a writer name wins entirely (its formatting, id and basedOn are used). sectPr: the `w:sectPr` that
is a **direct child of `w:body`**, copied as the raw XML slice (its `r:id`s point at the kept
header/footer rels); no reference or no body-level sectPr → the design's (§6.3's contract changes). Text width = `pgSz/@w:w − pgMar/@w:left −
pgMar/@w:right − pgMar/@w:gutter`, text height = `pgSz/@w:h − |top| − |bottom|`; a missing `pgSz`
element or attribute takes the built-in page value, a missing `pgMar` element or
`left`/`right`/`top`/`bottom` attribute the built-in 1440, a missing gutter 0 (pandoc's default
reference has neither: a4 → 11906 − 2880 = 9026 twips, a T04 unit test; pandoc assumes 420 pt). Built-in sectPr (page from `[pdf] paper`,
Typst's paper of that name in twips, A4 for a name Typst does not know: `a4` 11906×16838, `a5` 8391×11906, `us-letter`
12240×15840, `us-legal` 12240×20160; every Typst name since D70, C123, where it knew these four):
`<w:sectPr><w:footerReference w:type="default" r:id="{footer rel}"/><w:footnotePr><w:numRestart w:val="eachSect"/></w:footnotePr><w:pgSz w:w="…" w:h="…"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="720" w:footer="720" w:gutter="0"/><w:cols w:space="720"/></w:sectPr>`.
`word/footer{k}.xml`: `<w:ftr xmlns:w=… xmlns:r=…><w:p><w:pPr><w:pStyle w:val="{footer}"/></w:pPr>{PAGE field}</w:p></w:ftr>`.

> **Contract change (coordinator, 2026-11-01):** without a reference (or with one lacking a
> body-level `sectPr`) the built-in `sectPr` is generated from the design: `pgSz` from
> `[design.page] paper` else `[pdf] paper`, `pgMar` sides from `margin` (unset: layer 0's 25 mm, 1417, since D70, C124;
> 1440 before), `header`/`footer`
> from `header_offset`/`footer_offset` (unset 720), `w:titlePg` and header/footer references for the
> generated parts (design.md §7.2). A reference's body-level `sectPr` wins entirely, as do its styles
> for the names it defines; the precedence table is design.md §7.3 (T83, T87).
>
> **Offsets (T116, 2026-11-29; R13 D37, C66):** `w:header` and `w:footer` come from
> `Page::offsets()`: an unset `header_offset` or `footer_offset` is half of that side's margin, 709
> twips under layer 0's 25 mm (720 until T116), so the furniture sits where the PDF and printed
> HTML put it. With a reference document whose body-level `sectPr` wins, its own distances and parts
> stay, and no colour picture is added.
>
> **Columns (2026-11-15):** `[design.page] columns` above one splits the generated section into
> continuous sections: one column for the title block, the lead and each top-level figure, columns
> for the rest of the body. Paragraph-level `sectPr` elements end all but the last; each repeats the
> header/footer references, and only the first has `w:titlePg` (design.md §7.5).
>
> **Layer 0 always (D72, C131, C132, 2026-12-06; design.md §0.4, §7.2).** A build without `[design]` writes
> layer 0's section (A4, 25 mm margins, offsets half of them) and layer 0's footer, the page number, as
> one with `[design]` does: the built-in `sectPr` above, with 1-inch margins, half-inch offsets and a
> plain footer, is gone, and a design whose `[design.page] footer` slot is empty writes no footer part
> and no footer reference. A reference document's body-level `sectPr` missing a `pgMar` side still
> takes 1440 for it. `[pdf] paper` is empty by default: the page is `[design.page] paper`, A4 at layer
> 0, and a `[pdf] paper` someone sets replaces it until a design sets `page.paper`. A paper name Typst
> does not know, or one not in lower case, fails `writer check` and every build with
> `design-paper-unknown` (design.md §10) instead of falling back to A4.

### 6.4 Settings
Built-in `assets/docx/settings.xml` children: `<w:zoom w:percent="100"/>`,
`<w:defaultTabStop w:val="720"/>`, `<w:characterSpacingControl w:val="doNotCompress"/>`,
`<w:compat><w:compatSetting w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="15"/></w:compat>`,
`<m:mathPr><m:brkBin m:val="before"/><m:brkBinSub m:val="--"/><m:smallFrac m:val="off"/><m:dispDef/><m:lMargin m:val="0"/><m:rMargin m:val="0"/><m:defJc m:val="centerGroup"/><m:wrapIndent m:val="1440"/><m:intLim m:val="subSup"/><m:naryLim m:val="undOvr"/></m:mathPr>`
(Word's own default, verbatim: `word/settings.xml` of Word.app's `Contents/Resources/QuickStyles/Modern.dotx`,
read 2026-10-25; supersedes math.md §5.1's list, Deviations), less its `<m:mathFont m:val="Cambria Math"/>`:
`settings_xml` writes `<m:mathFont m:val="{fonts.math}"/>` as `m:mathPr`'s first child, the design's family,
else layer 0's New Computer Modern Math under the name an installed copy answers to, "NewComputerModernMath"
(`docx::design::math_font`, `design::installed_families`; T113, C19: design.md §0.4, exception 25; a
Word without the font sets the equations in Cambria Math, as when it is named: docx-validation.md's
T113 Word record),
`<w:decimalSymbol w:val="."/>`, `<w:listSeparator w:val=","/>`; root namespaces `w`, `m`, `r`, `o`, `v`,
`w10`, `sl`. Merge (after pandoc's `copyChildren`): for each name of `SETTINGS` in order, all occurrences
(pandoc copies only the first; writer keeps repeatable ones such as `w:activeWritingStyle`, `w:smartTagType`)
from the reference when the name is in pandoc's `settingsElementNames` (= `SETTINGS` minus
`w:footnotePr`, `w:endnotePr`, `m:mathPr`, `sl:schemaLibrary`) and the reference has it, else
writer's own element if any; `w:updateFields` always follows `[docx] update_fields`. A document with
footnotes writes `<w:footnotePr><w:footnote w:id="-1"/><w:footnote w:id="0"/></w:footnotePr>` in its
slot, before `w:compat` (`reference::FOOTNOTE_PR`; T115's follow-up, 2026-11-29). `w:autoHyphenation`
follows `text.hyphenate`, written either way after `w:defaultTabStop`, unless the reference sets its own,
which wins and `writer check` reports (T118, D60, C85); the ejected reference (§6.5) writes none, so a
reference made from it leaves hyphenation to the key. Word draws
footnotes.xml's separator paragraphs (§4.8) only when settings.xml names them, and a reference's own
`w:footnotePr` is never copied. The root
declares writer's namespaces plus every other `xmlns:*` of the reference root (sorted by prefix,
writer's URIs win), without `mc:Ignorable`.

### 6.5 `writer eject docx-reference FILE` (T43, `src/docx/custom_style.rs`)
`pub fn showcase_document() -> (Document, AssetRegistry)` is a resolved IR (`resolved.toc`,
`labels`, `bibliography` filled by hand) using every §2.3 style it can reach, each paragraph naming
its style ("This paragraph uses Body Text."): title block and abstract, TOC, numbered headings 1–6
and a `notoc` heading per level 1–6,
every list kind, quote, definition list, highlighted code, link, footnote, a captioned figure (a
built-in 64×32 grey PNG constant through `register_bytes`), table, listing, numbered LaTeX
equation, the five callouts and a custom one, a bibliography, a cell, a horizontal rule.
`pub fn reference_docx() -> Result<Vec<u8>>` = `write` of it with `Config::default()`, no
reference, `all_styles: true` (before serialising, `write` calls `styles.ensure(name, kind)` for
every §2.3 name, all 31 token styles included), a renderer that returns errors and no timestamp
(deterministic, validator-clean). Acceptance: every §2.3 name is in `styles.xml`, and every one is
used in `document.xml`, `footnotes.xml` or the footer except the 8 token styles `SCOPE_TOKENS` never
yields (VerbatimStringTok, OtherTok, AlertTok, InformationTok, WarningTok, CommentVarTok,
ExtensionTok, RegionMarkerTok) and the pure basedOn/link targets (Normal, Default Paragraph Font,
Body Text Char, the `* Char` styles, and since D72 Callout, an element style a div cannot take
(design.md §8.1, C133), which reaches the page through `Callout <Kind>`). eject prints the config lines `[docx]` and `reference_doc = "<FILE>"`.

## 7. Validation — T04 (validator, read-back helper), T43 (smoke, checklist)

### 7.1 Structural validator (`src/docx/validate.rs`)
```rust
pub struct Violation { pub rule: &'static str, pub part: String, pub message: String }
pub struct ValidateOptions { pub builtin_styles: bool }
pub fn validate(docx: &[u8], opts: &ValidateOptions) -> Vec<Violation>;
```
Every DOCX a test produces is validated and must give `[]`. **V01** ZIP readable, first entry
`[Content_Types].xml`, unique names, no directories, all mtimes 1980-01-01 00:00:00. **V02** non-media
parts well-formed; reading to `Eof` without error is not enough (quick-xml 0.42 accepts `<a><b>`,
`<a/><b/>`, `<a>&foo;</a>`, duplicate or unquoted attributes, U+0001, unbound prefixes, probe), so the
validator also keeps an element stack (every Start closed; exactly one root; only whitespace,
comments and PIs outside it), iterates every element's attributes with `with_checks(true)` and
`normalized_value(XmlVersion::Implicit1_0)?`, accepts an `Event::GeneralRef` only for
`amp`/`lt`/`gt`/`quot`/`apos` or a char ref whose `resolve_char_ref()` is an XML 1.0 char, checks
every text and attribute char with `is_xml_char`, and resolves every element and attribute prefix
against the in-scope `xmlns:*` (`xml` predeclared); one failing fixture per sub-check. **V03** one Default/Override per part, Overrides name parts,
`/word/document.xml` has the main type. **V04** `_rels/.rels` → `word/document.xml`. **V05** rel Ids
unique per file, internal targets exist, hyperlinks `TargetMode="External"`, every `r:id`/`r:embed`/
`r:link` resolves in its part's rels. **V06** child order (§5) in document, footnotes, styles,
numbering, settings. **V07** one body-level `w:sectPr`, last in `w:body`. **V08** bookmarks paired by
id within a part, ids unique across parts, names unique, ≤ 40 chars of `[A-Za-z0-9_]`. **V09** every
`w:hyperlink/@w:anchor` and `REF`/`PAGEREF`/`NOTEREF` target is a bookmark. **V10** field chars
balanced per part (begin, optional separate, end; nesting allowed). **V11** `wp:docPr/@id` unique
across parts. **V12** footnotes -1/0 are separator/continuationSeparator (by `w:type` and `w:id`: since T115 their
paragraph holds a border, not the `w:separator` child); each `footnoteReference` id ≥ 1 exists and is
referenced once. **V13** used numIds have a `w:num`, each `w:num` an
abstractNum, no duplicate ids, `ilvl` 0–8. **V14** pStyle/rStyle/tblStyle values are styleIds of that
type; styleIds unique; basedOn/next/link resolve; one default per type. **V15** each `w:tc` ends with
`w:p`; gridSpans per row sum to the `gridCol` count; `vMerge` continue only below restart/continue.
**V16** `w:t`/`w:instrText`/`m:t` with edge whitespace have `xml:space="preserve"`. **V17**
(`builtin_styles`) no theme attribute in `styles.xml`. **V18** media are referenced and their bytes
match the type (`\x89PNG`, `\xFF\xD8`; SVG: after an optional BOM, XML declaration, comments and
DOCTYPE, the first element is `<svg`). **V19** no `w:endnotePr` in settings, and no `w:footnotePr` but
§6.4's exactly: one child of the root holding `<w:footnote w:id="-1"/><w:footnote w:id="0"/>` and nothing else
(relaxed by T115's follow-up, 2026-11-29; pandoc writes none).
**V20** `dcterms:created`/`modified` both present (W3CDTF `…Z`) or both absent.

### 7.2 Read-back (helper by T04, wave 2; used by T40–T43) and 7.3 smoke (T43, `tests/docx_smoke.rs`)
Dev-dependency `docx-rs = { version = "=0.4.22", default-features = false }`. T04 writes `tests/common/docx.rs`:
`pub fn read_back(bytes: &[u8]) -> ReadBackCounts { paragraphs, styles, abstract_nums, images }` —
`docx_rs::read_docx_with_options(&bytes, ReadDocxOptions::default().with_image_previews(false))` must be `Ok`;
the counts of `document.children` paragraphs, `styles.styles`, `numberings.abstract_nums` and `images` are
asserted as an `insta` snapshot per fixture (`docx_snapshots__<fixture>__readback.snap`). Smoke (each tool
detected, else print `skipping`; no Word automation, osascript hangs, R3 §5): `textutil -convert txt -stdout out.docx`
exits 0 and contains every heading; `python3 -I -c "import docx,sys; d=docx.Document(sys.argv[1]); print(len(d.paragraphs), len(d.tables), len(d.inline_shapes))" out.docx`
equals the triple written in the test (python-docx from a venv, never installed by the test); `qlmanage -t -s 1000 -o <tmp> out.docx` PNG kept as an artefact.

### 7.4 Manual Word checklist (`docs/dev/docx-validation.md`, T43; run before each release on Word for Mac and Windows)
For `examples/*`, the showcase and `numbering.md` with a sub-figure group, an abstract heading and a
numbered `notoc` level-1 heading: no repair prompt;
`update_fields = true` → one "update fields" prompt, TOC and page-reference numbers appear, the
updated TOC leaves out `notoc` and abstract headings, every
figure/table/listing/equation number (both policies and the `(false, section)` fallback; sub-figures;
a figure after an unnumbered level-1 heading and after a numbered `notoc` one) and `NOTEREF` (still superscript) stays as cached, a hoisted nested footnote keeps
its number; `false` → no prompt; cross-reference and TOC links jump; SVG crisp, PNG
fallback in an older viewer; OMML editable, equation pictures on the baseline; lists restart, ☐/☒
sit where a bullet sits, right-aligned G before the text (D25); the bullets are the design's • ◦ ‣
(D24) in the paragraph's font, with no level `w:rPr` (C2); callouts form one box; token colours;
restyle test (change
Heading 1 colour and Callout Note fill in the ejected reference, rebuild: changes, header/footer and
page size come through); the file opens in LibreOffice and Google Docs.

## 8. Diagnostics
| code | level | raised by |
|---|---|---|
| `unsupported-construct` | warning (error with `--strict`) | remote/unsupported images, lists deeper than 9, table cells beyond the grid (T40/T41); §1.1 stubs |
| `math-conversion-failed` | warning (error with `--strict`) | §4.15 (T42) |
| `math-syntax`, `math-tag-ignored`, `math-macro-invalid` | warning (owner math.md §9) | §4.15 (T42) |
| `raw-skipped` | info, `check --target docx` only | non-`openxml` `Raw` (T71, markdown-dialect.md §10) |
| `docx-raw-invalid` | warning | malformed `openxml` raw text, dropped (T40) |
| `docx-unknown-anchor` | warning | a `Ref`, or a `#x` link to a label or `refs`, whose bookmark is not emitted (§4.9, T40) |
| `docx-style-kind-mismatch` | warning | a style name exists with another type (T04) |
| `docx-svg-no-fallback` | warning | SVG fallback PNG failed; SVG-only blip (T41) |

Diagnostics carry the enclosing block's span; an invalid reference document is an error, not a diagnostic.

> **Contract change (coordinator, 2026-11-01):** `check --target docx` adds `design-shadowed` (note):
> the reference document's `sectPr` or style names override design keys; the message names the parts
> (design.md §10). Design font files are not embedded (design.md §7.4, open point 1).

## 9. Verified API hints
```rust
// zip 9.0.5 (probes 2026-10-24/25: byte-identical twice, version-made-by 0x14 0x03 Deflated / 0x0A 0x03 Stored, mode 0o100644)
use zip::{write::SimpleFileOptions, CompressionMethod, DateTime, System, ZipWriter, ZipArchive};
let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated).compression_level(Some(6))
    .last_modified_time(DateTime::default()).system(System::Unix).unix_permissions(0o644);
let stored = deflated.compression_method(CompressionMethod::Stored).compression_level(None); // Some(_) → "Unsupported compression level"
let mut zw = ZipWriter::new(std::io::Cursor::new(Vec::new()));   // + use std::io::Write
zw.start_file("[Content_Types].xml", deflated)?; zw.write_all(xml.as_bytes())?;
let bytes = zw.finish()?.into_inner();
let mut ar = ZipArchive::new(std::io::Cursor::new(&bytes[..]))?;   // ar.by_name(name)?, ar.by_index(i)?.name()? → ZipResult<Cow<str>>
// quick-xml 0.42.0: names and values are &str now (QName(pub &str)); `unescape_value` is deprecated
use quick_xml::{events::Event, name::QName, Reader, XmlVersion};
let mut r = Reader::from_str(xml);
let (mut open, mut body_sect): (Vec<String>, Option<&str>) = (Vec::new(), None);  // open element names; the last body-level sectPr
loop { let start = r.buffer_position() as usize;
  match r.read_event()? {   // only a sectPr opened directly in w:body counts (a w:pPr/w:sectPr section break does not, §6.3)
    Event::Start(e) if e.name().as_ref() == "w:sectPr" && open == ["w:document", "w:body"] => { let n = e.name().as_ref().to_owned();
        r.read_to_end(QName(&n))?; body_sect = Some(&xml[start..r.buffer_position() as usize]); /* verbatim slice */ }
    Event::Start(e) => open.push(e.name().as_ref().to_owned()),
    Event::End(_) => { open.pop(); }
    Event::Empty(e) => for a in e.attributes() { let a = a?; let (k, v) = (a.key.as_ref(), a.normalized_value(XmlVersion::Implicit1_0)?); }
    Event::Eof => break, _ => {} } }
// imagesize 0.15.0: imagesize::blob_size(&bytes) -> ImageResult<ImageSize { width: usize, height: usize }> (PNG/JPEG/GIF/WebP; SVG → Err)
// syntect 5.3: state.parse_line(line, &ss) -> Result<Vec<(usize, ScopeStackOp)>, ParsingError>; for (text, op) in
//   syntect::easy::ScopeRegionIterator::new(&ops, line) { stack.apply(op)?; if text.is_empty() { continue } /* stack.as_slice() */ }
// presenter_rs src/pptx.rs (lift): fn escape(text: &str) -> String (l. 1860); fn clean(text: &str) -> String; fn is_xml_char(c: char) -> bool;
//   fn single_line(text: &str) -> String; XML_HEAD, NS_R, REL_IMAGE, REL_HYPERLINK, EMU_PER_INCH = 914_400, EMU_PER_POINT = 12_700;
//   test two_writes_give_the_same_bytes (l. 2688). Not `entries` (stored-only ZIPs): tests read parts with
//   ZipArchive::new(Cursor::new(&bytes[..])) + by_name(..)/by_index(..) + read_to_end.
// units: 1 in = 914 400 EMU = 1 440 twips; 1 twip = 635 EMU; 1 pt = 12 700 EMU = 20 twips; w:sz = half-points; border w:sz = 1/8 pt.
```

## Fixtures (PLAN §7)
- T04: `tests/fixtures/docx/reference.docx`, assembled from hand-written XML by the `#[ignore]`d
  test `regenerate_reference_fixture` (`tests/docx_reference.rs`; a normal test asserts the file
  equals its output): styles with heading 1 colour `FF0000` and a redefined `Callout`; a
  paragraph-level sectPr (ignored) and a body-level A5 sectPr referencing `header1.xml` ("REFERENCE
  HEADER") as `rId100`; settings with `w:updateFields w:val="false"`, `w:rsids`, `w:compat`,
  `w:footnotePr`, `w14:docId`; numbering with abstractNum/num 5 (kept) and 991/1000 (dropped);
  `theme/theme1.xml`, `fontTable.xml`, `webSettings.xml`, `docProps/app.xml`. Unit tests per module;
  `validate.rs` has one failing input per rule (V02: per sub-check); `tests/common/docx.rs` (§7.2).
- Hand-written resolved-IR inputs (no frontend needed) under `tests/fixtures/docx/ir/`: T40 owns
  `{blocks,lists,code,callouts,footnotes,refs,cells}.json` and creates `tests/docx_snapshots.rs`, which
  runs over every `ir/*.json` plus `tests/fixtures/ir/sample-document.json` (T01): every generated
  part pretty-printed (`docx_snapshots__<fixture>__<part>.snap`), validator, read-back; T41 owns
  `{figures,tables,toc,bibliography}.json`, T42 `math.json` (they only add files). The harness
  registers each `tests/fixtures/docx/images/*` with `AssetRegistry::register_bytes` (content-hash
  ids, the same on every machine) and the JSON uses those ids. T41: `tests/fixtures/docx/images/{dpi144.png
  (pHYs 5669 ppm), jfif300.jpg, drawing.svg, anim.gif, pic.webp}` (`pic.webp` made once with
  image-webp 0.2.4's `WebPEncoder` in a throwaway program) and end-to-end builds of
  `tests/fixtures/md/{figures,tables,math,references,footnotes,raw,numbering}.md`.
- T43: `reference.docx` regenerated with a header image and a theme picture fill
  (`word/theme/_rels/theme1.xml.rels` → `../media/…`), tested with a body figure → `validate() == []`
  (§6.2 ids); `reference-localized.docx` (`heading 1` has id `berschrift1`); the showcase snapshot;
  when `pandoc` is installed, its default reference (`pandoc -o <tmp>/ref.docx
  --print-default-data-file reference.docx`, generated at test time, never vendored) as the
  showcase's reference → `validate() == []`.

## Open points (local choices)
- T04: whether `StyleTable` parses `assets/docx/styles.xml` once into a `LazyLock`; message wording.
- T40: run-merging implementation; whether code tokens are computed per block or cached per (lang, text).
- T43: the showcase's sample texts and the grey PNG's bytes.

## Deviations from PLAN.md and the brief
- **Per-section captions** use the chapter number as literal text + `SEQ … \s 1`, not the brief's
  `STYLEREF 1 \s`: that switch returns a heading's *list* number, but writer's heading numbers are
  Section Number text (pandoc's form, also binding), so Word's recomputation (on by default) would
  print an error or nothing. The literal part stays right unless a figure is moved to another chapter;
  where Word's own count would differ (sub-figures, unnumbered or unlisted level-1 headings) the field gets `\r n` (§4.11).
- **Task split** (PLAN §5): bookmarks and internal links (§4.9) are T40's and the numbered-equation
  frame (§4.15) T42's, not T41's; T04 also writes the §1.1 cross-file stubs and the read-back helper
  (§7.2; vendored-assets.md's docx-rs row says "read-back, T43").
- **`m:mathPr`** (§6.4) is Word's own template value (verified), not math.md §5.1's pandoc list
  (`wrapRight`, no `defJc`/`wrapIndent`); math.md §5.1's list and its "not written" sentence are
  superseded, and T42 writes no settings.
- `w:updateFields` is in pandoc's copied-settings list but follows `[docx] update_fields`.
- Copied reference parts = targets of its theme/fontTable/webSettings/header/footer relationships
  (transitively), not pandoc's fixed paths; `app.xml` regenerated, no `custom.xml`; the sectPr is the
  body-level one (pandoc takes the first found, possibly a paragraph-level section break).
- New runtime dependency `imagesize` 0.15.0 (MIT; R3 §6, PLAN §9) for pixel sizes; T00 adds it.
- `docx::xml` lives inline in `src/docx/mod.rs` (PLAN §3.2 has no `xml.rs`); `custom_style.rs`
  (T43's only source file) hosts the eject showcase, while `custom-style` is honoured by T40
  through `StyleTable::custom` (T04). "Callout Title" is a character style so the title shares the box.
