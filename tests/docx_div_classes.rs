//! The built-in design's div classes in Word (T117, D49, C69): `center`,
//! `left` and `right` align, `small` and `large` size, the paragraph styles
//! of those names, and what such a div holds takes its alignment and size,
//! its nested blocks included, as HTML's and the PDF's blocks inherit them.

use std::io::{Cursor, Read};

use writer::docx::{DocxOptions, Picture, Renderer, ValidateOptions};
use writer::error::{Error, Result};
use writer::ir::MathDialect;
use writer::pipeline::{self, BuildOptions};

struct NoRenderer;

impl Renderer for NoRenderer {
    fn equation(
        &mut self, _: &str, _: MathDialect, _: bool,
    ) -> Result<Picture> {
        Err(Error::Other("no equations in this fixture".into()))
    }
    fn image(
        &mut self, _: &[u8], _: &str, _: Option<f64>, _: Option<&str>,
    ) -> Result<Picture> {
        Err(Error::Other("no images in this fixture".into()))
    }
    fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
        Err(Error::Other("no equations in this fixture".into()))
    }
}

/// `word/document.xml`, `word/styles.xml` and `word/footnotes.xml` of
/// `body` under the built-in design.
fn build(body: &str) -> (String, String, String) {
    build_with(body, "")
}

/// [`build`] with `config` as the writer.toml.
fn build_with(body: &str, config: &str) -> (String, String, String) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("writer.toml"), config).unwrap();
    let input = dir.path().join("doc.md");
    std::fs::write(&input, body).unwrap();
    let prepared = pipeline::prepare(&BuildOptions::new(input)).unwrap();
    let output = writer::docx::write(
        &prepared.document,
        &prepared.assets,
        &mut NoRenderer,
        &DocxOptions {
            design: &prepared.design,
            config: &prepared.config,
            reference: None,
            source_date_epoch: Some("0".into()),
            all_styles: false,
        },
    )
    .unwrap();
    let violations = writer::docx::validate(
        &output.bytes,
        &ValidateOptions { builtin_styles: true },
    );
    assert!(violations.is_empty(), "{violations:#?}");
    let mut archive = zip::ZipArchive::new(Cursor::new(&output.bytes)).unwrap();
    let mut part = |name: &str| {
        let mut xml = String::new();
        if let Ok(mut file) = archive.by_name(name) {
            file.read_to_string(&mut xml).unwrap();
        }
        xml
    };
    (
        part("word/document.xml"),
        part("word/styles.xml"),
        part("word/footnotes.xml"),
    )
}

/// The paragraph whose first text starts with `text`, from `<w:p>` to the
/// end of that text.
fn paragraph<'a>(xml: &'a str, text: &str) -> &'a str {
    let marker = format!("xml:space=\"preserve\">{text}");
    let at = xml
        .find(&marker)
        .unwrap_or_else(|| panic!("no paragraph starts with {text:?}"));
    &xml[xml[..at].rfind("<w:p>").unwrap()..at + marker.len()]
}

/// The properties of that paragraph, without the enclosing `w:pPr` tags.
fn props<'a>(xml: &'a str, text: &str) -> &'a str {
    paragraph(xml, text)
        .split_once("<w:pPr>")
        .and_then(|(_, rest)| rest.split_once("</w:pPr>"))
        .map_or("", |(props, _)| props)
}

/// The definition of the paragraph style `id`.
fn style<'a>(styles: &'a str, id: &str) -> &'a str {
    let marker = format!("w:styleId=\"{id}\"");
    let at = styles.find(&marker).unwrap_or_else(|| panic!("no style {id:?}"));
    let start = styles[..at].rfind("<w:style ").unwrap();
    let end = at + styles[at..].find("</w:style>").unwrap();
    &styles[start..end]
}

#[test]
fn the_classes_are_paragraph_styles_that_align_or_size() {
    let (document, styles, _) = build(concat!(
        "::: center\nCentred\n:::\n\n::: left\nLeft\n:::\n\n",
        "::: right\nRight\n:::\n\n::: small\nSmall\n:::\n\n",
        "::: large\nLarge\n:::\n",
    ));
    for (id, align) in
        [("center", "center"), ("left", "left"), ("right", "right")]
    {
        let style = style(&styles, id);
        assert!(style.contains("<w:basedOn w:val=\"BodyText\"/>"), "{style}");
        assert!(
            style.contains(&format!("<w:jc w:val=\"{align}\"/>")),
            "{style}"
        );
    }
    // 0.85 and 1.25 of the 11 pt body, to the half point (D19): 9.5 and
    // 14 pt.
    for (id, size) in [("small", 19), ("large", 28)] {
        let style = style(&styles, id);
        assert!(
            style.contains(&format!("<w:sz w:val=\"{size}\"/>")),
            "{style}"
        );
        assert!(!style.contains("<w:jc "), "{style}");
    }
    // A class no div selects is left out, as Header is without a header.
    let (_, unused, _) = build("::: center\nCentred\n:::\n");
    assert!(unused.contains("w:styleId=\"center\""));
    for id in ["left", "right", "small", "large"] {
        assert!(!unused.contains(&format!("w:styleId=\"{id}\"")), "{id}");
    }
    // A div's own paragraphs take the style and nothing direct.
    assert_eq!(props(&document, "Centred"), "<w:pStyle w:val=\"center\"/>");
    assert_eq!(props(&document, "Small"), "<w:pStyle w:val=\"small\"/>");
    assert!(!paragraph(&document, "Small").contains("<w:sz "));
}

#[test]
fn blocks_inside_a_div_take_its_alignment_code_excepted() {
    let (document, _, _) = build(concat!(
        "::: center\n## Heading\n\nText\n\n> Quoted\n\n- Item\n\n",
        "```\ncode\n```\n\n| A | B |\n|---|--:|\n| a | b |\n:::\n\n",
        "::: right\n## Righted\n:::\n\nAfter\n",
    ));
    assert_eq!(
        props(&document, "Heading"),
        "<w:pStyle w:val=\"Heading2\"/><w:jc w:val=\"center\"/>"
    );
    assert_eq!(
        props(&document, "Quoted"),
        "<w:pStyle w:val=\"BlockText\"/><w:jc w:val=\"center\"/>"
    );
    // A list's items take the div's own style, as its paragraphs do.
    let item = props(&document, "Item");
    assert!(item.starts_with("<w:pStyle w:val=\"center\"/>"), "{item}");
    assert!(!item.contains("<w:jc "), "{item}");
    // After the table, the table's space below (C38) and the alignment.
    let righted = props(&document, "Righted");
    assert!(righted.starts_with("<w:pStyle w:val=\"Heading2\"/>"));
    assert!(righted.ends_with("<w:jc w:val=\"right\"/>"), "{righted}");
    // Code starts at the box's start in all three (C68), and a table's cells
    // keep their column's alignment.
    assert!(!props(&document, "code").contains("<w:jc "));
    assert!(!props(&document, "a").contains("<w:jc "));
    assert!(props(&document, "b").contains("<w:jc w:val=\"right\"/>"));
    // Outside the div, nothing is direct.
    assert_eq!(
        props(&document, "After"),
        "<w:pStyle w:val=\"FirstParagraph\"/>"
    );
}

/// D64, C104: under justified text a heading in an aligned div takes the
/// div's alignment, and one in a justified div the alignment around that
/// div, never the justification, while the div's paragraphs stay
/// justified. A heading style aligned by the design keeps its own (C110).
#[test]
fn headings_in_a_div_take_its_alignment_but_never_justify() {
    let config = concat!(
        "[design.text]\njustify = true\n\n",
        "[design.styles.wide]\nalign = \"justify\"\n\n",
        "[design.styles.\"Heading 3\"]\nalign = \"right\"\n",
    );
    let (document, styles, _) = build_with(
        concat!(
            "::: center\n## Centred head\n\nCentred text\n:::\n\n",
            "::: wide\n## Wide head\n\nWide text\n:::\n\n",
            "::: center\n:::: wide\n## Nested head\n::::\n:::\n\n",
            "::: center\n### Own head\n:::\n",
        ),
        config,
    );
    let heading = style(&styles, "Heading2");
    assert!(heading.contains("<w:jc w:val=\"left\"/>"), "{heading}");
    assert_eq!(
        props(&document, "Centred head"),
        "<w:pStyle w:val=\"Heading2\"/><w:jc w:val=\"center\"/>"
    );
    assert_eq!(props(&document, "Wide head"), "<w:pStyle w:val=\"Heading2\"/>");
    assert_eq!(
        props(&document, "Nested head"),
        "<w:pStyle w:val=\"Heading2\"/><w:jc w:val=\"center\"/>"
    );
    assert_eq!(props(&document, "Wide text"), "<w:pStyle w:val=\"wide\"/>");
    let wide = style(&styles, "wide");
    assert!(wide.contains("<w:jc w:val=\"both\"/>"), "{wide}");
    // Heading 3's own alignment wins over the div's and the ragged default.
    let own = style(&styles, "Heading3");
    assert!(own.contains("<w:jc w:val=\"right\"/>"), "{own}");
    assert_eq!(props(&document, "Own head"), "<w:pStyle w:val=\"Heading3\"/>");
}

#[test]
fn blocks_inside_a_sized_div_take_its_size() {
    let (document, _, _) = build(concat!(
        ":::: small\n::: center\nNested\n:::\n::::\n\n",
        "::: small\n> Quoted *em*\n\n| A |\n|---|\n| a |\n\n",
        "```\ncode\n```\n:::\n\nAfter\n",
    ));
    // Nesting combines the classes (D49): the inner div's style aligns,
    // the outer's size reaches its paragraph's mark and runs.
    let nested = paragraph(&document, "Nested");
    assert!(
        nested.starts_with(concat!(
            "<w:p><w:pPr><w:pStyle w:val=\"center\"/>",
            "<w:rPr><w:sz w:val=\"19\"/><w:szCs w:val=\"19\"/></w:rPr></w:pPr>",
            "<w:r><w:rPr><w:sz w:val=\"19\"/><w:szCs w:val=\"19\"/></w:rPr>",
        )),
        "{nested}"
    );
    // A quote and a table cell take the size too; emphasis keeps it.
    let quoted = paragraph(&document, "Quoted");
    assert!(quoted.contains("<w:pStyle w:val=\"BlockText\"/>"), "{quoted}");
    assert!(quoted.contains("<w:sz w:val=\"19\"/>"), "{quoted}");
    let em = &document[document.find("Quoted ").unwrap()..];
    let em = &em[..em.find(">em<").unwrap()];
    assert!(em.contains("<w:i/>") && em.contains("<w:sz w:val=\"19\"/>"));
    let cell = paragraph(&document, "a");
    assert!(cell.contains("<w:pStyle w:val=\"Compact\"/>"), "{cell}");
    assert!(cell.contains("<w:sz w:val=\"19\"/>"), "{cell}");
    // Code has a size of its own, and the paragraph after the div none.
    assert!(!paragraph(&document, "code").contains("<w:sz "));
    assert!(!paragraph(&document, "After").contains("<w:sz "));
}

#[test]
fn a_class_in_a_note_keeps_the_notes_text() {
    let (_, _, notes) = build(concat!(
        "Text.[^1]\n\n",
        "[^1]: First.\n\n    ::: center\n    Centred.\n    :::\n\n",
        "    ::: small\n    Small.\n    :::\n",
    ));
    assert_eq!(
        props(&notes, "Centred."),
        "<w:pStyle w:val=\"FootnoteText\"/><w:jc w:val=\"center\"/>"
    );
    let small = paragraph(&notes, "Small.");
    assert!(small.contains("<w:pStyle w:val=\"FootnoteText\"/>"), "{small}");
    assert!(small.contains("<w:sz w:val=\"19\"/>"), "{small}");
}

#[test]
fn a_custom_style_that_names_no_design_style_passes_nothing_on() {
    let (document, _, _) =
        build("::: {custom-style=\"Letter Head\"}\n## Inside\n:::\n");
    assert_eq!(props(&document, "Inside"), "<w:pStyle w:val=\"Heading2\"/>");
}

#[test]
fn an_equation_in_a_class_div_keeps_the_equation_style() {
    let (document, _, _) = build(concat!(
        "::: center\nCentred before.\n\n$$\nx = 1\n$$\n:::\n\n",
        "::: small\n$$\ny = 2\n$$\n:::\n",
    ));
    // A class div sets no space, so the equation keeps Equation's spaces,
    // as in HTML and the PDF; the div's alignment and size reach it
    // (C69).
    let equations: Vec<&str> = document
        .split("<w:p>")
        .filter(|paragraph| paragraph.contains("<m:oMathPara"))
        .collect();
    assert_eq!(equations.len(), 2, "{document}");
    for equation in &equations {
        assert!(
            equation.starts_with("<w:pPr><w:pStyle w:val=\"Equation\"/>"),
            "{equation}"
        );
        for class in ["center", "small"] {
            let style = format!("<w:pStyle w:val=\"{class}\"/>");
            assert!(!equation.contains(&style), "{equation}");
        }
    }
    assert!(equations[1].contains("<w:sz w:val=\"19\"/>"), "{}", equations[1]);
}
