# The default theme

The built-in document theme uses writer's built-in design (Libertinus Serif,
whose files writer serves with the page), a comfortable reading measure, light
and dark colours, and print styles. It supports prose, figures, tables,
equations, code, references and notebook cells without downloading fonts or
stylesheets. Dark mode follows the reader's operating-system preference.

The stylesheets load in this order; a child theme's entries follow them:

```text
default/
├── theme.toml                 name, stylesheet order and code themes
├── styles/
│   ├── theme.css              tokens, typography and document elements
│   ├── notebook.css           cell layout, prompts, output and ANSI colours
│   └── print.css              page layout and print rules
├── templates/
│   ├── document.html          page shell and its six overridable blocks
│   └── partials/
│       ├── head.html          charset, viewport and document metadata
│       └── scripts.html       theme scripts and the live-reload helper
└── README.md
```

## Tokens

Override these CSS custom properties on `:root` in your theme. Colour tokens
have separate light and dark values; the other tokens apply to both schemes.
The fonts, sizes and light colours down to `--w-error` are writer's built-in
design (the `[design]` reference in the configuration guide): every page
declares them before the theme's stylesheets, so a theme's own values win,
and a document's `[design]` replaces them. The design also styles links,
cross-references and unresolved references (`[design.links]`): the link or
error colour with a solid underline at the body font's own thickness and
position, while contents entries take the text colour without a line. Those
rules apply inside the document; links a layout places outside it, such as an
`html.toc` sidebar or a link in `body_start`, take the theme's colours (`a` in
`--w-link`, `.toc a` in `--w-text`) without the design's underline. Lists,
definition lists, block quotes and rules are the design's too
(`[design.lists]`, `Block Text`, `Definition Term`, `Definition` and
`Horizontal Rule`): the theme no longer styles `ul`, `ol`, `dl`, `dd`,
`blockquote` or `hr`. The root font size is the design's
`text.size` in print and 12 pt (the browser's usual 16 px) on screen; lengths
are in `rem` of it. Code blocks, inline code, cell prompts, equations and
callouts are the design's too (`Source Code`, `Verbatim Char`, `Cell Prompt`,
`Equation`, `Callout`, `Callout Title`, `[design.code]` and
`[design.callout]`): the theme keeps only their layout, such as a wide code
block's scrolling and the equation's row. Footnotes and the bibliography are
the design's too (`Footnote Text`, `Footnote Reference`, `Bibliography` and
`[design.footnotes]`): the endnotes' size, rule and gaps, the marks in the
text, and each entry's size, spacing, label column and hanging indent. The
theme keeps only a back-link's `nowrap` and the tabular numerals of
citations and cross-references. Equation images are sized in `em` of the
text around them.

| token | default | dark | purpose |
|---|---|---|---|
| `--w-font-body` | `"Libertinus Serif",serif` | — | Running text and captions. |
| `--w-font-heading` | `"Libertinus Serif",serif` | — | Headings, TOC and callout titles. |
| `--w-font-mono` | `"DejaVu Sans Mono",ui-monospace,monospace` | — | Code and cell prompts. |
| `--w-font-size` | `1rem` | — | Body font size. |
| `--w-line-height` | `1.6` | — | Running-text line height. |
| `--w-measure` | `42rem` | — | Maximum document content width. |
| `--w-text` | `#23262b` | `#e9e6de` | Main text and fallback code text. |
| `--w-bg` | `#ffffff` | `#181c20` | Page background. |
| `--w-muted` | `#5c626d` | `#acb3ba` | Captions, metadata, numbers and prompts. |
| `--w-accent` | `#366b76` | `#a0c7cf` | Hover, focus and checkbox accent. |
| `--w-link` | `#235c93` | `#8abbe8` | Links and cross-references. |
| `--w-border` | `#c8c9c3` | `#515b63` | Rules, quotes and the TOC frame. |
| `--w-code-bg` | `#f2f1ec` | `#22282d` | Inline code and blocks with code theme `"none"`. |
| `--w-code-highlight` | `#fff0b3` | `#4b422b` | Highlighted code lines and inline highlights. |
| `--w-callout-note` | `#326b9a` | `#8dbce3` | Note edge. |
| `--w-callout-tip` | `#2c7758` | `#91c8a9` | Tip edge. |
| `--w-callout-important` | `#7954a1` | `#c0a8e0` | Important edge. |
| `--w-callout-warning` | `#946118` | `#e1bf80` | Warning edge. |
| `--w-callout-caution` | `#b24438` | `#e5a098` | Caution edge. |
| `--w-callout-other` | `#5c626d` | `#acb3ba` | Edge for custom callout kinds. |
| `--w-error` | `#cc0000` | `#ff8a80` | Unresolved references, math errors and stderr edge. |
| `--w-error-bg` | `initial` | `#3f2828` | Stderr and error-output background; `initial` takes the design's tint of `--w-error` on `--w-bg`. |

The light code theme is the design's `[design.code] theme`: writer's
`InspiredGitHub`, the syntax theme the PDF and Word use too. It applies on
light screens and in print, without its own text and background colours, so
code blocks keep `--w-text` on `--w-code-bg`. `OneHalfDark` (`code_theme_dark`)
applies on dark screens only and sets its own colours. Their generated styles
load after the entries above when code is present. To change the syntax
colours in every format, set `[design.code] theme`; a theme's `code_theme` in
its `[styles]` table still replaces the light theme in HTML alone.

Display equations have vertical padding for MathML glyph overhang. In dark
mode, `.math img` uses `invert(1) hue-rotate(180deg)` to keep the compiler's
dark ink legible. Print rules reset the filter. Custom themes can override
it to choose their equation image colours.

## Classes

These classes are emitted by writer. User-supplied classes can add further
styles without changing the document structure.

- `.title-block` — Document header; the design styles its parts and the
  rule under its last part (`Title` to `Abstract`, `[design.title_block]`).
- `.title` — Main title.
- `.subtitle` — Secondary title text.
- `.authors` — The authors, one under another, as in the PDF and Word.
- `.author` — One author's metadata.
- `.author-name` — Author's name.
- `.author-affiliation` — Affiliation on its own line.
- `.author-email` — Email link on its own line.
- `.author-id` — Author identifier on its own line.
- `.date` — Document date.
- `.abstract` — Abstract within the title block, inset by the design.
- `.abstract-title` — Compact abstract heading.
- `.number` — Heading or TOC number.
- `.task-list` — List with task items; its items without a checkbox keep
  their bullets or numbers.
- `.task-list-item` — Task item with no marker; the design puts its checkbox
  where a bullet or a number sits, ending the marker gap before the text
  (`[design.lists]`). Checkbox positioning context.
- `.hl-code` — Highlighted code block, scrolling when too wide.
- `.numbered` — Code line counter (from the design).
- `.line` — One code line; the design spans the block with its highlight.
- `.highlight` — Background highlight for code lines (from the design) or
  inline text.
- `.figure` — Figure block; its spacing is the design's `Figure` style.
- `.kind-image` — Centred image figure.
- `.kind-table` — Table figure with caption above its body.
- `.kind-listing` — Code listing with caption above its body.
- `.kind-other` — Centred general-purpose figure.
- `.caption-label` — Figure, table or listing label; its weight is the design's `[design.caption] label_weight`.
- `.align-left` — Left-aligned table cell.
- `.align-center` — Centred table cell.
- `.align-right` — Right-aligned table cell.
- `.equation` — Flex row containing a display equation and its number.
- `.equation-number` — Equation number at the right edge.
- `.math` — Mathematical content, inline or displayed.
- `.inline` — Inline mathematical expression.
- `.display` — Centred display math, scrolling when too wide.
- `.math-source` — Source shown when math cannot be converted; its code is in the inline code style (from the design).
- `.math-error` — Visible mathematical error.
- `.callout` — Inset note with a coloured left bar (from the design).
- `.callout-note` — Note bar colour.
- `.callout-tip` — Tip bar colour.
- `.callout-important` — Important bar colour.
- `.callout-warning` — Warning bar colour.
- `.callout-caution` — Caution bar colour.
- `.callout-title` — Bold callout heading (`Callout Title`).
- `.page-break` — Hidden on screen; forces a page break in print.
- `.toc` — Table of contents without list markers; shown in print without
  page numbers.
- `.toc-title` — TOC heading.
- `.references` — Bibliography section, headed by `.references-title`.
- `.csl-bib-body` — Bibliography entries.
- `.hanging-indent` — Entries that hang by the design's `Bibliography`
  indent.
- `.references-title` — Bibliography heading, styled as the design's
  `Heading 1`.
- `.csl-entry` — One bibliography entry; its size, spacing and hanging
  indent are the design's `Bibliography` style.
- `.csl-left-margin` — Bibliography label in the design's label column.
- `.csl-right-inline` — Bibliography text beside its label.
- `.citation` — Citation with tabular numerals.
- `.unresolved` — Error colour and the link underline (from the design).
- `.ref` — Cross-reference with tabular numerals.
- `.footnotes` — Endnote section; its size, rule and gaps are the design's
  (`Footnote Text`, `[design.footnotes]`).
- `.footnote-ref` — Footnote mark at the design's `Footnote Reference`
  size, raised by `[design.footnotes] raise` at the size of the text
  around it (one rule for the body, one for each heading, caption or
  other place whose size gives another raise), in the text colour.
- `.footnote-back` — Compact backlink to a footnote's source.
- `.smallcaps` — Small capitals, through `font-variant-caps` so that the
  design's ligature setting still applies.
- `.cell` — Notebook cell; positioning context, spaced by the design.
- `.cell-input` — Notebook input and its prompt.
- `.cell-prompt` — Muted monospace prompt (`Cell Prompt`), in the left
  margin on wide screens.
- `.cell-outputs` — Notebook output group.
- `.output` — One notebook output and its optional prompt.
- `.output-stream` — Stream output.
- `.stdout` — Standard output.
- `.stderr` — Standard error.
- `.output-error` — Error output; the design gives its code block an
  error-coloured left rule on a tint.
- `.output-display` — Display output.
- `.output-result` — Result output.

The theme also supports these directive, typst and notebook classes:

- `.columns` — Equal grid columns, stacked on narrow screens.
- `.column` — Column that allows code and equations to scroll within it.
- `.overline` — Overlined inline text, the line at the font's ascender as
  in the PDF.
- `.unresolved-reference` — Unresolved-reference placeholder.
- `.output-text` — Plain notebook output.
- `.output-stream-stdout` — Standard-output code block.
- `.output-stream-stderr` — Standard-error code block, framed as an error.
- `.output-json` — JSON output code block.
- `.subcaption` — Group-panel caption, a span in the `Subcaption` style (from the design); a div of this class is a plain div.
- `.no-print` — Content omitted from print.

writer's HTML also writes classes of these families:

- `.hl-*` — A highlighted code token.
- `.language-*` — A code block's language.
- `.ansi-*` — A run of ANSI-coloured notebook output (below).
- `.katex*` — KaTeX's equation markup.
- `.w-*` — The page furniture's headers and footers in print.

A Markdown div whose class is one of the classes above, other than
`.columns`, `.column` and `.no-print`, is styled as that markup in HTML alone,
so `writer check` warns `design-class-reserved` for it; a class that names the
div's own design style, such as `title` or `figure`, selects that style.

The div classes `left`, `center`, `right`, `small` (85% of the body text
size, wherever the div is) and `large` (125%) are not this theme's rules but
styles of writer's built-in design, so such a div looks the same in HTML, the
PDF and Word. They apply to Markdown divs only: raw HTML with these classes,
such as `<div class="center">` or `<span class="small">`, is plain text. A div
takes one style, the first of its classes that names one; nest one div in
another to combine them, such as a `center` div around a `small` one.

ANSI output retains its palette rather than adapting each colour to the page.
The colour names are `black`, `red`, `green`, `yellow`, `blue`, `magenta`,
`cyan` and `white`:

- `.ansi-<name>-fg`, `.ansi-<name>-bg` — Normal foreground and background.
- `.ansi-<name>-intense-fg`, `.ansi-<name>-intense-bg` — Intense palette pair.
- `.ansi-default-inverse-fg`, `.ansi-default-inverse-bg` — Swapped page colours.
- `.ansi-bold`, `.ansi-dim`, `.ansi-italic` — Weight, reduced opacity and italics.
- `.ansi-underline`, `.ansi-strike`, `.ansi-hidden` — Underline, strike and hiding.

## Print

Print takes the design's paper, margins and text size (A4, 25 mm and an 11 pt
root font by default). The document tokens use their light values regardless
of the screen scheme, and the design's background colour fills the whole
sheet, margins included. The page number comes from the design, not from
this theme: it is centred at the bottom of every page, the first included,
as in the PDF and Word, and it appears in print only. A footer the design
declares replaces it, and an empty `[design.page.footer]` removes it.
Browsers other than Chrome may omit margin-box page numbers.
`.no-print` content is hidden. `.page-break` forces a new page, and the
block after it starts that page without its space before, as in the PDF and
Word: also when the break ends a div, and when that block is a div that
opens with a heading, a table or listing with its caption above, or a
definition list. A `.no-print` div that ends with a break, hidden in print,
forces no page, and the block after it keeps its space. A child theme that
keeps `.page-break` from breaking in print (`break-after: auto`,
`display: none`) must also override `print.css`'s forced-break rule (its
selectors, at specificity (0,3,0) or more) with the space before it wants,
or the block after the break loses its space before. Headings stay with
the following content through the design's styles. A paragraph keeps at
least two lines at the foot and at the top of a page, from the design's
`widows` and `orphans` (1 lets a single line stand), as in the PDF and
Word: `print.css` no longer sets three.
Hyphenation, kerning and ligatures follow the design's `[design.text]` keys
on screen and in print (code and links never hyphenate, and headings and the
table of contents are never justified), and a right-to-left `lang` turns the
page (`dir="rtl"` on `<html>`) while
code and equations stay left to right and the header and footer keep the
sides the design names. As in the PDF
and Word, code, callouts, list items, notebook cells, tables and table and
listing figures may break across pages: a table's head row repeats, a caption
above a table or listing stays with it, and a callout's title and a cell's
prompt stay with what follows; a printed prompt stands above its cell, at
the start of the line. Image figures and equations are never split.
Long code lines wrap; with `[design.links] print_url = true`, external links
gain their destinations after the link text. Code prints in the design's
colours and syntax theme, on any screen scheme. ANSI output retains its
palette, and errors keep their light background tint. Equation images keep
their size relative to the text.

`print.css` no longer sets a page number itself. A child theme that copied
the two `@page` rules that did so keeps its own number, unnumbered first page
included, since a theme's rules follow the design's built-in ones.

## Extending

Create a child theme directory containing `theme.toml`:

```toml
name = "mytheme"
extends = "default"

[styles]
entries = ["styles/custom.css"]
```

Your entries load after the inherited entries. Set a value every format
shares in the theme's `[design]` (`[design.colors] link = "#275b4c"`), and
override a token in a child `:root` for what only the web page has, such as
the dark color scheme:

```css
@media (prefers-color-scheme: dark) {
    :root { --w-link: #9bd2bd; }
}
```

Override an inherited template by putting the same relative path under your
theme's `templates/`. To extend the page shell, use:

```jinja
{% extends "@default/document.html" %}
{% block body_end %}<footer>Published with writer.</footer>{% endblock %}
```

The six blocks are `head`, `styles`, `body_start`, `main`, `scripts` and
`body_end`. Keep `math_init()` in the styles block, `theme_style()` last among
the stylesheets, `html.main` once inside the page, and `live_reload()` in the
scripts when replacing those blocks. `html.main` includes the title, abstract,
TOC, body and footnotes.

The default shell uses only `html.main`. A custom layout can put `html.toc`
outside it, but that sidebar goes stale during `writer serve` until a full
reload: only the element with `data-writer-document` is patched.

To copy the complete built-in theme for direct editing, run
`writer eject theme ./theme`. Select it with `writer build document.md --theme
./theme`, or set `[html] theme = "./theme"` in `writer.toml`.
