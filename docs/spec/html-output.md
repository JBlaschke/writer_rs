# Spec: HTML output

**Status:** contract. Implemented by T13 (§1 markup, §2 escaping, `html::highlight`), T14 (§6.1 asset URLs per output
mode), T15 (§3 theme format, §4 template context and helpers, §5 styles, §6.2 page assembly), T19 (§7 the default
theme), T1A (the math renderer behind §1.8's hook). Consumers: T16 (pipeline, `dump --context`, snapshots), T18 (cell
markup), T1B (snapshots, `data-source`), T21 (serve routes, `resolve_helper_path`, the theme stylesheet), T22 (the
client hooks of §1.14), T25 (browser tests), T40 and T60 (`html::highlight` for DOCX runs and LaTeX tokens), T1C/T71
(`check` reports theme problems), T72 (`eject theme`), T74 (the guide).

The HTML output is one page: a theme template (`document.html`, minijinja) wraps markup that `html::emit` produces from
the resolved IR (`docs/spec/ir.md`); `assets::emit` resolves every `asset:<id>` placeholder for the output mode.
Templates never render IR nodes (no presenter `section/block/cell.html`). Theme machinery, helpers and asset emitter are
lifted from presenter_rs (R8 §3.4, §3.6, §5, §10 steps 9, 18–19) with the trims listed here.

## 1. Markup contract — T13 (`src/html/emit.rs`, `src/html/highlight.rs`)

### 1.1 General rules
- **Escaping:** every text and attribute value goes through `html::emit::escape` (§2.1).
- **Attribute order:** `id`, `class`, then the element's own attributes in the order this section writes them, then
  pass-through pairs (below) in key order, then position attributes (§1.14). `class` lists the emitter's classes first,
  then `attrs.classes` in source order; an empty class list writes no `class`. Boolean attributes are bare (`disabled`,
  `checked`, `data-writer-document`). Void elements have no slash (`<img …>`, `<br>`, `<hr>`, `<input …>`, `<col …>`).
- **Pass-through pairs** of `Attrs.pairs` (every IR node with `attrs`: `Heading`, `Div`, `Span`, `Callout`, `Figure`,
  `CodeBlock`, `Table`, `Math`, `Code`, `Link`, `Image`, `Cell`): a key the element consumes (listed per element) is
  skipped; `custom-style` (DOCX), `ansi` (notebook-mapping.md §5) and `typst-block` (a `.typ` source's `block[..]`,
  typst-dialect.md §2; design.md D67) are skipped everywhere; `style`, `title` (only
  where the element has no title of its own), `lang`, `dir`, `role` and keys starting with `data-` or `aria-` are
  written as `key="value"`; any other key `k` is written `data-k="value"`. A key equal to an attribute the emitter
  writes on that element (its own or a position attribute) is merged: `style` is appended after `;` (as for `Image`);
  any other (`role`, `data-cell`, `data-mime`, …) is skipped.
- **Whitespace** (normative; the snapshots depend on it):
  W1 every block element ends with exactly one `\n` after its closing tag;
  W2 a container of blocks (`blockquote ul ol dl dd figure aside div section nav header table thead tbody tfoot tr
  colgroup main`, and `li` unless W3) writes `\n` after its opening tag, then its children (each ending in `\n`), then
  its closing tag; exception: a TOC item with children writes no `\n` after `<li>` (§1.10);
  W3 elements holding only inlines, or nothing, are one line (the emitter adds no `\n` inside):
  `p hN dt td th figcaption pre`, `li` whose content is a single tight paragraph or nothing, TOC items without children
  (§1.10), `div.equation`, `p.callout-title`, `div.cell-prompt`, `div.page-break`, and a bibliography entry
  (`div.csl-entry` with its `div.csl-left-margin`/`div.csl-right-inline`, §1.12); `pre` holds §1.5's `LINES` (joined
  by `\n`) and nothing else;
  W4 inline content contains `\n` only right after `<br>`, inside raw HTML, between the lines of a `pre` (§1.5) and
  inside text written verbatim (math sources in text and attributes, `Code` text, `DocMeta`).
  `SoftBreak` is one space (ir.md). Line endings are `\n` only.
- **Anchor context:** inside any `<a>` the emitter writes (refs, TOC entries, footnote references) and inside `Link`
  content, `Link` renders as its inlines only, `Ref` renders its text without `<a>`, and a `Footnote`/`FootnoteRef` is
  written right after the outermost `</a>` (so its number and backlink target exist); TOC entries write no inline `id`.
- **Language:** `lang` = `resolve::LangTag::effective(&meta, config)` (`None` → English); `term`, `supplement` and
  `caption_separator` are references.md §4.1's (`resolve::*`, written by T01 in `resolve/l10n.rs`, Deviations).
- **Generated ids:** `refs`, `ref-<key>`, `fn-<n>`, `fnref-<n>`, `fnref-<n>-<k>`. They are reserved by references.md
  §1.3 (`label-reserved`, raised by resolve); the emitter writes both ids and raises nothing.

### 1.2 Fragments and the morph root
`emit` returns the fragments of §1.15; `main` is the morph root, the only element with `data-writer-document`,
containing everything document-derived: `main = "<main data-writer-document>\n" + title_block + body + footnotes +
"</main>\n"`. `title_block` (§1.3), `body` (the blocks in order; `Toc` and `Bibliography` render where they stand) and
`footnotes` (§1.11) each end with `\n` or are `""`. `toc` (context `html.toc`, for sidebars) is §1.10's `<nav>` for
every `resolved.toc` entry with `level ≤ D` (`D` = `config.document.toc` depth, else 3), without position attributes,
`""` when empty; whatever a theme places outside `html.main` is not morphed by the client (live-reload.md §1.2), so a
theme that puts `html.toc` there shows a stale sidebar in serve until a full reload (T19's `README.md` says so); the
default theme never uses `html.toc`.

### 1.3 Title block
Rendered from `DocMeta`; each line is omitted when its value is absent, the `authors` div when there are no authors, the
whole `header` when all are absent. Title, subtitle and date are plain strings (escaped, never parsed).
```html
<header class="title-block">
<h1 class="title">GPU allocation</h1>
<p class="subtitle">Subtitle</p>
<div class="authors">
<p class="author"><span class="author-name">J. Blaschke</span> <span class="author-affiliation">EIT</span> <a class="author-email" href="mailto:j@x.org">j@x.org</a> <span class="author-id">0000-0002-…</span></p>
</div>
<p class="date">2026-10-24</p>
<section class="abstract" role="doc-abstract">
<p class="abstract-title">Abstract</p>
<p>One paragraph.</p>
</section>
</header>
```
`abstract-title` text: `meta.vars["abstract-title"]` when a string (pandoc's variable), else
`term(&lang, Term::Abstract)`. Abstract blocks get no position attributes (spans relative to the YAML string).
Since T118 (design.md §0.4, D57, D58) the authors stand one under another, as in the PDF and Word (`theme.css`'s
flex row of `.authors` is gone), and the design's title-block rules set the affiliation, the email and the id each on a
line of its own in the contact look (`affiliation_size`, `affiliation_color`); the markup is unchanged.

### 1.4 Blocks
`C` = container content per W2; `INL` = inlines (§1.13).

| IR | HTML |
|---|---|
| `Heading{level n, inlines, attrs, number}` | `<hn id class …>` + (`number` Some: `<span class="number">N</span>` + one space) + `INL</hn>`; `id` = `attrs.id` (references.md: resolve gives every heading listed in `resolved.toc` an `attrs.id` equal to its `TocEntry.anchor`); flat, no `<section>` wrappers |
| `Paragraph` | `<p>INL</p>`; in a `tight` list item: `INL` alone, followed by `\n` unless the item is a W3 `li` (the paragraph is its only block) |
| `BlockQuote` | `<blockquote>C</blockquote>` |
| `List{Bullet}` / `List{Ordered{start}}` | `<ul>` / `<ol start="S">` (`start` only when ≠ 1) with class `task-list` when any item has `checked: Some` |
| `ListItem` | `<li>`; task item: `<li class="task-list-item">` and `<input type="checkbox" disabled>` (`… disabled checked>` for `Some(true)`) + one space prepended to the first `Paragraph`'s content (inside its `<p>` when loose), or, when the first block is not a paragraph, `<li class="task-list-item"><input …>` then `\n`, then the blocks per W2 |
| `DefinitionList` | `<dl>`, per item `<dt>INL</dt>` then per definition `<dd>C</dd>` |
| `CodeBlock` | §1.5 |
| `Figure` | §1.6 |
| `Table` | §1.7 |
| `Math` (block) | §1.8 |
| `Callout{kind, title, blocks, attrs}` | `<aside id class="callout callout-KIND …" role="note">` + `<p class="callout-title">TITLE</p>` + blocks; `title: None` → `term(&lang, Term::Note|Tip|Important|Warning|Caution)` for the five kinds, any other kind with its first character uppercased (`Remark`); consumes `kind`, `title` |
| `Div{attrs, blocks}` | `<div id class …>C</div>`; a `columns` div's `widths` pair becomes `style="grid-template-columns:<value>"` (consumed); a `column` div's `width` pair is consumed and not written (presenter's rule: the parent's `widths` sizes columns) |
| `Raw{format:"html"}` | the text verbatim, plus `\n` if it does not end with one; other formats: nothing |
| `ThematicBreak` | `<hr>` |
| `PageBreak` | `<div class="page-break"></div>`. A break with no rendered block after it, or inside a list item, a quote, a callout, a figure, a definition list, a footnote, the abstract or a div the PDF makes a block, never reaches the emitter: the pipeline removes it with a warning (`page-break-trailing`) or an error (`page-break-in-container`; design.md D66, D67) |
| `Toc{depth}` | §1.10 |
| `Bibliography` | §1.12 |
| `Cell` | §1.9 |

> **Contract change (coordinator, 2026-11-01):** a `Div` that design.md §8.2's resolver maps to a
> `[design.styles]` name carries `data-style="<name>"` after `class` (design.md §5.5); `custom-style`
> itself stays dropped. Without a declared design the markup is unchanged (T85).

### 1.5 Code blocks (`html::highlight`)
```
<pre id class="hl-code[ numbered][ classes]" style="counter-reset:line S-1" …><code class="language-LANG">LINES</code></pre>
```
- Attributes come from `markdown::code::CodeAttrs::from_attrs(&attrs)` (markdown-dialect.md §4.6; struct in
  Deviations). `numbered` is added when `CodeAttrs.numbered`; `style` only when numbered, holding
  `counter-reset:line S-1` when `start ≠ 1` and `--_line-digits:D` when the last line's number has D > 3 digits (the
  numbers' column is max(3, D) ch wide, as in the PDF; T113), joined by `;`; `class="language-LANG"` only when `lang`
  is `Some` (verbatim, escaped). Consumed pairs: `start`,
  `highlight`, `lines`, `caption`, `include`, `trim`, `escape`, `ansi`; classes `numbered` and `plain` are not repeated.
- `LINES`: drop one trailing `\n`, read `\r\n` as `\n`, split on `\n` (empty text → no lines); each line is
  `<span class="line">…</span>`, or `<span class="line highlight">…</span>` when `CodeAttrs::is_highlighted(start + i)`
  (i 0-based, whether or not numbered); lines are joined by `\n` with no trailing newline. Empty normalized text is
  never passed to `highlight_lines`; both paths then write `<code …></code>` with no line spans.
- **Notebook outputs** (a class `output-text`, `output-stream-*`, `output-error` or `output-json`; notebook-mapping.md
  §4, §9) are never highlighted. With an `ansi` pair (§5 there) the line contents are
  `notebook::ansi::to_html(&parse(pair))` (one string per line, split as above; a styled span crossing a line break
  ends and restarts), each inside `<span class="line">` as above. `notebook::ansi` is T18's (wave 4): T13 skips the
  pair and writes the escaped `text`; T18 adds this branch to `src/html/emit.rs` (additive, named in its PR).
- Highlighting (`resolve_syntax`): `lang` mapped through the alias table `console→bash, shell→bash, jsx→js,
  fortran→f90, ipynb→json`; `None`, `.plain`, and `text|plain|txt|none|output|ps1|powershell` are `Plain` (not
  highlighted); otherwise `SYNTAXES.find_syntax_by_token` → `Syntax`; not found → `Unknown`, rendered as plain, and the
  HTML emitter raises info `code-language-unknown` (DOCX and LaTeX treat `Unknown` as `Plain`). The normalized text plus
  one `\n` goes to `highlight_lines` (§10.1), which returns one string per line of syntect's classed spans
  (`SpacedPrefixed { prefix: "hl-" }`): scopes still open from the previous line are re-opened at the line start, every
  span closes before the line's `</span>`, an empty line is `<span class="line"></span>`. A parse error anywhere renders
  the whole block unhighlighted. `<pre class="hl-code">` is contract: the code theme's root rule is `.hl-code` (§5).
- Shared API (also for docx-output.md's coloured runs and latex-output.md's `\Wr*` tokens):
  ```rust
  pub static SYNTAXES: LazyLock<SyntaxSet>;   // two_face::syntax::extra_newlines()
  pub enum SyntaxChoice { Plain, Unknown, Syntax(&'static SyntaxReference) }
  pub fn resolve_syntax(lang: Option<&str>, plain: bool) -> SyntaxChoice;                  // aliases + rules above
  pub fn highlight_lines(syntax: &SyntaxReference, text: &str) -> Option<Vec<String>>;      // one HTML string per line, spans closed
  pub fn builtin_code_theme(name: &str) -> Option<&'static syntect::highlighting::Theme>;  // crate::syntax::builtin_theme: "InspiredGitHub" is writer.tmTheme (T113), else exact two-face as_name(); None for ansi, base16, base16-256 (§3.3)
  pub fn code_theme_css(theme: &syntect::highlighting::Theme) -> String;                   // css_for_theme_with_class_style(…, hl-)
  ```

### 1.6 Figures
```html
<figure id="fig-x" class="figure kind-image wide" …>
<img src="asset:3f9a1c2b7e0d" alt="Throughput per node" style="width:70%">
<figcaption><span class="caption-label">Figure 1:</span> Throughput per node</figcaption>
</figure>
```
- Class `figure kind-image|kind-table|kind-listing|kind-other` + `attrs.classes`; consumes `caption`, `kind`. `Image`
  figures write the image without its paragraph; others their blocks (sub-figures nest). `figcaption` is **first** for
  `Table`/`Listing`, **last** otherwise.
- Caption: `number` and `caption` both → `<span class="caption-label">LABEL</span>` + `TAIL` + caption inlines, where
  `LABEL` + `TAIL` = `SUP` + U+00A0 + `N` + `caption_separator(&lang)` and `TAIL` is its trailing ASCII spaces (English:
  `Figure 1:` + one space; references.md §4.5); number only → `<span class="caption-label">SUP N</span>` (U+00A0);
  caption only → inlines; neither → no `figcaption`. `SUP` = the figure's own `resolved.labels[id].supplement`, else
  `supplement(kind, &lang)` (`Image`/`Other` → `LabelKind::Figure`, `Table` → `Table`, `Listing` → `Listing`).

### 1.7 Tables
```html
<table>
<thead>
<tr>
<th scope="col"></th>
<th class="align-right" scope="col">nodes</th>
<th scope="col">GB/s</th>
</tr>
</thead>
<tbody>
<tr>
<th scope="row">0</th>
<td class="align-center" colspan="2">12.3</td>
</tr>
</tbody>
</table>
```
`<colgroup>` (before `thead`) only when some `ColumnSpec.width` is `Some`: one `<col>` per column,
`<col style="width:P%">` when it has a width (`P` = `width × 100` with at most two decimals, trailing zeros and dot
trimmed). `thead`/`tbody`/`tfoot` only when non-empty. `header: true` cells are `<th>` with `scope="col"` in head rows
and `scope="row"` elsewhere. Alignment class `align-left|align-center|align-right` from `TableCell.align`, else the
column's align at the cell's starting column (the first column not covered by an earlier cell of the row or a `rowspan`
from above); `Default` writes none. `colspan`/`rowspan` only when > 1. `Table.attrs` give `id`/classes/pairs; a
captioned table sits in its `Figure`.

> **Contract change (T114, 2026-11-28; D30, C37).** When every column has a width and their sum `S` is under 1,
> the table gets `style="width:S%"` (`S × 100`, the same two-decimal form), so that it is their sum wide as in Word
> and the PDF, and each `<col>` is its share of it, `width × 100 / S` %; a sum of 1 or more writes no table width
> and the shares of 1 (`P` as above). With a column without a width the table keeps the design's width
> (`[design.table] width`, §7) and the `<col>`s their plain `P`. An empty cell holds one line through the design's
> `td:empty::before, th:empty::before { content: "\200b" }`, as in Word.

### 1.8 Math (hook implemented by T1A per `docs/spec/math.md`)
The emitter never converts math. For every `Inline::Math` and `Block::Math` it calls the hook:
```rust
// src/html/emit.rs (T13)
pub struct MathRequest<'a> { pub source: &'a str, pub dialect: MathDialect, pub display: bool, pub span: Option<&'a SourceSpan> }
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]   // what was emitted; drives math_init() (§4.3)
pub struct MathUsage { pub katex: bool, pub mathml: bool, pub typst_mathml: bool, pub image: bool }
pub trait MathHook {   // returns exactly one element, `<span class="math inline|display" …>`, without id or positions
    fn equation(&mut self, eq: &MathRequest<'_>, assets: &mut AssetRegistry, diagnostics: &mut Diagnostics) -> String;
    fn usage(&self) -> MathUsage; }
pub struct KatexOnly { pub usage: MathUsage }   // T13's hook: unit tests, and the pipeline until T1A's MathRenderer
// src/html/math.rs (T1A, math.md §4): the image and typst routes compile through the borrowed World
pub struct MathRenderer<'a> { /* private */ }
impl<'a> MathRenderer<'a> {
    pub fn new(config: &'a Config, world: &'a mut WriterWorld) -> MathRenderer<'a>;
    pub fn with_design(self, design: &Design) -> Self;   // image size in em of the declared text.size (T113, math.md §4.4)
}   // + impl MathHook
```
`span` = the `Block::Math`'s span; for `Inline::Math` (no span in ir.md) the span of the nearest enclosing block that
has one (`None` in the title block and abstract).
- **KaTeX form** (`[math] html = "katex"`, LaTeX dialect; `KatexOnly` for every LaTeX equation):
  `<span class="math inline" data-math-style="inline" data-tex="SRC">SRC</span>` and the same with `display`; `SRC` =
  the escaped source verbatim in T13's `KatexOnly`; in T1A's `MathRenderer`, the escaped
  `math::latex_source::prepare(source).0` (math.md §4.1). The span content and `data-tex` are always the same text; T1A
  updates the T13/T16 snapshots that change (equations with `\tag`, `\label` or normalised environments; additive,
  named in its PR). `math.js` (math.md §4.2) renders exactly `[data-math-style]:not([data-rendered])` from the text
  content; `data-tex`, on every form (math.md §4.1), is the morph guard's key (§1.14). Sets `usage.katex`.
- **MathML and image forms** and every fallback: math.md §4 (T1A's `html::math::MathRenderer`): the root rule above
  without `data-math-style`, setting `usage.mathml` (math-core), `usage.typst_mathml` (the compiler's MathML, needing
  `EQUATION_CSS`) or `usage.image`. `KatexOnly` renders typst-dialect math (warning `math-conversion-failed`) as
  `<span class="math inline math-source" data-tex="SRC"><code>SRC</code></span>` (`display` likewise).
- **Display equations** (`Block::Math`): `<div id class="equation[ numbered]" …>` + the hook's element + (`number` Some:
  `<span class="equation-number">(N)</span>`) + `</div>`, one line (W3); `id` = `attrs.id`; inline math: the element.

### 1.9 Notebook cells (`Block::Cell`, notebook-mapping.md)
```html
<div id="cell-x" class="cell cls" data-cell="3" …>
<div class="cell-input">
<div class="cell-prompt">In [2]:</div>
<pre class="hl-code"><code class="language-python"><span class="line">…</span></code></pre>
</div>
<div class="cell-outputs">
<div class="output output-result" data-mime="text/html">
<div class="cell-prompt">Out [2]:</div>
…blocks…
</div>
</div>
</div>
```
- `data-cell` = `Cell.index`, always (identity, not a position attribute); `div.cell` writes `Cell.attrs.id`,
  `Cell.attrs.classes` without `numbered`/`plain`, and the other pairs per §1.1 (`start`, `highlight`, `lines`
  consumed). Input only when `show_input`: §1.5 applied to `CodeBlock { lang, text: source, attrs }` with
  `lang = (!cell.language.is_empty()).then(|| cell.language.clone())` (an empty language writes no `language-` class
  and no `code-language-unknown`) and `attrs` holding only the code attributes of `Cell.attrs` (classes
  `numbered`/`plain`, pairs `start`/`highlight`/`lines`; notebook-mapping.md §2), with no id and no span. Prompts only
  with `config.notebook.show_prompts`: `In [N]:` (`In [ ]:` without a count); `Out [N]:` first in a `Result` with a count.
- Outputs only when `show_output`: `CellOutput::pick("html")`'s blocks, ordinary rules, inside
  `<div class="output KIND" data-mime="M">`; `KIND` = `output-stream NAME` (the stream name), `output-error`,
  `output-display` or `output-result`; `M` = the `mime` of the candidate whose `blocks` is the picked slice
  (`std::ptr::eq`). An empty pick writes nothing; no outputs → no `cell-outputs`; neither input nor outputs → nothing.

### 1.10 Table of contents (`Block::Toc{depth}`)
```html
<nav class="toc" role="doc-toc">
<p class="toc-title">Contents</p>
<ol>
<li><a href="#sec-intro"><span class="number">1</span> Introduction</a>
<ol>
<li><a href="#sec-x"><span class="number">1.1</span> Detail</a></li>
</ol>
</li>
<li><a href="#sec-method">Method</a></li>
</ol>
</nav>
```
Entries = `resolved.toc` with `level ≤ depth`; an entry is the child of the nearest earlier entry with a lower level,
else top-level. Inlines in anchor context (§1.1); no number span when `number` is `None`; an item with children writes
`<li><a…>…</a>\n<ol>\n…</ol>\n</li>` as shown. The entry whose `anchor` is `refs` (references.md §4.8) renders
§1.12's heading text (`reference-section-title` when a string, else its inlines) instead of its inlines. Title:
`meta.vars["toc-title"]` when a string, else `term(&lang, Term::Contents)`. No entries → nothing;
`pipeline::prepare` removes such a block first, with the warning `toc-empty`, so it never reaches the emitter
(design.md D68).

### 1.11 Footnotes
- `Inline::Footnote{number n}`: `<sup class="footnote-ref"><a id="fnref-n" href="#fn-n" role="doc-noteref">n</a></sup>`;
  the k-th later `FootnoteRef` to n (k = 2, 3, …) uses `id="fnref-n-k"`, k counting the references to n in references.md
  §4.3 document order (abstract first; a footnote's blocks at its first reference), not in emission order; a
  `Footnote` or `FootnoteRef` with `number: None` (never after resolve) writes nothing.
- `footnotes` fragment, items in number order, the backlinks (`↩︎` = U+21A9 U+FE0E) of every reference appended to the
  last `<p>` of the item, or of the quote (through nested quotes) the item ends in when that ends in a paragraph
  (since T115), or as a new `<p>` when the last block is neither, separated by one space:
```html
<section class="footnotes" role="doc-endnotes">
<hr>
<ol>
<li id="fn-1">
<p>Text. <a class="footnote-back" href="#fnref-1" role="doc-backlink">↩︎</a> <a class="footnote-back" href="#fnref-1-2" role="doc-backlink">↩︎<sup>2</sup></a></p>
</li>
</ol>
</section>
```
  The k-th backlink (k ≥ 2) shows `↩︎<sup>k</sup>`. Abstract footnotes come first (markdown-dialect.md §2.2).
  Since T115 (2026-11-28; design.md §0.4 "Footnotes and bibliography", exception 1) the endnotes' look is the
  design's (`note_rules`, design.md §5.3): `.footnotes` takes `Footnote Text`'s size on the body's line height,
  `.footnotes>hr` is `[design.footnotes] separator` (its `length` of the text width from the left, a `border-top` of
  its `width` in its `color`, `clearance` above and `gap` below), two notes are `gap` apart, and so are a note's
  paragraphs, lists and quotes, those of a quote in a note and a loose list's items (D33, C52; code, tables, callouts,
  equations and figures keep their own spaces). `Footnote Text`'s `align` is `.footnotes`' `text-align`, and its
  `indent.left` and `indent.right` are margins on `.footnotes>ol>li`; its first-line indent, the number's place in
  Word and the PDF (D32), is not HTML's, whose numbers keep the list's column. `.footnote-ref` takes `Footnote
  Reference`'s size; neither it nor a back-link grows a line (`line-height:0`), and both keep the text colour (C44).
  Since T115's follow-up (2026-11-29, D36) a mark rises by `[design.footnotes] raise` at the size of the text around
  it, as in the PDF and Word, as a `vertical-align` length in `rem` (`mark_raise_rules`): `.footnote-ref` takes the
  raise at `text.size` (`0.2727rem`, 3 pt, at layer 0), and the marks in a heading (`h1:where(:not(.title))` and
  `.references-title`, `h2`…`h6`, an unlisted heading's selectors), the title (`.title`), the subtitle
  (`p.subtitle`), a caption (`figcaption`, `.kind-table>figcaption`, `.kind-image>figcaption`,
  `.kind-other>figcaption`), a quote (`blockquote`), a table cell (`th`, `td`) or a note (`.footnotes`) take the
  raise at that style's size where it differs from the raise they would otherwise inherit: at layer 0 `h1` 5 pt
  (`0.4545rem`), `h2` 4 pt, `h3` and the subtitle 3.5 pt, the title 6.5 pt, a caption and a note 2.5 pt
  (`0.2273rem`). A rule is the built-in part's unless the raise or, for an em raise, `text.size` or one of the sizes
  it reads comes from a user layer; a length raises every mark alike and writes `.footnote-ref`'s rule alone. A mark
  in text of another style of its own size (a custom style's div, a callout's title) keeps the body's raise
  (design.md exception 1).
  A note that ends in a quote takes its back-links in the quote's last paragraph, so that the next note is the gap
  below its last line; a note that ends in a list, code, a table or a rule still gets them in a `<p>` of their own,
  whose line adds to the space below that note (exception 1).

### 1.12 Citations, bibliography, references
- `Inline::Cite`: `<span class="citation" data-cites="K1 K2">INL</span>` (item keys, one space). Since T115 (D34)
  each cited item in `INL` (a `csl-item` span of `src/cite/render.rs`, `item_key`) is its own link to its entry,
  `<a href="#ref-K1" role="doc-biblioref">…</a>`, with the affixes and delimiters outside it, as Pandoc's
  `link-citations` writes it: `(<a href="#ref-doe2020" role="doc-biblioref">Doe &amp; Smith, 2020</a>; <a
  href="#ref-lee2019" role="doc-biblioref">Lee et al., 2019</a>)`. An item is linked only when the bibliography
  lists its key, and never inside a link or around one (a note style's item that holds a DOI or URL link, an item
  that a link holds): HTML cannot nest links, so such an item is written unlinked, as in Word and the PDF
  (`cite::render::holds_link`). A collapsed range links only its visible items ("1–4" links 1 and 4). The entries
  link nowhere back. `resolved: None`
  (unresolved IR only; resolve replaces a failing cite by references.md §4.7's `Span.unresolved-reference`) →
  `<span class="citation unresolved" data-cites="K1 K2">[?K1; K2]</span>`, the text of that placeholder. Note-class
  footnotes are made by resolve (references.md owns footnote numbers); the emitter never makes footnotes.
- `Block::Bibliography` with `resolved.bibliography` `Some` (else nothing):
```html
<section id="refs" class="references csl-bib-body hanging-indent" role="doc-bibliography">
<h1 class="references-title">Bibliography</h1>
<div id="ref-knuth1984" class="csl-entry"><div class="csl-left-margin">[1]</div><div class="csl-right-inline">D. E. Knuth, <em>The TeXbook</em>. Addison-Wesley, 1984.</div></div>
</section>
```
  `hanging-indent` only when `hanging_indent`; the level-1 heading is always written (references.md §4.8 lists it in
  `resolved.toc` with anchor `refs`), its text `meta.vars["reference-section-title"]` when a string, else
  `term(&lang, Term::Bibliography)`; without `prefix` an entry is `<div id class="csl-entry">INL</div>`.
  Since T115 the entries' look is the design's `Bibliography` style (`bibliography_rules`, design.md §5.3): its
  size and space below on `.csl-entry`, and its `indent.hanging` as the label column (`.csl-left-margin` floats left
  with that `min-width`, `.csl-right-inline` starts there, a wider label pushes the text right of it) and as the
  hanging indent under `.hanging-indent` (C47). `.references` and `.csl-bib-body` are hooks with no theme rule.
- `Inline::Ref`: `<a class="ref" href="#ANCHOR">TEXT</a>` (`resolved.text` in anchor context; `ANCHOR` =
  `resolved.anchor`, the label verbatim); empty anchor → `<span class="ref">TEXT</span>`; unresolved →
  `<span class="ref unresolved">[?TARGET]</span>`. `RefForm` changes nothing; `Page` renders as Normal, which
  `check --target html` reports as `unsupported-construct` (§8).

### 1.13 Inlines
| IR | HTML |
|---|---|
| `Text` | escaped text |
| `Emph`, `Strong`, `Strikeout`, `Subscript`, `Superscript`, `Underline` | `<em>`, `<strong>`, `<del>`, `<sub>`, `<sup>`, `<u>`; since T118 the design sizes and shifts `sub` and `sup` (`[design.text] script_size`, `superscript_raise`, `subscript_lower`; design.md §5.2, D54) |
| `SmallCaps` | `<span class="smallcaps">` (`font-variant-caps: small-caps`, T118) |
| `Code{text, attrs}` | `<code id class …>text</code>` (never highlighted) |
| `Math` | §1.8 |
| `Link{inlines, url, title, attrs}` | `<a id class href="URL" title="T" …>INL</a>` (`title` only when `Some`); content in anchor context |
| `Image{alt, url, title, attrs}` | `<img id class src="URL" alt="ALT" title="T" style="…" …>`; `ALT` = `ir::plain_text(alt)`; `width`/`height` (consumed) → `style="width:V;height:V"` (bare numbers get `px`); both, for an `asset:` SVG whose URL has no fragment → `src="URL#svgView(preserveAspectRatio(none))"`, which stretches it to the box as a raster is (design.md §4.5); neither, for an `asset:` image with a natural size (design.md §4.5, T110; the turned size of an EXIF quarter turn, as Chrome draws it; the URL's query and fragment ignored) → `style="width:<px>px"`, which the theme's `max-width:100%` clamps; an `asset:` SVG sized by its content (design.md §4.5) whose URL has no fragment gets the view the PDF draws it in, `URL#svgView(viewBox(0,0,<W px>,<H px>))`, and `aspect-ratio:<W px>/<H px>` in its style, also with `width` or `height` set; with both, the view ends `;preserveAspectRatio(none)`, which stretches the drawing to the box, and the style has no `aspect-ratio`; a `style` pair appended after `;` |
| `Footnote`, `FootnoteRef` | §1.11 |
| `Ref`, `Cite` | §1.12 |
| `LineBreak` | `<br>` + `\n` |
| `SoftBreak` | one space |
| `Span{attrs, inlines}` | `<span id class …>INL</span>` |
| `Raw{format:"html"}` | verbatim; other formats nothing |

URLs (`asset:<id>`, remote, `#label`) are written as in the IR, escaped; `assets::emit` resolves placeholders (§6.1).

### 1.14 Position attributes and client hooks (producer T13, consumer T22)
- Only when `EmitOptions::positions` (serve, or `[markdown] sourcepos = true`), last in the attribute list of the
  outermost element of every block whose `span` is `Some` (inside containers and footnotes too):
  `data-sourcepos="START-END"` (the span's 1-based lines), `data-source="I"` (`0` = main file, `k+1` for
  `document.includes[k] == span.file`) and `data-cell="C"` when `span.cell` is `Some` (not repeated on `div.cell`).
  Never on raw HTML, inline elements, `li`/`tr`/`td`, abstract blocks, or blocks without a span.
- Client hooks (live-reload.md): the single `[data-writer-document]`; `#writer-theme` (§4.2); math `data-tex` (an
  already rendered element whose old and new `data-tex` are equal is not morphed); `math.js` marks rendered elements
  `data-rendered="1"` and exposes `window.__writerRenderMath(root)`.

### 1.15 API
```rust
// src/html/emit.rs (T13)
pub struct EmitOptions<'a> { pub config: &'a Config /* effective */, pub positions: bool /* §1.14 */,
    pub includes: &'a [PathBuf] /* = document.includes */, pub math: &'a mut dyn MathHook,
    pub assets: &'a mut AssetRegistry /* equation images (T1A) */, pub diagnostics: &'a mut Diagnostics }
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Emitted { pub title_block: String, pub body: String, pub footnotes: String, pub toc: String, pub main: String, pub math: MathUsage }
pub fn emit(document: &Document, opts: &mut EmitOptions<'_>) -> Emitted;
pub fn escape(text: &str) -> String;
/// Every class the emitter writes on its own (not the user's); §7 requires the default theme to style each. The
/// three lists' names are in src/html/emit.rs, which this box does not copy (D74, C153).
pub const MARKUP_CLASSES: &[&str] = &[/* 70 names: "title-block", "title", …, "output-result" */];
/// The classes the frontends, resolve and the notebook reader give the IR, which HTML writes as they are (§7).
pub const FRONTEND_CLASSES: &[&str] = &[/* "overline", …, "output-json" */];
/// The prefixes of the class families: syntax tokens, code languages, ANSI runs, KaTeX's markup and the furniture's.
pub const CLASS_PREFIXES: &[&str] = &[/* "hl-", …, "w-" */];
/// A class of either list or with one of the prefixes; exact and case-sensitive, as class selectors are.
pub fn is_markup_class(class: &str) -> bool;
```

> **Contract change (coordinator, 2026-10-26):** class-coverage tests distinguish
> emitter-owned classes from classes supplied by fixture `Attrs.classes` (for
> example `mark` and `columns`). The latter need not appear in `MARKUP_CLASSES`;
> the constant remains the exact 70-name vocabulary above.

> **Contract change (D74, 2026-12-06; design.md open point 31, C153, C154).** writer's HTML vocabulary is one set in
> src/html/emit.rs: `MARKUP_CLASSES`, `FRONTEND_CLASSES` and `CLASS_PREFIXES`, read through `is_markup_class`. The
> theme's guards (`tests/default_theme.rs`, `tests/theme_tokens.rs`, `tests/html_emit.rs`) and `writer check`'s
> `design-class-reserved` read it: a Markdown div whose class is in it, other than a class that names the div's own
> layer-0 style (`title`, `abstract`, C155; a user's style of a markup class's name is not one, C159), is styled as
> that markup in HTML alone, and `writer check` warns.

## 2. Escaping and determinism — T13, T15

### 2.1 Escaping
`escape` maps `&`→`&amp;`, `<`→`&lt;`, `>`→`&gt;`, `"`→`&quot;`, `'`→`&#39;` and nothing else (identical to syntect's
`Escape`, so highlighted and plain code agree); it is used for text, attribute values (always double-quoted) and code.
Non-ASCII stays UTF-8. Raw HTML is written verbatim, never parsed or repaired. Inlined `<style>`/`<script>` text has
`</style`/`</script` written `<\/style`/`<\/script`; JSON in scripts goes through `script_safe_json` (§10.3: every `<`
becomes a JSON unicode escape); a script that would leave the tokenizer in "script data double escaped" is inlined as a
`data:` URI `src` (all lifted, R8 §3.6).

### 2.2 Determinism
Same `Document`, config, theme and output mode → byte-identical HTML and theme CSS: no `HashMap` iteration, no
timestamps, no `now`, no generator/version meta in the default theme, ids only from labels, keys and numbers, floats as
§1.7. Site file names hash their bytes; serve-only values (`build.id`, `?v=`) never appear in build output.

## 3. Theme directory format — T15 (`src/theme/*`, lifted from presenter theme-format.md §1–§3)

### 3.1 Layout
```
mytheme/
├── theme.toml               manifest (required)
├── templates/
│   ├── document.html        the page (required in the root theme; children may omit)
│   └── partials/*.html      optional includes (the default theme has head.html, scripts.html)
├── styles/*.css             listed in [styles] entries
├── assets/                  fonts, images: asset("x"), CSS url(x)
└── scripts/*.js             listed in [scripts] entries
```

### 3.2 `theme.toml`
```toml
name = "mytheme"               # required; valid in @<name>/ paths (presenter's check_theme_name)
extends = "default"            # optional: a built-in name or a directory relative to this file
description = "…"
[styles]
entries = ["styles/theme.css"] # .css only; concatenated into the theme stylesheet (§5)
code_theme = "InspiredGitHub"  # a two-face theme name (exact as_name()), a .tmTheme path relative to this file, or "none";
                               # unset in the whole chain: the design's [design.code] theme, normalised (T113)
code_theme_dark = "OneHalfDark"# same; wrapped in @media screen and (prefers-color-scheme: dark)
[scripts]
entries = []                   # e.g. ["scripts/extra.js"], loaded at the end of <body>
[vars]                         # free-form; templates read theme.vars.*
accent = "#2a76dd"
```
`ThemeManifest { name, extends, description, styles: StylesSection { entries, code_theme, code_theme_dark }, scripts:
ScriptsSection { entries }, vars }` (`src/theme/manifest.rs`, every table `#[serde(default, deny_unknown_fields)]`).
Trimmed from presenter: `reveal_theme`, `highlight_style`, `[reveal]`, `[layouts]`, `REVEAL_THEMES`; using one is
`Error::Theme` naming the replacement (`highlight_style` → `code_theme`; the others "has no meaning in writer").

> **Contract change (coordinator, 2026-11-01):** `theme.toml` gains an optional `[design]` table
> (design.md §2.2); `ThemeManifest` gains `design: serde_json::Map<String, serde_json::Value>`, kept
> raw and merged along `extends` like `[vars]` (design.md §1.2). Paths in it resolve against the
> theme directory and must stay inside it (`theme-link-outside`). The built-in theme declares none.

### 3.3 Inheritance, resolution, chain (lifted)
- Child values override parent values key by key; `styles.entries`/`scripts.entries` concatenate **parent-first**; code
  themes are plain overrides (unset in the whole chain = `"none"`); `[vars]` deep-merge, child wins.
- `theme::resolve(spec, search_roots)`: a directory with `theme.toml` under a search root wins over a built-in name
  (`default`); not found → `Error::Theme` listing where it looked. T16's `pipeline::resolve_theme` (shared by build,
  serve and `check`) builds `search_roots` from where the effective `[html] theme` was set (config.md §1, §3): `--theme`
  → [CWD]; front matter, notebook metadata or `writer-doc.with` (`theme`, or `theme` in the `html` map) → [the
  document's directory]; `writer.toml` → [that file's
  directory]; default → [] (built-ins only). `extends` is child-relative; chain child → root, ≤ 8, no cycles or
  duplicates; root has `document.html`.
- A code theme value ending in `.tmTheme` (ASCII case-insensitive) is a path, `"none"` disables, any other value must
  equal a two-face `as_name()` exactly (names may hold spaces: `Solarized (dark)`). A path follows the rules of style
  entries (relative, inside its theme, existing) and is read with `ThemeSet::load_from_reader`; an unknown name or
  unreadable file is `Error::Theme` (`theme-code-theme` in `check`), with the closest two-face name as a hint. The
  terminal themes `ansi`, `base16` and `base16-256` are rejected like an unknown name (hint: "terminal-only theme; its
  colours are ANSI palette indices"; their CSS is near-black on black), so 29 of the 32 two-face themes are usable.
- **Symlink safety** (presenter A4, lifted): every lookup (templates, `assets/`, entries, code theme files, CSS `url()`
  targets, `/__writer/asset/`) opens a file only when its canonical path is inside the canonical theme directory; a link
  leaving it counts as missing, logs a warning, and `check` reports `theme-link-outside`. `check` reports what a build
  fails on as errors in the theme files: missing or escaping entries and code theme files, a stylesheet that does not
  compile, a broken template among `document.html` and what it names as string literals in
  `include`/`extends`/`import`/`from` (decided statically, presenter W8FIX); an unused broken template is a warning.
- Templates: minijinja 2.24, `set_loader` over the chain (child first); `@<theme>/<path>` reads that theme's
  `templates/<path>`; disk themes are re-read on every render; `UndefinedBehavior::Lenient`; auto-escape for `.html`;
  `set_debug(true)` in serve; errors → `Error::Template { template, line, message }` (`template_error`).

```rust
// src/theme/{mod,resolve,templates}.rs (T15); ThemeDir/ThemeFile/ThemeSource as presenter's
pub const REQUIRED_TEMPLATES: [&str; 1] = ["document.html"];   // MAX_CHAIN_LEN = 8, MANIFEST_FILE = "theme.toml"
pub fn resolve(spec: &str, search_roots: &[&Path]) -> Result<Theme>;   pub fn builtin_names() -> Vec<String>;
pub struct Theme { pub chain: Vec<ThemeDir> }   // child → root
impl Theme { pub fn name(&self) -> &str; pub fn vars(&self) -> serde_json::Map<String, serde_json::Value>;
    pub fn style_entries(&self) -> Result<Vec<ThemeFile>>; pub fn script_entries(&self) -> Result<Vec<ThemeFile>>;   // parent-first
    pub fn code_themes(&self, design: &Design) -> Result<(Option<CodeTheme>, Option<CodeTheme>)>;   // (light, dark); None = "none"; light falls back to design.code.theme (T113)
    pub fn read_template(&self, name: &str) -> Result<Option<(String, String)>>; pub fn read_asset(&self, rel: &str) -> Result<Option<Vec<u8>>>;
    pub fn watch_dirs(&self) -> Vec<PathBuf>; pub fn problems(&self) -> Vec<Diagnostic>;
    pub fn environment(&self, debug: bool) -> Result<minijinja::Environment<'static>>; }
pub struct CodeTheme { pub label: String /* name or @theme/path */, pub theme: syntect::highlighting::Theme }
pub fn recording_reads<R>(f: impl FnOnce() -> R) -> (R, BTreeSet<PathBuf>);   // theme files read (watch set)
```

## 4. Template context and helpers — T15 (`src/html/{mod,context,document,paths}.rs`)

### 4.1 Context (what `document.html` receives; `writer dump --context` prints it)
```jsonc
{
  "document": { /* the resolved IR, ir.md */ },  "meta": { /* = document.meta */ },
  "features": { "math": true, "code": true, "notebook": false, "citations": true, "footnotes": true },
  "config": { /* the effective Config, config.md */ },
  "html": { "main": "<main data-writer-document>…", "title_block": "…", "body": "…", "footnotes": "…", "toc": "…" },
  "math": { "katex": true, "mathml": false, "typst_mathml": false, "image": false },   // Emitted.math
  "title": "GPU allocation", "lang": "en",   // meta.title, else the source stem; meta.lang, else config.document.lang, else "en"
  "dir": "rtl",                              // T118 (C82): only when lang is right to left (LangTag::is_rtl); absent otherwise
  "theme": { "name": "mytheme", "chain": ["mytheme", "default"], "code_theme": "InspiredGitHub",
             "code_theme_dark": "OneHalfDark", "vars": { "accent": "#2a76dd" }, "scripts": ["@default/scripts/x.js"] },
  "build": { "mode": "build", "standalone": true, "live_reload": false, "id": 0, "version": "0.1.0" }
}
```
`html.*` keep their `asset:` placeholders (resolved after rendering; `dump --context` shows them). `theme.scripts` are
`@<theme>/<path>` helper paths, chain parent-first. Templates insert `html.*` with `|safe`. Filters: minijinja
built-ins, `attrs` (a map → ` k="v"` pairs, escaped, `none` skipped), `json` (`tojson`); no `markdown` filter or `now`.

> **Contract change (coordinator, 2026-10-26):** `build` retains the lifted
> `BuildInfo` serialization order: `id` precedes `version`. The context example
> now matches that struct order.

> **Contract change (coordinator, 2026-11-01):** `theme` gains `"design": <design.md §3.3 JSON> | null`
> after `scripts` (`null` when no design is declared); `dump --context` shows it (T81).

### 4.2 Helpers (all return HTML marked safe)
| helper | standalone | site | serve |
|---|---|---|---|
| `style(path)` | `<style>…</style>`, `url()`s as `data:` | `<link rel="stylesheet" href="assets/<name>-<hash>.css">` + file | `<link rel="stylesheet" href="/__writer/asset/<path>">` |
| `script(path)` | `<script>…</script>` | `<script src="assets/<name>-<hash>.js"></script>` + file | `<script src="/__writer/asset/<path>"></script>` |
| `asset(path)` | `data:` URI | `assets/<name>-<hash>.<ext>` + file | `/__writer/asset/<path>`, `?v=<content_version>` for theme-chain files |
| `theme_style()` | `<style id="writer-theme">…</style>` | `<link id="writer-theme" rel="stylesheet" href="assets/theme-<hash>.css">` | `<link id="writer-theme" rel="stylesheet" href="/__writer/theme.css?v=<build id>">` |
| `math_init()` | §4.3 | §4.3 | §4.3 |
| `live_reload()` | `""` | `""` | exactly `<script src="/__writer/live-reload.js"></script>` (live-reload.md §1.2; that script bundles morphdom, §1.3) |

Helper paths (one resolver, `html::paths::resolve_helper_path`, also behind the `/__writer/asset/{*path}` route) are
normalized (`/`, `\`, `.`, `..`; climbing out finds nothing), then resolved by first segment: `vendor/…` → the embedded
vendor tree; `writer/…` → `assets/writer/`, and `writer/fonts/<face>.woff` → the WOFF files of `html::webfonts`
(Libertinus Serif's four faces, and its Semibold and Semibold Italic since T117; DejaVu Sans Mono's Regular and Bold
since T113, R13 D27);
`@<theme>/<path>` → that theme's root directory; else the chain's `assets/`, child first. Nothing found →
`Error::Template` naming the path and where it looked.

> **Contract change (T108, 2026-11-23; R13 D7).** `html::webfonts` serves the four faces of Libertinus Serif, the
> built-in body and heading family, at `writer/fonts/LibertinusSerif-{Regular,Italic,Bold,BoldItalic}.woff`: WOFF 1.0
> files made from the fonts every build embeds on first use (one zlib stream per table) and kept for the process.
> With `[html] fonts = "embed"` (the default; config.md) `design::tokens_css` writes an `@font-face` for each face of
> a design font without `files` that writer serves: an `asset:` placeholder (standalone `data:`, site
> `assets/<name>-<hash>.woff`) or, in serve mode, `/__writer/asset/writer/fonts/<face>.woff`. `"system"` writes the
> family names only. A served family's fallback is `serif`.

> **Contract change (T113, 2026-11-27; R13 D27).** `html::webfonts` also serves DejaVu Sans Mono, the built-in mono
> family, at `writer/fonts/DejaVuSansMono.woff` (400) and `DejaVuSansMono-Bold.woff` (700), upright only, made the same
> way from typst-assets' TTFs (204,800 and 202,100 B). Its faces are written only to a page with code
> (`features.code`: a code block, inline code or a notebook cell; `tokens_css`'s `code` argument), and its fallback
> is `ui-monospace,monospace` (`webfonts::Family`). Inline code sets `features.code` since T113's HTML stage
> (`markdown::collect_features`), so a page with inline code alone also gets the code theme's CSS (§5).

> **Contract change (T117, 2026-12-02; design.md §0.4, C79).** `html::webfonts` also serves Libertinus Serif's
> Semibold and Semibold Italic at weight 600, `writer/fonts/LibertinusSerif-{Semibold,SemiboldItalic}.woff` (226,640
> and 266,536 B), made the same way. They are written only when weight 600 applies to text set in Libertinus Serif
> (`webfonts::Face::semibold`, `html::design`'s `semibold`): a style at 600 whose `font`, or whose role's font, is
> that family, a style with no `font` counting for the body's and the heading's family; `[design.title_block]
> name_weight`, `[design.caption] label_weight` or `[design.table] header_weight` at 600 with their style's family
> (`Author`, the caption styles, `Compact`), else the body's; or a header or footer line at 600 in its slot's family.
> The family is compared without regard to case. A browser sets 600 in a semibold face where the family has one, as
> Typst does, and in the bold face otherwise.

> **Contract change (coordinator, 2026-11-01):** new helper `design_furniture(slot, variant)` (`slot`
> `"header"` | `"footer"`, `variant` `"first"` | `"rest"`) returning the screen furniture of
> design.md §9.3 or `""` (T86). `render`/`EmitOptions` receive `&Design` (design.md §5.5).

> **Contract change (T116, 2026-11-29; R13 D39, D40).** `design_furniture` returns `""` for a slot to which no
> layer above layer 0 gives content (`FurnitureSlot::on_screen`), the built-in page number among them, also when a
> user's empty `first` or `rest` only trims it: a continuous screen page has no use for it, and print draws it as
> margin boxes in either print mode (design.md §9.3). A slot a layer above layer 0 gives content renders as before,
> its document keys (`{title}`, `{author}`, …) already filled (design.md §9.2), and its outer `div` takes the
> `Header` or `Footer` style's `font-family` and `line-height` when the style sets them (D39), in fixed print's
> copy too.

### 4.3 `math_init()`
`""` unless `Emitted.math` has `katex`, `mathml` or `typst_mathml`; else these parts joined by `\n`: (1) with `katex`:
`style("vendor/katex/katex.min.css")`, `<script>window.__writerKatexOptions = JSON;</script>`
(`config.math.katex_options` through `script_safe_json`, `{}` when empty), `script("vendor/katex/katex.min.js")`,
`script("writer/math.js")`; (2) with `mathml` or `typst_mathml`: `<style id="writer-math">\n` + (`[math] mathml_font
= "embed"`: the math font's `@font-face` rules, below) + `math { font-family: <F>, "STIX Two Math", "Cambria Math",
"Libertinus Math", math; }` + (with `typst_mathml`: `\n` +
`crate::typst::html::EQUATION_CSS`, T03's const of typst-dialect.md §9) + `\n</style>`. Vendor paths are
vendored-assets.md §2's; `math.js` is T1A's lift of presenter's (globals `__writerRenderMath`, `__writerKatexOptions`).

> **Contract change (T113, 2026-11-27; R13 D28).** `<F>` is the design's `fonts.math` family as a CSS string ("New
> Computer Modern Math", layer 0's, when unset), where it was "Latin Modern Math", followed by the names an
> installed copy of it answers to (`design::installed_families`: "NewComputerModernMath", "NewComputerModern Math"
> for layer 0's, whose name is Typst's alias; design.md exception 25). Under `mathml_font = "embed"` a
> `fonts.math` with files gets one `@font-face` per face of its files (`design::font_file_faces`, as §5's design fonts,
> `resolve_css`d for the inline style); New Computer Modern Math without files gets `@font-face { font-family: "New
> Computer Modern Math"; src: url("<asset("vendor/new-computer-modern-math/NewCMMath-Book.woff2")>")
> format("woff2"); }\n`; another family without files none.
The image form needs nothing here.

### 4.4 `document.html` and rendering
T15 writes the default `templates/document.html` (T19 may restyle it, keeping these rules): `<html lang="{{ lang }}">`;
`<head>`: `partials/head.html` (charset, viewport, `<title>{{ title }}</title>`, description/author/keywords metas),
`{{ math_init() }}`, `{{ theme_style() }}` as the **last** stylesheet; `<body>`: `{{ html.main|safe }}` once, then
`partials/scripts.html` (`script()` per `theme.scripts`, then `{{ live_reload() }}`); blocks `head`, `styles`,
`body_start`, `main`, `scripts`, `body_end`. After rendering, T15 checks `html_count_attr(&html,
"data-writer-document") == 1` (§6.1; else `Error::Template` for `document.html`) and, in serve mode, that
`live_reload()` was called (else warning `theme-template`), then resolves placeholders with one `Emitter` pass.
```rust
// src/html/mod.rs (T15; lifted render/mod.rs): the types below, BuildMode { Build, Serve } (serde lowercase) and
// BuildInfo { mode, standalone, live_reload, id: u64, version: &'static str } with build(standalone)/serve(id) as presenter's,
// plus presenter's re-exports and `pub use document::{render, serve_stylesheet, SERVE_HELPER_PREFIX, SERVE_THEME_CSS};`.
// src/html/document.rs (T15; lifted render/html.rs) defines render, serve_stylesheet and the two consts.
pub struct RenderInput<'a> { pub document: &'a Document, pub assets: &'a mut AssetRegistry, pub theme: &'a Theme,
    pub config: &'a Config /* effective */, pub output: OutputMode, pub build: BuildInfo, pub math: &'a mut dyn MathHook }
pub struct RenderedDocument { pub html: String, pub theme_css: String, pub files: Vec<EmittedFile>,
    pub diagnostics: Diagnostics, pub theme_files: BTreeSet<PathBuf> }
pub fn render(input: RenderInput<'_>) -> Result<RenderedDocument>;   // emit → context → compile CSS → document.html → resolve
pub fn context_json(input: &mut RenderInput<'_>) -> Result<serde_json::Value>;   // dump --context (html/context.rs)
pub const SERVE_HELPER_PREFIX: &str = "/__writer/asset/";   pub const SERVE_THEME_CSS: &str = "/__writer/theme.css";
pub fn serve_stylesheet(theme: &Theme, key: &str, css: &str) -> Result<String>;   // a style() file in serve mode
```
`positions` = `build.mode == Serve || config.markdown.sourcepos`.

## 5. Styles — T15 (`src/html/styles.rs`, lifted `render/styles.rs` without the reveal fallback)
- **Compiled theme stylesheet** = the entries' absolute `@import`s (hoisted, below); per entry of the chain,
  parent-first, `/* @<theme>/<path> */\n` + its text (UTF-8, one BOM removed, `url()`s rewritten), ensuring a final `\n`; then, only
  with `features.code`, for a light code theme `/* code theme: <label> */\n` + `code_theme_css(light)` + `\n`, and for a
  dark one `/* code theme (dark): <label> */\n@media screen and (prefers-color-scheme: dark) {\n` +
  `code_theme_css(dark)` + `}\n`. When both are set the light CSS is wrapped too, in `@media print, not all and
  (prefers-color-scheme: dark) {\n` … `}\n`: 115 of InspiredGitHub's 131 selectors have no rule in OneHalfDark's CSS,
  and its two-class rules (`.hl-storage.hl-type`) outrank the dark one-class rules, so unwrapped light rules leak into
  dark mode; and print takes the light theme on a dark screen too (T113, C16).

> **Contract change (T113, 2026-11-27; R13 D16, C16, C17).** The light code theme is the first `code_theme` of the
> chain, else the design's `[design.code] theme` (`Theme::code_themes(design)`): layer 0's `"InspiredGitHub"` is
> `assets/typst/writer-doc/writer.tmTheme`, the file the PDF reads, and a design's theme is normalised in memory
> (`crate::syntax::normalise`: no root foreground or background, and no scope background equal to the root's), so its
> root `.hl-code` rule sets no colour and code is `colors.text` on `colors.code_bg`; `"none"` writes no light theme.
> A scope rule whose foreground is the root's is kept and written as `color: var(--w-text)`, and a rule with an
> explicitly empty font style as `font-weight: normal; font-style: normal`
> (`html::highlight::code_theme_css_own`): Typst and Word resolve a token's full style and leave it in the text
> colour where that style's foreground is the theme's, so a specific rule of the theme's colour (Python's `def`
> name) wins over a general coloured one in all three (`inherit` would take an enclosing span's colour). A
> chain's `code_theme` is used as written. The default theme sets no `code_theme` (§7); `code_theme_dark` stays. The
> language aliases of `resolve_syntax` (`console`/`shell` → `bash`, `jsx` → `js`, `fortran` → `f90`, `ipynb` →
> `json`) and its plain names are `crate::syntax::alias` and `is_plain`, shared with Word and the Typst emitter.
- `theme/styles.rs` (grass, 1,711 LOC) is not lifted. In the lifted `compile`, `compile_entry` becomes `decode_text` of
  a `.css` entry (other extensions, `.scss`/`.sass` included: `Error::Theme`, `theme-style-entry`, "SCSS themes arrive
  with T79"), and `inline_imports` becomes a scan of the entry's top-level `@import`s with presenter's
  `CSS_IMPORT`/`ImportRule` (lifted from that file; comments, strings and blocks skipped): an absolute URL
  (`remote_imports`' pattern) is removed and hoisted as `/* hoisted from <key> */\n<rule>` (presenter's format; in
  standalone output also the warning `remote-import`); any other is
  `Error::Style { file: <key>, message: "… list the file in [styles] entries" }`.
- **`url()` rewriting** (lifted): a relative `url()` in an entry resolves next to the entry, then `assets/<rel>` in the
  chain (child first), then a `vendor/…`/`writer/…` helper path; each must resolve (`Error::Style`) and becomes an
  `asset:<id>` placeholder (standalone, site) or `/__writer/asset/<helper path>?v=<content_version>` (serve; no `?v=`
  for vendor/writer files). `style()` of a vendor stylesheet is lenient (KaTeX's `.woff`/`.ttf` fallbacks stay).
- `id="writer-theme"` (§4.2), last stylesheet in `<head>`. Print rules, the `--w-*` properties and their dark values
  live in the entries (§7 for the default theme); dark mode is `prefers-color-scheme` only, like the dark code theme.
```rust
pub fn compile_theme_css(theme: &Theme, features: &Features, registry: &mut AssetRegistry) -> Result<String>;   // + serve variant (Targets::ServeUrls, lifted)
```

> **Contract change (coordinator, 2026-10-26):** each stylesheet entry retains
> its existing trailing newline, adding one only when missing, as in the lifted
> compiler. The new document model and helper implementation otherwise use the
> same stylesheet assembly.

> **Contract change (coordinator, 2026-11-01):** the compiled theme stylesheet becomes hoisted
> `@import`s + `design::tokens_css` + the entries + `design::layout_css` + the code-theme blocks
> (design.md §5.1–5.3). Both generated blocks are empty without a declared design, so today's
> output is unchanged; the token block comes first so an entry's own `:root` still wins, the layout
> block (`@page`, named styles, furniture, paragraph spacing) comes after the entries so a declared
> margin beats the default theme's `print.css`. Design font files are registered as assets and their
> `url()`s go through the same `Targets` as entry URLs. Since 2026-11-04 the untouched default
> `styles/print.css` is followed by `design::print_colors_css`, which repeats the declared colours
> for print (design.md §5.2). `compile_theme_css` gains a `&Design`
> parameter (T81). The generated blocks do not count toward §6.3's budget.

## 6. Emission modes and size budget — T14 (`src/assets/{mod,emit}.rs`), T15, T16

### 6.1 Asset URLs (lifted `assets/emit.rs`; prefix renamed)
```rust
// R6 §A.4 / R8 §11 signatures unchanged: Emitter::{new, with_files, resolve_html, resolve_css, resolve_css_in_assets_dir, url_for},
// EmittedFile { path, bytes }, data_uri (base64 STANDARD, padded), hashed_file_name, register_css_urls. Changed/added:
pub const SERVE_ASSET_PREFIX: &str = "/__writer/doc-asset/";
pub enum OutputMode { Standalone, Site { assets_dir: PathBuf, url_prefix: String }, Serve }
pub fn content_version(bytes: &[u8]) -> u64;   // blake3 first 8 bytes, LE (moved here from presenter's render/paths.rs)
```
| mode | `url_for(id)` | used by |
|---|---|---|
| `Standalone` | `data:<mime>;base64,…` | `build` (default, `[html] standalone = true`) → `<stem>.html` |
| `Site` | `url_prefix` + `hashed_file_name(hint, &content_hash(&bytes))` (the bytes, as presenter's `url_from` and ir.md §3; e.g. `assets/plot-5e0c7b1f9a2d.png`), file emitted | `--site` → `<stem>/index.html` + `<stem>/assets/` |
| `Serve` | `/__writer/doc-asset/<id>?v=<content_version of the asset's bytes>` | `serve` (the route serves `registry.read(id)`, ignoring the query) |

Placeholders are rewritten only in attribute values and `<style>`/`<script>` text; text and the text attributes
(presenter's `is_text_attribute`: `alt`, `title`, `placeholder`, `label`, `value`, `abbr`, `aria-*`) never; an
unresolvable placeholder is a build error (ir.md §3). The HTML scanner (`html_start_tags`, `html_attr_values`,
`HtmlScan`) moves from presenter's `markdown/render.rs` into `src/assets/mod.rs` as `pub(crate)` (T12 uses it for raw
HTML), plus T14's `pub(crate) fn html_count_attr(html: &str, attr: &str) -> usize`: the start tags outside comments and
raw-text elements that have `attr`, bare or valued (built on `HtmlScan::start_tags` like presenter's `has_math_markup`;
`html_attr_values` drops bare attributes).

> **Contract change (coordinator, 2026-10-26):** T14 caches file content versions by absolute
> path, length and modification time, hashing on a cache miss. Equal length and mtime reuse
> the version even if bytes changed; this is the accepted cache caveat. A deleted file raises
> `MissingAsset` in serve mode too. Standalone and serve drop an author's placeholder query
> while preserving its fragment; site keeps both. Serve writes the single `?v=` itself, so
> T23 must not lift presenter's later `version_file_assets` pass.

### 6.2 What each mode contains
- **Standalone:** one file, no request at load time except remote URLs the author wrote and absolute `@import`s
  (warning); KaTeX (JS, CSS, 20 woff2 as `data:`) only when `Emitted.math.katex`, the math font (New Computer Modern
  Math, +≈ 1.01 MB, T113) only when `Emitted.math.mathml || Emitted.math.typst_mathml` and `mathml_font = "embed"`,
  DejaVu Sans Mono's two WOFF faces (+≈ 543 KB) when the page has code (`features.code`), the design's mono family is
  it and `[html] fonts = "embed"` (T113, R13 D27), Libertinus Serif's four WOFF
  faces (+≈ 1.25 MB) when the design's body or heading family is one writer serves and `[html] fonts = "embed"`
  (T108), and its two semibold faces (+≈ 0.66 MB) when the design also names weight 600 (T117); no `asset:` and no
  `/__writer/`
  substring remains (tested). **Site:** the same page with
  files under `assets/` (theme CSS `assets/theme-<hash>.css`). **Serve:** dev-server URLs (§4.2, §6.1), positions on,
  `live_reload()` scripts; the server keeps `RenderedDocument.theme_css` for `/__writer/theme.css` and, for
  `/__writer/doc-asset/{id}`, the registry `render` was given (`RenderInput.assets`), which also holds what the math
  hook registered (equation images): live-reload.md's `WebPage` gains `assets: AssetRegistry` (a clone of
  `prepared.assets` filled by `render`), which `WebBuild.assets` takes instead of `prepared.assets.clone()`.

### 6.3 Size budget (standalone; checked by T16 and T19)
| part | size |
|---|---|
| default theme entries (T19 limit) | ≤ 24 KiB |
| code themes, only with `features.code` | InspiredGitHub 15,772 B + OneHalfDark 3,334 B (measured; other two-face themes 1.2–22.9 KB, ≈ 16 KB is the planning figure) |
| document without math | ≈ 45–60 KB; T16 asserts `minimal.md` ≤ 60 KB (58.5 KB since D73's edge rules past empty divs and first block's chain, C145, C146 and C160) |
| KaTeX inlined (only `math.katex`) | +644,746 B (js 273,081 + css 24,793 + 20 woff2 as data URIs 346,872; vendored-assets.md §6); T16 asserts `math.md` ≤ 708,000 B (KaTeX + theme entries ≤ 24 KiB + head, scripts, the design's CSS and markup ≤ 42 KB; the fixture has no code, so no code CSS; 700,000 B until D73, whose edge rules, C145, C146 and C160, took it to 705,477 B) |
| MathML (math-core or typst) with `mathml_font = "embed"` | +1,014,127 B (New Computer Modern Math, 760,576 B × 4/3, T113; Latin Modern Math's was +≈ 518 KB); `system`: +≈ 2 KB |
| DejaVu Sans Mono with `features.code` and `[html] fonts = "embed"` (T113, R13 D27) | +≈ 543 KB (two WOFF faces, 406,900 B, as data URIs); `"system"`: 0 |
| Libertinus Serif with `[html] fonts = "embed"` (T108) | +1,254,968 B (four WOFF faces, 941,224 B, as data URIs); T16 counts them apart and asserts ≤ 1,300,000 B; `"system"`: 0 |
| Libertinus Serif's semibold faces, with a design weight of 600 (T117) | +657,572 B (two WOFF faces, 493,176 B, as data URIs); `"system"`: 0 |
| images | bytes × 4/3 |

## 7. Default theme obligations — T19 (`assets/themes/default/`; T15 writes the first `theme.toml` and templates)
- `theme.toml`: `name = "default"`; `[styles] entries = […]` (T19's CSS files; T15 starts with `[]`),
  `code_theme_dark = "OneHalfDark"` (no `code_theme` since T113: the design's `[design.code] theme` gives the light
  theme, §5); `[scripts] entries = []` (§3.2).
- **Classes:** every class of `html::emit::MARKUP_CLASSES` and `html::emit::FRONTEND_CLASSES` (D74, C153; the
  frontend and notebook classes below), the directive classes `columns`, `column`
  (markdown-dialect.md §5.5; `center`, `small` and `large` are the design's since T117, below), the typst-frontend
  classes of typst-dialect.md §2.4 (`span.overline { text-decoration: overline }`, `span.highlight { background:
  var(--w-code-highlight) }`, distinct from `.line.highlight`; `div.left`/`div.center`/`div.right` are the design's
  since T117), resolve's
  `unresolved-reference` (references.md §4.7), the notebook classes `output-text`, `output-stream-stdout`,
  `output-stream-stderr`, `output-json` and `subcaption` (the `Subcaption` style's since D70; notebook-mapping.md §4, §9), and the ANSI classes of notebook-mapping.md §5 (`ansi-<name>-fg|bg`,
  `ansi-<name>-intense-fg|bg` for its eight names, `ansi-bold|dim|italic|underline|strike|hidden`,
  `ansi-default-inverse-fg|bg`; colours from its `PALETTE`) appear as `.<class>` in a selector. Behaviour: a readable
  measure on `[data-writer-document]`; images `max-width: 100%`; booktabs-like tables (rules at `thead`/`tbody` edges,
  no vertical lines; since T114 the design's, see the T114 box below); `pre.hl-code` scrolls horizontally; `pre.numbered { counter-reset: line }` and
  `pre.numbered .line::before` numbering with `counter-increment: line`; `.line.highlight` background; `.equation`
  centres `.math.display` (horizontal scroll when too wide) with `.equation-number` at the right; callouts with an edge
  colour per kind (`--w-callout-<kind>`, other kinds `--w-callout-other`); task items (`.task-list >
  .task-list-item`; a task list's plain items keep their bullets or numbers) and TOC lists without markers,
  a task item's checkbox `position: absolute` in a `position: relative` item (the design puts it in the marker's
  place, design.md §5.3 item 1a; since T112 the lists', definition lists', quotes' and rules' spacing, indents,
  bullets, borders and colours are the design's, not the theme's);
  `.hanging-indent .csl-entry` hanging, `.csl-left-margin`/`.csl-right-inline` side by side; `.unresolved` visibly
  marked; prompts in a left gutter, `.stderr`/`.output-error` tinted; `.page-break` hidden on screen only, by
  `@media screen { .page-break { display: none; } }` (never an unconditional `display: none`: a box-less element
  breaks no page in print); `.columns` a grid.
- **Tokens** on `:root`, one per line in `README.md`, contract-tested both ways by `tests/theme_tokens.rs`:
  `--w-font-body`, `--w-font-heading`, `--w-font-mono`, `--w-font-size`, `--w-line-height`, `--w-measure`, `--w-text`,
  `--w-bg`, `--w-muted`, `--w-accent`, `--w-link`, `--w-border`, `--w-code-bg`, `--w-code-highlight`,
  `--w-callout-{note,tip,important,warning,caution,other}`, `--w-error`, `--w-error-bg` (T19 may add more); every
  colour token is redefined in `@media (prefers-color-scheme: dark) { :root { … } }`.
- **Self-contained:** no `@font-face`, no `@import`, no remote `url()` in the entries; the fonts are the design's
  (`design::tokens_css`, before the entries), whose web fonts writer serves itself (§4, T108).
- **Print** (R6 §A.3, with `h1 { break-before: page }` dropped, page breaks added and the measure reset on the
  morph root, where this theme puts it):
```css
@page { size: A4; margin: 20mm 18mm; @bottom-center { content: counter(page); font: 9pt system-ui; } }
@page :first { @bottom-center { content: none; } }
@media print {
  html { font-size: 11pt; } body, [data-writer-document] { max-width: none; } body { background: #fff; color: #000; }
  h1, h2, h3 { break-after: avoid; } .page-break { display: block; break-after: page; }
  figure, table, pre, .callout, .equation, .cell, li { break-inside: avoid; }
  p { orphans: 3; widows: 3; } a[href^="http"]::after { content: " (" attr(href) ")"; font-size: 85%; }
  nav.toc, .no-print { display: none; } pre { white-space: pre-wrap; }
  * { print-color-adjust: exact; -webkit-print-color-adjust: exact; }
}
```
- `README.md`: layout of the theme, every token, the class list of §1 with one line each, how to extend
  (`extends = "default"`, `{% extends "@default/document.html" %}`), `eject theme`.

> **Contract change (coordinator, 2026-11-01):** the default theme's `document.html` calls
> `design_furniture("header", "first")` before and `design_furniture("footer", "first")` after
> `html.main` (design.md §9.3); with no design both render `""` and the default output is
> unchanged (T86; the §6.3 budget check still passes). `theme.toml` of the default theme does not
> declare `[design]`: its tokens stay in `styles/theme.css` (design.md §4.2).

> **Contract change (T108, 2026-11-23; R13 D5, D8, D16).** Every page carries the built-in design, whose tokens and
> rules come before the entries (design.md §5.2–§5.3), so the default theme no longer declares what the design
> does: `theme.css` drops the light values of `--w-font-body` … `--w-link` and the `body` font, size, colour and
> background, and the `p` margin; `print.css` drops `@page { size; margin }` (the design's `@page`, 25 mm), the
> 11 pt root (the design's `@media print { html { font-size } }`), `body { background: #fff; color: #000 }` and its
> light copies of the design's colours (the design's print colours follow it). The dark values and the tokens the
> design has no key for yet stay in the entries. In the print block above, read `@page { @bottom-center { … } }`
> and no `html` or `body` colour rule.

> **Contract change (T116, 2026-11-29; R13 D6, D37–D42, C59, C60; design.md §0.4).** `print.css` drops its page
> number, the `@page { @bottom-center { content: counter(page); … } }` and `@page :first { @bottom-center { content:
> none } }` of the block above: layer 0's footer slot prints it, centred, 8.5 pt in the design's muted colour
> (`colors.muted`, written as its value like every furniture colour, so a theme that sets `--w-muted` does not
> recolour it), on every page with page 1 included, as in the PDF and Word, and the screen shows none (D40). Its
> margin boxes come in the design's rules before the entries (design.md §5.3 item 4), so a child theme that copied
> the two old rules keeps its own number, unnumbered first page included (D16). The design's margin boxes take the
> `Header`/`Footer` style's font and line height and put the baseline where the PDF's is (C59: the near margin is
> the offset, half the margin when unset, less or plus Chrome's half-leading shift; design.md §9.3). With
> `colors.background` set, the design adds `@page { background-color: var(--w-bg) }` and `print-color-adjust: exact`
> on `html` in print (C60), so the colour fills the printed sheet, margins included; the screen keeps `body`'s
> background (D42). The theme's own `* { print-color-adjust: exact }` stays.

> **Contract change (T117, 2026-12-02; R13 D44, D45, D49, D50; design.md §0.4, §8.2, §8.3).** The div classes
> `center`, `left`, `right`, `small` and `large` are layer 0's design styles (`[data-style="center"]{text-align:center}`,
> `[data-style="small"]{font-size:0.8636rem}` and `[data-style="large"]{font-size:1.2727rem}` at 11 pt: 0.85em and
> 1.25em of `text.size`, written in rem so that a `small` div inside a `large` one is 9.5 pt too, as in the PDF and
> Word; in the built-in part), so `theme.css` drops `div.left`, `div.center`, `div.right`, `.small` and `.large`: the
> five apply to Markdown divs only, one style per div (the first class that names one), and raw HTML with these
> classes, a `<div class="center">` or a `<span class="small">`, is plain, as in the PDF and Word (D50).
> `span.overline` stays (T118 kept it, D56). A style's `keep_with_next` writes `break-inside:avoid` beside `break-after:avoid`
> (D44). In the print block above, read
> ```css
> .page-break { display: block; break-after: page; }
> figure.kind-image, figure.kind-other, .equation { break-inside: avoid; }
> .callout-title, .cell-prompt, figcaption:first-child, thead { break-after: avoid; }
> ```
> in place of `h1, h2, h3 { break-after: avoid; } .page-break { … }` and `figure, table, pre, .callout, .equation,
> .cell, li { break-inside: avoid; }` (D45): code, callouts, list items, cells, tables and table and listing figures
> break across pages, as in the PDF and Word, a caption above a table or listing stays with its body, a callout's
> title and a cell's prompt with what follows and a table's head with its first row; table rows may split (D47);
> headings keep with the next by layer 0's `keep_with_next`. `p { orphans: 3; widows: 3; }` stayed for T118, which
> removed it. In an
> endnote a div's blocks are the note's (C75): the note gap apart and from the blocks around the div, a design div's
> own larger space holding (`note_rules`).

> **Contract change (T111, 2026-11-26; R13 §3.4 M8, §4.2, D11, D20, D21, D23).** The design's palette is the whole light palette:
> `--w-border`, `--w-code-bg`, `--w-code-highlight`, `--w-error` and `--w-callout-*` are its tokens (design.md
> §5.2), so `theme.css` keeps no light colour literal (`--w-error-bg` is `color-mix(in srgb, var(--w-error) 7%,
> var(--w-bg))`, the dark scheme keeps its own values; since D72, C134, the light and print value is `initial`, so the
> error rule's own mix of the same tint, `CONSTANTS.error_tint`, applies) and `print.css` keeps no palette. Links, references and
> unresolved marks are the design's built-in rules (design.md §5.3 item 2a): `a` in `--w-link` with a solid,
> continuous underline whose thickness and offset are the body font's post metrics in em (`from-font` for a font
> without them), `.unresolved, .unresolved-reference` in `--w-error` with the same underline, `.toc a` in
> `--w-text` without one, `.toc .unresolved, .toc .unresolved-reference` and `.footnote-ref a, .footnote-back`
> inheriting their colour without one (since T115 also the citation links, `a[role="doc-biblioref"]`, D34, which
> a note style places outside `.citation` too), and `.author-email` without one, in the title block's colour. The colours
> and the exceptions are always the built-in part's; only the line moves after the theme when a layer above layer 0
> sets `links.underline`. `theme.css` drops its `a` offset and thickness and its wavy `.unresolved` rule and keeps
> `a:hover` and `a:focus-visible` (`--w-accent`), and keeps `a` in `--w-link` and `.toc a` in `--w-text` as
> colour-only fallbacks for links a layout places outside `[data-writer-document]` (e.g. a sidebar `html.toc`);
> the underline and the other link rules are the design's and apply only inside the document. In the print block above, read no `a[href^="http"]::after` rule: printed URLs
> are the design's `links.print_url` (layer 0 false), an `@media print` rule written only when it is true.

> **Contract change (T113, 2026-11-27; R13 §3.4 M7, D27–D29; C12, C13, C16, C17, C22–C25, C27).** Code, inline
> code, equations, callouts and notebook cells are the design's, through the vocabulary (design.md §5.3), as the
> paragraph is. `Source Code` → `pre`, `Verbatim Char` → `:not(pre)>code`, `Cell Prompt` → `.cell-prompt`, `Equation`
> → `.equation`, `Callout` → `.callout` and `Callout Title` → `.callout-title` (C13); these six write no
> `[data-style]` rule. The built-in part (before the entries) holds the structure: `pre` in `--w-text`,
> `text-align:start` and `tab-size:4` (C25), `pre>code` a block in the inherited font, `pre .line` an inline block of
> the full width, the numbers (`pre.numbered .line::before`, `max(3, --_line-digits)` ch, `--w-muted`, right
> aligned, not selectable), `pre .line.highlight` in `--w-code-highlight` and reaching the block's edges through
> negative margins equal to the padding, a stderr or error output (`pre.output-stream-stderr, pre.output-error`) with
> a 1.5 pt left rule in `--w-error` on `--w-error-bg` (C23), and a callout's kind colour in the private property
> `--_callout`. Layer 0's values (layer 0 at 11 pt): `pre` 0.8636rem (9.5 pt) at line height 1.5 with 0.8636rem
> padding (C12), 0.25rem radius, `--w-code-bg` and a paragraph's space below, as a cell and a prompt; an input's
> outputs and each next output a paragraph apart; inline code 0.9091rem with `.1em .3em` padding; the prompt
> 0.7727rem in `--w-muted` (D29); an equation 1.5rem above and below, KaTeX's own margin removed (C27); a callout
> 1.5rem above and below, `.85rem 1.15rem` padding plus its 0.25rem bar, which is a background gradient in
> `--_callout` (Chrome snaps a border's width to whole device pixels, a background's not), no fill and no radius
> (`[design.callout] fill` and `radius` write `color-mix(in srgb, var(--_callout) N%, transparent)` and
> `border-radius`); its title in the heading font, bold, 0.4rem above the body (C24). A code block under a tight
> item's text is `S` below it (C22). `theme.css` keeps `pre.hl-code { overflow-x: auto }`, `span.highlight`, the
> equation's flex layout and the cells' positioning; `notebook.css` the wide screen's prompts in the margin and the
> ANSI rules (and the subcaption's until D70); `print.css` the code's wrapping, and code prints in the design's colours and syntax
> theme (C16). Image math is sized in em of the text size (math.md §4.4).

> **Contract change (T114, 2026-11-28; R13 §3.4 M10, D30, D31, C31–C39).** Tables are the design's (`table_rules`,
> design.md §5.3), each declaration in the part of its keys: `table` collapses its borders (built-in part) and takes
> `[design.table] width` (`full` → `width:100%`, `content` → `auto`; CSS's automatic layout shares the columns by
> content, D30), `space_before`/`space_after` as its margins (1.5rem at layer 0, C31) and `rules.outer` above and below
> (1.5 pt), `thead:where(:not(:last-child))` `rules.header` below (0.75 pt; a table of head rows only has none, its
> outer rule ends it, as in the PDF and Word), both in `rule_color` (`var(--w-text)` at layer 0; the text's colour when
> unset); `th, td` take Compact's text keys and its spaces as padding top and bottom (0.5rem, the y
> inset) with its `text-align:left` (C33; a column's `.align-*` class still wins), `inset_x` as `padding-inline`
> (0.65rem) and `vertical-align:top` (C32); `th, thead td` take `header_weight` (bold, D31), `thead th, thead td`
> `header_fill`. `li:has(>p)>table` keeps the table's own space above a loose item's text (C39), and
> `.output>table:first-child` has none: the cell's edge holds (C39). No rule is drawn below a foot or between bodies
> (C36). `theme.css` drops its `table`, `thead`, `tfoot, tbody + tbody`, `th, td` and `th` rules and its
> `tabular-nums` (C34), and keeps `th > :last-child, td > :last-child { margin-bottom: 0 }`, the `.align-*` classes
> and `.kind-table` (T121's guard test allowlists what is left).

> **Contract change (T115, 2026-11-28; R13 §3.4 M12, D32–D34, C44, C45, C47, C51; its follow-up, 2026-11-29, D36).**
> Footnotes and the bibliography are the design's (§1.11, §1.12; design.md §5.3 `note_rules` and `bibliography_rules`):
> `Footnote Text` → `.footnotes`, `Footnote Reference` → `.footnote-ref` and `Bibliography` → `.csl-entry` join the
> vocabulary and write no `[data-style]` rule. `theme.css` drops its `.footnotes` margin and size, its `.footnote-ref`
> and `.footnote-ref a, .footnote-back` rules, the `.references` margin, the `.csl-bib-body` size and the `.csl-entry`,
> `.hanging-indent`, `.csl-left-margin` and `.csl-right-inline` literals (the design's built-in part writes their
> structure), and keeps `.footnote-back { white-space: nowrap }` and `.citation, .ref { font-variant-numeric:
> tabular-nums }` as structure. The endnotes stay after the body with their back-links (design.md exception 1). The
> marker's raise, the browser's `vertical-align: super` at T115, is since its follow-up (D36) `[design.footnotes] raise`
> at the size of the text around the mark as a `vertical-align` length in `rem` (0.2727rem, 3 pt, in body text at layer
> 0; §1.11).

> **Contract change (T118, 2026-12-03; R13 §2.9, D54–D62, C82–C84, C87; design.md §0.4, §5.2).** The typography
> keys are the design's, written explicitly at layer 0:
> - **One `html{}` rule** (C84) in the part of its keys: `-webkit-hyphens` and `hyphens` `manual` (`auto` with
>   `text.hyphenate`), `orphans:2;widows:2`, `font-kerning:normal` and `font-variant-ligatures:common-ligatures`.
>   The design's margin boxes inherit kerning and ligatures (`font-kerning:inherit;font-variant-ligatures:inherit`),
>   and `.smallcaps` sets `font-variant-caps`, since the `font-variant` shorthand reset the ligatures.
> - **Scripts** (D54, C87): `sup` and `sub` take `script_size` of the text around as `font-size` and
>   `superscript_raise` or `subscript_lower` as a length `vertical-align`, with `line-height:0`. The size of the text
>   around is the registered custom property `--_script-base` (`@property`, `inherits: true`), which every element sets
>   to `1em` and a script inherits; each length is `round(calc(f * var(--_script-base) + 0.001pt),calc(1rem/22))` at
>   11 pt (the divisor is twice `text.size` in points), a step of half a point in print that the screen scales as it
>   scales every design length (D8):
>   7 pt raised 3 pt or lowered 1.5 pt in body text at layer 0. The note marks' rules (`.footnote-ref`) still win.
> - **Constant rules** (C83), whatever the design: `pre,code{-webkit-hyphens:manual;hyphens:manual}` (code never
>   hyphenates; links since the follow-up below, `a{…}`), `pre,code,.katex{direction:ltr;unicode-bidi:isolate}` (code and KaTeX stay left to right in a
>   right-to-left page), and the fixed furniture's grid `direction:ltr` with `[dir=rtl] .w-furniture>*{direction:rtl}`,
>   so the header and footer keep their physical sides (D38) and each line runs in the page's direction.
> - **Direction** (D61, C82): `document.html` writes `<html lang="…" dir="rtl">` when `lang` is right to left
>   (Typst's list: ar dv fa he ks pa ps sd ug ur yi), and no `dir` otherwise (§4.1's `dir`). A span's or div's own
>   `lang` and `dir` attributes still pass through (design.md exception 14).
> - **Logical sides** (D62): the design CSS writes a style's indents, borders, bars and padding, the lists' and the
>   definitions' indents and the bibliography's label column as logical properties (`margin-inline-start`,
>   `padding-inline-start`, `border-inline-start`, `float:inline-start`, …), identical in a left-to-right page and
>   mirrored in a right-to-left one.
> - **The title block** (D58): `theme.css` drops `.authors { display: flex; flex-wrap: wrap; gap: 1em 2em; }`, so the
>   authors stack (§1.3).
> - **Print** (D59): in the print block above, read no `p { orphans: 3; widows: 3; }`: printed HTML keeps the design's
>   two lines at a break, as the PDF and Word do (design.md §0.4; the harness's l3 and l3b).
> - `span.overline` stays in `theme.css`; the PDF now draws its overline at the ascender too (D56).

> **Contract change (T119, 2026-12-03; R13 row 5.4, M5, D18; design.md §0.4, C93–C96, exceptions 11 and 50).**
> Chrome keeps a block's top margin after a forced break, where the PDF and Word start the page without it (design.md
> §0.3 "Page tops"). `print.css`'s second print block adds one rule (C94), after the `.cell-prompt` rule:
> ```css
> :is(.page-break, :has(> .page-break:last-child)):not(.no-print) + *,
> :is(.page-break, :has(> .page-break:last-child)):not(.no-print)
>     + * > :first-child:is(div, section, nav, aside, figure, figcaption, table, ul, ol,
>         li, dl, dt, blockquote, pre, hr, p, h1, h2, h3, h4, h5, h6),
> :is(.page-break, :has(> .page-break:last-child)):not(.no-print)
>     + * > :first-child > :first-child:is(/* the same list */),
> :is(.page-break, :has(> .page-break:last-child)):not(.no-print)
>     + .columns > .column > :first-child { margin-top: 0; }
> ```
> The block after a break, or after a div whose last child is the break, starts its page without space before; so
> does its first block one and two levels down (a heading at the top of a `box`, a `center` div or a list item, a
> table's or a listing's caption, a definition list's term) and the first block of each column of a `.columns`
> grid. A `.no-print` holder, hidden in print, forces no break, and the block after it keeps its space. The element
> list spares `.equation > .math.display`, whose negative margin pairs with its padding. The rule's specificity is
> (0,3,0) (`:is()` and `:has()` take their most specific argument, `.page-break:last-child`, and `:not()` adds a
> class), above every design rule that spaces a block from above (`figure.figure`, a heading, a callout, a caption,
> a term, a design div's `[data-style]`, all below (0,2,0)), which come later in the cascade. The rule reads no
> design value. It is `@media print` only, so the screen is unchanged; and since a natural break already drops the
> margin in Chrome, it changes nothing but the page after a forced break, as long as `.page-break` forces one. A
> theme that keeps `.page-break` from breaking in print (`break-after: auto`, `display: none`) must also override
> this rule, with the same selectors at (0,3,0) or more in its own entries, which load after `print.css`, giving the
> space before it wants; otherwise the block after the break loses its space before in the middle of a page. A
> printed `.cell-prompt` is `text-align: start` (C95; `left` before), so in a right-to-left page it stands at the
> line's start, as body text does.
>
> The constant c of R13 §3.2 (screen offset less Word's space above, per style) stays exception 11 and shifts nothing
> (C93, D18); printed page tops keep Chrome's rounding of the `@page` margin to a whole CSS pixel (25 mm = 94.488 px →
> 94), up to 0.74 pt high at a page top (design.md exception 50). A theme that ejected `print.css` before T119 keeps
> its copy, which no longer matches the embedded sheet: it has no forced-break rule, and the design's print colours
> are no longer repeated after it (design.md §5.2's "Print colours"; `src/html/styles.rs`, `untouched`), as after
> any earlier change to the sheet. Ejecting again restores both.

> **Contract change (follow-up to T118 and T119, 2026-12-03; D64, D65, D66, D67, C100, C103, C106; design.md §0.4,
> §5.3 item 1, §8.3, §8.8).**
> - **Headings and the contents are never justified** (D64, C103). When `text.justify` is true or a style is aligned
>   `justify`, the design CSS writes `:where([data-writer-document]) :where(h1,h2,h3,h4,h5,h6,nav.toc)
>   {text-align:var(--_heading-align,start)}`. It has no specificity, so a heading style's own `align` (C110), `.title`
>   and a theme's own heading rule win. A container whose style aligns its text left, centre or right (a design div,
>   `blockquote`, `.callout`, `dd`, `section.abstract`, `.footnotes`) sets `--_heading-align` to `start`, `center` or
>   `end`, so its headings follow it, as the PDF's do; one aligned `justify` sets none.
> - **Links never hyphenate** (D65, C100): a constant rule after `pre,code`'s, `a{-webkit-hyphens:manual;
>   hyphens:manual}`, whatever `text.hyphenate` says. A cross-reference, a note mark and a contents entry are `a`
>   elements too.
> - **A caption or a term that opens a container** (C106): where a quote's or a design div's (with `space_before`)
>   first child loses its top margin, `>:first-child>:is(figcaption,dt):first-child{margin-top:0}` drops the margin of
>   a caption above the first figure's body and of the first term of an opening definition list too, which would
>   otherwise collapse out past the container's top; the PDF drops it there. A callout always opens with its title, so
>   it needs none. Word kept that space until D73 (design.md exception 52, retired) and gives it the container's
>   too since C147.
> - **Page breaks** (D66, D67): writer removes a `:::pagebreak` that ends the document or stands inside a container
>   before HTML is written (§1's `PageBreak` row); the emitter is unchanged.

> **Contract change (D70, 2026-12-06; design.md §0.4, "One value, written once", C118, C120, C121, C123).** No value is
> written twice:
> - **A notebook panel's subcaption** (C118): `figure_rules` writes `:where(span).subcaption` from layer 0's
>   `Subcaption` style (`0.85em`, `font-size:0.8636rem`, 9.5 pt at 11 pt; it was `notebook.css`'s `.85em`, 9.35 pt);
>   a theme's own `.subcaption` rule wins over layer 0's, and a declared `Subcaption` over the theme's, as for the
>   other styles. The rule names the span only: a div never selects `Subcaption` (`design::RUN_STYLES`;
>   `design::ELEMENT_STYLES` since D72, C133), so a `::: Subcaption` or `::: subcaption` div has no `data-style` and is
>   the body's size, as in the PDF and Word.
> - **The furniture's size and colour** (C120): a header's or footer's lines take the `Header` or `Footer` style's size
>   and colour where the slot sets none, in margin boxes and in `fixed` mode alike; the fixed footer's own `0.75em`
>   is gone.
> - **`theme.css`** drops `.title { font-size: 2em }` on a narrow screen (the `Title` style's size holds) and the whole
>   `.math-source` rule (C121): its `<code>` takes `Verbatim Char`'s font and size.
> - **The paper** (C123): the page height and text width the emitter computes come from Typst's paper of the design's
>   name (`design::paper`), A4 for a name Typst does not know, as before. Since D72, C132, such a name fails
>   `writer check` and every build (`design-paper-unknown`), so the fallback is never reached.
> - `writer init`'s `custom.css` sets no `--w-measure`: a new project's line length is `text.measure`.

> **Contract change (D71, 2026-12-06; design.md §0.3, §0.4's D71 and D72 paragraph, §8.3, §8.8, C127, C128, C136, C139).** A
> container's space after replaces its last block's at any depth, as in the PDF:
> - **The closing chain** (C127): `blockquote`'s, `.callout`'s and a spaced design div's `>:last-child{margin-bottom:0}`
>   became `X>:last-child,X :last-child:where(:not(X :not(:last-child):not(X) *,.equation>*)){margin-bottom:0}`, so a
>   last child's last child, and so on down, gives way too: a table's margin inside its figure, a definition list's or
>   a loose list's last paragraph's, a caption under an image no longer collapse out past the container's bottom, nor
>   add to a callout's padding. The chain stops below a non-last block, and a display equation's own block keeps its
>   margin. `:where` keeps the rule's specificity that of `X>:last-child`. A container nested in one with the same
>   selector below a non-last block keeps only its own `>:last-child` (design.md exception 57).
> - **A space before alone** (C128): a style that sets `space_before` and no `space_after` writes the body's paragraph
>   spacing as its `margin-bottom`, and the chain with it, as the PDF keeps `P` below it. The merged style decides, so
>   a part that sets only `space_before` over another layer's `space_after` writes neither. At layer 0 `Image Caption`,
>   `Definition` and `Abstract Title` gain `margin-bottom:0.9277rem` and the chain, which reach only a div that selects
>   one of them: `figcaption`, `dd` and `.abstract-title` keep their own rules (design.md §8.8).
> - **A loose item's and a definition's bottom** (C136): `text.paragraph_spacing` also writes `li:has(>p)+li` and
>   `dd:where(:not(:last-child))` with P (`margin-top` and `margin-bottom`), so a loose item and a definition, the
>   list's last aside, stand P above the next whatever they end with, the larger where a div or quote that ends them
>   leaves more, as the PDF's item spacing does. A `Definition` space after, written later at the same specificity,
>   replaces P; inside a note the note's own `li:has(>p)+li`, more specific, holds.
> - **An empty div** (C139): a div that holds no block writes `data-style` only when its style draws (a border across
>   its top or bottom, or a fill that top or bottom padding makes high; `design::empty_div_draws`), so an empty div
>   whose style draws nothing takes none of its spaces, as Word and the PDF. Its `id` and classes stay.

> **Contract change (D73 and D74, 2026-12-06; design.md §0.3, §0.4's D73 and D74 paragraph, §8.3, §8.8, C141, C142,
> C145, C146, C149, C150, C153–C155, C157, C159, C160).** A container's space before replaces its first block's at
> any depth, as its space after does its last block's:
> - **The opening chain** (D73, C146, C160): a design div whose style sets `space_before`, or only `space_after` (its
>   top is then the body's space before, none), and a quote write the one chain
>   `X>FIRST,X FIRST:where(:not(X :not(FIRST):not(X) *,.equation>*,li>:is(ul,ol,pre))){margin-top:0}`, C127's chain at
>   the top, and a callout writes `X>FIRST{margin-top:0}` alone; the two `>FIRST>:is(figcaption,dt):first-child` rules
>   stay, more specific, for a caption and a term inside a quote. The chain stops at a nested list or code block in a
>   list item, which keeps its S under a tight item's text, a bare text node (C160). The paragraph above an after-only
>   div keeps its own space after, as the PDF's `above: none` does.
> - **Edges past empty divs** (C141, C145): `FIRST` is `:nth-child(1 of :where(:not(div:empty:not([data-style]))))` and
>   `LAST` the same with `:nth-last-child`, each `:first-child`'s or `:last-child`'s specificity, in the edge rules of
>   a design div, a quote and a callout (the cell, output, `thead` and note rules keep theirs). A div that holds
>   nothing (`design::holds_nothing`: no block, or only raw blocks for another format and such divs) and whose style
>   draws nothing writes no `data-style` and nothing inside, `<div class="ten"></div>`, so `:empty` holds and it is no
>   container's edge. A div that holds only such divs is not `:empty` (design.md exception 59).
> - **A drawn empty div** (C142, C157): a left or right border over top or bottom padding draws a bar as high as the
>   padding, so such a style keeps its `data-style` on an empty div, as a fill with padding does. Such a div has no
>   child to carry P below it, so `:where(div:empty[data-style]){margin-bottom:P}`, without specificity, stands P below
>   its box, as the PDF's `writer-styled` stands its `below`; a style's own space after and the edge rules win.
> - **Definitions** (C149, correcting C136): `dd:where(:has(+dt)){margin-bottom:P}` replaces
>   `dd:where(:not(:last-child))`, so between two definitions of one term the blocks' own spaces hold, as in the PDF's
>   one description; `dd:where(:not(:has(+dd)))>p` and its tight list (`:is(ul,ol):where(:not(:has(>li>p)))`), each
>   `LAST`, give way, so a `Definition` space after below P holds before the next term and below the list, as the PDF's
>   terms spacing stands it. A note's definition list agrees with the PDF.
> - **Loose items** (C150, correcting C136): a loose list is one whose items hold a paragraph, `:is(ul,ol):has(>li>p)`:
>   `>li+li{margin-top:P}`, `>li>:is(ul,ol){margin-bottom:P}`, `>li>table` (C4's table space) and the note's
>   `.footnotes>ol>li :is(ul,ol):has(>li>p)>li` replace their `li:has(>p)` forms, so a loose list's item without a
>   paragraph (a heading, code, a table) stands P from its neighbours too. A loose list in which no item holds a
>   paragraph cannot be told from a tight one (design.md exception 58).
> - **The abstract's headings** (C155): `section.abstract hN` replaces `.abstract hN`, so a `::: abstract` div's
>   headings keep their own styles.
> - **Markup classes** (D74, C153, C154): §1.15's box; `writer check` warns `design-class-reserved`.

> **Contract change (D72, 2026-12-06; design.md §8.1, §8.2, C133).** `ELEMENT_STYLES` moves to `src/design`, where
> `design::style_for` skips it for every format; `styles_css` still writes no `[data-style]` rule for its names. A div
> that names one by a class or `custom-style` now also writes no `data-style` attribute for it (it matched no rule
> before), and `writer check` warns (`design-style-reserved`). A div class that equals one of writer's markup classes
> (`equation`, `cell-prompt`, `callout`, `callout-title`, `title`, `footnotes`) still matches writer's own rules for
> that class (design.md open point 31; since D74 `writer check` warns `design-class-reserved` for it, C154).

> **Contract change (D72, 2026-12-06; design.md §3.3, C134).** The design's CSS reads the spec's constants from
> `design::CONSTANTS`, as the PDF and Word do: a border's unset width, the error output's rule and tint, inline code's
> padding and radius, the line-number column's digits and gap, the scripts' half-point step, the furniture's gutter
> (`furniture_grid()`, which replaces `FURNITURE_GRID`) and rule gap, and the exact pitch's split. The CSS is the
> same bytes. The default theme no longer restates the error tint: `--w-error-bg` is `initial` in light and in print,
> so the error rule's own `color-mix` of `CONSTANTS.error_tint` applies there, and the dark scheme keeps `#3f2828`; the
> computed background is unchanged in a light, a dark and a printed page.

## 8. Diagnostics
| code | level | raised by | when |
|---|---|---|---|
| `code-language-unknown` | info | T13 | a code block's language has no syntax after aliases (§1.5) |
| `math-conversion-failed` | warning | T1A (T13's `KatexOnly` for typst math) | math.md |
| `remote-import` | warning | T15 | standalone stylesheet with an absolute `@import` |
| `theme-template` | error; warning for a template the build does not load and for a serve render without `live_reload()` | T15 | template problems (lifted presenter rules) |
| `theme-style-entry`, `theme-script-entry`, `theme-code-theme`, `theme-link-outside` | error (`theme-link-outside`: warning) | T15 via `check` | lifted from presenter (`theme-highlight-style` renamed, `theme-plugins` dropped) |

Hard failures: `Error::Theme`, `Error::Template`, `Error::Style` (ir.md §5), unresolvable placeholders. HTML renders
every IR construct. The one lossy case is `Ref { form: Page }`, which renders as Normal; `check --target html` reports
it as `unsupported-construct` (warning, references.md §6, T71); the emitter raises nothing for it. `Raw` of other
formats is skipped silently (`check`: `raw-skipped`).

> **Contract change (coordinator, 2026-11-01):** new codes from design.md §10, reported through the
> theme/HTML `check` pass: `design-font-file`, `design-image-missing` (errors), `design-style-unused`
> (warning), `design-theme-unavailable` (warning, non-HTML targets only). Design errors in a theme's
> `theme.toml` are `Error::Theme` located with `line_of_key` (design.md §4.4).

## 9. Fixtures
| owner | what | where |
|---|---|---|
| T13 | unit tests per row of §1.4/§1.13 on hand-built IR, plus a label `fn-1` (both ids written, no diagnostic), a footnote inside `Link` content, a footnote body re-referencing an earlier note (§1.11 order), duplicate pass-through keys (§1.1), an output `CodeBlock` with an `ansi` pair (no `data-ansi`); snapshots of `tests/fixtures/ir/sample-document.json` (T01) through `emit` with `KatexOnly`, positions off and on | `tests/html_emit.rs` → `tests/snapshots/html_emit__sample_{build,positions}.snap` |
| T13 | highlighting: Python with a multi-line docstring (spans re-opened per line), `.numbered start=5 highlight="6-7"`, unknown language, `.plain` | unit tests in `html/highlight.rs` |
| T14 | `url_for` in the three modes, `?v=` changes with the bytes, text attributes untouched | `tests/assets.rs` (lifted + additions) |
| T15 | `tests/fixtures/themes/child-theme/`: `theme.toml` (`extends = "default"`, entries `["styles/child.css"]`, `code_theme = "Nord"`, `[scripts] entries = ["scripts/child.js"]`, `[vars] accent = "#aa3300"`), `templates/partials/head.html` (adds `<meta name="x-child" content="{{ theme.vars.accent }}">`), `styles/child.css` (`url(logo.svg)`), `assets/logo.svg`, `scripts/child.js`; tests: chain order, entry concatenation, code CSS only with `features.code`, `url()` in three modes, every helper in three modes, symlink refusal, missing `document.html`, presenter keys rejected, a `context_json` snapshot (version redacted); on temporary copies of the fixture: relative `@import` → `Error::Style`, absolute `@import` hoisted (+ `remote-import` in standalone), `.scss` entry → `theme-style-entry`, `code_theme = "styles/code.tmTheme"` loaded, light+dark code CSS both wrapped (§5), a template without `data-writer-document` or with two → `Error::Template`, a serve render without `live_reload()` → `theme-template` warning, `</script` in a script entry → `<\/script` | `tests/theme_resolve.rs`, `tests/html_render.rs` |
| T16 | build-mode `html.main` snapshot of every `tests/fixtures/md/*.md`: the harness calls the frontend (ir.md §4), then `resolve` with `lenient: true, library: None`, then `html::emit` with `KatexOnly`, positions off, and snapshots `html.main` whatever the diagnostics, with a diagnostics snapshot beside it; a fixture whose parse returns `Err` (`includes.md` once T1B adds the cycle check) is snapshotted as the error's Display text; ONE serve-mode full-page snapshot (`minimal.md`, `BuildInfo::serve(1)`, `OutputMode::Serve`: helper URLs, `live_reload()`, positions); size assertions of §6.3 | `tests/html_snapshots.rs` |
| T18 | `html.main` snapshots of every `tests/fixtures/ipynb/*.ipynb` (cell markup §1.9, ANSI lines §1.5); `outputs.ipynb`'s HTML holds no U+001B and no `data-ansi` | `tests/notebook_snapshots.rs` |
| T1A | `md/math.md` under `[math] html` = `katex`, `mathml`, `image` (math.md fixtures) | `tests/html_math.rs` |
| T1B | updates `references.md`/`includes.md` snapshots; adds `tests/fixtures/md/include-chain.md` (owner T1B: `:::include include/part-a.md`, which includes `include/part-b.md`; its Markdown and HTML snapshots too) and asserts its `data-source` values (0, 1, 2) with positions on | `tests/html_snapshots.rs` |
| T19 | coverage of every class §7 lists (including `overline`, `left`, `right` and a `span.highlight` rule), token test, entries ≤ 24 KiB, no `@import`/remote `url()`, no rule outside `@media screen` that hides `.page-break`; updates T16's `tests/snapshots/html_snapshots__*.snap` that its `document.html`/entries change (additive, named in its PR) | `tests/theme_tokens.rs`, `tests/default_theme.rs` |

## 10. Verified API hints
### 10.1 Per-line classed highlighting (probe `scratchpad/build/html-spec-probe`, syntect 5.3.0 + two-face 0.5.2, run 2026-10-24)
```rust
use std::sync::LazyLock;
use syntect::html::{line_tokens_to_classed_spans, ClassStyle};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;
pub static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);
const STYLE: ClassStyle = ClassStyle::SpacedPrefixed { prefix: "hl-" };
fn open_tags(stack: &ScopeStack, out: &mut String) { for scope in stack.as_slice() {   // re-open scopes left open by the previous line
    let classes: Vec<String> = scope.build_string().split('.').map(|a| format!("hl-{a}")).collect();
    out.push_str("<span class=\""); out.push_str(&classes.join(" ")); out.push_str("\">"); } }
pub fn highlight_lines(syntax: &SyntaxReference, text: &str) -> Option<Vec<String>> {
    let (mut ps, mut stack, mut out) = (ParseState::new(syntax), ScopeStack::new(), Vec::new());
    for line in LinesWithEndings::from(text) {                 // text: one trailing '\n' guaranteed by the caller
        let ops = ps.parse_line(line, &SYNTAXES).ok()?;       // newline syntaxes need the '\n'
        let body = line.strip_suffix('\n').unwrap_or(line);
        let ops: Vec<_> = ops.into_iter().map(|(i, op)| (i.min(body.len()), op)).collect();
        let mut html = String::new(); open_tags(&stack, &mut html);
        let (spans, _) = line_tokens_to_classed_spans(body, &ops, STYLE, &mut stack).ok()?;
        html.push_str(&spans);
        for _ in 0..(html.matches("<span").count() - html.matches("</span>").count()) { html.push_str("</span>"); }
        out.push(if body.is_empty() { String::new() } else { html });
    }
    Some(out)
}
```
Probe output (docstring line 3 of 3; line 2 is empty and yields `""`): `<span class="hl-source hl-python"><span class="hl-comment hl-block
hl-documentation hl-python">    string<span class="hl-punctuation …">&quot;&quot;&quot;</span></span></span>`.
`find_syntax_by_token("nosuchlang")` → `None`. syntect escapes `& < > ' "` (`src/escape.rs`). `highlight_lines(py, "\n")`
→ `Some([""])` (hence §1.5's empty-text rule). Root rules (same probe): `ansi` `.hl-code { color: #000000;
background-color: #000000 }`, `base16`/`base16-256` `color: #070000` on `#000000` (§3.3).

### 10.2 Code theme CSS
```rust
let themes = two_face::theme::extra();                            // EmbeddedLazyThemeSet; 32 themes, names in R6 §A.1
let name = two_face::theme::EmbeddedLazyThemeSet::theme_names().iter().find(|n| n.as_name() == "InspiredGitHub");
let css = syntect::html::css_for_theme_with_class_style(themes.get(*name.unwrap()), STYLE)?;   // root rule ".hl-code { color; background-color }"
let custom = syntect::highlighting::ThemeSet::load_from_reader(&mut std::io::Cursor::new(bytes))?;   // .tmTheme (feature plist-load, in default-fancy)
```
Cargo (no `onig`, R6 §A.1; exact pins as vendored-assets.md §7.3):
`syntect = { version = "=5.3.0", default-features = false, features = ["default-fancy"] }`,
`two-face = { version = "=0.5.2", default-features = false, features = ["syntect-fancy"] }`.

### 10.3 Lifted presenter signatures (R8 §11; rename `presenter` → `writer`, `Deck` → `Document`)
`render::paths` → `html::paths`, `render::styles` → `html::styles` (+ `features`), `render::html` → `html::document`,
`render::context` → `html::context`, `render::mod` → `html::mod`; `theme::{resolve, templates, recording_reads}`,
`assets::emit::*` and `error::template_error` keep their paths (`theme::styles` is not lifted, §5).
`script_safe_json(json) = json.replace('<', "\\u003c")`. minijinja stays 2.24 (`loader`, `json`, `loop_controls`,
`custom_syntax`; PLAN §3.3).

## Open points (a task may decide locally)
- T13: `String` vs `fmt::Write`, how footnote bodies are collected (output fixed by §1.11).
- T14 (decided): cache `content_version` per `(path, len, mtime)` between serve rebuilds (§6.1).
- T15: message wording; whether `context_json` and `render` share one builder. T19: entry file names and split, token
  values, colours, font stacks.

## Deviations from PLAN.md and the brief
- **Contract change, files and dependencies:** PLAN §3.2's line becomes
  `src/html/{emit,highlight}.rs: T13   {mod,context,document,paths,styles}.rs: T15   math.rs: T1A`
  (`paths.rs`/`styles.rs` keep presenter's `render/paths.rs`/`render/styles.rs` file-for-file; T00 creates the stubs and
  `mod` lines), and T03 joins T15's dependencies (`crate::typst::html::EQUATION_CSS`; waves unchanged). The HTML scanner
  goes into `src/assets/mod.rs`, `content_version` into `src/assets/emit.rs` (both T14). Dependency lines also gain
  T14 for T12 (the HTML scanner) and T13 for T18 (the `ansi` arm in `html/emit.rs`, `html::emit` snapshots), and T60
  gains T13 (`html::highlight`, below); waves unchanged (T13 and T14 are in wave 2).
- **Math hook:** T13 (wave 2) cannot call T1A's `html/math.rs`, so §1.8 defines `MathHook` with `KatexOnly`;
  `RenderInput.math` carries it. T1A's dependency line becomes T03, T15, T16, T30 (T30 from math.md §3.6); T1A moves to
  wave 5, which supersedes math.md's "its wave stays 4"; T42 stays in wave 6. T16 constructs `KatexOnly` in
  `src/pipeline/html.rs`, and T1A replaces that one line with `html::math::MathRenderer::new(&config, world)` (§1.8;
  `world` is the pipeline's `&mut WriterWorld`, live-reload.md §5.2; additive, named in its PR). `math_init()` is T15's:
  it needs only `Emitted.math`, vendored paths, `EQUATION_CSS`.
- **`math.js` placeholder:** `math_init()` writes `script("writer/math.js")` whenever `math.katex`, and a missing helper
  path is `Error::Template` (§4.2), but `assets/writer/math.js` is T1A's (wave 5) while T15 (wave 3) and T16 (wave 4)
  render KaTeX pages. Contract change: T00 creates `assets/writer/math.js` as a one-line placeholder
  (`/* writer math.js: replaced by T1A (math.md §4.2) */`); T1A replaces its content. T16's `math.md` bound (§6.3)
  already allows the real file (≤ 2 KB).
- **Localisation before T17:** T13 (wave 2, depends on T01 only) cannot call T17's code (same wave). Contract change:
  `LangTag`, `Term`, `term`, `supplement`, `caption_separator` (references.md §4.1/§4.5, signatures unchanged, with
  their unit tests) and `assets/l10n/en.toml` move to T01 in a new file `src/resolve/l10n.rs`; T01 also writes
  `pub mod l10n; pub use l10n::{LangTag, Term, term, supplement, caption_separator};` into `src/resolve/mod.rs` (stub:
  T01 → T17, like `markdown/mod.rs`), so `resolve::*` paths hold. T01 writes them complete; T17 consumes them. Waves
  unchanged.
- **Math assets in standalone files:** KaTeX is inlined iff `Emitted.math.katex`; the math font (Latin Modern Math
  until T113, now `fonts.math`'s, §4.3) iff
  (`math.mathml` or `math.typst_mathml`) and `mathml_font = "embed"`, which includes typst math under the default
  `html = "katex"` (typst equations always render as MathML, math.md §4.5). This supersedes vendored-assets.md §2.1's
  "only when `features.math` and `html = "katex"`" and "only for `html = "mathml"`".
- **Theme `url()`s are strict:** an unresolvable `url()` in a theme entry or direct helper stylesheet
  compilation is `Error::Style` (§5). A template `style()` call wraps that failure
  in `Error::Template`, retaining the stylesheet detail, as in the lifted helper boundary. vendored-assets.md §2.1's "everywhere else an unresolvable URL is `missing-asset`" applies only to
  document assets (ir.md §3); vendor CSS stays lenient.
> **Contract change (coordinator, 2026-10-26):** stylesheet failures keep their
> `Error::Style` form in direct CSS APIs and become `Error::Template` when raised
> through a template helper. This preserves the lifted template error context.

- **One highlighter:** docx-output.md's coloured runs and latex-output.md §6's `\Wr*` tokens use
  `html::highlight::{SYNTAXES, resolve_syntax}` (aliases and plain rules included; `Unknown` = `Plain`), not
  `find_syntax_by_token(lang)` directly, so `console` or `jsx` highlight alike in every output.
- **`CodeAttrs` before T11:** T13 (wave 2) reads code attributes through `markdown::code` (T11, same wave). Contract
  change: `src/markdown/code.rs` moves to T01 (wave 1, before both; no wave changes), which writes it complete; T11 adds
  the `invalid-code-attr` check there (additive). Every emitter uses:
  ```rust
  #[derive(Debug, Clone, PartialEq, Eq)]   // `from_attrs` ignores invalid values; `lines=` sets `numbered`, `|` read as `,`
  pub struct CodeAttrs { pub numbered: bool, pub plain: bool, pub start: u64 /* ≥ 1, default 1 */,
                         pub highlight: Vec<std::ops::RangeInclusive<u64>> /* line numbers as displayed */ }
  impl CodeAttrs { pub fn from_attrs(attrs: &Attrs) -> CodeAttrs; pub fn is_highlighted(&self, line: u64) -> bool; }
  ```
  `CodeAttrs` carries no language: the brief's `lang` is `CodeBlock.lang` (for a cell, `Cell.language`, §1.9), which
  every emitter reads directly. latex-output.md §4.7's "gives the language" must read "the language from
  `CodeBlock.lang`; `.plain`, `.numbered`, `start` from `CodeAttrs::from_attrs(&attrs)`" (coordinator).
- **ANSI outputs:** `notebook::ansi` is T18's (wave 4, after T13), so T18 adds the HTML branch (§1.5;
  notebook-mapping.md §5 "Ownership").
- **Code theme CSS only when `features.code`** (still "appended to the theme stylesheet", per document), so "+16 KB per
  code theme" is an addition to the base budget.
- **No `markdown` filter:** it needs T12 (same wave as T15); the emitter renders the title block, so templates need no
  Markdown, and titles stay plain text.
- **Relies on references.md** for two shapes: TOC-listed headings carry `attrs.id == TocEntry.anchor`, and note-class
  citations arrive already wrapped in footnotes (ir.md's `ResolvedCite.note` comment states the effect; resolve owns
  footnote numbering).
- **Localized defaults** (references.md §4.1, §4.5: `term`, `supplement`, `caption_separator` for `lang`) for the
  callout, TOC, abstract and bibliography titles and caption labels; pandoc's `toc-title`, `abstract-title`,
  `reference-section-title` in `meta.vars` override them (the `refs` TOC entry follows the heading, §1.10, though
  references.md §4.8 builds it from the term). Unlike pandoc, the bibliography heading is always written (references.md
  lists it in the TOC).
