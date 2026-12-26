writer 0.5.2 fixes how an SVG without a size of its own is measured and
drawn. Such an image now has the same size in every output, its text
included, scales on the web page as it does in the PDF, and no longer
fills the build log with font warnings. Projects need no changes, and
the bundled Typst package stays at `@writer/doc` 0.7.0.

## Changes

- **SVGs without a size of their own.** An SVG with neither a `viewBox`
  nor a fixed `width` and `height` is as large as its drawing. writer
  now measures that drawing with its text, set in the PDF's fonts, so
  the web page, Word and LaTeX give the image the size the PDF draws it
  at. In 0.5.1 the measure left the text out, and every build warned
  `No match for '…' font-family` for each run of text in such an SVG.
  Those warnings are gone.
- **On the web page.** A browser gives such an SVG no proportions, so in
  0.5.1 the drawing appeared unscaled and cropped to the image's box.
  The image now carries the view the PDF draws it in, so it scales with
  its box, in a narrow column too. The same holds for an SVG logo in a
  header or footer and for an SVG page background. With both a `width`
  and a `height` it is stretched to that box, like every other image
  since 0.5.1, which removes the exception the 0.5.1 notes listed.
- **SVG text in Word and LaTeX.** The picture Word falls back to and the
  PDF the LaTeX export includes for an SVG now set text that names no
  available font in the document's body font, as the PDF does.
- **Compatibility.** On the web page, in Word and in LaTeX, an SVG
  without a size of its own that holds text can come out larger than in
  0.5.1: it now has the size the PDF always gave it. Two limits remain.
  Such an image inside a block with a font of its own, such as a
  heading, is measured in the body font. And on the web page, one whose
  path ends in a fragment of its own (`drawing.svg#layer`) gets no
  view, so browsers still draw it unscaled and cropped.

## Downloads

One archive per platform: macOS (Apple silicon and Intel), Linux (x86_64 and
arm64, glibc) and Windows (x64 and arm64). Each holds the `writer` binary,
the MIT license and the notices of every embedded asset and linked crate.
Check a download against `SHA256SUMS`, unpack it and put `writer` on your
`PATH`.

The binaries are not signed or notarized. On macOS, remove the quarantine
mark of a browser download with `xattr -d com.apple.quarantine writer`.

The web page, PDF and Word outputs need nothing else at run time. Compiling
the LaTeX export needs a separate TeX installation. Chrome-based PDF is not
supported yet; the embedded Typst path needs no browser.

Read the [user guide](https://jblaschke.github.io/writer_rs/guide/) or start
with the [examples](https://jblaschke.github.io/writer_rs/#examples).
