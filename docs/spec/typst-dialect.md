# Spec: typst dialect, `@writer/doc`, the embedded compiler

**Status:** contract. Implemented by T03 (§6 World incl. `world_inputs` (§6.2), the
`IncludeProvider` trait and `Synthesized` (§6.4), `SourceMap` complete with `from_lines` (§5.1),
§8.1–8.3 compile, §9 renditions and MathML), T31 (§4 package, `typst::package::eject`), T30 (§5
emitter, building its source map with T03's `SourceMap::from_lines`), T32 (§8.4 PDF pipeline,
including the `[pdf] template` mount and `EmitOptions.template` of §4.6/§6.3, `dump --typst`, the
oracle test, emitter snapshots of the Markdown fixtures), T34 (§10 `--to typst` export, including
the template copy, and the BYO-template end-to-end test of §4.6), T50 (§2–§3 frontend), T52 (`.typ`
inputs end to end, §7's round-trip golden), T53 (§2.7 `.md`/`.ipynb` includes, §6.4's
`MarkdownIncludes::synthesize` body, `include-notebook`), T71 (§7 lints), T72 (§10 eject wiring), T16 (§6.4's provider installation and
its stub). Consumers: T16 (dispatch), T20/T24 (`accessed()`, pages),
T1A/T41/T42/T60 (renditions, MathML), T73 (diagnostic mapping), the guide.

Frozen specs cite sections by number: config.md → §3 (arguments), §4 (template); cli.md → §2
(subset), §7 (lints); ir.md §3 → §6 (`/__assets/`). Types not defined here are ir.md's and
config.md's. Pins: typst crates **0.15.1**, `@writer/doc` **0.1.0**, vendored `@preview/mitex`
**0.2.7** (latest on packages.typst.org, 2026-10-24; vendored-assets.md is authoritative for its
files). Facts come from R1, R2, R4, R5 and probes run for this spec and its review
(`scratchpad/build/typst-dialect-probe`, `td-*-review`, `td-maint-probe`; quoted as *probe*).

## 1. Modules and constants
| file | owner | contents |
|---|---|---|
| `src/typst/mod.rs`, `world.rs` | T03 | `pub const WRITER_DOC_VERSION: &str = "0.1.0"; pub use crate::vendor::MITEX_VERSION;` `WriterWorld` (§6), `world_inputs` (§6.2), the `IncludeProvider` trait and `Synthesized` (§6.4) |
| `src/typst/{compile,render,html,sourcemap}.rs` | T03 | §8.1–8.3, §9; `SourceMap` complete incl. `from_lines` (§5.1) |
| `src/typst/package.rs` | T03 (serving), T31 (`eject`, `install_dir`) | reads `@writer/doc` through `crate::vendor::get("typst/writer-doc/<vpath>")` and `@preview/*` through `vendor::typst_package_dir` (vendored-assets.md §5.1, §5.3); no embed of its own |
| `src/typst/emit.rs`, `frontend.rs`, `includes.rs` | T30, T50, T53 (T16: `MarkdownIncludes` stub) | §5; §2–§3 (`typst::frontend::parse`, ir.md §4); §6.4's `MarkdownIncludes` (the trait is T03's, in `world.rs`) |
| `assets/typst/writer-doc/**` | T31 (+T53 in `cells.typ`) | §4 |

> **Contract change (coordinator, 2026-11-01):** `WRITER_DOC_VERSION` becomes `0.2.0` when T84 adds
> the `writer-div` export (design.md §6.4, open point 10); the import line of §5.3, the
> `eject typst-package` directory and the snapshots follow.

## 2. The structured subset: typst → IR (T50; §2.7 also T53)

> **Contract change (coordinator, 2026-10-28):** T50 may split its implementation
> into private frontend/{walker,literals,metadata,calls,tables,normalize}.rs children,
> declared only in frontend.rs. Target-free check activates with T50; T71's
> per-target guard and T52's target dispatch stay explicit. The pipeline applies
> final CLI strictness before returning Typst Prepared, so metadata cannot
> weaken a CLI strict flag before subset rendering. The shared missing-asset
> parser accepts the optional Typst column suffix for watch recovery.

### 2.1 Entry point and failure policy
`pub fn parse(source: &SourceInfo, text: &str, config: &Config) -> Result<Parsed>` (ir.md §4):
`Source::detached(text)`; every error of `root.errors_and_warnings()` is `E-TYP-SYNTAX` and the result
is `Ok(Parsed)` with `blocks: []` (R2 §3.3: one unclosed `(` swallows the rest of the file); every
warning is `W-TYP-SYNTAX` (same message, hint and column rules; the IR is still built; *probe*:
```` ```c++ ```` warns "no whitespace between language tag and raw text"). Otherwise walk the root
`Markup` with the typed AST (R2 §2.7), positions from `LinkedNode` offsets. Every diagnostic has
`span: SourceSpan { start_line, end_line, file }` (`Lines::byte_to_line` + 1) and a message ending in
` (col N)` (`byte_to_column` + 1). `E-TYP-*` are `Level::Error`, `W-TYP-*` `Level::Warning` (§2.8;
math.md §9 owns `E-TYP-MATH-CODE`, a warning); `E-TYP-*` errors fail the input's `html`, `docx` and
`latex` targets (cli.md: the others are still written). The `pdf` target of a `.typ` input never
consults the IR; when it is the only target the frontend still runs (T52), its diagnostics are
dropped and its `meta.date` feeds §8.4's timestamp policy and `World::today`. `[typst] strict =
true` or `--strict` raise every `W-TYP-*` to `Level::Error` (code unchanged; cli.md names
`W-TYP-*`). The frontend applies `Config::merge_front_matter` (§3) to a clone of `config` before
using it. **Assembly:** `document.source = source.clone()`, `document.assets =
registry.infos(&source.base_dir)`, `includes` per §2.7, and `features` from content (ir.md §2.6):
`math` for any equation, `mi` or `mitex`, `code` for any `CodeBlock` or `Cell`, `notebook` for any
`Cell`, `citations` for any `Cite`, `footnotes` for any `Footnote`, merged across includes
(`Features::merge`).

### 2.2 Markup → IR
A `Markup` is flat (R2 §3.1). **Block-level** children end the current paragraph: `Heading`,
`ListItem`/`EnumItem`/`TermItem`, `Equation` with `block()`, `Raw` with `block()`, `ModuleInclude`,
and calls to `figure image table quote(block: true) list enum terms align block par pagebreak colbreak
line outline bibliography v heading callout mitex listing code-cell include-notebook`,
`raw(block: true)` and `math.equation(block: true)`. A paragraph is a maximal run of other children
between `Parbreak`s and block-level children; leading/trailing spaces are trimmed, adjacent `Text`
merged, empty paragraphs dropped.
Statements (`set`, `let`, `show`, `import`), comments, `Semicolon` and `Hash` leaves are zero-width.

| syntax | IR |
|---|---|
| `Text` / `Escape` (`get()`) | `Text` |
| `Space` | `SoftBreak` if it contains a newline, else `Text(" ")` |
| `Linebreak` (also `linebreak()`) | `LineBreak`; a `Space` directly before or after it is dropped (`a \⏎b` is `Text`, `Space`, `Linebreak`, `Space("\n")`, `Text`, *probe*) |
| `Shorthand` | `Text` of `get()`: `~`→U+00A0, `--`→U+2013, `---`→U+2014, `...`→U+2026, `-?`→U+00AD, `-`→U+2212 |
| `SmartQuote` | `Text` chosen by a port of typst's `SmartQuoter::quote` (typst-library 0.15.1 `text/smartquote.rs`), one quote stack per paragraph, `before` = the previous character (none → space; math or image → U+FFFC): after a digit `′`/`″` unless the innermost open quote has this kind; `'` after a letter or U+FFFC → `’` unless the innermost open quote is single; close (`”`/`’`) when the innermost open quote has this kind and `before` is not whitespace or `([{`; otherwise open (`“`/`‘`) (*probe*: `"well-" and 5' and x"y"` → `“well-” and 5′ and x“y”`) |
| `Strong`, `Emph` | `Strong`, `Emph` (body walked as inlines) |
| `Raw`, `block() == false` | `Code { text: lines joined by "\n", attrs: { classes: [lang] if lang } }` |
| `Raw`, `block() == true` | `CodeBlock { lang, text: lines joined by "\n", attrs: {} }` |
| `Link` (auto-link) | `Link { inlines: [Text(url)], url, title: None }` |
| `Ref` | `Ref { target, supplement, form: Normal }`: `@t` → `None`, `@t[]` → `Some([])`, `@t[x]` → `Some(walked x)`; `FootnoteRef` when `target` (with `writer-fn-` stripped as in §2.3) labels a footnote (post-walk fix-up) |
| `Heading` | `Heading { level: depth, inlines: body }`; depth > 6 → level 6 + `W-TYP-ARG-IGNORED` naming the depth (ir.md: 1–6) |
| `ListItem` / `EnumItem` | consecutive items of one kind separated only by `Space`/`Parbreak` form one `List`; `tight` = no `Parbreak` between items (then forced `false` if an item holds a block other than `Paragraph`/`List`/`CodeBlock`, ir.md §2.1); `Ordered { start: first item's number() or 1 }` |
| `TermItem` | consecutive items → one `DefinitionList`; each item → `DefinitionItem { term, definitions: [description blocks] }` |
| `Equation` | `block()` → `Block::Math { source: body full_text trimmed, dialect: Typst }`; else `Inline::Math` |
| `#ident` | a recorded literal `let` (§2.6): `Str`/`Int`/`Float` → `Text`, content → its walked markup; else `E-TYP-IDENT-UNKNOWN` |
| `CodeBlock`, `Conditional`, loops, `Closure`, `Contextual`, `Binary`, `Unary`, other `FieldAccess`, `DestructAssignment`, `FuncReturn`, `LoopBreak/Continue` | `E-TYP-CODE-UNSUPPORTED`, dropped |

Equations are kept verbatim (`Block::Math`/`Inline::Math`, dialect `Typst`), `#` code included: math.md
owns all math-level diagnostics; code inside math is diagnosed per target by math.md §9
(`E-TYP-MATH-CODE`, LaTeX only) and by the `equation_mathml` fallback (math.md §3.5).

> **Table capacity (coordinator, 2026-10-28):** Structured tables are bounded
> to 65,536 grid slots across their sections. Checked column/span expansion
> beyond that budget emits E-TYP-ARG-INVALID and drops the table call while
> retaining surrounding content. Native PDF compilation remains independent.
> Auto/percent track mixtures and all-fr ratios are supported; fr mixed with
> auto/percent is unsupported. Cell auto/vertical-only alignment inherits the
> column instead of replacing its horizontal alignment.

> **Literal content capacity (coordinator, 2026-10-28):** Captured content
> shares a replay allowance across included files: at most 64 active content
> expansions and 65,536 replayed expressions/content entries per parse. The
> first exceeded limit emits a located E-TYP-ARG-INVALID and drops that replay.
> Direct source markup does not consume this allowance. This bounds recursive
> literal bindings without evaluating code or changing native PDF behavior.
> Each decoded literal value also has a 65,536-node, 64-level and 8 MiB string
> allowance, checked before cloning bound arrays/dictionaries. Excess values
> emit E-TYP-ARG-INVALID. Ordinary literal arrays and aliases remain supported.

### 2.3 Labels
A `Label` attaches to the nearest preceding sibling in the same `Markup` that is not `Space`,
`Parbreak` or a comment (typst-eval 0.15.1 `markup.rs`: `Unlabellable` = space, parbreak, tag;
*probe*: `= H⏎⏎<sec-x>` labels the heading); none (start of the markup) → `W-TYP-LABEL-ORPHAN`.
Targets: `Heading` → `attrs.id`; block `Equation`, `math.equation`, `mitex` → `Block::Math.attrs.id`;
`figure` → `Figure.attrs.id`; `table` → `Table.attrs.id`; `Raw`/`raw`/`listing` → `CodeBlock`/`Code`
`attrs.id`; `link`, `box(image(..))` → `Link`/`Image` `attrs.id`; `metadata(none)` → §2.4's empty
`Div`/`Span`; `footnote[..]` → `Footnote.label` (a label `writer-fn-X` yields `label: Some("X")`,
§5.6); `callout` → `Callout.attrs.id`; `code-cell` → `Cell.attrs.id`; anything else →
`W-TYP-LABEL-IGNORED`. Labels already satisfy references.md's alphabet; `label("x y")` is
`label-invalid`.

> **Labelled plain tables (coordinator, 2026-10-28):** Keep the label on the
> inner Table, with reference kind Other. After figure inference, normalize a
> labelled Table outside an existing Table figure into an unnumbered,
> captionless Table figure with no outer id and the same span. This satisfies
> IR invariants without assigning a table number or changing reference kind.
> If that table contains nested figures, carry its id on a containing Div and
> clear only the table id instead; this is the representable Other-kind anchor
> without forbidden figure nesting. Enclosing non-Other figures downgrade when
> required by the same invariant, without discarding labels or content.

### 2.4 Allow-listed calls (callee `Ident` or `FieldAccess`, optionally through an import alias)
Named arguments not listed are `W-TYP-ARG-IGNORED`, except the *silent* ones (layout-only, PDF
only). A required argument missing or of the wrong shape is `E-TYP-ARG-INVALID`; `..spread` is
`E-TYP-ARG-SPREAD`; any other callee is `E-TYP-CALL-UNKNOWN`.

| call | IR | mapped args · *silent args* |
|---|---|---|
| `figure(body, caption:, kind:, numbering:)` | `Figure { kind, caption, body, attrs }` | kind: explicit `image`→Image, `table`→Table, `raw`→Listing, any string→Other + `W-TYP-FIGURE-KIND`; else from body (a content block holding only one such child counts as that child): `image(..)`→Image, `table(..)`→Table, `Raw`/`raw(..)`/`listing(..)`→Listing, anything else (incl. `Equation`) → Other; a body not matching ir.md §2.2's shape for the kind → Other; `numbering: none` → class `unnumbered` (references.md §2.3) · *placement, scope, gap, outlined* (`supplement`, other `numbering` values warn) |
| `image(path, width:, height:, alt:)` | `Paragraph[Image]` at block level; inside `box(..)` → inline `Image` | path `Str` or `path(Str)`, relative to the file (`/x` = World root, §6.1), registered with `AssetRegistry::register_file`; missing → `missing-asset` (markdown-dialect.md §4.3); width/height `Numeric` in pt/mm/cm/in/em or `%` → `attrs.pairs` (`"70%"`, `"3cm"`), `auto` → none; alt `Str` → `[Text]`; with both width and height the image is stretched to the box in every output (design.md §4.5), where Typst's own default `fit` covers it · *fit, scaling, format, page* |
| `std.layout(region => image(path, width: calc.min(..), ..))` | as `image(..)`, without a width | writer's own form of an image with a natural size (design.md §4.5, T110), at block level or inside `box(..)`: the closure's body must be one `image(..)` call, whose `calc.min(..)` width is dropped and whose other arguments map as for `image`; any other `std.layout(..)` is `E-TYP-ARG-INVALID` |
| `table(columns:, align:, ..cells)` | `Table` | columns: `Int` n, or an array of tracks (`auto` → `width: None`; `x%` → `Some(x/100)`; all-`fr` arrays → `fr/sum`); align: one alignment or an array per column, as a physical side (`left`→Left, `center`→Center, `right`→Right, `auto`→Default; `start`→Left and `end`→Right, swapped in a right-to-left document, T118 D62; `x + y` takes the horizontal part; a `table.cell`'s `align` alike); cells fill a column×row grid row-major honouring colspan/rowspan, short last row padded with empty cells; cell content must be one paragraph (else paragraphs joined with `LineBreak`, other blocks dropped, `W-TYP-TABLE-CELL`); `Str` cells → `Text` · *rows, stroke, inset, fill, gutter, column-gutter, row-gutter* |
| `writer-table(head:, body:, foot:, ..)` / `writer-th(cell)` | `Table`, as `table(..)` / a `TableCell` with `header: true` | writer's own calls (§5.4; T114): `writer-table` takes `table`'s arguments and lays the table out in the design's look, its row counts *head, body, foot* silent (the sections give them); `writer-th` wraps a cell, its content or a `table.cell(..)[..]`, outside the head rows (a row header, D31), takes one positional cell (`E-TYP-ARG-INVALID` otherwise; a named argument is `W-TYP-ARG-IGNORED`, as for any call); alone, outside a table, it is `E-TYP-ARG-INVALID` as `table.cell` is |
| `table.header(..cells)`, `table.footer(..cells)`, `table.cell(colspan:, rowspan:, align:)[..]` | `head` / `foot` rows, `TableCell` | `header: true` for header cells · *repeat, fill, stroke, inset*; `x:`/`y:` warn |
| `table.hline(..)`, `table.vline(..)`, `v(..)`, `h(..)`, `colbreak(..)` | nothing | silent |
| `quote(block:, attribution:)[..]` | `block: true` → `BlockQuote`; else `Text("“") + inlines + Text("”")` | `attribution` warns |
| `list(tight:, ..items)`, `enum(start:, tight:, ..items)`, `terms(..terms.item(t, d))` | `List` / `DefinitionList` | items are content blocks walked as blocks |
| `align(dir)[..]`, `block[..]`, `par[..]`, `box[..]`, `text(..)[..]` | `Div { classes: [dir] }` for `left`/`center`/`right` else `Div {}`, where the class `left` is the text's start and `right` its end (D62): `start`→`left`, `end`→`right`; `left`/`right` are absolute and swap in a right-to-left document (T118); `block` → `Div { pairs: {typst-block: "true"} }`, a container Typst breaks no page in (design.md D67), which HTML, Word and LaTeX ignore; `par` → its blocks; `box`/`text` → `Span { attrs: {} }` | all other args silent |
| `strong`, `emph`, `underline`, `strike`, `smallcaps`, `super`, `sub` `[..]` | `Strong`, `Emph`, `Underline`, `Strikeout`, `SmallCaps`, `Superscript`, `Subscript` | |
| `overline[..]`, `highlight[..]` | `Span { classes: ["overline"] }` / `["highlight"]` | in the PDF (T118, D55, D56), `writer-doc` draws an overline without an explicit offset at the font's ascender, as CSS does, and fills a highlight with the design's `colors.highlight`; Word shades a highlight's runs and has no overline (design.md exception 8) |
| `writer-unresolved[..]` | `Span { classes: ["unresolved-reference"] }`, references.md §4.7's placeholder | writer's own call for `[?label]` (§5.6; T111, R13 D21) |
| `writer-subcaption[..]` | `Span { classes: ["subcaption"] }`, a notebook panel's subcaption | writer's own call (§5.5; §4.2's D70 contract change; design.md D70, C118) |
| `raw(text, lang:, block:)` | `Code` / `CodeBlock` | text must be `Str` |
| `heading(level:, numbering:, outlined:)[..]` | `Heading` (level default 1, > 6 as §2.2); `numbering: none` → class `unnumbered`; `outlined: false` → class `notoc` (references.md §2.2) | *bookmarked* |
| `math.equation(block: true, numbering: none, $ … $)` | `Block::Math` (dialect `Typst`, class `unnumbered`) | the only accepted shape (§5.4) |
| `metadata(none)` + label | the only content of its paragraph → `Div { attrs: { id }, blocks: [] }`, else `Span { attrs: { id }, inlines: [] }` (the emitter's anchor, §5.6) | other `metadata(..)` silent |
| `link(dest)[body]` | `Link`; dest `Str` → url, `Label` → `#label`; no body → `[Text(dest)]` | |
| `footnote[body]` / `footnote(<l>)` | `Footnote { blocks, label }` / `FootnoteRef { label }` (`writer-fn-` stripped as in §2.3) | *numbering* |
| `cite(<key>, form:, supplement:)` | `Cite { items: [{ key, locator: plain text of supplement }], mode }`; `form`: `"normal"`/`"prose"`/`"year"`/`"author"`/`"full"`/`none`; `cite` calls separated only by `Space` form one `Cite` group (a call with a different form starts a new group) | `style` warns |
| `ref(<l>, form:, supplement:)` | `Ref { form: Normal \| Page }` | |
| `pagebreak(..)` / `line(..)` or `writer-rule()` / `outline(depth:)` / `linebreak()` | `PageBreak` / `ThematicBreak` / `Toc { depth }` (default: effective `document.toc` depth, else 3) / `LineBreak` (§2.2) | *weak, to, length, title, indent*; `writer-rule` is writer's own call for a thematic break (§5; T112). `weak: true` without `to:` sets the `PageBreak`'s `weak`, which only the trailing check reads. A `pagebreak()` with no rendered block after it is dropped from the IR with the warning `page-break-trailing`: "`#pagebreak()` ends the document; HTML, Word and LaTeX drop it, and the PDF compiled from this source keeps an empty last page; remove it" for a strong break or one with `to:` (design.md D66, C109, exception 51), and D66's "`#pagebreak()` ends the document and makes no page; remove it" for a weak one, for which Typst makes no page either. One inside a container (a list, `terms`, `quote(block: true)`, a `footnote`, a `block`, …) is dropped from the IR with the error `page-break-in-container` in check, HTML and Word (D67); the PDF compiled from the source reports Typst's own error, so the pipeline's native `.typ` filter keeps writer's out of it. `align` is no container. An `outline()` that lists no entry (no heading at or above its depth, or only `outlined: false` ones; the bibliography's entry counts) is dropped from the IR with the warning `toc-empty`: "`#outline()` has no entries; HTML, Word and LaTeX leave it out, and the PDF compiled from this source keeps its title; add headings, or remove it" (design.md D68); the PDF, compiled from the source, prints Typst's title (exception 54), and the native filter lets the warning through. With `title: none` that PDF prints nothing either, and the warning reads "`#outline()` has no entries and is left out; add headings, or remove it" (C112); so does the contents a `toc` from `writer.toml` or front matter inserts in a source without `writer-doc`, which places no outline in that PDF ("the table of contents has no entries and is left out; add headings, or set `toc` to false"). A `pagebreak()`, strong or weak, before only an outline whose title that PDF prints is trailing in the IR (C109) and warns "`#pagebreak()` ends the document; HTML, Word and LaTeX drop it, and the PDF compiled from this source keeps a last page with only the contents title; remove it"; before only one that prints nothing it warns as above. A PDF-only build reports `toc-empty` and `page-break-trailing` only when the frontend read the whole source, with no `E-TYP-` or `W-TYP-` finding besides `W-TYP-DUPLICATE-BLOCK` and `W-TYP-PACKAGE-VERSION`: headings a function makes, or an `outline(target:)`, which the IR cannot read, fill that PDF's outline (C112) |
| `bibliography(sources, style:)` | `Bibliography`; `sources` (`Str`, `path(Str)`, array) → `vars.bibliography`, `style` → `vars.cite_style` (§3) | *title, full* |
| `writer-cite[source][rendered]` | the inlines of `source` (`@key`, `#cite(..)`, with prefix and suffix text), read as above | writer's own citation (§5.6; T115, C46): `rendered` is writer's text and is not read; exactly two positional arguments |
| `writer-bibliography(sources:, style:, title:)[entries]` | `Bibliography`; `sources` and `style` as `bibliography`'s | writer's own bibliography (§5.6; T115, C46) · *title*; the entries (`writer-bib-entry(key, prefix:, hanging:)[..]`, which alone maps to nothing) are writer's rendering and are not read |
| `callout(kind:, title:)[body]` | `Callout { kind (default "note"), title, blocks }` | |
| `mi(src)` / `mitex(src, numbering:)` | `Inline::Math` / `Block::Math` with `dialect: Latex`; `src` a `Raw` (its text) or `Str`, minus a leading copy of `macros_as_newcommands(&macros_from_config(&config.math.katex_options))` of the effective config (math.md §6); `numbering: none` → class `unnumbered` | |
| `listing(numbered:, start:, highlight:, plain:)[raw]` | `CodeBlock` with class `numbered`/`plain`, pairs `start`, `highlight` | |
| `code-cell(index:, count:, lang:, input:, prompts:, kinds:)[out]..` | `Cell` with `index`, `language` = lang, `source` = the input raw's text, `execution_count` = count, `show_input` = input is not `none`, `show_output` = any outputs; per trailing block one `CellOutput` with one candidate (mime `text/x-typst`, the walked blocks), of the kind at its position in `kinds` (`"stdout"`/`"stderr"` → `Stream`, `"error"` → `Error` with empty name and value, `"display"`, `"result"` with `execution_count` = count), else `Display`; `prompts` (a boolean) is the configuration's and only checked (T113) | |
| `include-notebook(file, cells:, tags:, hide-input:, hide-output:)` (`file` = `path(Str)` or `Str`) | the blocks of `notebook::parse_with(source, json, &effective_config, ParseOptions { includes: &mut *crate::markdown::include::cell_includes_in(source, &chain), nested: true, selection })` (`source` = the notebook, `chain` as §2.7; notebook-mapping.md §7.3, authoritative; T53) | |

> **Contract change (coordinator, 2026-11-01):** `writer-div(style: S, classes: C)[body]` joins the
> allow-list: it maps to `Div { attrs: { classes: C, pairs: { "custom-style": S } } }` (no pair when
> `S` is `none`), so the §7 round trip of design.md §6.4's emitter output holds (T84).

### 2.5 Literal arguments
`Str`, `Int`, `Float`, `Bool`, `none`, `auto`, `Numeric`, `Label`, `ContentBlock`, alignment idents
(`left right center top bottom horizon start end`) and their `+`, `Unary(-)` of a number,
`Array`/`Dict` of literals, `path(Str)`, `label(Str)`, `datetime(year:, month:, day:)`, idents bound
by a literal `let`, and allow-listed calls where §2.4 expects them (`image` in `figure`, `table.*` in
`table`). Trailing `[..]` blocks are positional arguments (R2 §3.1).

### 2.6 `show`, `set`, `let`, `import`
- **`#show: writer-doc.with(..)`** (also `#show: writer-doc`, or `alias.writer-doc.with(..)`) as a
  child of the root `Markup`: the first one is parsed per §3; later ones and any other show rule are
  `W-TYP-SHOW-IGNORED`. The name is matched whatever module exports it (a BYO template, §4.6).
- **Top-level set rules** (children of the root `Markup`) write `DocMeta` or front-matter-style keys
  into `DocMeta.vars` (§3), later in source order wins: `set document(title:, author:, date:,
  keywords:, description:)` → `DocMeta`; `set text(lang:)` → `lang`; `set heading(numbering: p|none)`
  → `numbering.headings = p|false`; `set math.equation(numbering: none|p)` → `numbering.equations =
  "none"|"all"`; `set page(paper:)` → `paper`; `set bibliography(style:)` → `cite_style`. Other args
  of these targets and set rules on `par table raw list enum terms block image figure.caption
  footnote.entry quote outline align` are silent; anything else, and set rules not at the top
  level, is `W-TYP-SET-IGNORED`.
- **`let`**: `#let name = <literal>` binds for the rest of the enclosing markup (a scope per content
  block); closures and destructuring are `W-TYP-LET-IGNORED` (later calls → `E-TYP-CALL-UNKNOWN`).
- **`import`**: `"@writer/doc:<v>"` and `"@preview/mitex:<v>"` (any item list, `*`, `as alias`) are
  recognised; `<v>` ≠ `WRITER_DOC_VERSION` / `MITEX_VERSION` is `W-TYP-PACKAGE-VERSION`. Every
  other import is `W-TYP-IMPORT-IGNORED` and names it imports are unknown callees.

### 2.7 Includes (T50 for `.typ`, T53 for `.md`/`.ipynb`)
`#include "p"` (or `path("p")`) at block level: `p` relative to the including file; kind by
`ir::detect_kind`. `.typ` → this frontend recursively; `.md` → `markdown::parse` with a clone of the
effective config whose `document.toc` is `Toc::Off` (no `Toc` at the include position) and
markdown-dialect.md §8's rules (front matter → `include-meta-ignored`). `markdown::parse` merges the
included file's own front matter over that clone (ir.md §4), so a `toc` key there still makes it
insert its `Toc` (markdown-dialect.md §2.1); the arm therefore removes `Parsed.document.blocks[0]`
when it is a `Block::Toc` with `span: None` (only that inserted `Toc` has no span, ir.md §2.8; an
explicit `:::toc` keeps its span and stays), as markdown-dialect.md §8 requires; `.ipynb` →
`notebook::parse_with(source, json, &effective_config, ParseOptions { includes: &mut
*crate::markdown::include::cell_includes_in(source, &chain), nested: true, selection:
Selection::default() })` (`source` = the notebook; `chain` = the canonical paths of the `.typ` files
from the main file to the including one, outermost first; notebook-mapping.md §7.3; never
`notebook::parse`). T50
writes the `.typ` arm and one `.md`/`.ipynb` arm raising `E-TYP-INCLUDE-MISSING` ("including
.md/.ipynb from typst arrives in T53"); T53 replaces that arm. Blocks are spliced in place; assets,
features and diagnostics merged; every block gets `SourceSpan.file`; `Document.includes` lists every file,
transitively, in first-use order. Missing/unreadable → `E-TYP-INCLUDE-MISSING`; a cycle (message names
the chain) → `E-TYP-INCLUDE-CYCLE`; nesting deeper than 8 → `E-TYP-INCLUDE-DEPTH`; a non-literal path
→ `E-TYP-INCLUDE-DYNAMIC`. The PDF compile serves `.md`/`.ipynb` through §6.4.

> **Included metadata (coordinator, 2026-10-28):** A Typst child uses its own
> effective config while walking, but never changes the outer DocMeta. Explicit
> nonempty show/set metadata emits include-meta-ignored at the include site.
> Remove only a synthetic span-None child TOC; keep explicit outline blocks.
> Invalid known literal argument shapes emit E-TYP-ARG-INVALID and skip the
> argument; nonliteral template arguments emit E-TYP-TEMPLATE-ARG. Remaining
> genuine config validation failures keep the existing Result error contract.

### 2.8 Diagnostic codes
| code | level | meaning |
|---|---|---|
| `E-TYP-SYNTAX` · `E-TYP-CODE-UNSUPPORTED` | error | parser error (message, hints from `SyntaxDiagnostic`) · code outside the subset |
| `E-TYP-CALL-UNKNOWN` · `E-TYP-IDENT-UNKNOWN` | error | callee not allow-listed · `#x` without a literal binding |
| `E-TYP-ARG-INVALID` · `E-TYP-ARG-SPREAD` · `E-TYP-TEMPLATE-ARG` | error | wrong/missing argument shape · `..args` · non-literal `writer-doc.with` argument (skipped, §3) |
| `E-TYP-INCLUDE-MISSING`, `-CYCLE`, `-DEPTH`, `-DYNAMIC` | error | §2.7 |
| `W-TYP-SYNTAX` · `W-TYP-FIGURE-KIND` | warning | parser warning (as `E-TYP-SYNTAX`) · a string `kind:`: its own counter in the PDF, the image counter in HTML/DOCX/LaTeX (references.md §2.3) |
| `W-TYP-ARG-IGNORED`, `-SET-IGNORED`, `-SHOW-IGNORED`, `-LET-IGNORED`, `-IMPORT-IGNORED` | warning | construct kept by the PDF only |
| `W-TYP-LABEL-ORPHAN`, `-LABEL-IGNORED` · `W-TYP-TABLE-CELL` | warning | §2.3 · table cell content is not one paragraph |
| `W-TYP-PACKAGE-VERSION` · `W-TYP-PATH-STRING` | warning | imported `@writer/doc`/`@preview/mitex` version ≠ embedded · a `str` where the package needs `path(..)` (§3) |
| `W-TYP-DUPLICATE-BLOCK` · `W-TYP-TEMPLATE-IGNORED` | warning | `toc`/`bibliography` given to `writer-doc` and also placed explicitly (the PDF shows both) · `[pdf] template` set for a `.typ` input (T52) |
| `W-TYP-RAW-CITE` | warning | `writer check`, PDF and Typst targets: raw Typst in Markdown or a notebook cites (a `cite` call, or `@key` naming no label) and no raw Typst places a `#bibliography`; writer's bibliography is its own content, not Typst's (§5.6, T115) |

`unresolved-reference`, `duplicate-label`, `ambiguous-label`, `unnumbered-target` and
`unknown-citation-key` are resolve's, raised on this frontend's `Ref`/`Cite` shapes exactly as for
Markdown (markdown-dialect.md §7.3).

## 3. `writer-doc.with(..)` arguments (T50 parses, T31 implements, T30 emits)

The vocabulary is config.md §3's front-matter keys in kebab-case: those arguments, and every key at
every nesting level of their dict values (`numbering`, the table maps), convert to the front-matter
spelling by replacing `-` with `_` (`cite-style` → `cite_style`, `pdf: (allow-packages: true)` →
`allow_packages`). Every other argument keeps its name verbatim, as a front-matter key does, so
pandoc's `toc-title` stays `toc-title`, the name html-output.md and docx-output.md read. The
frontend writes `DocMeta` fields directly and everything else into `DocMeta.vars` (as front matter
would), so
`Config::merge_front_matter` applies it with the same precedence (config.md §1). Values must be §2.5
literals (`E-TYP-TEMPLATE-ARG` otherwise); `auto` means "not given".

| argument | type | default | → | package use |
|---|---|---|---|---|
| `title`, `subtitle` | content \| str \| none | none | `DocMeta.*` (plain text) | title block, `document(title:)` |
| `author` / `authors` | str / array of str or dicts (`name, affiliation, email, id`) | () | `DocMeta.authors` | title block, `document(author:)` |
| `date` | str \| `datetime(..)` \| none | none | `DocMeta.date` (`"YYYY-MM-DD"` for datetime) | title block; PDF date (§8.4) |
| `abstract` | content \| none | none | `DocMeta.abstract_` (walked as blocks) | abstract block |
| `keywords`, `description` | str or array / str | (), none | `DocMeta.*` | `document(..)` |
| `lang` | str | config `document.lang` | `DocMeta.lang` | `set text(lang:)` |
| `toc` | bool \| int 1–6 | false | `[document] toc` | `outline(depth:)` after the title block. With no entry to list, the IR's contents is dropped with the warning `toc-empty` ("the table of contents has no entries; HTML, Word and LaTeX leave it out, and the PDF compiled from this source keeps its title; add headings, or set `toc` to false"), and the PDF prints Typst's title (design.md D68, exception 54) |
| `numbering` | bool \| `(headings: false\|true\|str, figures: "document"\|"section", equations: "labelled"\|"all"\|"none")` | config | `[numbering]` | numbering policy (§4.3) |
| `bibliography` | `path(..)` \| array of `path(..)` | none | `[references] bibliography` | `bibliography(..)` appended after the body |
| `cite-style` / `csl` | str (style name) \| `path(..)` (.csl) | `"ieee"` | `[references] style` | `bibliography(style:)` |
| `cite-locale` | str | `auto` (→ `writer-config` `"cite_locale"`) | `[references] locale` (as `vars.cite_locale`: the generic `-` → `_` rule of this section, read by `Config::merge_front_matter`, config.md §3) | locale rules (references.md §3) |
| `paper` | str | `auto` (→ the design's `page.paper`, `"a4"` at layer 0; `writer-config`'s `"paper"` when writer passes one, D72) | `[pdf] paper` | `set page(paper:)` |
| `design` | `auto` \| none \| dict (design.md §3.3 shape) | `auto` (→ `sys.inputs.writer-design`) | skipped, like the typography arguments | the design `writer-doc` applies (design.md §6.2); exports pass their copied design (design.md §6.7); a dictionary's `footnotes.raise` is `(em: n)` or `(pt: n)` as in the JSON, or a length or a number of points (`note-raise`; a `pt` wins over the built-in design's `em` it is laid over; D36) |
| `title-block` | `auto` \| none \| function `(meta, theme) => content` | `auto` | skipped, like the typography arguments (a function is not a §2.5 literal) | who draws the title block (design.md §8.7): the package, nobody, or the function; a `[pdf] template` passes it, the emitter never writes it |
| `toc-title`, `abstract-title`, `reference-section-title` | str \| content (plain text) | `auto` | `DocMeta.vars` under that name (pandoc's variables: html-output.md §1.3, §1.10, §1.12; docx-output.md §4.4, §4.13, §4.14) | titles of the outline, the abstract and the bibliography (§4.2) |
| `theme`, `template`, `reference-doc`, `latex-template` | str | — | config.md §3 | ignored |
| `markdown`, `math`, `references`, `html`, `pdf`, `docx`, `latex`, `typst`, `notebook` | dict | (:) | the same tables | uses `pdf.paper` |
| anything else | literal | — | `DocMeta.vars` | ignored (`..extra` sink) |

typst 0.15.1 resolves a **string** path inside the package function that uses it, so
`bibliography: "refs.bib"` fails to compile (typst-library 0.15.1 `PathOrStr::resolve`: a string
resolves relative to the file where the function is called, here inside `@writer/doc`'s root;
*probe*: `bib("refs.bib")` defined in a package fails, `bib(path("refs.bib"))` works). The frontend
accepts a `str` with `W-TYP-PATH-STRING`; the package `panic`s with "writer-doc: pass bibliography:
path(\"refs.bib\")".

## 4. The `@writer/doc` package (T31; `cells.typ` T31 + T53)

### 4.1 Files (`assets/typst/writer-doc/`, embedded by `crate::vendor`, vendored-assets.md §5)
`typst.toml` (`[package] name = "doc"`, `version = "0.1.0"`, `entrypoint = "lib.typ"`,
`compiler = "0.15.1"`, `license = "MIT"`, `description`); `lib.typ` (entrypoint: `writer-doc`,
`listing`, re-exports `callout`, `code-cell`, `include-notebook`); `callout.typ`; `numbering.typ`;
`cells.typ`; `oracle.typ`; `template.typ` (the starter that `eject typst-template` writes, §4.6);
from `0.4.0` `design.typ` (the design input, its conversion rules, the vocabulary styles and the
tokens of design.md §8.7, and from `0.5.0` the line boxes of design.md §6.2; `lib.typ` imports and
re-exports all of it with `#import "design.typ": *`); `writer-defaults.json` (the built-in design,
`writer-builtin`, design.md §6.2, with since D72 the spec's `constants` object of design.md §3.3).
The package uses only typst built-ins (no `@preview` imports); LaTeX math needs the separate
`#import "@preview/mitex:0.2.7": mi, mitex`. Versioning: `WRITER_DOC_VERSION` changes with any change
of the argument vocabulary or output (minor before 1.0); emitted files import exactly it; `check`
warns on others (`W-TYP-PACKAGE-VERSION`).

> **Initial implementation clarification (T53, 2026-10-29):** T53 completes
> the deferred helper in T31's unreleased `0.1.0` package. Keep the initial
> version/import fixtures during that completion; after first publication,
> every package-file change updates `WRITER_DOC_VERSION` as specified above.

### 4.2 `writer-doc(..)` and layout defaults
`#let writer-doc(title: none, subtitle: none, author: none, authors: (), date: none, abstract: none,
abstract-title: auto, keywords: (), description: none, lang: auto, toc: auto, toc-title: auto,
numbering: auto, bibliography: none, reference-section-title: auto, cite-style: auto, csl: auto,
cite-locale: auto, paper: auto, …table dicts…, ..extra, body)`;
positional `extra` is a `panic`. Parameters shadow the built-ins `title`, `numbering`,
`bibliography`, `math` and `pdf` (global modules in typst 0.15.1, `typst-library` `lib.rs`; *probe*:
`show math.equation` with a `math: (:)` parameter fails, "dictionary does not contain key
"equation""), so the body uses `std.title`, `std.numbering`, `std.bibliography`, `std.math.equation`
and `std.pdf`. An `auto` value takes `sys.inputs.writer-config` (§6.2) and then the built-in
default. Under writer (`"writer-version" in sys.inputs`) the package leaves `document(date: auto)`
so writer's PDF timestamp applies; otherwise an ISO `YYYY-MM-DD` `date` becomes `document(date:
datetime(..))`. Defaults, embedded fonts only: `page(paper, margin: (x: 2.5cm, y: 2.5cm), numbering:
"1")`, `text(font: "Libertinus Serif", size: 11pt, lang: L, region: R)` (references.md §4.5's
`LangTag::parse` of `lang`), `par(justify: true)`, `show std.math.equation: set text(font: "New
Computer Modern Math")`, `show raw: set text(font: "DejaVu Sans Mono")`, and with a `cite-locale`
references.md §3's `show cite`/`show bibliography` rules and bibliography `title:`. Order: title
block (title 17pt, subtitle, authors joined by ", " with affiliations below, date), abstract
(heading `abstract-title`, else §4.3's dictionary word `abstract`; indented 2em, under `set heading(numbering:
none, outlined: false)`), `outline` when `toc`, body, `bibliography(..)` when `bibliography` is given;
references.md §3's numbering rules cover all of them. A non-`auto` `toc-title` /
`reference-section-title` becomes `set outline(title: ..)` / `set std.bibliography(title: ..)` over
the whole document (explicit `#outline`/`#bibliography` calls follow it) and replaces the
citation-locale `title:` of the bibliography the package places.

> **Contract change (coordinator, 2026-11-01):** a middle rung joins the defaults: an explicit
> argument wins over `sys.inputs.writer-design` (design.md §6.1), which wins over the built-in
> default. `from-design(key, default)` decodes it like `from-config`; the package exposes
> `writer-design` (the decoded dictionary or `(:)`), `writer-div(style: none, classes: (), body)`
> (design.md §8.4) and `writer-furniture(spec, text-width)` (design.md §9.4). The mapping of design
> keys to `set`/`show` rules is design.md §6.2; a declared furniture slot sets `page(header: none,
> footer: none, numbering: none)` and places the furniture through `page(background:)` (T82, T85, T88;
> T116 replaced this path, see its note below).

> **Contract change (2026-11-09, package `0.3.0`):** `writer-doc` gains `design: auto`, the design
> it applies: `auto` → `sys.inputs.writer-design`, `none` → the built-in defaults, a dictionary in
> design.md §3.3's shape → that design; explicit arguments still win over all three.
> `writer-furniture` gains `line-height: none` (the design's `text.line_height`); `writer-div` reads
> the applied design from `state("writer-design")`, which `writer-doc` records, and falls back to
> the input. `writer-doc` derives `par.leading` and `par.spacing` from the design's
> `text.line_height` and `text.paragraph_spacing` as `pitch − line box` and `leading + spacing`,
> measuring the body font's cap-height box in a `context` block (design.md §6.2), so the PDF's
> line pitch and paragraph gaps match HTML's and Word's; `writer-div` and `writer-furniture`
> apply the same rule at their own sizes. `WRITER_DOC_VERSION` becomes `0.3.0`.

> **Contract change (2026-11-19, package `0.4.0`; T93, T94):** `writer-doc` applies the design's
> styles named after writer's own paragraph kinds to the PDF's elements, as show-set rules that a
> template's later rules override key by key (design.md §8.7): `Heading N`, `Heading N Unlisted`,
> `TOC Heading`, `toc N`, `Caption`, `Table Caption`, `Image Caption`, `Compact` (table cells),
> `Title`/`Subtitle`/`Author`/`Date` (the title block's parts) and `Header`/`footer` (the
> furniture lines' font and pitch). New: `writer-doc(title-block: auto)` (`auto`, `none`, or a
> function `(meta, theme) => content`; any other value fails the assertion "writer-doc:
> title-block must be auto, none or a function"); `design-tokens(design: auto, ..rest)` and
> `style-tokens(tokens, name)` (the design as Typst values); `writer-furniture(.., font: none)`;
> `design-leading(pitch, size, box: auto)`; the helpers `style-key`, `design-style`,
> `style-value`, `style-over`, `style-face`, `style-text`, `style-leading`, `style-rules`,
> `vocabulary`, `cell-inset`, `apply-rules`, `vocabulary-layout`, `typed-style`, `contents-title`,
> `styled-title-block` and `title-styles`. The design helpers move from `lib.typ` to `design.typ`
> (§4.1); every name `lib.typ` exported before is still exported. Without a declared design, and
> with one that declares none of those names, the output is byte-identical to `0.3.0`'s.
> `WRITER_DOC_VERSION` becomes `0.4.0`; a document or template that imports `@writer/doc:0.3.0`
> gets `W-TYP-PACKAGE-VERSION` (native input) or a compile error that names the embedded version
> (a `[pdf] template`), as at every bump.

> **Contract change (2026-11-21, package `0.5.0`; T97, T98):** with an applied design,
> `writer-doc` lays the document out in Word's line boxes (design.md §0.3, §6.2): `text.top-edge`
> and `text.bottom-edge` are lengths that split the pitch at the baseline, `par.leading` is
> `0pt`, every paragraph's spacing is carried by a block, and a style's `space_before` and
> `space_after` are plain block spacing between line boxes, of which the larger holds where two
> blocks meet. Gone: `line-box`, `design-leading`, `design-spacing`, `style-leading`. New in
> `design.typ`: `cap-height(face)`, `font-lines(design, face)`, `line-edges(design, pitch,
> face)`, `inherited-pitch()`, `line-trim(design, pitch, face)`, `spacing-model(settings)`,
> `flow-mark(below)`, `par-end(it)`, `open-flow(mark, body)`, `empty-cell(it)` and the content
> element names `styled-content`, `content-sequence` and `blank-content`. Changed: `style-rules`,
> `vocabulary`, `cell-inset`, `vocabulary-layout` and `styled-title-block` take the document's
> pitch where they took a leading; `writer-furniture(.., design: (:))`. The design input gains a
> `lines` table (design.md §3.3). Without an applied design the output is byte-identical to
> `0.4.0`'s. design.md §6.3 lists what a template author meets. `WRITER_DOC_VERSION` becomes
> `0.5.0`; a document or template that imports `@writer/doc:0.4.0` gets `W-TYP-PACKAGE-VERSION`
> (native input) or a compile error that names the embedded version (a `[pdf] template`), as at
> every bump.

> **Contract change (coordinator, 2026-11-22, package `0.6.0`; T107, R13 D14):**
> `WRITER_DOC_VERSION` becomes `0.6.0` before milestone M9's defaults reach the package (design.md
> §0.4; T108 onward). Only the version changes: the output is byte-identical to `0.5.0`'s. A
> document or template that imports `@writer/doc:0.5.0` gets `W-TYP-PACKAGE-VERSION` (native
> input) or a compile error that names the embedded version (a `[pdf] template`), as at every
> bump.

> **Contract change (coordinator, 2026-11-23, package `0.7.0`; T123, R13 D14):** writer v0.4.0
> ships `0.6.0`, so `WRITER_DOC_VERSION` becomes `0.7.0` before M9's defaults reach the package.
> Only the version changes: the output is byte-identical to `0.6.0`'s, and an import of
> `@writer/doc:0.6.0` meets the version check as at every bump.

> **Contract change (T111, 2026-11-26, package `0.7.0`; R13 D20, D21, D23; design.md §0.4).** The
> package names no colour of its own: callouts, a listing's line numbers (`colors.muted`), its
> highlighted lines (`colors.highlight`) and its block fill (`colors.code_bg`) and the
> `design-tokens` colours read the applied design (`applied-design(key)`, `design-colour(key)` in
> `design.typ`, layer 0's value for a key the design leaves out). New in `lib.typ`:
> `writer-link(settings, it)`, which `writer-doc` applies as `show link` and as `show ref` for a
> reference with an element (a citation keeps its look): `text(fill: link-fill)` and, while
> `links.underline` is true, `underline(evade: false)` at the font's own thickness and offset;
> a link labelled `<writer-plain>` (the title block's email) keeps its look, and outline entries
> and footnote markers are no `link` elements, so they keep theirs. `writer-unresolved(body)` sets
> an unresolved reference's text (§5.6) in `colors.error`, underlined the same way. A template that
> delegates to `writer-doc` gets these rules, and its own `show link` rules apply on top of them.

> **Contract change (T116, 2026-11-29, package `0.7.0`; R13 D37, D38; design.md §0.4, C58).**
> `writer-doc`'s arguments are unchanged. A declared furniture slot is now the page's own `header`
> or `footer` (`furniture-slot(settings, name)` in `lib.typ`), under Typst's default
> `header-ascent` and `footer-descent`: a box that fills the marginal area they leave, from the
> page edge, with the furniture's outer line box at the slot's offset from that edge. An unset
> `header_offset` or `footer_offset` is half of that side's margin, worked out from the margin
> `writer-doc` sets (`furniture-margin(settings)`), so the design input and `writer-defaults.json`
> keep both offsets `null` and a template's own `margin:` moves the furniture with it (30 % of the
> margin until T116). The footer side is always set, since the built-in design declares a footer;
> an explicitly empty slot is `none`, and an undeclared header is left out, so a header a template
> or a `.typ` source sets before `writer-doc` stays. `layout`'s `numbering: "1"` stays: beside
> explicit marginals Typst draws no number of its own, the PDF keeps its `/PageLabels`, and the
> furniture is tagged `/Artifact /Type /Pagination /Subtype /Header` (or `/Footer`) where it was a
> `/Background` artifact. `page(background:)` holds only a `[page.background]` image
> (`furniture-background(settings)`), over the page's fill, `colors.background`. The built-in
> design (`writer-defaults.json`) now declares layer 0's footer, `{page}` centred in 8.5pt
> `colors.muted` on every page, and the `Header` and `Footer` styles, so a template that calls
> `writer-doc` without writer's input numbers its pages as writer does. A template's own `set
> page(header: ..)` or `set page(footer: ..)` after `writer-doc` replaces writer's slot on that
> side and keeps Typst's default place in the margin, as before T116 (such a rule after content
> starts a new page, R12 §3). Furniture text stays plain: the package expands only `{page}` and
> `{pages}`. writer fills the document keys `{title}`, `{subtitle}`, `{author}`, `{date}` and
> `{meta.KEY}` (D38) before it passes the design, so a template that calls `writer-doc` with a
> design of its own gets them literally unless it fills them itself.

> **Contract change (T117, 2026-12-02, package `0.7.0`; R13 D44–D47, D49; design.md §0.4, §8.4,
> C68, C71–C73).** `writer-doc`'s arguments are unchanged. The built-in design
> (`writer-defaults.json`) declares the div-class styles `center`, `left`, `right` (`align`),
> `small` (9.5 pt) and `large` (14 pt), so `#writer-div(style: "center")[..]` centres in a
> template that calls `writer-doc` without writer's input too. `writer-styled` makes no block for a
> style without a space, box or keep key: its text and alignment rules wrap the body between
> paragraph breaks, so the body's first and last blocks keep their own spaces (C68). A style with
> `keep_together` is a `kept-block` (design.typ): an outer breakable block with the spaces and
> stickiness, around a `layout` that measures the body and makes it unbreakable when it fits the
> region, breakable where it stands when it is taller (C71). `writer-doc` sets `text(overhang:
> false)`, so no punctuation hangs past a line's end (C73), and code blocks are set
> `align(start)` inside an aligned div. Definition lists' terms are sticky blocks that stay with
> their descriptions (`terms` indent the item by the description's indent, the term is moved back
> by it; C72), while `Definition Term`'s `keep_with_next` is true, as at layer 0 (since D72, C140:
> a term style that sets it false lets its term end a page). Table and listing figures are
> breakable (`show figure.where(kind: std.table)` and `kind: raw`, `set block(breakable:
> true)`), their caption above a sticky block kept with the body (`caption-label`; D45). A
> callout's top and bottom padding are `v(weak: false)` inside its box, so a callout split
> across pages has none at the break (D46), and `Callout`'s `keep_together` keeps it whole
> through `kept-block`.

> **Contract change (T118, 2026-12-03, package `0.7.0`; R13 D54–D56, D59–D62; design.md §0.4,
> §6, C86, C89, C91, C92).** `writer-doc`'s arguments are unchanged; the built-in design
> (`writer-defaults.json`) gains `text.hyphenate` (false), `widows` and `orphans` (2), `kerning`
> and `ligatures` (true) and the scripts (`script_size` 0.65em, `superscript_raise` 0.25em,
> `subscript_lower` 0.15em), so a template that calls `writer-doc` without writer's input gets
> them too.
> - `typography` (lib.typ) sets `text(hyphenate:, kerning:, ligatures:, costs:)` from the design:
>   hyphenation is explicit, so `par(justify: true)` no longer turns it on (D60); a widow or
>   orphan of 2 costs 100%, of 1 0% (D59). `show raw: set text(hyphenate: false)` keeps code
>   whole; links hyphenated with the text when the key was on, until the follow-up below kept
>   them whole (D65).
> - `inline-layout` sets `super` and `sub` as `typographic: false` with the design's size and
>   baseline at the surrounding text's size, each rounded half up to 0.5 pt (`raise-at`,
>   design.typ; D54): 7 pt raised 3 pt or lowered 1.5 pt in 11 pt text. A `super` or `sub` that
>   sets `typographic: false`, a size or a baseline of its own is left alone, which keeps the
>   footnote marks' model (D36). It also sets `highlight(fill: colors.highlight)` (D55), draws an
>   `overline` without an explicit offset at the ascender (D56) and sets `emph` italic, so
>   emphasis inside italic text stays italic as in HTML and Word (C92, design.md exception 45
>   retired).
> - Direction follows `lang` alone: `writer-doc` leaves `text(dir:)` at `auto` (C86), so Typst's
>   own right-to-left languages turn the text and `raw` keeps code left to right. design.typ
>   exports `rtl-languages`, `right-to-left()` and `mirrored`: in a right-to-left document a
>   style's padding, indents and side borders swap sides, `style-rules`' `align` reads left and
>   right as start and end (D62), a list's marker is `align(end)` in its indent, definitions and
>   footnote entries indent from the right, and the furniture's grid stays left to right with each
>   column in the text's direction (D38's physical sides). Callouts put their bar on the start
>   side. Code is not mirrored. A table column's `left` and `right` stay physical, as HTML's
>   `.align-left` and `.align-right` and Word's swapped `w:jc` do.
> - The frontend reads the document's direction from its `lang` (`writer-doc.with(lang:)` or the
>   configuration; an included file takes its includer's): `#align(left)` and `#align(right)` are
>   absolute, so in a right-to-left document they become the end (`right`) and start (`left`)
>   classes, and a table's `start` and `end` become its physical right and left.
> - The title block guards each author field's type (C89: `affiliation: auto` no longer fails),
>   reads `authors: none` or `auto` as no authors (`author-list`; `author` then stands alone)
>   and sets the affiliation, the email (a link with the line's look) and the id (D57) on lines of
>   their own in the contact look.
> - `kept-block` keeps a block with the next when its last heading keeps with the next
>   (`last-heading-sticks`, C91), as Word and printed HTML do.

> **Contract change (follow-up to T118 and T119, 2026-12-03, package `0.7.0`; design.md D64–D67,
> C97, C103, C105, exception 51).** `writer-doc`'s arguments are unchanged.
> - Headings and the contents are never justified (D64, C103): after `set par(justify:)`,
>   `show heading: set par(justify: false)` and `show outline.entry: set par(justify: false)`.
>   Typst lays a heading out as wide as its widest line, so under `justify` a wrapped heading
>   spread to it; it now keeps the alignment around it (a `center` div's centre). A heading
>   style's own `align`, set later by `vocabulary-layout`, still wins (C110).
> - Links never hyphenate (D65): `show link`, `show ref` and `show outline.entry: set
>   text(hyphenate: false)` replace T118's `show link: set text(hyphenate: true)`. Typst 0.15.1
>   documents no hyphenation as a link's default, but the rule never applies; a reference and a
>   contents entry are no `link` elements.
> - A caption's and a term's space (C97, C105): design.typ's `caption-top-space` and
>   `caption-bottom-space` read `Table Caption`'s or `Caption`'s `space_before` above a table or a
>   listing whose caption stands above it and `Image Caption`'s `space_after` below an image whose
>   caption stands below it, each where larger than `Figure`'s; `figure-layout` sets them as the
>   figure's `block(above:)` or `block(below:)`, and a list item carries them out. The terms'
>   show rule wraps the list in a block whose `above` is the larger of the flow's and `Definition
>   Term`'s `space_before`. Layer 0 sets neither larger, so the built-in output does not move.
> - Page breaks (D66, D67): writer drops a `PageBreak` with no rendered block after it and
>   refuses one inside a container before emitting (§2's `pagebreak(..)` row), so the emitter
>   never writes a `#pagebreak()` that Typst would refuse or that would make an empty last page.

> **Contract change (D70, 2026-12-06, package `0.7.0`; design.md §0.4, "One value, written once",
> C118, C120, C124).** `writer-doc`'s arguments are unchanged.
> - `writer-subcaption(body)` is new: a notebook panel's subcaption, its text in the design's
>   `Subcaption` character style (`style-text`), as HTML's `.subcaption` span and Word's
>   run; the emitter writes it where it wrote `#text(size: 0.85em)[..]`, and the frontend reads
>   it back as a `subcaption` span.
> - `furniture-slot` takes a header's or footer's text from the `Header` or `Footer` style
>   (`design-style`) and no longer sets a footer without a size in 0.75em: the resolved slot
>   carries the style's size and colour (design.md §3.2).
> - `callout` drops its earlier box for a design without `[design.callout]`: `applied-design`
>   falls back to `writer-builtin`, which sets it.

> **Contract change (D72, 2026-12-06, package `0.7.0`; design.md §0.4, §3.3, §6.2, C132, C134).**
> `writer-doc`'s arguments are unchanged.
> - `writer-config`'s `paper` is optional: writer leaves it out when `[pdf] paper` is empty, its
>   default, and `paper: auto` then takes the design's `page.paper` (C132).
> - `sys.inputs.writer-design` and `writer-defaults.json` carry a `constants` object, writer's
>   `design::CONSTANTS` (design.md §3.3). `design.typ` binds it as `writer-constants`, from the
>   input, else from `writer-defaults.json`, never from a template's `design:` dictionary, and
>   reads it where the package held its own literals: a border's unset width, the error output's
>   rule and tint, the furniture's column gutter and rule gap, inline code's padding and radius,
>   a listing's line-number column, the raise's half-point grid and the exact pitch's split
>   (C134). The output does not move.
> - A heading and a definition term are sticky because their style's `keep_with_next` is true,
>   as layer 0's is for `Heading 1`–`6` and `Definition Term`: a style that sets it false lets
>   its heading or term end a page, as in HTML and Word (C140; tests in
>   tests/typst_typography.rs, `a_heading_style_that_does_not_keep_lets_its_heading_end_a_page`
>   and, since C156, `a_term_style_that_does_not_keep_lets_its_term_end_a_page`).

> **Contract change (D73, 2026-12-06, package `0.7.0`; design.md §0.4, C143, C148).**
> `writer-doc`'s arguments are unchanged.
> - A definition carries its last block's space to the next term, as a list item does (C148):
>   `below` reads a definition list's last description, `carried-terms` rebuilds a list in which
>   a description ends in a block with a space below (a callout, a table, an image, a rule, a
>   spaced div, a loose list) or starts with one with a space above more than the term's, and
>   labels it `<writer-carried>`; the terms spacing (`term-gap`) stands the rest, and the last
>   description's block keeps its space below the list, at least P. Before, the next term stood
>   the terms spacing alone. The harness's other definition lists did not move.
> - The emitter writes `#writer-div(style: none, classes: (..))[..]` for a named div that holds
>   nothing and whose style draws nothing (C143, §5.4), which `writer-div` lays out as its body.

### 4.3 Callouts, numbering, figures
- `callout(kind: "note", title: auto, body)`: `title: auto` → the dictionary word for the kind
  (below; "Note", "Tip", "Important", "Warning", "Caution" in English; other kinds: the kind with
  its first character uppercased, as html-output.md §1.4); the edge colour is the applied design's
  `colors.callout.<kind>`, other kinds `colors.callout.other` (T111; distinct literals before); a
  `block(breakable: true, width: 100%)`. Since T113, with `[design.callout]` applied: D26's box,
  a left border of `border_width` in the kind's colour, the padding, no fill (`fill` 0; a tint
  over `colors.background` when above 0), `radius` when above 0; the box takes `Callout`'s spaces
  and text, the title is a sticky block in `Callout Title` (C24: the heading font, bold, the text
  colour, 0.4em below), and `metadata((writer-above: "Callout"))` and `(writer-below:
  "Callout")` around it carry its spaces out of a list item (C22; design.md §0.4 M4).
- **Writer-only words.** typst's translations lack `abstract`, `note`, `tip`, `important`,
  `warning` and `caution`, so `callout.typ` embeds a dictionary of them per language holding the
  words of `assets/l10n/*.toml` (references.md §4.5; T01 ships `en.toml` only), looked up like
  `resolve::term`: in a `context`, `text.lang + "-" + upper(text.region)` (when the region is not
  `none`), then `text.lang`, then `"en"`. `lib.typ` imports it for the abstract heading (§4.2).
  A T31 test compares, for every `assets/l10n/*.toml` file and every key, the embedded word with
  `resolve::term`, and fails on an embedded language that has no file, so the PDF prints the
  HTML/DOCX/LaTeX words (as for Bibliography below).
- `numbering.typ` and `oracle.typ` are references.md §3 (its code is normative, incl. the only
  `show ref` rule: section-mode equation references; supplements are typst's own localized words,
  which `resolve::supplement` copies). `numbering.typ` embeds references.md's term Bibliography per
  language for the `title:` under a citation locale (a T31 test compares it with `resolve::term`).
  Figure kinds are typst's `image`, `table`, `raw`; writer's `Other` figures use `kind: image`.
- **Caption-less numbered figures.** typst shows no caption block, and so no "Figure 1", for a
  figure without `caption:`, although it counts it and `@fig-x` reads "Figure 1"; html-output.md
  §1.6, docx-output.md §4.10 and latex-output.md §4.5 print the label for such a figure (ir.md §1
  allows `caption: None` with an id). So for a figure whose `caption` is `none` and whose
  `numbering` is not `none`, the package prints one centred line `[#it.supplement#sym.space.nobreak#n]`,
  `n` = `numbering(it.numbering, ..it.counter.at(it.location()))` in a `context`, with no separator,
  where the caption would go: directly above `it` for `kind: table` and `raw`, directly below
  otherwise (spacing `it.gap`). T31 implements it inside `writer-numbering`'s `show figure` rule of
  references.md §3, keeping the oracle call (CROSS: references.md §3's code gains this branch).
  Since T110, with a design applied, that line takes the style of its kind's caption (`Caption`
  with `Image Caption` or `Table Caption` over it, the label weight of `[design.caption]`), and
  the space is a weak `v(it.gap)`. Since T110 the emitter (§5.4) writes `caption: []` for such a
  figure, so writer's own output shows the label through `writer-doc`'s `figure.caption` rule in
  the caption's style (design.md §8.7), not through this branch. The frontend reads an empty
  caption back as none, so §7's round trip is unchanged; this branch serves hand-written figures
  without `caption:`. A T31 test
  compiles a labelled caption-less image under both figure policies (with heading numbering on)
  and finds "Figure 1" / "Figure 1.1" in the PDF's text.
- `listing(numbered: false, start: 1, highlight: "", plain: false, body)`: wraps one raw block;
  line numbers from `start`; `highlight` uses the `"1-3,5"` grammar of markdown-dialect.md §4.6;
  `plain` re-creates the raw without `lang`.

### 4.4 `cells.typ`
`code-cell(index: 0, count: none, lang: "", input: none, prompts: false, kinds: (), ..outputs)`:
the input raw block, then each output, the paragraph spacing between them (T113). With `prompts`
(R13 D29; the emitter passes it under `[notebook] show_prompts`), a `Cell Prompt` line `In [n]:`
above the input and `Out [n]:` above each output whose kind in `kinds` is `"result"` while
`count` is not `none`, as HTML and Word print them (notebook-mapping.md §9). An output of kind
`"stderr"` or `"error"` frames its code blocks as C23 says: a 1.5 pt left rule in `colors.error`
on a 7% tint of it over `colors.background` (`color.mix`, the label `<writer-error>`). Before
T113 the PDF printed no prompts.
`include-notebook(file, cells: auto, tags: none, hide-input: auto, hide-output: auto)` (T53,
additive): notebook-mapping.md §7.3 is authoritative (`file` a `path`, imports `writer-cells` from
it, selection semantics, panics).

### 4.5 Oracle (`oracle.typ`)
references.md §3 and §7 own it: with `sys.inputs.writer-oracle == "1"` every labelled heading,
figure, block equation and footnote is followed by `#metadata((kind: K, label: L, number: N))
<writer-oracle-L>`, `N` as typst displays it (`"1."`, `"(1.2)"`) or `none` when unnumbered;
`writer-fn-…` footnotes get none.

### 4.6 BYO template (`[pdf] template`: T30 writes the import, T32 mounts it, T34 tests it)
A `.typ` file exporting `writer-doc`, a function `(..args, body) => content` accepting §3's arguments
(it may ignore any), usually importing `@writer/doc` and delegating to it. For Markdown/notebook
inputs the emitter imports it after the package (§5.3) so it shadows `writer-doc`. T32's
`load_typst_main` (live-reload.md §5.2, used by `build --to pdf` and serve's pages view) mounts the
template's directory at `/__writer/template/` (§6.3) and passes `EmitOptions.template =
Some("/__writer/template/<file name>")`; T34 copies the template for `--to typst` (§10) and tests
this path end to end. `eject
typst-template FILE` writes `template.typ`: `#import "@writer/doc:0.1.0" as base` and `#let
writer-doc(..args, body) = { show heading: set text(fill: rgb("#1a3a8a")); base.writer-doc(..args,
body) }` with comments naming every argument.

> **Contract change (coordinator, 2026-11-01):** a template that delegates inherits the design
> defaults; one that builds its own layout reads `sys.inputs.writer-design` itself (design.md §6.3).
> Template code and explicit arguments always win over the design.

> **Contract change (2026-11-19, package `0.4.0`; T94):** the delegating form is `show:
> base.writer-doc.with(..args)` **first**, the template's own `set` and `show` rules after it,
> then `body`. In that order the template's rules are the inner ones, so they override, key by
> key, what `writer-doc` and the design set (design.md §6.3, §8.7); the template is then a list
> of overrides and of what the design has no key for. The starter becomes:
> ```typst
> #import "@writer/doc:0.4.0" as base
>
> #let writer-doc(..args, body) = {
>     let theme = base.design-tokens(..args)
>     show: base.writer-doc.with(..args)
>
>     // Rules written here override the package and the design key by key.
>     show heading: set text(fill: rgb("#1a3a8a"))
>     body
> }
> ```
> with comments that name every argument (`title-block` among them), `theme` (`design-tokens`,
> design.md §8.7) and the override order. The earlier form (`show`/`set` rules, then
> `base.writer-doc(..args, body)`) still compiles; its rules lose to `writer-doc`'s own and, from
> this version on, to the design's vocabulary styles for the keys those set. A template passes
> `title-block:` after `..args` (`base.writer-doc.with(..args, title-block: cover)`): a later
> named argument replaces an earlier one of the same name.

> **2026-11-21 (package `0.5.0`; T97):** the starter's import line is `#import
> "@writer/doc:0.5.0" as base`; its rules and comments are unchanged.

> **2026-11-22 (package `0.6.0`; T107):** the starter's import line is `#import
> "@writer/doc:0.6.0" as base`; its rules and comments are unchanged.

> **2026-11-23 (package `0.7.0`; T123):** the starter's import line is `#import
> "@writer/doc:0.7.0" as base`; its rules and comments are unchanged.

## 5. IR → typst emitter (T30)

### 5.1 API
```rust
// src/typst/emit.rs
pub struct EmitOptions<'a> {
    pub config: &'a Config,
    pub assets: AssetPaths,
    pub template: Option<String>,     // import path of a BYO template (§4.6), e.g. "/__writer/template/my.typ"
    pub bibliography: Vec<String>,    // paths as written into `#writer-bibliography(sources:)` (T115; `#bibliography(..)` before)
    pub style: String,                // its `style:` (a style name, or a path string)
    pub footnote_prefix: String,      // "" for documents; "<8 hex of blake3(root-relative path)>-" for includes (§6.4)
    pub fragment: bool,               // an unresolved §6.4 include: no `#show` rule, §5.6's fragment rules
}
pub enum AssetPaths {
    Virtual,                          // `/__assets/<id>.<ext>` (compile, `dump --typst`)
    Export { dir: String },           // `<dir>/<name>` (`--to typst`, §10)
    Source,                           // a File asset's path relative to `source.base_dir` (round trip)
}
pub struct Emitted { pub text: String, pub map: SourceMap, pub diagnostics: Diagnostics,
                     pub assets: BTreeMap<String, String> /* asset id → path written into `text` */ }
pub fn emit(document: &Document, assets: &AssetRegistry, opts: &EmitOptions) -> Result<Emitted>;
/// One part per run of top-level blocks [start, end); the main text gets `#include "<file>"` at `start`.
pub struct IncludeRun { pub start: usize, pub end: usize, pub file: String }
pub fn emit_split(document: &Document, assets: &AssetRegistry, opts: &EmitOptions, runs: &[IncludeRun])
    -> Result<(Emitted, Vec<Emitted>)>;
// src/typst/sourcemap.rs (T03, complete incl. from_lines, PLAN §3.2; T30's emit and T53's .ipynb module
// build their maps with from_lines, notebook-mapping.md §7.3)
pub struct SourceMap { /* one Option<SourceSpan> per emitted line */ }
impl SourceMap { pub fn lookup(&self, line: usize /* 1-based */) -> Option<&SourceSpan>; pub fn len(&self) -> usize;
                 pub fn from_lines(lines: Vec<Option<SourceSpan>>) -> SourceMap; }
```
`emit` fails only on an `asset:` placeholder missing from the registry (ir.md §3: build error); its
warnings (`math-conversion-failed`, `math-tag-ignored`, `unsupported-construct`) are in `diagnostics`.

### 5.2 Escaping
| context | rule |
|---|---|
| markup text (`Text`, captions, titles) | backslash before every ``\ # * _ ` $ < > @ [ ] ~ ' "`` (*probe*: `me@example.com` is a `Ref`, `a<b>` a `Label`, `'`/`"` smart quotes) |
| markup `-`, `.`, `/` | `-` before `-`, `?` or a digit (shorthands); the first `.` of every `...`; `/` before `/` or `*` (comments; also defuses `https://` auto-links, *probe*) |
| markup, first non-blank character of a line | `=`, `+`, `-`, `/`, and the `.` of a leading `\d+\.`; a line-starting `Text` loses its leading whitespace. The text after an item's `- `, `+ ` or `/ Term: `, and after the `[` of a one-item loose list's call form (§5.4), starts a line too (typst reads it as one, *probe*: `- - x` nests; T112) |
| after a `#…` code expression | emit `;` when the next character is `.`, `(` or `;` (*probe*: `#strike[x];.Hello` keeps `.Hello` as text) |
| definition-list term | the markup-text rules plus `\` before every `:` (typst ends the term at the first `:`; *probe*: `/ Note: x: def` → term `Note`) |
| string literal `"…"` | `\\`, `\"`, `\n`, `\r`, `\t`, other control characters `\u{XX}` |
| array / dict literal | `()` empty, `(x,)` one element (`("A")` is a string, *probe*), `(a, b)` otherwise; `(:)` empty dict |
| label | verbatim `<id>` (the alphabets agree) |
| raw block | fence of `max(3, longest backtick run + 1)` backticks at the current indentation, language right after it; lines indented like the fence (empty lines stay empty); closing fence on its own line (*probe*: typst dedents by exactly that indentation). A `lang` failing `typst_syntax::is_ident` (`c++`, `c#`, `html.j2`; typst reads only an identifier: ```` ```c++ ```` → lang `c`, first line `++`, *probe*) → `#raw(block: true, lang: "c++", "…")` with the string rules instead, also inside `#listing(..)[..]` and `#figure(..)`. Since T113 the language first goes through writer's alias map (`crate::syntax::alias`, shared with HTML and Word): `console` and `shell` → `bash`, `jsx` → `js`, `fortran` → `f90`, `ipynb` → `json`; other names, the plain ones (`text`, `output`, …) included, are written as given (design.md §0.4, exception 16) |
| LaTeX math argument | `` `src` `` when `src` has no backtick (single-backtick raws may span lines, *probe*), else a string literal |

### 5.3 File skeleton
```typst
// Generated by writer from document.md; edit the source, not this file.
#import "@writer/doc:0.1.0": *
#import "@preview/mitex:0.2.7": mi, mitex          // only if the document has LaTeX math
#import "/__writer/template/my.typ": writer-doc     // only with [pdf] template (§6.3)
#show: writer-doc.with(
  title: [GPU allocation], authors: ("J. Blaschke", (name: "A. Colleague", affiliation: "EIT")),
  date: "2026-10-24", abstract: [One paragraph.], lang: "en",
  numbering: (headings: "1.1", figures: "section", equations: "labelled"), paper: auto, toc: false,
)
```
Arguments in this order, each only when set: `title subtitle authors date abstract abstract-title
keywords description` (`abstract-title` = `meta.vars["abstract-title"]` when a string, §3; the
other two title vars go into §5.4's `#outline`/`#bibliography` calls); always `lang` (meta, else
config), `numbering` (effective config), `paper` and `toc: false` (the IR carries the `Toc` blocks; `auto` would add `writer-config`'s outline as well);
`paper` is `auto`, the design's paper, unless the design sets no `page.paper` and `[pdf] paper` is
non-empty, which it then names (D72, C132; it named `[pdf] paper` whenever the design set none);
`cite-locale: "<code>"` when `[references] locale` is non-empty (references.md §3). `bibliography`
is never passed (the IR carries the `Bibliography` block). Fragments and `emit_split`'s parts have
the import lines but no show rule. Blocks are separated by one blank line; LF line ends, no trailing
spaces, final newline.

### 5.4 Blocks
| IR | typst |
|---|---|
| `Heading` | `=`×level + ` ` + inlines + ` <id>`; class `unnumbered` (while heading numbering is on, references.md §2.2) / `notoc` (alias `unlisted`) → `#heading(level: L, numbering: none, outlined: false)[..] <id>`, each argument only for its class |
| `Paragraph` | inlines; a paragraph whose only inline is an `Image` → `#image(..)` |
| `BlockQuote` | `#quote(block: true)[` ⏎ blocks (indented 2) ⏎ `]` |
| `List` | `- ` / `+ ` items (first ordered item `N. ` when start ≠ 1); continuation and nested blocks indented 2; loose lists: blank line between items; a loose list of one item, which markup would read as tight: `#list(tight: false)[..]`, `#enum(tight: false)[..]` or `#enum(tight: false, start: N)[..]` with the item's blocks inside, indented 2 (T112); every item ends its line, an empty one included, so the next item is an item of its own; a list after one of the same kind with only labels or blocks that write nothing between them (an empty div, a raw block for another format), which Typst would join into it, takes the call form with every item in brackets, `#list(tight: T)[..][..]` or `#enum(tight: T[, start: N])[..][..]` (C144; an item's or a definition's body starts afresh); task items: `Text("☐ ")`/`Text("☒ ")` prepended (`☐` alone for an empty task item) |
| `DefinitionList` | `/ term: ` (§5.2 term escaping, §5.5 breaks) + the definitions' blocks (first paragraph inline, the rest indented 2) |
| `CodeBlock` | raw fence (§5.2); non-default code attributes (markdown-dialect.md §4.6: `plain`, `numbered`, `start`, `highlight`) → `#listing(numbered: true, start: 3, highlight: "1-3,5")[` fence `]` |
| `Figure` Image / Table / Listing | `#figure(image(..) \| table(..) \| fence, caption: [..]) <id>` (a table figure since T114 `writer-table(..)` followed by `, kind: table`: Typst infers a figure's kind from its body, which `writer-table` lays out in a `context`), or `caption: []` for a numbered figure without a caption (T110, §5.5); class `unnumbered` adds `numbering: none` (references.md §2.3) |
| `Figure` Other | `#figure(kind: image, [` ⏎ blocks ⏎ `], caption: [..]) <id>` (`caption: []` and `numbering: none` likewise); inner figures nest |
| `Table` | `#table(columns: (auto, 30%), align: (left, right), table.header([..], ..), cells.., table.footer(..))`; widths `Some(w)` → `w×100%`; `align` omitted when all `Default`; a cell with spans or `align` → `table.cell(colspan:, rowspan:, align:)[..]`. Since T114 (package `0.7.0`, C35) `#writer-table(head: H, body: B[, foot: F], columns: .., ..)` with the same arguments after the number of head, body and foot rows (`foot` only when there are foot rows); a `header: true` cell outside `table.header` is `writer-th(..)` around the cell (D31). `writer-table` lays the table out in `[design.table]`'s look (`table-look`, design.typ): three rules (the outer above and below, the header under the last head row) in `rule_color`, no grid, the head rows in `header_weight` and `header_fill`, Compact's spaces above and below each cell's line box and `inset_x` beside it, each rule's halves counted in the rows' pitch (C36); a `full` table's columns without a width share the width by their widest lines, a spanning cell widening the columns it covers by even shares where they hold less than its line (D30, `column-widths`, `full-columns`); a block labelled `<writer-table>` takes `[design.table] space_before`/`space_after` (C31), with marks `(key: "table.space_before")` and `(key: "table.space_after")` that carry them out of a list item (design.md §0.4, C39, C40) |
| `Math` | typst `$ src $`; LaTeX `#mitex(a)`, `a = latex_source::for_typst(source, &macros_from_config(&config.math.katex_options)).0` written per §5.2 (`math-tag-ignored` when it removed something); `mitex::convert_math(&a, None)` erring → `$ #raw("<source>") $` + `math-conversion-failed` (math.md §6); class `unnumbered` → `#math.equation(block: true, numbering: none, $ src $)` / `#mitex(a, numbering: none)` (references.md §2.4); then ` <id>` |
| `Callout` | `#callout(kind: "warning", title: [..])[` ⏎ blocks ⏎ `] <id>` (`title` omitted when `None`) |
| `Div` | `#metadata(none) <id>` when labelled (§5.6), then its blocks (ir.md §1) |
| `Raw` | `typst`: text verbatim; other formats skipped (`check` reports `raw-skipped`) |
| `ThematicBreak` / `PageBreak` / `Toc` | `#writer-rule()` / `#pagebreak()` / `#outline(depth: N)`, plus `title: "<meta.vars["toc-title"]>"` (§5.2 string) when that is a string. `writer-rule()` (package `0.7.0`, T112; `#line(length: 100%)` until then) draws the design's `Horizontal Rule`: an empty block whose top border is the line, in `colors.border`, with the style's spaces (design.md §0.4, §8.7), followed by `metadata((writer-below: "Horizontal Rule"))`, from which a list carries the space below out of an item (design.md §0.4 M4); `writer-div` ends in the same mark with its style |
| `Bibliography` | since T115 (C46) `#writer-bibliography(sources: ("p1", "p2"), style: "ieee", title: [..])[` one `#writer-bib-entry("KEY", prefix: [..])[..]` per entry `]` (§5.6), only when `resolved.bibliography` is `Some` (references.md §4.9, §6); the title is `meta.vars["reference-section-title"]` when that is a string, else the term Bibliography in the document's language. Until T115: `#bibliography(("p1", "p2"), style: "ieee")` from `EmitOptions` with that title |
| `Cell` | `#code-cell(index: 3, count: 2, lang: "python", prompts: true, kinds: ("stdout", "result"), input: [` fence `])[` output blocks `]`…; `prompts: true` under `[notebook] show_prompts`; `kinds` one per output (a stream's name, `"error"`, `"display"`, `"result"`) when outputs are shown (T113); `input: none` when `!show_input`; no outputs when `!show_output`; each output = `CellOutput::pick("typst")` |

> **Contract change (coordinator, 2026-11-01):** the `Div` row becomes: no id, classes or
> `custom-style` → its blocks (unchanged); `#metadata(none) <id>` when labelled; then, with classes
> or `custom-style`, `#writer-div(style: "<name>" | none, classes: ("a", "b"))[ …blocks… ]` where
> `style` is design.md §8.2's resolved name, else the raw `custom-style` value, else `none`
> (`EmitOptions` gains `design: &Design`). Presenter
> layout divs are wrapped too; `writer-div` is the identity without a matching style (design.md
> §6.4, T84). Since D71's review (design.md C139) an empty div whose style draws nothing wrote
> its label alone, no `writer-div`; since D73's (C141, C143) a named div always writes
> `writer-div`, which keeps its classes for the frontend to read back, and one that holds nothing
> (`design::holds_nothing`: no block, or only raw blocks for another format and such divs) and
> whose style draws nothing (`design::empty_div_draws`, C142) writes `style: none`, so its spaces
> hold nowhere, as in HTML and Word.

### 5.5 Inlines
`Text` escaped; `Emph`/`Strong` → `_.._`/`*..*`, or `#emph[..]`/`#strong[..]` when a letter or digit
touches either side or when it sits directly in a bare `_.._`/`*..*` of its own kind, which Typst
would close at its first delimiter (T118, C92; a content block such as `#link(..)[..]` starts
afresh); `Strikeout` `#strike[..]`, `Subscript` `#sub[..]`, `Superscript` `#super[..]`,
`Underline` `#underline[..]`, `SmallCaps` `#smallcaps[..]`; `Code` → `` `t` `` (no backtick, no
newline, no class) else `#raw("t")` (`lang:` = the first class, if any); `Math` → `$src$` / `#mi(a)`
(`a`, pre-flight and fallback `$#raw("<source>")$` as §5.4); `Link` → `#link("url")[..]` (body
omitted when it is exactly `[Text(url)]`); a `#x` url → `#link(<x>)[..]` when `x` is in
`resolved.labels`, else its inlines only (`link-target-missing`, `#refs` included; references.md
§4.9), and always `#link(<x>)[..]` in fragments; `Image` → `#box(image("..", width: .., height: ..,
alt: ".."))`; `LineBreak` → ` \` + newline; `SoftBreak` → newline + indentation; inside a markup
heading and a definition-list term `SoftBreak` → one space and `LineBreak` → `#linebreak()` (typst
ends both at the first newline; *probe*: `= a⏎b` is a heading `a` and a paragraph `b`, `/ a⏎b: c` a
syntax error); `Span` with class `subcaption` → `#writer-subcaption[..]` (group-panel
sub-captions, notebook-mapping.md §9; `#text(size: 0.85em)[..]` until D70); with class
`unresolved-reference` (the resolver's placeholder, references.md §4.7) or `unresolved` →
`#writer-unresolved[..]` (§5.6; T111, R13 D21; nested inside the `#writer-subcaption[..]` when it
has both); any other `Span` → its inlines (labels per §5.6
either way);
`Raw` → `typst` text verbatim, others dropped;
`Footnote` → `#footnote[..]` (block form when not one paragraph) + ` <flabel>`; `FootnoteRef` →
`#footnote(<flabel>)` (§5.6). Image arguments: path per `AssetPaths`; `width`/`height` with `px`
or no unit converted at 0.75 pt/px, other units verbatim; with both, `fit: "stretch"` after them,
so the image fills the box as in every backend (design.md §4.5);
`alt` = `plain_text(alt)` when non-empty. An `asset:` image with neither `width` nor `height`
that has a natural size (design.md §4.5, T110) is written `std.layout(region => image("..",
width: calc.min(Wpt, region.width, region.height * W / H), alt: ".."))` (`#` before it in markup,
inside `#box(..)` inline as before), so it has that size at most the region's width and, at its
aspect ratio, height; Typst alone would read an untagged raster at 72 dpi. A numbered figure
without a caption gets `caption: []`, so `writer-doc` shows its label as Word and HTML do (design.md
§8.7); the frontend reads an empty caption as none. An image URL that is not `asset:` (remote, `data:`) →
`#link("url")[alt]` plus `unsupported-construct` (typst cannot fetch URLs).

### 5.6 References, citations, footnotes
- **Labels** (references.md §6): an element with `attrs.id` gets ` <id>` after its one typst
  element (inline elements: `<id>` with no space before it, *probe*: `` `t`<x> ``,
  `#link("u")[t]<x>`); `Div` and `Span` emit no single element and get `#metadata(none) <id>`
  (inline `#metadata(none)<id>`) before their children.
- `Ref` (supplement `None` → `@t`, `Some([])` → `@t[]`, else `@t[..]`; references.md §4.5) whose
  target is in `resolved.labels` with `number: None` (unnumbered heading or figure) →
  `#link(<t>)[resolved text]`; `form: Page` → `#ref(<t>, form: "page")` (+ `supplement: [..]`);
  otherwise `@t…`. When the target ends with `.`/`:` or the next character is a label character,
  `#ref(<t>)` / `#ref(<t>, supplement: [..])` is used instead (typst strips trailing `.`/`:`). In
  documents a `Ref` whose target is in no `resolved.labels` and a `Cite` with `resolved: None` print
  the text `[?target]` inside `#writer-unresolved[..]` (`#writer-unresolved[\[?target\]]`; T111,
  R13 D21: the package sets it in `colors.error`, underlined like a link while `links.underline`,
  and the frontend reads it back as the placeholder `Span`, §2.4, so §7's round trip holds; the
  placeholder `Span` (class `unresolved-reference`) and a `Span` with class `unresolved` are
  written the same way, §5.5); fragments are not resolved (§6.4) and write every `Ref` and `Cite`
  syntactically (`@t`, `@key`, `#cite(..)`) for typst to resolve in the whole document.
- A resolved `Cite` in a document (T115, C46, D34) is `#writer-cite[source][rendered]`: `source`
  is the syntactic form below, never shown and read back by the frontend (§2.4); `rendered` is
  `ResolvedCite.inlines`, in which each cited item's span (class `csl-item`, `key`) is
  `#link(label("ref-KEY"))[..]<writer-plain>`, a link to its entry in the text colour. A document's
  `Bibliography` is `#writer-bibliography(sources: (..), style: "..", title: [..])[..]` (the
  sources and style it was rendered from, as the export names them; the title the document's
  `reference-section-title`, else the term in its language) holding one
  `#writer-bib-entry("KEY", prefix: [..])[..]` per entry (`hanging: true` for an unlabelled
  entry of a hanging style), which the package lays out in the `Bibliography` style: an
  unnumbered `Heading 1` labelled `<refs>`, each entry a paragraph labelled `ref-KEY`, its label in
  a column as wide as the style's hanging indent or as the label when that is wider. PDFs and
  exports therefore hold no `#bibliography`: raw Typst that cites must place its own
  (`W-TYP-RAW-CITE`, §2.8). Fragments write every `Cite` syntactically, as below, and `.typ`
  inputs and `writer-doc.with(bibliography:)` keep Typst's own bibliography. A paragraph that is
  one `writer-cite` is followed by `#h(0pt)` like a lone link (`only_a_link`; a note of one
  citation needs none). An item is linked only when the bibliography lists its key, and neither
  inside a `#link` nor around one (a note style's item that holds a DOI or URL link, an item in a
  link's text; `cite::render::holds_link`): such an item is written as its inlines, unlinked, as
  HTML and Word write it, since Typst would keep only the inner link. A collapsed range links
  its visible items only.
- `Cite`, per sub-group (references.md §5.4: one starts at each item with a prefix and ends after
  each item with a suffix), sub-groups separated by one space: prefix markup + one space, the items'
  calls separated by single spaces (one typst group, R5 §3.2: `@key` / `@key[locator]` for
  `Normal`, else `#cite(<key>, form: "prose"[, supplement: [locator]])`, `form: none` for mode
  `None`), then one space + suffix markup. A `Cite` separated from the previous `Cite` only by
  whitespace (different modes; resolve merged the others) is preceded by `#h(0pt)`, which stops
  typst's grouping (references.md §6; the frontend drops `h(..)`).
- Footnotes: `flabel` = the label verbatim when `Footnote.label` is a typst label (references.md
  §1.2), else `writer-fn-` + `footnote_prefix` + the Markdown/notebook name (characters outside the
  label alphabet → `_`); the k-th repeat of the same final label in one emitted unit gets `-k`
  (`emit_split`'s main text and parts are one unit); `label: None` (inline `^[..]`) → no label. A
  `FootnoteRef` uses the `flabel` of the `Footnote` with the same number, in fragments of the one
  with the same label in the same scope (references.md §1.2).

> **Contract clarification (coordinator, 2026-10-27):** final footnote labels
> are reserved across the emitted unit. Advance `-k` until the candidate is
> unused, including when a different source name already claimed it: `a`,
> `a-2`, then a scoped repeat of `a` must not define `writer-fn-a-2` twice.
> Image alt text never allocates footnote labels (references.md §4.3).

### 5.7 Determinism, position stability, source map
`emit` is a pure function of its inputs (no clock, environment, machine path or per-build id). The
text emitted for a top-level block depends only on that block, the `resolved.labels` entries of the
targets it references, and the options; an edit changes the edited block's lines and shifts later
ones, so `Source::replace` reparses only that region. `SourceMap` line *i* holds the span of the
innermost block with a span being emitted when line *i* starts; header lines hold `None`.

> **Contract clarification (coordinator, 2026-10-27):** `AssetPaths::Source`
> resolves the explicit source base directory before relativizing File assets,
> matching the registry's canonical file paths. This mode reads directory
> metadata so symlink aliases such as `/tmp` produce valid relative paths.
> Virtual and Export modes remain pure functions of their supplied inputs.

## 6. The World (T03, `src/typst/world.rs`)

### 6.1 Construction, roots, sources
```rust
pub struct WriterWorld { /* LazyHash<Library> ×2 (paged, html), FontStore, slots, mounts, packages, … */ }
pub enum MainFile { Path(PathBuf) /* a .typ under root */, Virtual /* /__writer-main.typ */ }
pub struct WorldOptions { pub root: PathBuf, pub main: MainFile, pub today: Datetime,
    pub system_fonts: bool, pub font_paths: Vec<PathBuf>, pub package_paths: Vec<PathBuf>,
    pub allow_packages: bool, pub inputs: BTreeMap<String, String> }
impl WriterWorld {
    pub fn new(opts: WorldOptions) -> Result<Self>;
    pub fn from_config(config: &Config, root: &Path, main: MainFile, today: Datetime) -> Result<Self>; // inputs: world_inputs(config)
    pub fn set_main_text(&mut self, text: &str, map: SourceMap);      // Virtual main: Source::replace
    pub fn set_assets(&mut self, assets: AssetRegistry);
    pub fn mount(&mut self, prefix: &str, dir: &Path);                 // §6.3
    pub fn set_inputs(&mut self, inputs: BTreeMap<String, String>);    // rebuilds the Libraries only if changed
    pub fn set_include_provider(&mut self, provider: Box<dyn IncludeProvider>);
    pub fn reset(&mut self);                                           // before every rebuild
    pub fn accessed(&self) -> BTreeSet<PathBuf>;
    pub fn include_diagnostics(&self) -> Diagnostics;
    pub fn source_map(&self, id: FileId) -> Option<SourceMap>;
    pub fn real_path(&self, id: FileId) -> Option<PathBuf>;
}
impl typst::World for WriterWorld { /* library, book, main, source, file, font, today */ }
/// §6.2's `writer-version` and `writer-config` entries for `config`; the only producer of that map.
pub fn world_inputs(config: &Config) -> BTreeMap<String, String>;
```
Root = the input's directory (`SourceInfo.base_dir`), typst-cli's default. A `.typ` input reaches
only files below its own directory (typst's sandbox: "path `"../x"` would escape the project root",
typst-library `foundations/path.rs`); documents and fixtures keep bibliographies, images and
includes below the `.typ` file. Main: a `.typ` input is `RootedPath::new(VirtualRoot::Project,
VirtualPath::virtualize(root, input)?).intern()`; Markdown/notebook inputs use `/__writer-main.typ`
(raw typst then resolves relative paths against the root). Sources are retained per `FileId`
(`RootedPath::intern`) across compiles; `reset()` marks disk-backed slots stale, clears
`accessed()`/`include_diagnostics()` and, in debug builds, drops the cached `@writer/doc` files
(live-reload.md §5.3); the next access re-reads and applies `Source::replace`
(unchanged text → no edit); `file()` of a `.typ` id is `Bytes::from_string(source)`. Unchanged inputs
return the same `Source`/`Bytes` and `library()`/`book()` are stable, as typst's process-global comemo
cache needs (R1 §4). `font(i)` = `FontStore::font` (out of range → `None`); `today(_)` =
`Datetime::from_ymd` of the policy timestamp (§8.4), offset ignored. One `WriterWorld` lives for a
whole `build` or `serve` session (render helpers included). `crate::typst::{compile,render,html}`
never call `typst::comemo::evict`; callers evict once per build (live-reload.md §5.3 (c)).

### 6.2 Libraries and inputs
Two Libraries from the same `Dict`: paged (`Library::builder().with_inputs(d).build()`) and HTML
(`.with_features([Feature::Html].into_iter().collect())`), selected by an internal mode flag that only
`html.rs` sets. `sys.inputs`: `writer-version` = the crate version (always); `writer-config` = JSON
of the effective config below the document, `serde_json` compact, keys in this order:
`{"lang": document.lang, "toc": depth (0 = off), "numbering": {"headings": false | "<pattern>"
(`true` written as its pattern "1.1"), "figures": "document" | "section", "equations": "labelled" |
"all" | "none"}, "paper": pdf.paper (left out when empty, its default since D72, C132), "cite_locale":
references.locale ("" when unset)}`;
`writer-oracle` = `"1"` only in the oracle test. `world_inputs(config)` (§6.1) is the only producer
of the first two: `from_config` starts with it, `WorldSlot::get` and `load_typst_main`
(live-reload.md §5.2–5.3) pass `world_inputs(&prepared.config)` to `set_inputs`, and the oracle test
(references.md §7) inserts `writer-oracle = "1"` into `world_inputs(&config)`. Nobody serializes the
map by hand, so `set_inputs` sees an equal map for an unchanged config and keeps the Libraries
(and typst's comemo cache) instead of alternating between two spellings.

> **Contract change (coordinator, 2026-11-01):** `world_inputs(config, design)` adds
> `writer-design` = design.md §3.3 JSON with virtual asset paths, compact, **only when a design is
> declared** (the key is absent otherwise, so the map, the Libraries and the comemo cache are
> unchanged for undeclared designs). `world_inputs` stays the only producer; furniture images are
> registered in the `AssetRegistry` before the inputs are built (design.md §6.1, T82).

### 6.3 Virtual files (all under `VirtualRoot::Project`)
| vpath | served from |
|---|---|
| `/__writer-main.typ` | `set_main_text` (Markdown/notebook inputs) |
| `/__assets/<id>.<ext>` | `AssetRegistry::read(id)`; ext from MIME: png, jpg, gif, webp, svg, pdf, else bin |
| `/__writer/template/<name>` | the directory of `[pdf] template` (`mount`) |
| `/__writer/bib/<n>/<name>`, `/__writer/csl/<name>` | the n-th `[references] bibliography` file, a `.csl` style (`mount`) |
| `/__render/main.typ`, `/__render/image.<ext>` | §9 scratch sources and image bytes |
| `*.md`, `*.ipynb` | `source()`: the typst of the `IncludeProvider` (§6.4; `#include` reads `World::source`); `file()`: the bytes on disk (`read`, `image`, data loaders) |
| anything else | `vpath.realize(root)` on disk (`FileError::from_io` on failure) |

`accessed()` holds the real path of every disk file served since the last `reset()` (project files,
mounted files, `File` assets, include sources plus the files their parse read, package files from disk
roots); embedded and virtual files never appear. It feeds the watch set (live-reload.md).

The original `MainFile::Path` is native Typst regardless of its extension,
including an explicit `--format typ` on a `.md` or `.ipynb` filename. Its file
kind remains native while render helpers temporarily switch the main source;
other Markdown/notebook source IDs still use the include provider.

### 6.4 Includes of `.md`/`.ipynb` (trait and `Synthesized`: T03 in `src/typst/world.rs`; `MarkdownIncludes` stub and installation: T16; its body: T53)
```rust
// src/typst/world.rs (T03)
pub trait IncludeProvider: Send + Sync {
    /// Typst for a `.md`/`.ipynb` file requested through `#include`. `path` is the absolute real
    /// path of the included file (`vpath.realize(root)`, also the `SourceInfo.path` the provider
    /// builds); `root` is the World root (§6.1). The World passes both.
    fn synthesize(&self, path: &Path, root: &Path) -> Result<Synthesized>;
}
pub struct Synthesized { pub text: String, pub map: SourceMap, pub assets: AssetRegistry,
                         pub files: Vec<PathBuf>, pub diagnostics: Diagnostics }
```
`IncludeProvider` and `Synthesized` are T03's; T53 writes only `MarkdownIncludes::synthesize`'s
body in `src/typst/includes.rs`.
`typst::includes::MarkdownIncludes { config }`: a `.md` is parsed with `markdown::parse` and a clone
of the effective config whose `document.toc` is `Toc::Off` (a leading `Block::Toc { span: None }`
that `markdown::parse` still returns, §2.7, is removed before `emit`), then emitted with
`fragment: true`, `AssetPaths::Virtual` and `footnote_prefix` = the first 8 hex of blake3 of
`path.strip_prefix(root)` written with `/` separators, + `-` (the same for a `.ipynb`,
notebook-mapping.md §7.3), **without `resolve`**: a fragment alone cannot resolve labels and citations of the whole document
(resolve would turn them into `[?x]` placeholders, references.md §4.7, insert a `Toc` and invent auto
ids that collide across fragments); §5.6's fragment rules apply and typst resolves (a reference to
an unnumbered heading then fails as in hand-written typst). A `.ipynb` gives notebook-mapping.md
§7.3's `writer-cells` module (from `notebook::parse_cells(.., nested: true, ..)`, parts emitted the
same way). The World merges `assets`, records `files` in `accessed()`, keeps `diagnostics` for
`include_diagnostics()`, caches the result until `reset()`, and maps `Err` to
`FileError::Other(Some(message))` (typst reports it at the `#include`). A World without a provider
(T03's own tests) answers `source()` of a `.md`/`.ipynb` id with `FileError::Other(Some("including
.md/.ipynb from typst arrives in T53"))` (PLAN §5's wording, the same message as T16's stub).

**Installation (T16).** `WorldSlot::get` (live-reload.md §5.2–5.3, `src/pipeline/mod.rs`) calls
`world.set_include_provider(Box::new(MarkdownIncludes { config }))` on every call, `config` =
`prepared.config.clone()` for `Some(prepared)`, else the config it creates the World from (a kept
World keeps its provider), so `build` (every target, `--watch`), serve (web and pages) and `check`
share it. T16 adds `pub struct MarkdownIncludes { pub config: Config }` and its `IncludeProvider`
impl to `src/typst/includes.rs` as a stub (additive, like `include::scan_includes` in T1B's file)
whose `synthesize(&self, path: &Path, root: &Path)` returns `Err(Error::Other("including
.md/.ipynb from typst arrives in T53"))`;
T53 replaces only that body, so no integration file changes after T16.

> **T53 implementation clarifications (2026-10-29):** source interception
> follows the input detector's Markdown/notebook extensions, case-insensitively,
> including `.markdown`; `file()` still returns original bytes. The original
> caller-selected native main retains T52's raw-file identity.
>
> Canonical provider paths outside the canonical root, or not representable as
> UTF-8 root-relative paths, fail explicitly. A native fragment uses parent
> emission settings with TOC off, clears ignored metadata before emission, and
> reports explicit ignored document fields once at the included file's line1.
> Parser-local options remain local; ignored abstracts do not reserve imports
> or note identities. Only nonempty runs go to `emit_split`; empty retained
> entries and code variants remain selectable. Exact duplicate conversion
> diagnostics from three passes are kept once, in first-seen order.
>
> Failed provider/structured parses retain attempted paths and best-effort
> declared descendants for missing-file recovery. Successful dependency lists
> also include missing-image attempts. Refused out-of-root sources are not
> scanned. Mapped source-span files take precedence over synthesized owners
> when reporting nested compiler locations.

### 6.5 Packages and the downloader
`file()` for `VirtualRoot::Package(spec)`, first match wins: (1) `writer/doc` at `WRITER_DOC_VERSION`
(`typst/writer-doc/`) and `preview/*` at `vendor::typst_package_dir` (mitex at `MITEX_VERSION`) from
the `vendor` embed (vendored-assets.md §5.3; read from disk in debug builds); (2) each `[typst]
package_paths` root (relative to its `writer.toml`): `{root}/{namespace}/{name}/{version}/{vpath}`;
(3) `SystemPackages::from_parts(
FsPackages::system_data(), FsPackages::system_cache(), UniversePackages::new(d)).obtain(&spec)?
.load(vpath)` (data dir, cache dir, download for `preview` only) with `d` = `WriterDownloader` (`ureq`
+ rustls, user agent `writer/<version>`) under `[pdf] allow_packages`/`--allow-packages`, else
`NoDownloader` (`stream` → `Err(io::ErrorKind::NotFound.into())`). typst-kit features: `scan-fonts`,
`system-packages`, `universe-packages` (never `system-downloader`: no OpenSSL; not `embedded-fonts`,
§6.6). Another `writer/doc` version not on disk → `PackageError::VersionNotFound(spec,
WRITER_DOC_VERSION)`.

### 6.6 Fonts
`FontStore::new()`, then `extend(writer::typst::fonts::embedded())` (Libertinus Serif, New Computer
Modern, New Computer Modern Math, DejaVu Sans Mono: typst-assets' fonts, stored deflated by `build.rs`
and yielded exactly as `typst_kit::fonts::embedded()` would, vendored-assets.md §3.1), then
`extend(scan(dir))` for each `[pdf] font_paths` entry, then `extend(system())` when `[pdf]
system_fonts`. Embedded first makes output independent of the machine for the package's families;
`system_fonts = false` gives byte-identical PDFs across machines (R1 §8).

> **Contract change (coordinator, 2026-11-01):** `WorldOptions` gains `font_files: Vec<PathBuf>`
> (the design's `fonts.*.files`), loaded with `scan(file)` after `[pdf] font_paths` and before the
> system fonts: embedded → `font_paths` → design files → system (design.md §6.5, T82). A native
> `.typ` input gets the input but nothing injected (design.md §6.6).

## 7. Lints and the round trip (T71, T52)

`check` on a `.typ` input runs §2 and reports every §2.8 code (cli.md cites this section).
Per-target lints for documents emitted to typst (`--target pdf|typst`): `raw-skipped` (info) for raw
blocks of other formats; `unsupported-construct` (warning) for a non-`asset:` image, an image MIME
typst cannot decode, and a `Bibliography` block without sources; T33's `mitex` pre-flight
(`math-conversion-failed` when `mitex::convert_math(src, None)` errs).

**Round trip** (T52, `tests/typst_roundtrip.rs`: it needs `markdown::parse` T12, `emit` T30 and
this frontend T50): for every `tests/fixtures/md/*.md` except `presenter-deck.md`, `includes.md` and
`raw.md`, with `R(x) = resolve(x, &ResolveOptions { config: <that side's config after
merge_front_matter>, library: <effective configured Library, or None>, lenient: true })`: `normalize(R(md)) ==
normalize(R(typ_frontend(emit(R(md), AssetPaths::Source))))`. `normalize` (one function, applied to
both sides) compares `meta`, `blocks`, `features` and `resolved` only, and: sets every `span` to
`None`; clears `meta.vars` (config keys act through `R`'s config; of the other vars only §3's
three title vars are emitted, §5.3–5.4);
splices `Div` and `Span` children; drops `Raw` of formats other than `typst`, and `Bibliography`
blocks when `resolved.bibliography` is `None`; clears `Attrs.classes`/`pairs` except the classes
`unnumbered` and `notoc` (`unlisted` read as `notoc`) on headings, figures and display math (a
heading's `unnumbered` only while that side's heading numbering is on, §5.4), image
`width`/`height` (px and bare numbers converted to pt) and `CodeBlock` attributes re-read through
`CodeAttrs::from_attrs` (canonical `numbered`/`plain`/`start`/`highlight`; inline
`Code` follows the ordinary class/pair clearing rule, retaining its id and exact
text because line controls apply only to blocks); applies
`latex_source::prepare` to latex math sources (math.md §6); replaces each `Ref` with `form: Normal`
and `resolved.number == ""` by `Link { inlines: resolved.text, url: "#" + target, title: None,
attrs: {} }` (§5.6); drops `LabelKind::Footnote` entries of `resolved.labels` (a stripped
`writer-fn-` name is a typst label; references.md Deviation 9 (f)); turns `SoftBreak` in headings
and terms into `Text(" ")`; sets `Image.title`/`Link.title` to `None` and `Image.alt` to
`[Text(plain_text(alt))]` (empty when blank); turns task items into `checked: None` plus the
`☐ `/`☒ ` text; merges a term's definitions into one; lifts cite prefixes/suffixes out as §5.6
writes them; treats `meta.lang == None` as `config.document.lang`; clears body-cell `header` flags;
merges adjacent `Text`. Any other difference is an emitter or frontend bug.

> **Citation round-trip representation (coordinator, T70):** compare two
> test-only views after resolve. The canonical view keeps subgroup items,
> modes, lifted affixes, cache presence and the cache's `note` flag, while the
> rendered view keeps the complete rendered abstract/body/TOC/bibliography
> inline and block trees. Build the rendered view from the original caches
> before clearing their content in the canonical view: replace each `Cite`
> recursively with its existing `resolved.inlines`, applying the same
> normalization rules to that content. This compares a combined cache with the
> reparsed individual caches plus lifted affixes without guessing text
> boundaries or rerendering stateful groups. Every rendered text, formatting,
> order, Footnote body and number remains compared; every other feature and
> resolved fact remains in the canonical comparison. Cache content is moved
> between comparison views, not discarded. No runtime or public API changes,
> additional normalization loss, independent subgroup rerender or new fixture
> exclusion is allowed. Positive combined/split controls and cache content,
> number, formatting, order, presence and note-flag tamper controls guard this
> representation.

> **Round-trip refinement (coordinator, 2026-10-29):** canonicalize only
> `features.notebook` to the presence of a surviving `Block::Cell` on each
> normalized side. A Markdown document can include a notebook containing only
> Markdown cells: its merged notebook feature records source provenance, while
> the flattened Typst has no code-cell from which to recover that provenance.
> Preserve every other feature bit. A dropped actual Cell still changes the
> normalized notebook bit and remains a regression. No citation-placeholder
> normalization is added; `R` without a configured library already classifies unknown
> citation keys to their visible placeholders.

## 8. Compile and the PDF pipeline (T03 §8.1–8.3, T32 §8.4)

### 8.1 API (`src/typst/compile.rs`)
```rust
pub struct Compiled<T> { pub output: Option<T>, pub diagnostics: Diagnostics }
impl<T> Compiled<T> { /// The first error becomes `Error::Compile`; warnings are returned.
    pub fn into_result(self) -> Result<(T, Diagnostics)>; }
pub struct PdfOptions { pub timestamp: Datetime /* UTC */, pub ident: Option<String> }
pub struct Pdf { pub bytes: Vec<u8>, pub pages: usize }
pub struct OracleEntry { pub kind: String, pub number: Option<String> }   // references.md §7
pub fn compile_document(world: &mut WriterWorld) -> Compiled<PagedDocument>;  // pages: live-reload.md §4.1
pub fn compile_pdf(world: &mut WriterWorld, opts: &PdfOptions) -> Compiled<Pdf>;
pub fn oracle(document: &PagedDocument, label: &str) -> Option<OracleEntry>;
pub fn map_diagnostic(world: &WriterWorld, diag: &SourceDiagnostic) -> Diagnostic;
pub fn pdf_timestamp(pdf: &PdfConfig, meta: &DocMeta, source_date_epoch: Option<&str>, now: SystemTime) -> Result<Datetime>;
```
`compile_pdf` calls `typst_pdf::pdf` with `typst_pdf::PdfOptions { ident: opts.ident → Smart::Custom
or Smart::Auto, creator: Smart::Custom(Some(format!("writer {}", env!("CARGO_PKG_VERSION")))),
timestamp: Some(Timestamp::new_utc(opts.timestamp)), page_ranges: None, standards: default, tagged:
true, pretty: false }`. When the tagged export fails with Typst's internal error "expected link
ancestor in logical tree" (a paragraph that is only a link, citation or reference, followed by
`par-end`'s block; design.md §6.6), `compile_pdf` exports again with `tagged: false` and adds the
warning `pdf-untagged` (no location) with the hint to write text, or `#h(0pt)`, after the link.
The emitter writes `#h(0pt)` after a paragraph that is one link (alone or in one wrapper:
emphasis, strong, strike-out, sub- or superscript, underline, small capitals, span), so
Markdown and notebooks never reach the fallback.

### 8.2 Diagnostics
Each `SourceDiagnostic` becomes a `Diagnostic { level: Error|Warning, code: "typst-error" |
"typst-warning", message: message + "\n  hint: " per hint, path, span }`. Location: `diag.span` when it
lies in a project file; otherwise the **last** (outermost) tracepoint of `diag.trace` whose span lies
in a project file (the user's call; *probe*: `[mitex-convert@mitex.typ:26, mimath@/main.typ:4]`), with
"in <package>/<file>:<line>" added as a hint; otherwise the package location with path
`@<ns>/<name>:<ver>/<file>`. Span → line: `world.range(span)` then
`source.lines().byte_to_line(start) + 1`. `/__writer-main.typ` and synthesized include lines map
through their `SourceMap` (`SourceSpan` with the Markdown file, line and cell); unmapped lines report
the input path without a line; real files report their own path. `PackageError::NotFound` of a
`preview` package without download adds the hint "writer downloads @preview packages only with
`[pdf] allow_packages = true` or `--allow-packages`". `into_result` builds
`Error::Compile { path, line, message, hints }` from the first error.

### 8.3 Oracle
`oracle` is references.md §7's code (`query_label` of `writer-oracle-{label}`, `MetadataElem`, a
`number` of `none` → `None`).

### 8.4 PDF pipeline (T32, `src/pipeline/pdf.rs`; `.typ` inputs T52, `src/pipeline/typst_source.rs`)
Markdown/notebook (`pdf.rs`): parse → resolve → `emit` (`AssetPaths::Virtual`; bibliography, style
and template mounted, §6.3) → `set_main_text` → `compile_pdf` → `dist/<stem>.pdf` (`N pages`).
`.typ` (`typst_source.rs`, PLAN §3.2): the frontend (for `meta`, §2.1), then `MainFile::Path(input)`
→ T03's `compile_pdf` with the same timestamp policy (`pdf_timestamp`, §8.1). **Timestamp policy**
(config.md `[pdf] timestamp`): non-empty → `time::OffsetDateTime::parse(v,
&time::format_description::well_known::Rfc3339)`, `to_offset(UtcOffset::UTC)`, then
`Datetime::from_ymd_hms` (invalid → `Error::Config`); else `meta.date` matching
`^\d{4}-\d{2}-\d{2}$` → that day 00:00:00 UTC; else `SOURCE_DATE_EPOCH`; else now (whole seconds).
Computed once per session, it drives `PdfOptions.timestamp` and `World::today`; the package keeps
`document(date: auto)` under writer (§4.2), so `/CreationDate` is the policy value (*probe*: a set
document date overrides the timestamp). Fixed timestamp + `system_fonts = false` → byte-identical
PDFs (T32 test). `dump --typst` prints `emit`'s text. **Oracle test** (T32, `tests/pdf_oracle.rs`):
references.md §7 (expected kind and display-form number per label, `None` when unnumbered) over
`numbering.md` and its policy variants, `figures.md`, `tables.md`, `code.md`, `math.md`,
`references.md` and `typ/subset.typ`.

## 9. Renditions and MathML (T03)

```rust
// src/typst/render.rs
pub struct Rendition { pub svg: Vec<u8>, pub png: Vec<u8> /* 2 px/pt */, pub pdf: Option<Vec<u8>>,
                       pub width_pt: f64, pub height_pt: f64, pub baseline_pt: f64 }
pub fn equation(world: &mut WriterWorld, source: &str, dialect: MathDialect, display: bool) -> Result<Rendition>;
pub fn image(world: &mut WriterWorld, bytes: &[u8], mime: &str, width_pt: Option<f64>,
             family: Option<&str>) -> Result<Rendition>;
// src/typst/html.rs
pub const EQUATION_CSS: &str = "/* Alignment */\n…";   // typst-html 0.15.1 EQUATION_CSS_STYLES, expanded
pub fn equation_mathml(world: &mut WriterWorld, source: &str, display: bool) -> Result<String>;
```
`equation` and `image` compile `/__render/main.typ` (main switched to it for the call) after the
preamble `#set page(width: auto, height: auto, margin: 0pt, fill: none)` + `#set text(top-edge:
"bounds", bottom-edge: "bounds")` (R4 §5.2: without it descenders are clipped) + `#set text(fill:
rgb(C))` when the `writer-design` input (§6.2) has `colors.text` C, so a rendition takes the
design's text colour (T111). `equation` appends
`#box($src$)` / `#box($ src $)` (typst) or the mitex import and `#box(mi(..))` / `#box(mitex(..))`
(LaTeX, §5.2 literal; `source` is already `for_typst` text, math.md §3.4); `pdf: None`.
`image` stores the bytes as `/__render/image.<ext>` (§6.3 ext; other MIME → `Error::Other`) and
appends `#set text(font: "<family>")` (when given: the family an SVG's text that names none the
world has takes in the PDF, `Sizing::family`, design.md §4.5) and `#image("/__render/image.<ext>",
width: <w>pt)` (width only when given); `pdf: Some`
(`typst_pdf::pdf`, `timestamp: None`). Page 1 → `typst_svg::svg` → `svg`; `typst_render::render(page,
&RenderOptions { pixel_per_pt: 2.0.into(), render_bleed: false }).encode_png()` → `png`; size from
`page.frame`; for `equation`, `baseline_pt` = `pos.y + g.frame.baseline()` of the first
`FrameItem::Group` whose frame `has_baseline()` (the box: without it many equations yield no group
and a height fallback lifted inline pictures by 3.9 pt, math.md §3.4), and no such group →
`Err(Error::Other("equation has no baseline"))`; for `image` it is the height. Compile errors →
`Error::Compile` (§8.2). `equation_mathml` compiles only `$src$`/`$ src $` with the HTML library,
no preamble (there `#set page(..)` warns "page set rule was ignored during HTML export", R1 §5.3),
runs `typst_html::html(&doc, &HtmlOptions { pretty: false })` and returns the first `<math
…>…</math>`; the detached "html export is under active development" warning is dropped, any other
warning ("… was ignored during MathML export") is `Err` so callers fall back per math.md.
`EQUATION_CSS` is the `<style>` typst emits for a document with an equation (R4 §7); a T03 test
compiles one equation and asserts equality.

## 10. Exports and eject (T34, T72)

`build x.md --to typst` (T34, `src/pipeline/typst.rs`) writes `<out>/<stem>.typ` with
`AssetPaths::Export { dir: "<stem>_assets" }`: each referenced asset is copied to `<stem>_assets/<name>`
(`name` = `file_name_hint` with characters outside `[A-Za-z0-9._-]` → `-`; later duplicates in asset-id
order get `-<id[..6]>` before the extension); bibliography and `.csl` files and a `[pdf] template`
(not the files it imports; the import line names its copy) are copied there too (cli.md's output
table). **Materialised includes**: first-level includes are the files named by the input's own
`:::include` directives, found by a non-recursive scan: comrak-parse the input's text as the walker
does (after `markdown::directives::colon_prepass`, with `markdown::comrak_options(&config.markdown)`;
for an `.ipynb` input, each markdown cell's text as notebook-mapping.md §2.6 does), keep the
`BlockDirective` children of the document whose `markdown::directives::parse_directive_info(info).name`
is `include`, and resolve each path as markdown-dialect.md §8 does (relative to the input's
directory), canonicalised. `include::scan_includes` is not used: it is transitive (every nested
include up to `MAX_DEPTH`) and serves the watch set (live-reload.md §6.1). A run starts at a
top-level block whose canonicalised `span.file` is a first-level include other than the current
run's and extends over following blocks with `span.file != None` (so a nested include stays in its
first-level file's run); each
run becomes `<stem>_<include stem>.typ` (duplicates `-2`, `-3`) via `emit_split` and is `#include`d
by the main file. The tree compiles with `typst compile --package-path <eject typst-package dir>`
(T34's test: a `WriterWorld` rooted at `<out>`, no mounts). `--to typst` on a `.typ` input is an error
(cli.md) suggesting `writer build part.md --to typst` for its `.md` includes. Output line as `latex`.

> **Contract clarification (coordinator, 2026-10-27):** allocate export names
> for referenced assets only, in asset-id order. If `-<id[..6]>` itself
> collides with an allocated name, try `-<id[..6]>-2`, then `-3`, etc., before
> the extension. A generated name must never overwrite another asset.
>
> **Portability clarification (T34, 2026-10-28):** compare allocated basenames
> using ASCII lowercase while preserving their chosen spelling. Trim trailing
> dots, use `asset` for an empty result, and prefix Windows device basenames
> (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, including an
> extension) with `asset-`. This changes only otherwise conflicting or
> unrepresentable Export names; Virtual and Source paths retain their rules.
> Copied resources share this occupied-name set after referenced assets, in
> bibliography order, then path CSL, then template. Repeated canonical resource
> paths reuse one copy; distinct resources use the first six content-hash
> characters and the same collision-counter rule when necessary.
>
> **Shared LaTeX namespace (T60, coordinator, 2026-10-29):** keep the
> existing Typst referenced Image/Link set and its names first. Then reserve
> LaTeX-only picked Image ids, MIME-corrected/rendition names and bibliography
> names using latex-output.md §1.2's fixed priority, even in a standalone export.
> The pure planner performs no reads. Physical Typst resources retain the
> existing canonical reuse/content-hash allocator and may claim an ordinary
> basename already reserved for the same written resource path. Auxiliary
> resource names change only when a new LaTeX reservation blocks their exact
> old destination. A raw asset and its rendition cannot share a byte owner.
>
> For notebook scanning, retained raw cells with MIME `text/markdown` follow
> the same rules as Markdown cells. Span-based runs preserve block order and
> contents: adjacent occurrences of the same file can coalesce, and a nested
> file also named by a first-level include can start a separate run. Export
> does not reconstruct occurrence ancestry from flattened source spans.

`eject typst-package DIR [--install]` (T31: `typst::package::eject(dir: &Path) -> Result<Vec<PathBuf>>`,
`install_dir() -> Result<PathBuf>`; T72 wires both eject commands in `src/cli/eject.rs`) writes
`DIR/writer/doc/0.1.0/` and `DIR/preview/mitex/0.2.7/` (vendored-assets.md §5.3's 11 files);
`--install` uses typst's data package directory (`<data dir>/typst/packages`, as
`FsPackages::system_data()`, R1 §3). An existing version
directory → exit 2, nothing written. `eject typst-template FILE` writes `template.typ` (§4.6).

> **Contract change (2026-11-09; replaces the 2026-11-01 note):** an export of a project that
> declares a design carries it (design.md §6.7): `<stem>_assets/writer-design.json` with
> tree-relative image and font paths, the furniture and background images beside the body's
> assets, the declared font files under `<stem>_assets/fonts/`, and `design:` in the main file's
> show rule, which loads the JSON and turns each image path into a `path(..)` value. The names
> `writer-design.json` and `fonts` are reserved after the body's assets and before the
> bibliography, CSL and template copies. The tree compiles with `typst compile --font-path
> <out>/<stem>_assets/fonts --package-path <eject typst-package dir> <out>/<stem>.typ` (plus
> `--ignore-system-fonts` where `[pdf] system_fonts = false`); `dump --typst` and exports of
> undeclared designs are unchanged. The package version is `0.3.0`.
>
> **2026-11-19:** the package version is `0.4.0` (§4.2): exports import `@writer/doc:0.4.0` and
> `eject typst-package DIR` writes `DIR/writer/doc/0.4.0/`, now with `design.typ`.
>
> **2026-11-21:** the package version is `0.5.0` (§4.2): exports import `@writer/doc:0.5.0`,
> `eject typst-package DIR` writes `DIR/writer/doc/0.5.0/`, and an export's `writer-design.json`
> holds the design's `lines` table (design.md §3.3, §6.7).
>
> **2026-11-22:** the package version is `0.6.0` (§4.2): exports import `@writer/doc:0.6.0` and
> `eject typst-package DIR` writes `DIR/writer/doc/0.6.0/`; nothing else changes.
>
> **2026-11-23:** the package version is `0.7.0` (§4.2): exports import `@writer/doc:0.7.0` and
> `eject typst-package DIR` writes `DIR/writer/doc/0.7.0/`; nothing else changes.
>
> **2026-11-28 (T115, C54):** an export's bibliography is writer's own (§5.6): the main file
> holds `#writer-bibliography(..)` with writer's rendered entries and no `#bibliography`. The
> bibliography and `.csl` copies stay in `<stem>_assets/`, and `writer-bibliography`'s `sources:`
> and `style:` name them, so `--to typst` reads them back as `Bibliography` with
> `vars.bibliography` and `vars.cite_style` (§2.4). Typst itself no longer reads them, and raw
> Typst in the export that cites (a `cite` call, or `@key` naming no label) must place its own
> `#bibliography`; `writer check` reports `W-TYP-RAW-CITE` when it does not (§2.8).

## 11. Verified API hints

Cargo: vendored-assets.md §7.3 is authoritative (`=0.15.1` pins of `typst`, `typst-syntax`,
`typst-layout` for `PagedDocument`/`Page`, `typst-html`, `typst-pdf`, `typst-svg`, `typst-render`;
typst-kit with §6.5's features; no direct `comemo`, `ecow` or `typst-assets`: use `typst::comemo`,
`typst::ecow`). R1 §5.1's probe manifest is for reference only. World skeleton: R1 §5.2 (verified;
writer adds slots, mounts and packages to `source`/`file`); `Library::builder().with_inputs(d)`,
`id.root()`, `id.vpath().realize(root)?`, `typst::compile::<PagedDocument>(&world)` →
`Warned { output, warnings }`, `Downloader::stream`: R1 §9. Trace (*probe*):
```rust
fn loc(world: &dyn World, span: DiagSpan) -> Option<(FileId, usize)> {
    let id = span.id()?; let range = world.range(span)?;
    Some((id, world.source(id).ok()?.lines().byte_to_line(range.start)? + 1))
}
let outer = diag.trace.iter().rev().find_map(|t| loc(world, t.span.into())
    .filter(|(id, _)| matches!(id.root(), VirtualRoot::Project)));
```
Oracle query: references.md §7. Baseline: R4 §9. Syntax walk: R2 §9 (`Label::get()` has no `<>`,
`Ref::target()` no `@`, `Ref::supplement()` is `Option<ContentBlock>`; `Markup::exprs()` drops the
`Space` after a statement); `typst_syntax::is_ident` (§5.2's raw-language rule).

## Fixtures

| fixture | owner | contents |
|---|---|---|
| `tests/fixtures/typ/minimal.typ` | T50 | `#import "@writer/doc:0.1.0": *`, `writer-doc.with` with every §3 argument kind, one heading, paragraph, footnote |
| `tests/fixtures/typ/subset.typ` + `typ/refs.bib` | T50 | every §2.4 call and §2.2 node, labels on each target kind, refs/cites (`path("refs.bib")`: §6.1's root is `typ/`; `refs.bib` is a byte copy of `bib/refs.bib`, a T50 test asserts equal bytes), `mi`/`mitex`, lists/terms (one with a `:` in the term), tables with spans; oracle test (T32) |
| `tests/fixtures/typ/unsupported.typ` | T50 | one instance of every §2.8 code except `E-TYP-SYNTAX` |
| `tests/fixtures/typ/math.typ` | T50 | R2 §4.2's 15 equations, one with `#` code (kept verbatim, §2.2), `mat(delim: #none, …)` |
| `tests/fixtures/typ/includes.typ` + `typ/include/{part.typ, cycle-a.typ, cycle-b.typ}` | T50 (`.typ` includes only); T53 adds `part.md` (front matter `toc: true`; a T53 test asserts that neither the IR nor the synthesized typst holds a `Toc`/`#outline` for it, §2.7, §6.4), `nb.ipynb` and their `#include` lines (additive) and re-blesses the snapshot | §2.7, §6.4 |
| `tests/fixtures/typ/include-notebook.typ` + `typ/include/cells.ipynb` | T53 | notebook-mapping.md §7.3 / Fixtures |
| `tests/fixtures/typ/include-notebook-missing.typ` | T53 | selects an unknown index of `cells.ipynb`: `notebook-cell-not-found` in the HTML export, a panic naming it in the PDF (notebook-mapping.md Fixtures) |
| `tests/fixtures/typ/syntax-error.typ` | T50 | `E-TYP-SYNTAX` with line/col, empty IR |

Snapshots: `typst_frontend__<name>.snap` and `__<name>-diagnostics.snap` (T50, IR `--no-resolve`,
paths redacted); `typst_emit__<md fixture>.snap` (T32, every `tests/fixtures/md/*.md`: it needs
`markdown::parse`; T30 tests against `ir/sample-document.json` and inline `Document`s, one with
exactly one author and one keyword, §5.2's one-element arrays). T03 uses
inline sources; T31 compiles an inline copy of `minimal.typ` (T50's file lands in the same wave)
and one inline document per numbering policy, plus §4.3's caption-less figure case; T32: oracle, PDF byte identity (§8.4); T34: export
trees of `includes.md`, `figures.md`, and a BYO template's PDF and export (§4.6); T52: §7's round
trip.

## Open points (a task may decide locally)
- T03: retained slots through `typst_kit::files::FileStore<WriterLoader>` (R1 §3) or an own
  `Mutex<BTreeMap<FileId, Slot>>` (observable rules of §6.1 fixed either way).
- T30: line wrapping of long argument lists (one argument per line is fine) within §5.2–5.3.
- T31: colours, title-block spacing and callout styling within §4.2–4.3's fixed values.
- T50: `LinkedNode` offsets vs summing `len()` while walking (R2 §2.3).

## Deviations from PLAN.md and the brief
- **Section order** follows the frozen specs' citations (config.md → §3/§4, cli.md → §2/§7, ir.md →
  §6), not the task's topic order.
- **Bibliography paths** (PLAN §2.2 writes `bibliography: "refs.bib"`): typst 0.15.1 resolves a string
  inside the package that uses it (*probe*), so the package needs `path("refs.bib")`; strings are
  accepted by the frontend with `W-TYP-PATH-STRING` and fail in the PDF with a clear message.
- **Round trip** "identity modulo spans" (brief) is identity modulo spans *and* §7's documented losses
  (classes, titles, `Div`/`Span`, `meta.vars`, cite prefixes, refs to unnumbered targets as links,
  …): typst has no slot for them. An explicit figure `kind:` wins unless the body violates ir.md
  §2.2's shape for it (then `Other`). The golden moves from T50 (PLAN §5) to T52: T50 (wave 3)
  has neither `markdown::parse` (T12) nor `emit` (T30); T52 depends on both through T32. Likewise
  the emitter snapshots of the Markdown fixtures move from T30 to T32. CROSS: PLAN §5's T50 row
  drops "md→typ→IR round-trip golden", T52's row gains it.
- **Eviction**: the brief's "`comemo::evict(10)` after each compile" becomes once per build
  (live-reload.md §5.3 (c)); `compile_pages` and its `PageSvg` are gone (live-reload.md §4.1).
- **Eject wiring** is T72's (`src/cli/eject.rs`, PLAN §3.2), not T34's (PLAN §5's T34 row);
  T31 provides the functions. CROSS: PLAN §5's T34 row drops the eject wiring.
- **`[pdf] template`** (PLAN §5 gives it to T34): T32 mounts it in `load_typst_main` and sets
  `EmitOptions.template` (§4.6, §8.4), which serve's pages view relies on without waiting for T34
  (live-reload.md Fixtures); T34 copies it in the export and tests the BYO path. Dependencies are
  unchanged (T34 already depends on T32). CROSS: PLAN §5's T34 row reads "BYO typst template tests
  (`[pdf] template` mounted by T32), `build --to typst` export with materialised includes …".
- **Include provider installation** (no PLAN row names it): T16's `WorldSlot::get` installs §6.4's
  `MarkdownIncludes`, whose stub T16 adds to T53's `src/typst/includes.rs` (additive); T53 replaces
  its body. Dependencies are unchanged (T16 already depends on T03). CROSS: PLAN §3.2's
  `includes.rs: T53` gains "(`MarkdownIncludes` stub: T16)", PLAN §5's T16 row gains "§6.4 include
  provider installed by `WorldSlot::get` (stub)", and live-reload.md §5.3's World creation names it.
- **`equation_mathml`** takes `display: bool` in addition to the brief's `(world, source)`: typst's
  MathML differs between inline and display (`msubsup` vs `munderover`, R4 §7).
- **`src/typst/html.rs`** is not in PLAN §3.2; it belongs to T03 (T00 adds it to the skeleton).
- **Materialised includes for `.typ` inputs** (PLAN §2.2): cli.md (frozen) makes `--to typst` on a
  `.typ` input an error, so materialisation applies to `.md`/`.ipynb` inputs; a `.typ` author converts
  an included `.md` with `writer build part.md --to typst`.
- **R2 §7.1's `lorem(n)`** is not in the subset (`E-TYP-CALL-UNKNOWN`): its text cannot be
  reproduced without typst's word list. `math.equation(..)` is accepted only in references.md
  §2.4's unnumbered shape; `$ … $` covers the rest.
- **`E-TYP-MATH-CODE`** (R2 §7.3: every `E-*` fails HTML/DOCX/LaTeX) is math.md §9's LaTeX-only
  warning; the frontend keeps such equations (math.md Deviations).


> **T32 coordinator seams (2026-10-28):** Preserve public PDF/pipeline APIs.
> Private detailed build/loading entries retain successful emission findings
> and complete failed compiler diagnostics for target dispatch and later pages.
> The World exposes its full retained timestamp privately and can remove a
> mounted subtree plus cached disk slots without removing reserved resources.
> The PDF loader replaces only its template/bib/csl namespaces, owns no reset
> or cache eviction, and uses the same timestamp as World::today. Mapped
> diagnostic span.file wins, then compiler path, then original input.
> Page counts read the pinned exporter's plain XMP packet and are tested
> against the compiler's exact count; unsupported bytes return None.
