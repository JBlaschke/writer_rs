//! Links, references and the palette in every format (T111; R13 D20 to
//! D23, §3.4 M8): one small document with a caption, a quotation, a link, a
//! resolved and an unresolved reference, a footnote, the contents and an
//! author's email, built under case (b)'s colours (`tests/xfmt/case-b.toml`),
//! and smaller ones for contents entries, code links, math and code blocks.

use std::collections::BTreeSet;
use std::io::{Cursor, Read};
use std::path::Path;

use base64::Engine;
use writer::config::Target;
use writer::pipeline::{self, BuildOptions, WorldSlot};

const DOCUMENT: &str = concat!(
    "---\ntitle: Links\nauthor:\n  - name: Ada Lovelace\n",
    "    email: ada@example.org\n---\n\n",
    "# Introduction {#sec-intro}\n\n",
    "See [the site](https://example.org) and @sec-intro, then ",
    "@sec-missing.[^1]\n\n",
    "> A quotation.\n\n",
    "![A caption.](pic.png){#fig-pic}\n\n",
    "[^1]: The note.\n\n",
    "# Second section\n\nMore text.\n",
);

/// Case (b)'s colours: text, muted, accent and link.
const CASE_B: &str = concat!(
    "[design.colors]\ntext = \"#242424\"\nmuted = \"#575757\"\n",
    "accent = \"#a96d4b\"\nlink = \"#a96d4b\"\n",
);

/// The outputs of one build.
struct Outputs {
    html: String,
    docx: Vec<u8>,
    styles: String,
    document: String,
    typst: String,
    latex: String,
    pdf: Vec<u8>,
}

/// [`DOCUMENT`] in every format under `design`, appended to `writer.toml`.
fn build(design: &str) -> Outputs {
    build_document(DOCUMENT, design)
}

fn build_document(document: &str, design: &str) -> Outputs {
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("doc.md");
    std::fs::write(&input, document).unwrap();
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/typ/image.png"),
        root.path().join("pic.png"),
    )
    .unwrap();
    std::fs::write(
        root.path().join("writer.toml"),
        format!(
            "[document]\ntoc = true\n\n[html]\nstandalone = true\n\n\
             [pdf]\nsystem_fonts = false\n\n{design}"
        ),
    )
    .unwrap();
    let report = pipeline::build_targets(
        &BuildOptions::new(&input),
        &[
            Target::Html,
            Target::Docx,
            Target::Typst,
            Target::Latex,
            Target::Pdf,
        ],
        &mut WorldSlot::new(),
    );
    assert!(report.prepared.is_ok());
    for result in &report.targets {
        assert!(result.written.is_ok(), "{:?}", result.written);
    }
    let read = |name: &str| {
        std::fs::read_to_string(root.path().join("dist").join(name)).unwrap()
    };
    let docx = std::fs::read(root.path().join("dist/doc.docx")).unwrap();
    Outputs {
        html: read("doc.html"),
        styles: part(&docx, "word/styles.xml"),
        document: part(&docx, "word/document.xml"),
        docx,
        typst: read("doc.typ"),
        latex: read("doc.tex"),
        pdf: std::fs::read(root.path().join("dist/doc.pdf")).unwrap(),
    }
}

/// The PDF of a Typst `source`, built with layer 0's design and `design`.
fn build_typst_pdf(source: &str, design: &str) -> Vec<u8> {
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("doc.typ");
    std::fs::write(&input, source).unwrap();
    std::fs::write(
        root.path().join("writer.toml"),
        format!("[pdf]\nsystem_fonts = false\n\n{design}"),
    )
    .unwrap();
    let report = pipeline::build_targets(
        &BuildOptions::new(&input),
        &[Target::Pdf],
        &mut WorldSlot::new(),
    );
    assert!(report.prepared.is_ok());
    for result in &report.targets {
        assert!(result.written.is_ok(), "{:?}", result.written);
    }
    std::fs::read(root.path().join("dist/doc.pdf")).unwrap()
}

fn part(bytes: &[u8], name: &str) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut text = String::new();
    archive.by_name(name).unwrap().read_to_string(&mut text).unwrap();
    text
}

/// One Word style's definition.
fn style<'a>(styles: &'a str, id: &str) -> &'a str {
    let start = styles
        .find(&format!("w:styleId=\"{id}\""))
        .unwrap_or_else(|| panic!("no {id} style"));
    let start = styles[..start].rfind("<w:style ").unwrap();
    let end = start + styles[start..].find("</w:style>").unwrap();
    &styles[start..end]
}

/// The PDF's fill and stroke colours as `RRGGBB`, and the stroke widths
/// of each stroke colour, from Typst's content streams (`r g b scn`).
struct Paint {
    fills: BTreeSet<String>,
    strokes: Vec<(String, f64)>,
}

fn paint(pdf: &[u8]) -> Paint {
    let colour = regex::Regex::new(
        r"([\d.]+) ([\d.]+) ([\d.]+) (scn|SCN)|([\d.]+) w\b|\b(S)\b",
    )
    .unwrap();
    let mut fills = BTreeSet::new();
    let mut strokes = Vec::new();
    for content in streams(pdf) {
        let mut stroke = String::new();
        let mut width = 1.0;
        for caps in colour.captures_iter(&content) {
            if let Some(op) = caps.get(4) {
                let hex = (1..=3)
                    .map(|i| {
                        let value: f64 = caps[i].parse().unwrap();
                        format!("{:02X}", (value * 255.0).round() as u8)
                    })
                    .collect::<String>();
                if op.as_str() == "scn" {
                    fills.insert(hex);
                } else {
                    stroke = hex;
                }
            } else if let Some(value) = caps.get(5) {
                width = value.as_str().parse().unwrap();
            } else {
                strokes.push((stroke.clone(), width));
            }
        }
    }
    Paint { fills, strokes }
}

/// The PDF's Flate streams, inflated.
fn streams(pdf: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(start) = find(&pdf[at..], b"stream\n").map(|i| at + i + 7) {
        let Some(end) = find(&pdf[start..], b"endstream").map(|i| start + i)
        else {
            break;
        };
        let mut text = Vec::new();
        let mut decoder = flate2::read::ZlibDecoder::new(&pdf[start..end]);
        if decoder.read_to_end(&mut text).is_ok() {
            found.push(String::from_utf8_lossy(&text).into_owned());
        }
        at = end + b"endstream".len();
    }
    found
}

/// The font size and fill colour (`RRGGBB`) of each text run the PDF shows.
fn text_runs(pdf: &[u8]) -> Vec<(f64, String)> {
    let token = regex::Regex::new(
        r"([\d.]+) ([\d.]+) ([\d.]+) scn|/\S+ ([\d.]+) Tf|\b(TJ|Tj)\b",
    )
    .unwrap();
    let mut runs = Vec::new();
    for content in streams(pdf) {
        let mut fill = String::new();
        let mut size = 0.0;
        for caps in token.captures_iter(&content) {
            if caps.get(1).is_some() {
                fill = (1..=3)
                    .map(|i| {
                        let value: f64 = caps[i].parse().unwrap();
                        format!("{:02X}", (value * 255.0).round() as u8)
                    })
                    .collect();
            } else if let Some(value) = caps.get(4) {
                size = value.as_str().parse().unwrap();
            } else {
                runs.push((size, fill.clone()));
            }
        }
    }
    runs
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

#[test]
fn case_b_colours_reach_word_html_and_pdf() {
    let out = build(CASE_B);
    // Word: the muted quotation and caption, the link colour on Hyperlink.
    assert!(style(&out.styles, "BlockText").contains("w:val=\"575757\""));
    assert!(style(&out.styles, "Caption").contains("w:val=\"575757\""));
    assert!(style(&out.styles, "Hyperlink").contains("w:val=\"A96D4B\""));
    // HTML: the tokens the rules use.
    assert!(out.html.contains("--w-muted:#575757"));
    assert!(out.html.contains("--w-link:#a96d4b"));
    // PDF: the caption's muted text and the link's colour.
    let paint = paint(&out.pdf);
    assert!(paint.fills.contains("575757"), "{:?}", paint.fills);
    assert!(paint.fills.contains("A96D4B"), "{:?}", paint.fills);
    assert!(paint.fills.contains("242424"), "{:?}", paint.fills);
}

#[test]
fn links_and_references_are_coloured_and_underlined() {
    let out = build(CASE_B);
    // Word: the Hyperlink style is underlined, and a resolved reference
    // takes it as a link does.
    let hyperlink = style(&out.styles, "Hyperlink");
    assert!(hyperlink.contains("<w:u w:val=\"single\"/>"), "{hyperlink}");
    let linked = out
        .document
        .matches("<w:rPr><w:rStyle w:val=\"Hyperlink\"/></w:rPr>")
        .count();
    assert_eq!(linked, 2, "the link and the resolved reference");
    // HTML: the built-in rule before the theme, solid, continuous and in
    // the body font's own metrics (Libertinus Serif: 0.058em, 0.04em).
    assert!(out.html.contains(concat!(
        ":where([data-writer-document]) a{color:var(--w-link);",
        "text-decoration-line:underline;text-decoration-style:solid;",
        "text-decoration-skip-ink:none;text-decoration-thickness:0.04em;",
        "text-underline-offset:0.058em}",
    )));
    assert!(out.html.contains("<a class=\"ref\" href=\"#sec-intro\">"));
    // Typst: the package's rules, and the PDF's strokes in the link colour
    // under the link and the reference, as thick as the font's line.
    assert!(out.typst.contains("#link(\"https://example.org\")[the site]"));
    let paint = paint(&out.pdf);
    let links: Vec<_> =
        paint.strokes.iter().filter(|(colour, _)| colour == "A96D4B").collect();
    assert_eq!(links.len(), 2, "{:?}", paint.strokes);
    assert!(links.iter().all(|(_, width)| (width - 0.44).abs() < 1e-3));
}

#[test]
fn unresolved_references_take_the_error_colour_in_every_format() {
    let out = build(CASE_B);
    // Word: the error colour, underlined like a link.
    assert!(out.document.contains(concat!(
        "<w:r><w:rPr><w:color w:val=\"CC0000\"/><w:u w:val=\"single\"/>",
        "</w:rPr><w:t xml:space=\"preserve\">[?sec-missing]</w:t></w:r>",
    )));
    // HTML: the placeholder's class and the built-in rule.
    assert!(out.html.contains(
        "<span class=\"unresolved-reference\">[?sec-missing]</span>"
    ));
    assert!(out.html.contains(concat!(
        ":where([data-writer-document]) .unresolved,",
        ":where([data-writer-document]) .unresolved-reference",
        "{color:var(--w-error);text-decoration-line:underline;",
    )));
    // Typst and the PDF: the package's function, filled and underlined.
    assert!(out.typst.contains("#writer-unresolved[\\[?sec-missing\\]]"));
    let paint = paint(&out.pdf);
    assert!(paint.fills.contains("CC0000"));
    assert!(paint.strokes.iter().any(|(colour, _)| colour == "CC0000"));
    // LaTeX: the colour alone (D22).
    assert!(out.latex.contains("\\definecolor{writererror}{HTML}{CC0000}"));
    assert!(out.latex.contains("\\textcolor{writererror}{{[}?sec-missing{]}}"));
    assert!(out.latex.contains("filecolor=writerlink,runcolor=writerlink"));
    assert!(out.latex.contains("\\definecolor{writerlink}{HTML}{A96D4B}"));
}

#[test]
fn contents_footnote_marks_and_the_email_keep_their_own_look() {
    let out = build(CASE_B);
    // Word: the contents' entries and the email have no Hyperlink style.
    let toc = out.document.find("PAGEREF").unwrap();
    let entry = out.document[..toc].rfind("<w:hyperlink").unwrap();
    assert!(!out.document[entry..toc].contains("Hyperlink"));
    let email = out.document.find("ada@example.org").unwrap();
    let run = out.document[..email].rfind("<w:r>").unwrap();
    assert!(!out.document[run..email].contains("Hyperlink"));
    // HTML: the text colour without a line, and their own colour.
    assert!(out.html.contains(
        ":where([data-writer-document]) .toc a\
         {color:var(--w-text);text-decoration-line:none}"
    ));
    assert!(out.html.contains(concat!(
        ":where([data-writer-document]) .footnote-ref a,",
        ":where([data-writer-document]) .footnote-back,",
        ":where([data-writer-document]) a[role=\"doc-biblioref\"]",
        "{color:inherit;text-decoration-line:none}",
    )));
    // The email keeps the title block's colour, as in Word and the PDF.
    assert!(out.html.contains(
        ":where([data-writer-document]) .author-email\
         {text-decoration-line:none}"
    ));
    assert!(!out.html.contains(".author-email{color:inherit"));
    // LaTeX: hyperref's link colour leaves the contents and the marks.
    assert!(out.latex.contains(
        "\\hypersetup{linkcolor=writertext}\\writer@tableofcontents"
    ));
    assert!(out.latex.contains(
        "\\renewcommand\\@makefnmark{{\\color{writertext}\\writer@makefnmark}}"
    ));
    // PDF: three underlines in any colour, as thick as Libertinus Serif's
    // at 11 pt (the link, the reference and the unresolved one): the two
    // contents entries, the footnote mark and the email have none.
    let paint = paint(&out.pdf);
    let lines = paint
        .strokes
        .iter()
        .filter(|(_, width)| (width - 0.44).abs() < 1e-3)
        .count();
    assert_eq!(lines, 3, "{:?}", paint.strokes);
}

#[test]
fn links_lose_their_underline_everywhere_when_it_is_off() {
    let out = build(&format!("{CASE_B}\n[design.links]\nunderline = false\n"));
    assert!(!style(&out.styles, "Hyperlink").contains("<w:u "));
    assert!(out.document.contains(concat!(
        "<w:r><w:rPr><w:color w:val=\"CC0000\"/></w:rPr>",
        "<w:t xml:space=\"preserve\">[?sec-missing]</w:t></w:r>",
    )));
    // The user's key comes after the theme (R13 D16); the colour stays
    // before it, with layer 0's.
    let layout = out.html.find("/* design: layout */").unwrap();
    assert!(out.html[layout..].contains(
        ":where([data-writer-document]) a{text-decoration-line:none}"
    ));
    assert!(
        out.html[..layout]
            .contains(":where([data-writer-document]) a{color:var(--w-link)}")
    );
    let paint = paint(&out.pdf);
    assert!(paint.fills.contains("A96D4B"));
    assert!(
        paint.strokes.iter().all(|(c, _)| c != "A96D4B" && c != "CC0000"),
        "{:?}",
        paint.strokes
    );
}

#[test]
fn printed_urls_follow_print_url() {
    let out = build(CASE_B);
    assert!(!out.html.contains("attr(href)"));
    let out = build(&format!("{CASE_B}\n[design.links]\nprint_url = true\n"));
    assert!(out.html.contains(concat!(
        "@media print{:where([data-writer-document]) a[href^=\"http\"]::after",
        "{content:\" (\" attr(href) \")\";font-size:85%}}",
    )));
}

/// The email's rules in HTML: its own, without a line, then the title
/// block's with the muted colour, both before the user's part, whoever set
/// `links.underline`, so the email stays muted as in Word and the PDF.
#[test]
fn the_email_keeps_the_title_block_colour_whoever_sets_the_underline() {
    for underline in ["true", "false"] {
        let design =
            format!("{CASE_B}\n[design.links]\nunderline = {underline}\n");
        let out = build(&design);
        let layout = out.html.find("/* design: layout */").unwrap();
        let own = out
            .html
            .find(
                ":where([data-writer-document]) .author-email\
                 {text-decoration-line:none}",
            )
            .unwrap();
        let block = out
            .html
            .find(":where([data-writer-document]) .author-email,")
            .unwrap();
        let muted = block + out.html[block..].find('}').unwrap();
        assert!(out.html[block..muted].contains("color:var(--w-muted)"));
        assert!(own < block && block < layout, "{own} {block} {layout}");
        assert!(!out.html.contains(".author-email{color:inherit"));
        // Word: the email's run is muted, without the Hyperlink style.
        let email = out.document.find("ada@example.org").unwrap();
        let run = out.document[..email].rfind("<w:r>").unwrap();
        assert!(out.document[run..email].contains("w:val=\"575757\""));
    }
}

/// A link, a reference or an unresolved reference in a heading keeps the
/// contents entry's look where the contents repeat the heading (D23).
#[test]
fn contents_entries_hold_links_and_references_without_their_look() {
    let out = build_document(
        concat!(
            "---\ntitle: Contents\n---\n\n",
            "# About [Typst](https://typst.app) {#sec-a}\n\nText.\n\n",
            "# See @sec-a again\n\n",
            "# Missing @sec-missing here\n",
        ),
        CASE_B,
    );
    // PDF: the body has no link, so link- or error-coloured text at the
    // body's 11 pt, or an 11 pt line, would be in the contents.
    let runs = text_runs(&out.pdf);
    assert!(runs.iter().any(|(size, fill)| *size == 11.0 && fill == "242424"));
    for colour in ["A96D4B", "CC0000"] {
        assert!(runs.iter().any(|(size, fill)| *size > 11.0 && fill == colour));
        assert!(
            !runs.iter().any(|(size, fill)| *size == 11.0 && fill == colour),
            "{colour} in the contents"
        );
    }
    let paint = paint(&out.pdf);
    assert!(
        paint.strokes.iter().all(|(_, width)| (width - 0.44).abs() > 1e-3),
        "{:?}",
        paint.strokes
    );
    // HTML: an unresolved reference in an entry takes the entry's look.
    assert!(out.html.contains(concat!(
        ":where([data-writer-document]) .toc .unresolved,",
        ":where([data-writer-document]) .toc .unresolved-reference",
        "{color:inherit;text-decoration-line:none}",
    )));
    // Word: the contents' cached entries are plain runs.
    let mut at = 0;
    let mut entries = 0;
    while let Some(found) = out.document[at..].find("PAGEREF") {
        let end = at + found;
        let start = out.document[..end].rfind("<w:hyperlink").unwrap();
        let entry = &out.document[start..end];
        assert!(!entry.contains("Hyperlink"), "{entry}");
        assert!(!entry.contains("<w:color "), "{entry}");
        assert!(!entry.contains("<w:u "), "{entry}");
        entries += 1;
        at = end + "PAGEREF".len();
    }
    assert_eq!(entries, 3);

    // A Typst source's reference, which `show ref` styles, as well.
    let pdf = build_typst_pdf(
        concat!(
            "#import \"@writer/doc:0.7.0\": *\n",
            "#show: writer-doc.with(title: [Contents], toc: true)\n",
            "#set heading(numbering: \"1.\")\n\n",
            "= About <sec-a>\n\nText.\n\n= See @sec-a again\n",
        ),
        CASE_B,
    );
    let runs = text_runs(&pdf);
    assert!(runs.iter().any(|(size, fill)| *size > 11.0 && fill == "A96D4B"));
    assert!(
        !runs.iter().any(|(size, fill)| *size == 11.0 && fill == "A96D4B"),
        "the link colour in the contents"
    );
}

/// Code in a link keeps the link's look in Word, where a run holds one
/// character style (D20).
#[test]
fn code_in_a_link_keeps_the_link_look_in_word() {
    let document = "A [`code`](https://example.org/code) link.\n";
    let out = build_document(document, CASE_B);
    assert!(out.document.contains(concat!(
        "<w:rPr><w:rStyle w:val=\"VerbatimChar\"/>",
        "<w:color w:val=\"A96D4B\"/><w:u w:val=\"single\"/></w:rPr>",
    )));
    let paint = paint(&out.pdf);
    assert!(paint.strokes.iter().any(|(colour, _)| colour == "A96D4B"));
    let out = build_document(
        document,
        &format!("{CASE_B}\n[design.links]\nunderline = false\n"),
    );
    assert!(out.document.contains(concat!(
        "<w:rPr><w:rStyle w:val=\"VerbatimChar\"/>",
        "<w:color w:val=\"A96D4B\"/></w:rPr>",
    )));
}

/// Math renditions take the design's text colour, not Typst's black.
#[test]
fn math_renditions_take_the_text_colour() {
    let out = build_document(
        "Inline $x^2 + 1$ math.\n",
        concat!(
            "[math]\nhtml = \"image\"\n\n[docx]\nmath = \"image\"\n\n",
            "[design.colors]\ntext = \"#123456\"\n",
        ),
    );
    let image =
        regex::Regex::new(r#"src="data:image/svg\+xml;base64,([^"]+)""#)
            .unwrap();
    let mut svgs = Vec::new();
    for caps in image.captures_iter(&out.html) {
        let engine = base64::engine::general_purpose::STANDARD;
        svgs.push(String::from_utf8(engine.decode(&caps[1]).unwrap()).unwrap());
    }
    assert_eq!(svgs.len(), 1, "the HTML rendition");
    let mut archive = zip::ZipArchive::new(Cursor::new(&out.docx)).unwrap();
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).unwrap();
        let name = file.name().unwrap().into_owned();
        if name.starts_with("word/media/") && name.ends_with(".svg") {
            let mut svg = String::new();
            file.read_to_string(&mut svg).unwrap();
            svgs.push(svg);
        }
    }
    assert_eq!(svgs.len(), 2, "the HTML and Word renditions");
    for svg in &svgs {
        assert!(svg.contains("fill=\"#123456\""), "{svg}");
        assert!(!svg.contains("#000000"), "{svg}");
    }
}

/// The callout colours, the code background, the highlighted line and the
/// line numbers reach the PDF from the design.
#[test]
fn callouts_and_listings_take_the_palette_in_the_pdf() {
    let out = build_document(
        concat!(
            "> [!NOTE]\n> A note.\n\n",
            "```python {.numbered start=10 highlight=\"11\"}\n",
            "a = 1\nb = 2\n```\n",
        ),
        concat!(
            "[design.colors]\nmuted = \"#575757\"\n",
            "code_bg = \"#eeeeff\"\nhighlight = \"#ffeeaa\"\n\n",
            "[design.colors.callout]\nnote = \"#8a5a00\"\n",
        ),
    );
    let paint = paint(&out.pdf);
    for colour in ["575757", "EEEEFF", "FFEEAA", "8A5A00"] {
        assert!(paint.fills.contains(colour), "{colour}: {:?}", paint.fills);
    }
}
