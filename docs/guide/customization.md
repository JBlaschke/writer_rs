# Customizing appearance

A shared design controls typography, paragraph styles and page furniture in
HTML, Typst PDF and Word. HTML themes, Typst templates, Word reference
documents and LaTeX templates provide further control over their outputs.

## Cross-format design

Put `[design]` in an HTML theme's `theme.toml`, in `writer.toml`, or in
front matter under `design:`. One definition supplies typography, paragraph
styles and page furniture to HTML, Typst PDF and Word, over writer's
[built-in design](built-in-design.md): a key you leave unset keeps its
built-in value in every output. The sample LaTeX template takes the design's
text size, line height, paragraph spacing, fonts, paper, margins and colors,
and keeps its own look for the rest.

Typography and geometry use lengths with `pt`, `mm`, `cm`, `in` or `em`,
where one em is the text size, or a named style's own size inside that style.
Colors are hex values or names from the design's color table:

```toml
[design.fonts]
body = "Source Sans 3"
heading = "Source Sans 3"

[design.text]
size = "11pt"
line_height = 1.35
paragraph_spacing = "3.6mm"
justify = false

[design.colors]
text = "#242424"
accent = "#a96d4b"
link = "accent"

[design.page]
paper = "a4"
margin = { top = "50mm", right = "22mm", bottom = "38mm", left = "22mm" }
```

The color table is the whole palette: besides the text, accent, muted, link
and background colors it holds `border`, `code_bg`, `highlight`, `error` and
one `callout.<kind>` edge per callout kind, and no output names a color of its
own for these elements. Links and resolved cross-references take `link` with
the body font's own underline in Word, HTML and the PDF; unresolved
references take `error`. `[design.links]` drops the underline or prints
external addresses in printed HTML:

```toml
[design.colors]
error = "#b00020"
callout = { warning = "#8a5a00" }

[design.links]
underline = false
print_url = true
```

Named paragraph styles select document divs by `custom-style` first, then by
class. Matching ignores case and punctuation: `Inside Address` also matches
`:::inside-address`. When `custom-style` does not name a design style, the
first matching class can select one. Inline spans do not receive these paragraph styles.

```toml
[design.styles.Recipient]
line_height = "12.1pt"
space_after = "6mm"
keep_together = true
```

```markdown
:::recipient
Dr Example
Example Institute
:::
```

HTML writes `data-style="Recipient"`, generated Typst writes
`writer-div(style: "Recipient", ...)`, and Word selects the corresponding
paragraph style. A div takes one style, the first name that selects one, and
`writer check` warns about a div whose names select two, and about a class
that writer's HTML uses for its own markup, such as `equation` or `callout`
(`design-class-reserved`; [named paragraph
styles](configuration.md#named-paragraph-styles)). To combine looks,
nest the divs: an inner div's paragraphs take the outer div's text keys where
their own style leaves them unset (in Word, its alignment and size). The
built-in design already declares `center`, `left`, `right`, `small` and
`large`, so `::: center` and `::: small` look alike in every output.
`keep_together` keeps the whole div on one page, and `keep_with_next` keeps it
whole and with the block that follows, in HTML, the PDF and Word alike.

A style named after one of writer's built-in Word styles, such as `Title`,
`Heading 1`, `TOC Heading`, `toc 2`, `Caption` or `footer`, restyles that Word
style rather than adding one. Word applies it wherever writer uses the style:
headings, the title block, the contents list, captions and footer lines. The
keys you set replace the built-in values and everything else stays, so a
restyled `TOC Heading` keeps its outline level and stays out of the contents
list, and `toc 2` keeps its indent. Header lines use a style named `Header`,
which you can declare the same way. The PDF applies the same styles to its
headings, title block, contents list, captions, table cells and furniture
lines, and HTML to all of these except the furniture lines, so one table
styles all three outputs; see [named paragraph
styles](configuration.md#named-paragraph-styles) for the list.
`writer check` does not report any of these styles as unused.

In HTML these styles become CSS rules that follow the theme's stylesheets
and weigh as much as a plain selector for the element. A theme rule such as
`h1 { margin-top: 2em }` therefore loses to `Heading 1`'s `space_before`,
while a more specific one such as `.report h1 { margin-top: 2em }` still
wins, and a property the style does not set stays the theme's. A theme that
declares one of these styles can delete the CSS that restated it.

Furniture slots can contain an image, lines, a right column and a rule. Text
is plain text. `{page}` and `{pages}` become page counters in printed output;
screen HTML displays `1`. `{title}`, `{subtitle}`, `{author}`, `{date}` and
`{meta.KEY}` take the document's front matter in every output. A `first` or
`rest` table replaces the base slot for that page class; it does not inherit
the base slot's contents.

```toml
[design.page]
header_offset = "17mm"
footer_offset = "10mm"

[design.page.header.first]
image = { src = "assets/logo.png", width = "50mm" }
lines = ["Example Institute"]
color = "accent"

[design.page.header.rest]
lines = ["Example Institute | Correspondence"]
size = "10pt"

[design.page.footer]
rule = true
lines = ["Page {page} of {pages}"]
```

Without a footer of your own, every output prints the page number, small and
centred, at the foot of each page; the HTML page on screen, being one long
page, shows none. A footer you declare replaces it whole, and
an empty furniture table clears an inherited slot. An unset `header_offset` or
`footer_offset` is half of that side's margin. HTML prints through
page margin boxes by default; `design.page.print = "fixed"` selects repeated fixed furniture.
Margin boxes flatten per-line styling to the slot's styling; screen HTML,
Typst and Word support per-line weight, italic, size and color.
`[design.page.background]` adds a full-page picture behind the content of page
one, or of every page with `pages = "all"`, in all three outputs; the
[configuration reference](configuration.md#page-background) lists its keys.

Design sources merge over the built-in design: parent theme first, then child
theme, project settings and document front matter. Tables merge by key; lists
replace. Resource paths are relative to the file declaring them, before
merging. Theme resources must stay inside their theme. Font and image changes
rebuild every affected output.

| Existing customization | How it interacts with design |
|---|---|
| HTML theme CSS | Token overrides win, and theme rules win over values only the built-in design sets. A value your `[design]` declares wins over a plain theme rule for the same element, and a more specific theme rule wins over it; dark-mode theme rules still apply. |
| Typst PDF template | A template delegating to `writer-doc` receives design defaults; explicit arguments and later rules win. |
| Word reference document | Existing styles and the body section, including referenced headers and footers, win. Missing styles can use generated definitions. |

A font family can be a string or a table with `family` and `files`. HTML emits
font-face rules and copies or embeds the files. PDF loads those files into its
font book. Word selects fonts by family name and does not embed the files, so
readers need the fonts installed. When writer can read the family's files, a
style's `weight` gives Word the face of that weight by its own name, such as
`Source Sans 3 SemiBold`, which readers need installed too; otherwise Word
uses bold from weight 600 up. A role you leave unset keeps the built-in
family, and `heading` follows your `body` until you set it.

Inspect, validate and package a design with:

```sh
writer dump --design letter.md
writer check letter.md --target html,pdf,docx
writer eject theme portable-theme --design letter.md
```

`dump --design` prints resolved points, colors and absolute paths, built-in
values included; `dump --design --defaults` also says where each value comes
from. Ejection copies referenced resources under `assets/design/` and rewrites
paths. `check` reports missing font files and images. For Markdown and
notebooks, it also reports unavailable PDF font families, unused styles, divs
whose names select more than one style, and reference documents or templates
that shadow the design. An unavailable theme produces a warning when HTML is not
requested. Native Typst keeps its own styling authority and receives only design
resource checks. Missing resources and malformed design values fail a build.

See the [configuration reference](configuration.md#design) for all keys and
the [letter example](../../examples/letter/README.md) for a complete project.

## Extend the HTML theme

A small child theme usually needs only two files:

```text
theme/
  theme.toml
  styles/custom.css
```

In `theme/theme.toml`:

```toml
name = "my-report"
extends = "default"

[styles]
entries = ["styles/custom.css"]

[design.colors]
link = "#275b4c"
```

The theme's `[design]` reaches every format. Keep CSS for what only the web
page has, such as the dark color scheme. In `theme/styles/custom.css`:

```css
@media (prefers-color-scheme: dark) {
    :root { --w-link: #9bd2bd; }
}
```

Select the directory in `writer.toml`:

```toml
[html]
theme = "theme"
```

Child entries load after inherited entries. Their resource URLs resolve
relative to their own files. Use CSS entries; SCSS is not supported. The
[default theme reference](../../assets/themes/default/README.md) lists its
tested tokens and classes, including print behavior.

Override an inherited template by writing the same relative filename under
`templates/`. To extend the page shell, a child
`theme/templates/document.html` can use:

```jinja
{% extends "@default/document.html" %}
{% block body_end %}<footer>Published with writer.</footer>{% endblock %}
```

A replacement page must render `html.main` exactly once. Preserve its
`data-writer-document` root, math initialization and live-reload helper.
Only that document root is patched during preview; a custom TOC placed
outside it will remain stale until a full reload. Inspect available data with
`writer dump document.md --context`.

To copy the entire built-in theme instead of extending it:

```sh
writer eject theme full-theme
writer build document.md --theme full-theme
```

The copied theme keeps its original root-theme name and files. The destination
must not already exist, even as an empty directory. Its `theme.toml` ends with
every `[design]` setting as a comment, each with an example and what it
changes; uncomment the ones you need. `writer dump --design --defaults
document.md` lists the built-in value of each.

## Generated Typst PDF template

```sh
writer eject typst-template report-template.typ
```

The command prints the configuration to select the file:

```toml
[pdf]
template = "report-template.typ"
```

This template applies to PDF generated from Markdown or notebooks. The look
comes from `[design]`; the template holds what the design has no key for, and
overrides for the PDF alone. The exported file is the smallest such template:

```typst
#import "@writer/doc:0.7.0" as base

#let writer-doc(..args, body) = {
    let theme = base.design-tokens(..args)
    show: base.writer-doc.with(..args)

    // Rules written here override the package and the design key by key.
    show heading: set text(fill: rgb("#1a3a8a"))
    body
}
```

The order matters. A `set` or `show` rule written after `show:
base.writer-doc.with(..args)` wins over the design for the properties it
sets and leaves the others alone: the rule above changes the heading colour
and keeps the size, weight and spacing of the theme's `Heading 1`. A rule
written before that line loses to the design.

`theme` is the design as Typst values, so a rule can name a colour or a
margin instead of repeating it: `theme.colors.accent`, `theme.fonts.heading`,
`theme.text.size`, `theme.page.margin.top`. An unset key is `none`.
`base.style-tokens(theme, "Title")` returns one named style; its `text` field
holds the arguments that give `text(..)` the style's font, size, weight and
colour.

`title-block` replaces the built-in title block: `none` draws nothing, and a
function receives the document's metadata and the theme. This template draws
a cover page from the theme's `Title` and `Subtitle` styles, gives tables a
header row in the accent colour and sets second-level headings in italics in
the PDF only:

```typst
#import "@writer/doc:0.7.0" as base

#let cover(meta, theme) = {
    let face(name) = base.style-tokens(theme, name).text
    v(60mm)
    if meta.title != none { text(..face("Title"), meta.title) }
    if meta.subtitle != none {
        v(6mm)
        text(..face("Subtitle"), meta.subtitle)
    }
    pagebreak(weak: true)
}

#let writer-doc(..args, body) = {
    let theme = base.design-tokens(..args)
    show: base.writer-doc.with(..args, title-block: cover)

    set table(fill: (x, y) => if y == 0 { theme.colors.accent })
    show table.cell.where(y: 0): set text(fill: white, weight: "bold")
    show heading.where(level: 2): set text(style: "italic")
    body
}
```

If your theme was tuned in Word and an older template carried the PDF's look,
three things follow the design's named styles, which the built-in design always
declares: the space around headings and contents entries, the text and padding
of table cells (`Compact`) and the line height of header and footer lines
(`Header`, `Footer`). To keep a value for the PDF alone, write the rule after
the `writer-doc` line, for example
`show heading.where(level: 1): set block(above: 2em, below: 1em)`.

`writer-doc` builds lines and spaces as Word does ([body
text](configuration.md#body-text)), from the built-in design when nothing else
is given, and a template's own rules meet that layout:

- A line's top edge is the font's ascent instead of its cap height. Text that
  a template places against the top of a line or of the page sits lower by
  the difference, 2.6 pt at 11 pt Libertinus Serif. A cover or another page
  that the template draws itself gets Typst's edges back by starting with
  `set text(top-edge: "cap-height", bottom-edge: "baseline")` and `set
  par(leading: 0.65em)`.
- Typst's leading is zero. `set par(leading: 4pt)` after the `writer-doc`
  line adds 4 pt between the line boxes; to change the line pitch, set
  `text.line_height` in the design or pass `leading:` to `writer-doc`.
- Footnotes and display equations have rules of their own, which that `set
  par(leading: ..)` does not reach. A footnote's lines are line boxes at the
  note's size: `show footnote.entry: set par(leading: 2pt)` after the
  `writer-doc` line adds 2 pt between them, and `set footnote.entry(gap:
  1em)` sets the space between two notes. The rows of a display equation
  keep the leading they had before, the line pitch less the cap height:
  `show math.equation.where(block: true): set par(leading: 1em)` sets
  another.
- `set par(spacing: 8pt)` after the `writer-doc` line sets the paragraph
  spacing, measured between line boxes.
- A first-line indent needs `all: true`, as in `set par(first-line-indent:
  (amount: 1em, all: true))`. Typst indents only a paragraph that directly
  follows another one, and the package ends every paragraph with an invisible
  block that carries its spacing.
- The first block of the document keeps its `space_before` at the top of the
  first page. A template that added a `v(..)` there for that removes it.
- Lists follow `[design.lists]` ([lists](configuration.md#lists)): the
  package sets `list.marker` to the design's bullets, each right-aligned in a
  box `indent - marker_gap` wide, and `enum.numbering` to a function that
  sets the number the same way. A template's own `set enum(numbering: "a)")`
  after the `writer-doc` line replaces that function, so its numbers start
  at the list's edge instead of ending `marker_gap` before the text. A
  `set list(marker: ..)` of its own replaces the design's bullets, and Typst
  cycles it by the depth of bulleted lists alone. A task list (items that
  start with `☐` or `☒`) is shown as an `enum` whose numbers are the boxes.

A native Typst document applies its own show rule in source and ignores this
setting with a warning.

## Portable Typst packages

```sh
writer eject typst-package typst-packages
```

The directory contains versioned `writer/doc` and `preview/mitex` packages.
Configure a local root under `[typst] package_paths`, or pass that root to an
external Typst compiler's package-path option. Writer already has its own
copies embedded; ejection is useful for external source compilation.

An exported source tree (`writer build document.md --to typst`) imports the
package version it was generated with, so eject the packages with the same
Writer. A design that declares font files also ships them in the export's
`fonts/` directory, which Typst only reads through `--font-path`:

```sh
typst compile --font-path dist/document_assets/fonts --package-path typst-packages dist/document.typ
```

A project without `[design.fonts]` files has no `fonts/` directory and needs
no `--font-path`. Typst's command line scans the installed fonts unless you
pass `--ignore-system-fonts`, the counterpart of `[pdf] system_fonts = false`.

`writer eject typst-package typst-packages --install` selects Typst's platform
data directory instead of the supplied destination. The directory argument
is still required by the command syntax. Inspect the printed destination and
configuration before using a system-wide workflow.

## Word styles and page setup

```sh
writer eject docx-reference reference.docx
```

Open the result in Word and edit the named styles you want to change. It
demonstrates the styles writer uses. Keep their names so writer can match
them, and save the document. Select it with:

```toml
[docx]
reference_doc = "reference.docx"
```

The reference supplies styles, page setup and supported header/footer/theme
parts. Its sample body is not copied into your report. See the
[Word output](outputs.md#word) notes about equations and fields.

## LaTeX template

```sh
writer eject latex-template writer-template.tex
```

Select it with `[latex] template = "writer-template.tex"`, or use the build
flag `--latex-template`. The template uses a TeX-friendly Jinja syntax:

```tex
\documentclass{article}
\VAR{preamble}
\begin{document}
\VAR{body}
\end{document}
```

Both `\VAR{preamble}` and `\VAR{body}` are required. The preamble slot
contains generated definitions and packages needed by the chosen body. It
does not take over a custom template's citation-family packages or decide
where that template prints its bibliography.

The ejected sample includes compatible citation setup. If you use a minimal
template like the one above with citations, select `cite = "plain"` and
`emit_bibliography = true` under `[latex]`, or add the appropriate citation
packages and bibliography command yourself. Avoid printing the bibliography
twice when combining template and body settings.

The sample reads the design through `\VAR{design...}`: `design.geometry` for
the geometry package (paper and margins in `mm`); `design.size` and
`design.baselineskip`, bare numbers the sample follows with `bp` (the
design's points), and `design.parskip`, which already ends in `bp`, for the
body text; `design.fonts` for the families, `design.font_files` for
loading the built-in fonts from TeX Live's files when XeLaTeX cannot find
them by name, and `design.colors` and `design.callouts` as hex values for
xcolor. The sample defines them as `writertext`, `writermuted`,
`writeraccent`, `writerlink`, `writerborder`, `writererror` and
`writercallout<kind>`; hyperref's links take `writerlink`, while contents
entries and footnote marks keep `writertext`, and an unresolved reference is
set in `writererror`, which falls back to the text's color in a template that
does not define it. `labels` holds the caption, contents, abstract and
bibliography names for the document's language; the sample sets them when
the document begins, so rename a caption in that `\AtBeginDocument` block
rather than earlier in the preamble. `description` holds the front matter's
description, and `pdf` the title, author names, description and keywords
for the PDF's metadata. A template that ignores them keeps its own look.

Title, author, `description`, `labels`, `pdf` and `design.fonts` are already
escaped for LaTeX; do not pass them through `tex`. Escape custom text
variables with `tex`, such as `\VAR{vars.venue | tex}`; raw template text is
your responsibility. `[latex] engine` chooses source-generation and Unicode
rules, so compile using the matching TeX engine. Writer never invokes it.

The [LaTeX template example](../../examples/latex-template/README.md) changes
colors, a code token macro and a custom venue line while preserving the
sample's template contract.

## Resource destinations

Ejection refuses existing destination files. Package ejection can preserve
unrelated files in a package root, but refuses its selected version paths.
Use new names instead of expecting an overwrite flag. Configuration snippets
go to stdout, including in quiet mode; human status goes to stderr.
