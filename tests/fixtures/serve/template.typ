// Serve fixture: template edits rebuild pages while the web view is skipped.
#import "@writer/doc:0.7.0" as base

// Rules after the package's override the design (layer 0 colours headings).
#let writer-doc(..args, body) = {
    show: base.writer-doc.with(..args)
    show heading: set text(fill: rgb("#1a3a8a"))
    body
}
