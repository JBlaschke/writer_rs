writer 0.5.1 fixes two image bugs. A Word build no longer fails on an
image whose path ends in a query or fragment, and an image given both a
width and a height now fills exactly that box in every output. Projects
need no changes, and the bundled Typst package stays at `@writer/doc`
0.7.0.

## Changes

- **Image paths with a query or fragment in Word.** A local image such as
  `![Plot](plot.png#v2)` or `![Plot](plot.png?v=2)` failed the Word build
  with "unknown asset id". HTML, the PDF and LaTeX already ignored the
  suffix, and now Word does too. A picture used both with and without a
  suffix is stored in the Word file once.
- **Images with both a width and a height.** Such an image now fills
  exactly that box in the web page, the PDF, Word and LaTeX, stretched
  where the box's proportions differ from the image's, as pandoc does.
  In 0.5.0 the PDF scaled the image to cover the box and cropped what
  stuck out, and the web page drew an SVG at its own proportions inside
  the box. Word, LaTeX and raster images on the web page already
  stretched. Typst exports (`--to typst`) now pass `fit: "stretch"`. To
  keep an image's shape, give only one of `width` and `height`. See
  [figures](https://jblaschke.github.io/writer_rs/guide/authoring.html#figures-tables-equations-and-code).
- **Compatibility.** A PDF figure that relied on the crop now shows the
  whole image, distorted where the proportions differ. The PDF of a
  native `.typ` document is compiled by Typst as written, so its
  `image(.., width: .., height: ..)` still covers and crops unless it
  passes `fit: "stretch"`, while its web page and Word file stretch. On
  the web page, an SVG with neither a `viewBox` nor a fixed `width` and
  `height` has no proportions to stretch: browsers draw it at its own
  size, cropped to the box.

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
