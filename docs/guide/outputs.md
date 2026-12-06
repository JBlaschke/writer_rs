# Choosing outputs

Choose one target or a comma-separated list:

```sh
writer build document.md --to html,pdf,docx,latex,typst
```

The default is HTML for Markdown and notebooks, and PDF for native Typst.
`writer.toml` can change those defaults. A mixed build shares document
preparation, then builds each requested target. A target failure can leave
successful outputs from the other targets; the command still exits with an
error. An invalid source, configuration or configured bibliography can fail
preparation before targets run.

## Files and destinations

By default, outputs go in `dist` next to the source. An `out_dir` configured
in `writer.toml` is relative to that configuration file.

| Target | Output for `document.md` |
|---|---|
| HTML | `dist/document.html` |
| HTML site | `dist/document/index.html` and `dist/document/assets/` |
| PDF | `dist/document.pdf` |
| Word | `dist/document.docx` |
| LaTeX | `dist/document.tex` and resources in `dist/document_assets/` |
| Typst source | `dist/document.typ`, resources in `dist/document_assets/` and materialized include parts beside the main source |

With one target, `-o` names the output file; for an HTML site it names the site
directory. With several targets, it names the output directory:

```sh
writer build document.md --to pdf -o report.pdf
writer build document.md --to html,docx -o publication
writer build document.md --site -o website
```

Source-export resource directories sit beside the named source file. Keep the
source, its resource directory and any include parts together when moving an
export. Writer refuses output paths that would replace input resources.

## HTML

The default standalone HTML keeps the built-in theme, document images and
required math resources in one file. Open it from disk or publish it on a web
server. User-written links, custom styles and raw HTML can still reference
external resources.

Use `--site` for separate assets and `--standalone` to override a site setting.
The design sets HTML's fonts, sizes, spaces, colors and page on screen and in
print, as it does the PDF's and Word's, and the theme's CSS can change what the
built-in design sets ([built-in design](built-in-design.md)). The browser's
print view breaks lines and pages itself; the PDF target uses Typst for
typesetting. A printed page keeps the design's colors and link underlines and
shows a link's text only; `[design.links] print_url = true` appends an external
link's address after it ([links](configuration.md#links)).
The printed page also fills the whole sheet, margins included, with
`colors.background` and prints the design's header and footer. Without a footer
of your own that is the page number at the foot of every page, which the screen
view does not show
([page geometry](configuration.md#page-geometry-and-furniture-slots)).
After a `:::pagebreak`, the printed page starts with the next block without
the space above it, as the PDF and Word do. A page break at the very end of the
document makes no empty page in any output
([page breaks](authoring.md#page-breaks)).

## PDF

Writer embeds the Typst compiler and fonts. Markdown and notebook documents
become generated Typst; a native Typst input compiles its original source.
The native path supports the full Typst language. Other outputs from that same
file use the [structured subset](typst.md).

System font discovery is enabled by default. To make builds independent of
installed fonts and pin the compiler time, use a project configuration such as:

```toml
[pdf]
system_fonts = false
allow_packages = false
timestamp = "2026-10-29T12:00:00Z"
```

The timestamp can otherwise come from the document date or
`SOURCE_DATE_EPOCH`. Embedded packages work offline; external package downloads
require an explicit opt-in. Font discovery is cached for the session.

The design, writer's built-in one with your `[design]` keys over it, supplies
PDF font families, body size and line height, paragraph gaps, colors, page
geometry, paragraph styles and page furniture.
The bundled `writer-doc` reads resolved values through the `writer-design`
compiler input. Named styles that carry a Word style name, such as
`Heading 1`, `Title` or `toc 2`, style the same elements here as in Word,
and lines and the spaces between blocks are built as Word builds them
([body text](configuration.md#body-text)). A custom template receives all of
this when it delegates to `writer-doc`; explicit arguments win, and so do
Typst rules placed after the `writer-doc` call ([PDF
template](customization.md#generated-typst-pdf-template)).
Links and resolved cross-references are in the design's link color and
underlined at the body font's own thickness and position, as in Word and
HTML; unresolved references and citations, `[?label]`, are in its error
color. `[design.links] underline = false` drops the underline in all three.
Contents entries keep the text color, and footnote markers, the title block's
email and the page furniture's links keep their own look.
Declared font files load after `pdf.font_paths` and before system fonts.
Design font and image changes are content inputs and rebuild retained sessions;
other font discovery remains cached until the session restarts.

## Word

Word output preserves editable paragraphs, lists, tables, code and supported
equations. Equations use OMML by default; a conversion that cannot preserve an
equation falls back to an image and produces a finding. Set `[docx] math =
"image"` to request equation images throughout.

Writer supplies named styles and field values for captions and references.
Word may update fields and TOC page numbers when opening the file, depending
on its settings. A reference document supplies styles and page setup; it is
not a body template. See [customization](customization.md) for editing it.

Without a reference document, the design generates Word font names, paragraph
spacing, named styles, page geometry and header/footer parts. A named style
that matches a built-in Word style name, such as `Heading 1` or `toc 2`,
restyles that style in place and keeps the properties it does not set.
First-page furniture can differ from the continuation pages, and a page
background is a behind-text picture anchored in the header. A page color from
`colors.background` is drawn the same way, as a page-sized picture of the
color behind every page; white draws none.
Font files are not embedded; Word selects the declared family by name.

Word gets the document's language with its main region when `lang` names only
a language, so `de` becomes `de-DE` and `en` becomes `en-US`: Word for Mac
hyphenates German only under a region. Give the region yourself, such as
`de-AT`, to choose another. Inline code, code blocks, links, cross-references
and the table of contents never hyphenate, and a justified document leaves
code lines at their start and never justifies headings or the table of
contents, in Word as in the PDF and HTML. Word has not yet been checked by
hand with these settings for links, headings and the table of contents, so a
line end there may still differ. In a right-to-left language each run of
Word's text carries its direction, so mixed text reads in the same order as in
the PDF and HTML, inline code stays left to right, quote and callout bars
stand at the start of the line, and the header and footer stay on the sides
the PDF puts them.

`[design.page] columns` sets the body in two or more columns, with the title
block, an optional lead section and each figure across the full width. See
[columns in Word](configuration.md#columns-in-word).
A named style's `frame` floats its divs in a Word frame, for example beside
the title. See [frames in Word](configuration.md#frames-in-word).

A reference document's existing style definitions and body-level section,
including its referenced headers and footers, take precedence. Missing styles
can use the design's generated definitions, and a reference without a body
section can use the generated page setup. `check --target docx` reports
`design-shadowed` for Markdown/notebook inputs when a reference explains why
design settings do not appear.

A `:::pagebreak` before a paragraph or heading becomes that paragraph's
page-break-before property, which Word ignores when the paragraph already
starts a page. Content that exactly fills the page before the break, such as
a table of contents, therefore never leaves a blank page. Before a table,
figure, code block or list the break stays a paragraph holding a page break,
and so does a break that opens the document, before any title or shown block:
Word then starts with a blank page, as the PDF and printed HTML do.
A break with nothing shown after it, or one inside a list, quote or other
container, never reaches Word
([page breaks](authoring.md#page-breaks)). A captioned table or code listing,
or a definition list, at the very start of a quote, or of a div whose style
sets a space above, keeps its caption's or first term's space above in Word,
and in such a div takes none of the div's own space. The PDF and HTML start
the quote or the div with the container's own space.

## LaTeX source

```sh
writer build document.md --to latex
```

Writer emits a complete `.tex` source with its template. It copies local
image resources, converts SVG/GIF/WebP images to PDF, and copies supported
`.bib` sources into the sidecar directory. Hayagriva YAML bibliographies can
resolve citations for other formats but cannot be exported as LaTeX BibTeX
resources.

Compile from the output directory so its relative resource paths resolve:

```sh
cd dist
latexmk -pdf -interaction=nonstopmode -halt-on-error document.tex
```

This separate step needs a TeX installation and latexmk. Writer itself never
runs a TeX engine. `[latex] engine` selects source-generation and Unicode
policies; choose a matching engine when compiling. Custom templates own their
citation packages and bibliography placement. The
[template example](../../examples/latex-template/README.md) demonstrates the
required slots and safe custom text.

The sample template takes the text size, line height, paragraph spacing, fonts,
paper, margins and colors from the
[design](customization.md#cross-format-design), the built-in one included. It
names figures, tables, listings, the contents, the abstract and the bibliography
in the document's language, lists the bibliography in the contents as the other
outputs do, and writes the title, authors, description, keywords and language
into the PDF's metadata. A page break that opens the document makes no blank
first page in LaTeX, which starts no page that holds nothing. Images without a
width or height take the natural size the other formats give them, no wider than
the line. Headings, captions, lists, code, tables and callouts keep LaTeX's own
look. XeLaTeX and LuaLaTeX use the design's fonts when they find them installed
under their family names, and take Libertinus Serif and DejaVu Sans Mono, the
built-in fonts, from TeX Live's own files otherwise; pdfLaTeX has packages for
those two only. Otherwise Latin Modern stands in, and font files listed in the
design are not loaded.

To inspect source without copying resources, use `writer dump document.md
--latex`. Its stdout is the exact template result, including its final newline
policy; diagnostics go to stderr. A dumped file can reference resources that
have not been materialized, so use `build` for a portable export.

## Typst source

```sh
writer build document.md --to typst
```

This exports generated source, resource files and materialized Markdown or
notebook include parts. It also copies configured bibliography, path-valued
CSL and custom template resources as needed by the export. The main file uses
relative paths into that output bundle.

Every export carries the resolved design, the built-in one included:
`<stem>_assets/writer-design.json`, its header, footer and background images
beside the other assets, and its declared font files under
`<stem>_assets/fonts/`. The main file passes that JSON to `writer-doc`, so the
bundle renders the same fonts, colours, margins and named styles without any
compiler input.

The exported source uses the bundled document package. To use it in an
external Typst installation, supply the corresponding package files through
a local package root, and point Typst at the copied fonts:

```sh
typst compile --font-path dist/document_assets/fonts --package-path typst-packages dist/document.typ
```

Typst's command line reads font files only through `--font-path`; leave it
out and the declared families fall back to whatever is installed. It scans
the installed fonts by default; `--ignore-system-fonts` is the counterpart of
`[pdf] system_fonts = false`. See
[customization](customization.md#portable-typst-packages) for the package
root. Writer's own PDF build already has those packages and fonts.

`writer dump document.md --typst` prints generated source without exporting
the bundle. `--to typst` rejects a source that is already Typst; keep that
original file as its source document.
