//! Generated Word header/footer parts, fields, media and reference precedence.

use std::io::{Cursor, Read, Write};
use std::path::Path;

use writer::design::{
    Align, Background, BackgroundAlign, BackgroundImage, BackgroundPages,
    Color, Fit, FurnitureImage, Pt, Rule, RulePosition, VerticalAlign,
};
use writer::docx::xml::{
    CT_DOCUMENT, CT_RELS, CT_SETTINGS, CT_STYLES, NS_R, NS_RELS, NS_W,
    REL_OFFICE_DOCUMENT, REL_SETTINGS, REL_STYLES,
};
use writer::docx::{DocxOptions, Picture, Renderer};
use writer::error::{Error, Result};
use writer::ir::MathDialect;
use writer::pipeline::{self, BuildOptions};

#[path = "common/docx.rs"]
mod common_docx;

struct NoRenderer;
impl Renderer for NoRenderer {
    fn equation(
        &mut self, _: &str, _: MathDialect, _: bool,
    ) -> Result<Picture> {
        Err(Error::Other("no equations in fixture".into()))
    }
    fn image(
        &mut self, _: &[u8], _: &str, _: Option<f64>, _: Option<&str>,
    ) -> Result<Picture> {
        Err(Error::Other("PNG furniture needs no renderer".into()))
    }
    fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
        Err(Error::Other("no equations in fixture".into()))
    }
}

fn part(bytes: &[u8], name: &str) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    archive.by_name(name).unwrap().read_to_string(&mut xml).unwrap();
    xml
}

fn names(bytes: &[u8]) -> Vec<String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..archive.len())
        .map(|index| {
            archive.by_index(index).unwrap().name().unwrap().into_owned()
        })
        .collect()
}

fn write(prepared: &pipeline::Prepared, reference: Option<&Path>) -> Vec<u8> {
    let options = DocxOptions {
        config: &prepared.config,
        design: &prepared.design,
        reference,
        source_date_epoch: None,
        all_styles: false,
    };
    let output = writer::docx::write(
        &prepared.document, &prepared.assets, &mut NoRenderer, &options,
    )
    .unwrap();
    let violations = writer::docx::validate(&output.bytes, &Default::default());
    assert!(violations.is_empty(), "{violations:#?}");
    common_docx::read_back(&output.bytes);
    output.bytes
}

fn letter() -> pipeline::Prepared {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/design/letter/letter.md");
    pipeline::prepare(&BuildOptions::new(input)).unwrap()
}

fn reference_without_section(path: &Path, even_headers: &str) {
    let overrides = [
        ("word/document.xml", CT_DOCUMENT),
        ("word/styles.xml", CT_STYLES),
        ("word/settings.xml", CT_SETTINGS),
    ]
    .into_iter()
    .map(|(name, content_type)| {
        format!(
            r#"<Override PartName="/{name}" ContentType="{content_type}"/>"#
        )
    })
    .collect::<String>();
    let parts = [
        (
            "[Content_Types].xml",
            format!(
                r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="{CT_RELS}"/><Default Extension="xml" ContentType="application/xml"/>{overrides}</Types>"#
            ),
        ),
        (
            "_rels/.rels",
            format!(
                r#"<Relationships xmlns="{NS_RELS}"><Relationship Id="rId1" Type="{REL_OFFICE_DOCUMENT}" Target="word/document.xml"/></Relationships>"#
            ),
        ),
        (
            "word/document.xml",
            format!(
                r#"<w:document xmlns:w="{NS_W}" xmlns:r="{NS_R}"><w:body><w:p/></w:body></w:document>"#
            ),
        ),
        (
            "word/_rels/document.xml.rels",
            format!(
                r#"<Relationships xmlns="{NS_RELS}"><Relationship Id="rId1" Type="{REL_STYLES}" Target="styles.xml"/><Relationship Id="rId2" Type="{REL_SETTINGS}" Target="settings.xml"/></Relationships>"#
            ),
        ),
        (
            "word/styles.xml",
            format!(
                r#"<w:styles xmlns:w="{NS_W}"><w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val="22"/></w:rPr></w:rPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="ReferenceNormal"><w:name w:val="Normal"/><w:rPr><w:sz w:val="32"/></w:rPr></w:style></w:styles>"#
            ),
        ),
        (
            "word/settings.xml",
            format!(
                r#"<w:settings xmlns:w="{NS_W}">{even_headers}</w:settings>"#
            ),
        ),
    ];
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, xml) in parts {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
    }
    std::fs::write(path, zip.finish().unwrap().into_inner()).unwrap();
}

/// A one-paragraph document whose `writer.toml` is `config`.
fn prepared(config: &str) -> (tempfile::TempDir, pipeline::Prepared) {
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join("document.md");
    std::fs::write(&input, "Text.\n").unwrap();
    std::fs::write(directory.path().join("writer.toml"), config).unwrap();
    let prepared = pipeline::prepare(&BuildOptions::new(&input)).unwrap();
    (directory, prepared)
}

fn reference_id(document: &str, kind: &str, page: &str) -> Option<String> {
    let start = format!(r#"<w:{kind}Reference w:type="{page}" r:id=""#);
    let (_, rest) = document.split_once(&start)?;
    Some(rest.split_once('"')?.0.into())
}

#[test]
fn first_header_shared_footer_and_media_are_valid_parts() {
    let bytes = write(&letter(), None);
    let first = part(&bytes, "word/header1.xml");
    let rest = part(&bytes, "word/header2.xml");
    let footer = part(&bytes, "word/footer1.xml");
    let document = part(&bytes, "word/document.xml");
    for (name, xml) in [
        ("design_furniture_header_first", &first),
        ("design_furniture_header_rest", &rest),
        ("design_furniture_footer", &footer),
        (
            "design_furniture_document_rels",
            &part(&bytes, "word/_rels/document.xml.rels"),
        ),
        (
            "design_furniture_header_rels",
            &part(&bytes, "word/_rels/header1.xml.rels"),
        ),
    ] {
        insta::assert_snapshot!(name, xml);
    }
    assert!(first.contains("cx=\"1800000\""));
    // The image paragraph takes the header style with nothing before it, a
    // single line and, without a gap, the letter's paragraph spacing after;
    // its mark is one point so it adds no line of its own.
    assert!(first.contains(concat!(
        "<w:pPr><w:pStyle w:val=\"Header\"/>",
        "<w:spacing w:before=\"0\" w:after=\"204\" w:line=\"240\" ",
        "w:lineRule=\"auto\"/><w:contextualSpacing w:val=\"0\"/>",
        "<w:jc w:val=\"center\"/><w:rPr><w:sz w:val=\"2\"/>",
        "<w:szCs w:val=\"2\"/></w:rPr></w:pPr>",
    )));
    assert!(first.contains("Generative Biology Institute"));
    assert!(first.contains("A96D4B"));
    assert!(rest.contains("EIT Oxford | Generative Biology Institute"));
    assert!(!rest.contains("wp:inline"));
    // The rule paragraph is a one-point footer line with no space around it.
    assert!(footer.contains(concat!(
        "<w:p><w:pPr><w:pStyle w:val=\"Footer\"/><w:pBdr>",
        "<w:top w:val=\"single\" w:sz=\"6\" w:space=\"1\" ",
        "w:color=\"A96D4B\"/></w:pBdr>",
        "<w:spacing w:before=\"0\" w:after=\"0\" w:line=\"20\" ",
        "w:lineRule=\"exact\"/><w:contextualSpacing w:val=\"0\"/>",
        "<w:rPr><w:sz w:val=\"2\"/><w:szCs w:val=\"2\"/></w:rPr></w:pPr>",
        "<w:r><w:rPr><w:sz w:val=\"2\"/><w:szCs w:val=\"2\"/></w:rPr><w:t/>",
        "</w:r></w:p>",
    )));
    assert!(footer.contains("w:pos=\"9412\""));
    assert!(!footer.contains(" PAGE "));
    // The furniture styles keep the lines a line apart rather than a
    // paragraph (the letter's 3.6 mm paragraph spacing) apart.
    let styles = part(&bytes, "word/styles.xml");
    for id in ["Header", "Footer"] {
        let style = styles
            .split_once(&format!("w:styleId=\"{id}\""))
            .unwrap()
            .1
            .split_once("</w:style>")
            .unwrap()
            .0;
        assert!(
            style.contains("<w:spacing w:before=\"0\" w:after=\"0\"/>"),
            "{id}: {style}"
        );
    }
    assert!(document.contains("<w:titlePg/>"));
    assert!(document.contains("<w:headerReference w:type=\"first\""));
    assert!(document.contains("<w:footerReference w:type=\"first\""));
    assert!(document.contains("<w:footerReference w:type=\"default\""));
    assert_eq!(
        names(&bytes)
            .iter()
            .filter(|name| name.starts_with("word/media/"))
            .count(),
        1
    );
}

/// An unset offset is half its side's margin (D37) and an explicit one
/// stays as given, in twips of the section's `w:pgMar`.
#[test]
fn unset_offsets_are_half_the_margin_and_explicit_ones_stay() {
    for (config, header, footer) in [
        ("", 709, 709),
        ("[design.page]\nmargin = \"10mm\"\n", 283, 283),
        ("[design.page.margin]\ntop = \"40mm\"\n", 1134, 709),
        (
            "[design.page]\nheader_offset = \"12mm\"\nfooter_offset = \"10mm\"\n",
            680,
            567,
        ),
    ] {
        let (_directory, prepared) = prepared(config);
        let document = part(&write(&prepared, None), "word/document.xml");
        let offsets = format!("w:header=\"{header}\" w:footer=\"{footer}\"");
        assert!(document.contains(&offsets), "{config:?}: {document}");
    }
    // The letter's own 17 mm and 10 mm.
    let document = part(&write(&letter(), None), "word/document.xml");
    assert!(document.contains("w:header=\"964\" w:footer=\"567\""));
}

/// Each line paragraph's mark is at the line's size and in the slot's font,
/// so that the `Header` or `footer` style's size sets no other pitch (C63).
#[test]
fn line_marks_take_the_line_size_and_the_slot_style_font() {
    fn mark(family: &str, half_points: u32) -> String {
        format!(
            concat!(
                "<w:rPr><w:rFonts w:ascii=\"{0}\" w:hAnsi=\"{0}\" ",
                "w:cs=\"{0}\"/><w:sz w:val=\"{1}\"/><w:szCs w:val=\"{1}\"/>",
                "</w:rPr></w:pPr>",
            ),
            family, half_points
        )
    }
    // Layer 0's page number: 8.5 pt in the body's font, centred.
    let (_directory, built_in) = prepared("");
    let footer = part(&write(&built_in, None), "word/footer1.xml");
    assert!(footer.contains(&mark("Libertinus Serif", 17)), "{footer}");
    assert!(footer.contains("<w:jc w:val=\"center\"/>"));
    assert!(footer.contains(" PAGE "));
    // The letter's 7.5 pt footer and 10 pt continuation header.
    let bytes = write(&letter(), None);
    let footer = part(&bytes, "word/footer1.xml");
    assert_eq!(footer.matches(&mark("Source Sans 3", 15)).count(), 4);
    let rest = part(&bytes, "word/header2.xml");
    assert!(rest.contains(&mark("Source Sans 3", 20)), "{rest}");
    // The tab before a right line shares the line too: a bare tab would
    // take the style's 8.5 pt and make the line taller than its 7.5 pt.
    let tab = |family: &str, half_points: u32| {
        format!(
            concat!(
                "<w:r><w:rPr><w:rFonts w:ascii=\"{0}\" w:hAnsi=\"{0}\" ",
                "w:cs=\"{0}\"/><w:sz w:val=\"{1}\"/><w:szCs w:val=\"{1}\"/>",
                "</w:rPr><w:tab/></w:r>",
            ),
            family, half_points
        )
    };
    assert!(!footer.contains("<w:r><w:tab/></w:r>"), "{footer}");
    assert_eq!(footer.matches(&tab("Source Sans 3", 15)).count(), 2);
    // A 9 pt header whose right column also holds a line of its own.
    let config = concat!(
        "[design.page.header]\n",
        "size = \"9pt\"\n",
        "lines = [\"H1\"]\n",
        "right_lines = [\"R1\", \"R2\"]\n",
    );
    let (_directory, header) = prepared(config);
    let header = part(&write(&header, None), "word/header1.xml");
    assert!(!header.contains("<w:r><w:tab/></w:r>"), "{header}");
    assert_eq!(header.matches(&tab("Libertinus Serif", 18)).count(), 2);
    // A line's own size sets its mark, the larger line of a paragraph
    // shared by both columns sets that paragraph's, and the `footer`
    // style's font is the lines' family.
    let config = concat!(
        "[design.styles.footer]\n",
        "font = \"Mark Face\"\n",
        "[design.page.footer]\n",
        "size = \"8pt\"\n",
        "lines = [\"A1\", { text = \"A2\", size = \"12pt\" }, \"A3\"]\n",
        "right_lines = [{ text = \"B1\", size = \"14pt\" }]\n",
    );
    let (_directory, styled) = prepared(config);
    let footer = part(&write(&styled, None), "word/footer1.xml");
    let paragraphs: Vec<&str> = footer.split("<w:p>").skip(1).collect();
    assert_eq!(paragraphs.len(), 3, "{footer}");
    for (paragraph, size) in paragraphs.iter().zip([28, 24, 16]) {
        assert!(paragraph.contains(&mark("Mark Face", size)), "{paragraph}");
    }
    assert!(!footer.contains("Libertinus Serif"));
}

/// With a right column, `lines` are a left column whatever `align` says, as
/// in the PDF and HTML (design.md §9.1), so that a line without a right
/// partner starts at the margin (T116's Word record: case-x4's second
/// header line was centred). Without one, `align` sets every line.
#[test]
fn right_column_puts_every_line_paragraph_flush_left() {
    fn alignments(xml: &str) -> Vec<&str> {
        xml.split("<w:jc w:val=\"")
            .skip(1)
            .map(|rest| rest.split_once('"').unwrap().0)
            .collect()
    }
    // case-x4: the header's default `center`, two lines beside one right
    // line; the footer's explicit `right`, one line beside three.
    let config = r#"
[design.page.header]
lines = ["HL1", "HL2"]
right_lines = ["HQ1"]
[design.page.footer]
align = "right"
lines = ["FL1"]
right_lines = ["FQ1", "FQ2", "FQ3"]
"#;
    let (_directory, columns) = prepared(config);
    let bytes = write(&columns, None);
    let header = part(&bytes, "word/header1.xml");
    assert_eq!(alignments(&header), ["left", "left"], "{header}");
    let footer = part(&bytes, "word/footer1.xml");
    assert_eq!(alignments(&footer), ["left"; 3], "{footer}");
    // One column keeps the slot's alignment on every line.
    let config = r#"
[design.page.header]
lines = ["HL1", "HL2"]
[design.page.footer]
align = "right"
lines = ["FL1"]
"#;
    let (_directory, single) = prepared(config);
    let bytes = write(&single, None);
    let header = part(&bytes, "word/header1.xml");
    assert_eq!(alignments(&header), ["center", "center"], "{header}");
    let footer = part(&bytes, "word/footer1.xml");
    assert_eq!(alignments(&footer), ["right"], "{footer}");
}

/// The decoded pixel and size of a one-pixel PNG, checking its chunks.
fn solid_pixel(png: &[u8]) -> [u8; 3] {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let mut chunks = Vec::new();
    let mut rest = &png[8..];
    while !rest.is_empty() {
        let length = u32::from_be_bytes(rest[..4].try_into().unwrap());
        let length = length as usize;
        let kind = std::str::from_utf8(&rest[4..8]).unwrap().to_owned();
        let data = rest[8..8 + length].to_vec();
        let mut crc = flate2::Crc::new();
        crc.update(&rest[4..8 + length]);
        let stored = &rest[8 + length..12 + length];
        assert_eq!(crc.sum().to_be_bytes(), stored, "{kind} CRC");
        chunks.push((kind, data));
        rest = &rest[12 + length..];
    }
    let kinds: Vec<&str> =
        chunks.iter().map(|(kind, _)| kind.as_str()).collect();
    assert_eq!(kinds, ["IHDR", "sRGB", "IDAT", "IEND"]);
    // 1 x 1, 8-bit RGB.
    assert_eq!(chunks[0].1, [0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0, 0, 0]);
    let mut scanline = Vec::new();
    flate2::read::ZlibDecoder::new(&chunks[2].1[..])
        .read_to_end(&mut scanline)
        .unwrap();
    assert_eq!(scanline.len(), 4);
    assert_eq!(scanline[0], 0, "no filter");
    [scanline[1], scanline[2], scanline[3]]
}

fn media_bytes(bytes: &[u8], name: &str) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut data = Vec::new();
    archive.by_name(name).unwrap().read_to_end(&mut data).unwrap();
    data
}

/// The anchor of the page colour in a header part: the page's size in EMU,
/// behind the text, from the page's corner, stretched, under any picture.
fn colour_anchor(xml: &str, extent: &str) -> String {
    let found: Vec<String> = anchors(xml)
        .into_iter()
        .filter(|anchor| anchor.contains("adec:decorative"))
        .collect();
    assert_eq!(found.len(), 1, "{xml}");
    let anchor = found[0].clone();
    for expected in [
        r#"relativeHeight="0" behindDoc="1""#,
        r#"<wp:positionH relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionH>"#,
        r#"<wp:positionV relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionV>"#,
        extent,
        "<wp:wrapNone/>",
        r#"descr=""><a:extLst><a:ext uri="{C183D7F6-B498-43B3-948B-1728B52AA6E4}"><adec:decorative xmlns:adec="http://schemas.microsoft.com/office/drawing/2017/decorative" val="1"/>"#,
        "<a:stretch><a:fillRect/></a:stretch>",
    ] {
        assert!(anchor.contains(expected), "{expected} in {anchor}");
    }
    assert!(!anchor.contains("a:srcRect"));
    anchor
}

/// `colors.background` fills every page in Word as a one-pixel sRGB picture
/// stretched over the page behind the text, in every header part the
/// section uses, under a `[page.background]` picture; white, the paper's
/// colour and layer 0's, paints nothing (C61).
#[test]
fn background_colour_is_a_page_sized_picture_in_every_header() {
    const A4: &str = r#"<wp:extent cx="7560310" cy="10692130"/>"#;
    let colour = "[design.colors]\nbackground = \"#fdf6e3\"\n";

    // Layer 0's white: no picture, and no header part to hold one.
    let (_directory, plain) = prepared("");
    let bytes = write(&plain, None);
    assert!(!names(&bytes).iter().any(|name| name.starts_with("word/header")));
    assert_eq!(media(&bytes), 0);

    // No header slot: a header part of its own on every page, holding the
    // colour in Word's minimum exact line.
    let (_directory, coloured) = prepared(colour);
    let bytes = write(&coloured, None);
    let document = part(&bytes, "word/document.xml");
    assert!(!document.contains("<w:titlePg/>"));
    assert_eq!(reference_id(&document, "header", "first"), None);
    let id = reference_id(&document, "header", "default").unwrap();
    let rels = part(&bytes, "word/_rels/document.xml.rels");
    assert!(rels.contains(&format!("Id=\"{id}\"")));
    let header = part(&bytes, "word/header1.xml");
    let anchor = colour_anchor(&header, A4);
    assert!(header.contains(&format!(
        "<w:spacing w:before=\"0\" w:after=\"0\" w:line=\"14\" w:lineRule=\"exact\"/></w:pPr>{anchor}</w:p>"
    )));
    let target = part(&bytes, "word/_rels/header1.xml.rels");
    let png = target.split("Target=\"").nth(1).unwrap().split('"').next();
    let png = format!("word/{}", png.unwrap());
    assert_eq!(solid_pixel(&media_bytes(&bytes, &png)), [0xfd, 0xf6, 0xe3]);
    assert!(part(&bytes, "[Content_Types].xml").contains("Extension=\"png\""));
    assert!(part(&bytes, "word/footer1.xml").contains(" PAGE "));
    assert!(anchors(&part(&bytes, "word/footer1.xml")).is_empty());

    // The page size of the design's paper.
    let letter_paper =
        format!("{colour}[design.page]\npaper = \"us-letter\"\n");
    let (_directory, us) = prepared(&letter_paper);
    let header = part(&write(&us, None), "word/header1.xml");
    colour_anchor(&header, r#"<wp:extent cx="7772400" cy="10058400"/>"#);

    // The letter: both its header parts, page one's and the others', hold
    // the colour in their first paragraph, before the furniture.
    let mut stationery = letter();
    stationery.design.colors.background = Some(Color([0xfd, 0xf6, 0xe3]));
    let bytes = write(&stationery, None);
    let document = part(&bytes, "word/document.xml");
    let first = reference_id(&document, "header", "first").unwrap();
    let rest = reference_id(&document, "header", "default").unwrap();
    assert_ne!(first, rest);
    for name in ["word/header1.xml", "word/header2.xml"] {
        let header = part(&bytes, name);
        let anchor = colour_anchor(&header, A4);
        assert!(header.contains(&format!("</w:pPr>{anchor}")), "{name}");
    }
    // One colour, one media part however many headers hold it.
    assert_eq!(media(&bytes), 2);

    // A picture on page one only: page one's part holds the colour under
    // the picture, the other pages' the colour alone.
    let directory = tempfile::tempdir().unwrap();
    let wide = directory.path().join("wide.png");
    std::fs::write(&wide, png_header(300, 200)).unwrap();
    let centre = (Align::Center, VerticalAlign::Center);
    let mut cover = coloured;
    cover.design.page.background =
        background(&wide, Fit::Cover, centre, BackgroundPages::First);
    let bytes = write(&cover, None);
    let document = part(&bytes, "word/document.xml");
    assert!(document.contains("<w:titlePg/>"));
    let first = reference_id(&document, "header", "first").unwrap();
    let rest = reference_id(&document, "header", "default").unwrap();
    assert_ne!(first, rest);
    let first = part(&bytes, "word/header1.xml");
    let found = anchors(&first);
    assert_eq!(found.len(), 2, "{first}");
    assert_eq!(found[0], colour_anchor(&first, A4));
    assert!(found[1].contains(r#"relativeHeight="1" behindDoc="1""#));
    assert!(found[1].contains(r#"<a:srcRect l="26430" r="26430"/>"#));
    let rest = part(&bytes, "word/header2.xml");
    assert_eq!(anchors(&rest).len(), 1);
    colour_anchor(&rest, A4);
    // Every page: one part with both.
    cover.design.page.background =
        background(&wide, Fit::Cover, centre, BackgroundPages::All);
    let bytes = write(&cover, None);
    let document = part(&bytes, "word/document.xml");
    assert!(!document.contains("<w:titlePg/>"));
    assert_eq!(anchors(&part(&bytes, "word/header1.xml")).len(), 2);
    assert!(!names(&bytes).contains(&"word/header2.xml".to_owned()));

    // A reference with its own section keeps it, without the colour.
    let reference = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/docx/reference.docx");
    let bytes = write(&stationery, Some(&reference));
    for name in
        names(&bytes).iter().filter(|name| name.starts_with("word/header"))
    {
        assert!(!part(&bytes, name).contains("adec:decorative"), "{name}");
    }
}

#[test]
fn image_gap_sets_the_spacing_after_the_image_paragraph() {
    fn image(prepared: &mut pipeline::Prepared) -> &mut FurnitureImage {
        let header = prepared.design.page.header.as_mut().unwrap();
        header.first.as_mut().unwrap().image.as_mut().unwrap()
    }
    let mut prepared = letter();
    image(&mut prepared).gap = Some(Pt(3.0 * 72.0 / 25.4));
    let first = part(&write(&prepared, None), "word/header1.xml");
    assert!(first.contains(
        "<w:spacing w:before=\"0\" w:after=\"170\" w:line=\"240\" \
         w:lineRule=\"auto\"/>"
    ));
    assert!(!first.contains("w:after=\"204\""));
    // Without a resolved gap the paragraph takes the document defaults'
    // space after (the paragraph spacing), stated on the paragraph so that
    // the header style's own spacing does not replace it.
    image(&mut prepared).gap = None;
    let first = part(&write(&prepared, None), "word/header1.xml");
    assert!(first.contains(
        "<w:spacing w:before=\"0\" w:after=\"204\" w:line=\"240\" \
         w:lineRule=\"auto\"/>"
    ));
    prepared.design.text.paragraph_spacing = None;
    let first = part(&write(&prepared, None), "word/header1.xml");
    assert!(first.contains(
        "<w:spacing w:before=\"0\" w:after=\"0\" w:line=\"240\" \
         w:lineRule=\"auto\"/>"
    ));
}

#[test]
fn rule_below_the_header_lines_is_a_tight_header_paragraph() {
    let mut prepared = letter();
    let header = prepared.design.page.header.as_mut().unwrap();
    header.rest.as_mut().unwrap().rule = Some(Rule {
        position: RulePosition::Below,
        color: Color([128, 128, 128]),
        width: Pt(0.5),
    });
    let rest = part(&write(&prepared, None), "word/header2.xml");
    let lines = rest.find("EIT Oxford | Generative Biology Institute").unwrap();
    let rule = rest.find("<w:bottom w:val=\"single\" w:sz=\"4\"").unwrap();
    assert!(lines < rule);
    // 10 pt lines: round(0.3 × 10 − 1 − 0.5 / 2) = 2 pt of space (C62).
    assert!(rest.contains(concat!(
        "<w:p><w:pPr><w:pStyle w:val=\"Header\"/><w:pBdr>",
        "<w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"2\" ",
        "w:color=\"808080\"/></w:pBdr>",
        "<w:spacing w:before=\"0\" w:after=\"0\" w:line=\"20\" ",
        "w:lineRule=\"exact\"/><w:contextualSpacing w:val=\"0\"/>",
    )));
}

/// A rule's `w:space` puts its stroke's centre 0.3 em of the lines' size
/// from their line box, as in the PDF and HTML: the one-point paragraph and
/// half the stroke make up the rest, in whole points from 0 to 31 (C62).
#[test]
fn rule_space_keeps_the_stroke_three_tenths_of_an_em_from_the_lines() {
    let mut prepared = letter();
    for (size, width, space) in [
        (11.0, 0.5, 2),
        (8.5, 0.5, 1),
        (7.5, 0.75, 1),
        (40.0, 0.5, 11),
        (2.0, 1.0, 0),
        (200.0, 0.5, 31),
    ] {
        let footer = prepared.design.page.footer.as_mut().unwrap();
        let rest = footer.rest.as_mut().unwrap();
        rest.size = Some(Pt(size));
        rest.rule = Some(Rule {
            position: RulePosition::Above,
            color: Color([128, 128, 128]),
            width: Pt(width),
        });
        footer.first = footer.rest.clone();
        let footer = part(&write(&prepared, None), "word/footer1.xml");
        let border = format!(
            "<w:top w:val=\"single\" w:sz=\"{}\" w:space=\"{space}\" ",
            (width * 8.0) as u32
        );
        assert!(footer.contains(&border), "{size} pt: {footer}");
    }
}

#[test]
fn placeholders_are_fields_and_empty_footer_removes_builtin_numbering() {
    let mut prepared = letter();
    let mut footer =
        prepared.design.page.footer.as_ref().unwrap().first.clone().unwrap();
    footer.lines[0].text = "Page {page} of {pages}".into();
    let slot = prepared.design.page.footer.as_mut().unwrap();
    slot.first = Some(footer.clone());
    slot.rest = Some(footer);
    let bytes = write(&prepared, None);
    let footer = part(&bytes, "word/footer1.xml");
    assert!(footer.contains(" PAGE "));
    assert!(footer.contains(" NUMPAGES "));
    // Word formats a recomputed field result like the field's runs, so every
    // run of both fields carries the line's colour and size, not just the
    // cached result.
    let field_runs = footer
        .split("<w:r>")
        .filter(|run| {
            run.contains("<w:fldChar") || run.contains("<w:instrText")
        })
        .collect::<Vec<_>>();
    assert_eq!(field_runs.len(), 8);
    for run in field_runs {
        assert!(run.starts_with("<w:rPr>"), "{run}");
        assert!(
            run.contains("<w:color w:val=\"575757\"/><w:sz w:val=\"15\"/>"),
            "{run}"
        );
    }
    prepared.design.page.footer = Some(Default::default());
    let bytes = write(&prepared, None);
    let footer = part(&bytes, "word/footer1.xml");
    assert!(footer.contains("<w:p/>"));
    assert!(!footer.contains(" PAGE "));
}

#[test]
fn reference_body_section_keeps_its_own_furniture_verbatim() {
    let reference = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/docx/reference.docx");
    let bytes = write(&letter(), Some(&reference));
    let original = std::fs::read(&reference).unwrap();
    let original_names = names(&original);
    for name in names(&bytes).into_iter().filter(|name| {
        name.starts_with("word/header") || name.starts_with("word/footer")
    }) {
        assert!(
            original_names.contains(&name),
            "unexpected generated part {name}"
        );
        assert_eq!(part(&bytes, &name), part(&original, &name));
    }
}

#[test]
fn reference_normal_size_supplies_unset_furniture_sizes_without_section() {
    let directory = tempfile::tempdir().unwrap();
    let reference = directory.path().join("reference.docx");
    reference_without_section(&reference, "");
    let mut prepared = letter();
    prepared.design.text.size = None;
    for slot in
        [&mut prepared.design.page.header, &mut prepared.design.page.footer]
            .into_iter()
            .flatten()
    {
        for furniture in [&mut slot.first, &mut slot.rest].into_iter().flatten()
        {
            furniture.size = None;
        }
    }
    let bytes = write(&prepared, Some(&reference));
    let styles = part(&bytes, "word/styles.xml");
    assert!(styles.contains(r#"<w:sz w:val="22"/>"#));
    assert!(styles.contains(r#"<w:sz w:val="32"/>"#));
    for name in ["word/header1.xml", "word/header2.xml"] {
        assert!(part(&bytes, name).contains(r#"<w:sz w:val="32"/>"#));
    }
    // A footer without a size is the text's too: the `Footer` style's
    // 0.75em reaches it through the resolver, not here (D70).
    let footer = part(&bytes, "word/footer1.xml");
    assert!(footer.contains(r#"<w:sz w:val="32"/>"#));
    assert!(!footer.contains(r#"<w:sz w:val="24"/>"#));
    assert!(!footer.contains(r#"<w:sz w:val="17"/>"#));
}

#[test]
fn retained_even_header_setting_aliases_rest_furniture_only_when_enabled() {
    let directory = tempfile::tempdir().unwrap();
    let reference = directory.path().join("reference.docx");
    let mut prepared = letter();
    for (setting, enabled) in [
        ("", false),
        (r#"<w:evenAndOddHeaders w:val="false"/>"#, false),
        (r#"<w:evenAndOddHeaders w:val="0"/>"#, false),
        (r#"<w:evenAndOddHeaders w:val="off"/>"#, false),
        ("<w:evenAndOddHeaders/>", true),
        (r#"<w:evenAndOddHeaders w:val="true"/>"#, true),
        (r#"<w:evenAndOddHeaders w:val="1"/>"#, true),
        (r#"<w:evenAndOddHeaders w:val="on"/>"#, true),
    ] {
        reference_without_section(&reference, setting);
        let bytes = write(&prepared, Some(&reference));
        let document = part(&bytes, "word/document.xml");
        if !setting.is_empty() {
            assert!(part(&bytes, "word/settings.xml").contains(setting));
        }
        for kind in ["header", "footer"] {
            let default = reference_id(&document, kind, "default").unwrap();
            let even = reference_id(&document, kind, "even");
            assert_eq!(even, enabled.then_some(default));
        }
        assert_ne!(
            reference_id(&document, "header", "first"),
            reference_id(&document, "header", "default"),
        );
        assert_eq!(
            names(&bytes)
                .iter()
                .filter(|name| name.starts_with("word/media/"))
                .count(),
            1,
        );
    }
    // A design without a footer slot has no footer on any page: Word draws
    // the page from the design alone, as PDF and HTML do (D72).
    prepared.design.page.footer = None;
    let bytes = write(&prepared, Some(&reference));
    let document = part(&bytes, "word/document.xml");
    for kind in ["default", "even", "first"] {
        assert_eq!(reference_id(&document, "footer", kind), None, "{kind}");
    }
    assert!(reference_id(&document, "header", "even").is_some());
}

/// A PNG signature and header of the given size: the writer reads the size
/// and copies the bytes, and the readers do not decode them.
fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
    bytes
}

fn background(
    path: &Path, fit: Fit, align: (Align, VerticalAlign),
    pages: BackgroundPages,
) -> Option<Background> {
    Some(Background {
        image: BackgroundImage {
            path: path.into(),
            fit,
            align: BackgroundAlign { horizontal: align.0, vertical: align.1 },
        },
        pages,
    })
}

fn anchors(xml: &str) -> Vec<String> {
    regex::Regex::new(
        r"<w:r><w:drawing><wp:anchor .*?</wp:anchor></w:drawing></w:r>",
    )
    .unwrap()
    .find_iter(xml)
    .map(|found| found.as_str().into())
    .collect()
}

fn media(bytes: &[u8]) -> usize {
    names(bytes).iter().filter(|name| name.starts_with("word/media/")).count()
}

#[test]
fn page_background_is_a_behind_text_picture_in_the_first_page_header() {
    use BackgroundPages::{All, First};
    let directory = tempfile::tempdir().unwrap();
    let wide = directory.path().join("wide.png");
    let tall = directory.path().join("tall.png");
    std::fs::write(&wide, png_header(300, 200)).unwrap();
    std::fs::write(&tall, png_header(100, 300)).unwrap();
    let centre = (Align::Center, VerticalAlign::Center);
    let plain = write(&letter(), None);

    // The cover: page one's header gains one anchored run in its first
    // paragraph and is otherwise unchanged; the continuation header is not.
    let mut prepared = letter();
    prepared.design.page.background =
        background(&wide, Fit::Cover, centre, First);
    let bytes = write(&prepared, None);
    let first = part(&bytes, "word/header1.xml");
    insta::assert_snapshot!("design_background_header_first", first);
    let found = anchors(&first);
    assert_eq!(found.len(), 1);
    assert!(first.contains(&format!("</w:pPr>{}", found[0])));
    assert_eq!(first.replace(&found[0], ""), part(&plain, "word/header1.xml"));
    for expected in [
        r#"behindDoc="1""#,
        r#"<wp:positionH relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionH>"#,
        r#"<wp:positionV relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionV>"#,
        r#"<wp:extent cx="7560310" cy="10692130"/>"#,
        "<wp:wrapNone/>",
        r#"<a:srcRect l="26430" r="26430"/>"#,
    ] {
        assert!(found[0].contains(expected), "{expected}");
    }
    assert_eq!(
        part(&bytes, "word/header2.xml"),
        part(&plain, "word/header2.xml")
    );
    assert_eq!(
        part(&bytes, "word/_rels/header1.xml.rels")
            .matches("relationships/image")
            .count(),
        2
    );
    assert!(part(&bytes, "word/document.xml").contains("<w:titlePg/>"));
    assert_eq!(media(&bytes), 2);

    // Every page: each header part carries the picture, the footer does not.
    prepared.design.page.background =
        background(&wide, Fit::Cover, centre, All);
    let bytes = write(&prepared, None);
    for name in ["word/header1.xml", "word/header2.xml"] {
        assert_eq!(anchors(&part(&bytes, name)).len(), 1, "{name}");
    }
    assert!(anchors(&part(&bytes, "word/footer1.xml")).is_empty());
    assert_eq!(media(&bytes), 2);

    // A slot whose variants agree is split so only page one has the picture.
    let slot = prepared.design.page.header.as_mut().unwrap();
    slot.first = slot.rest.clone();
    prepared.design.page.background =
        background(&wide, Fit::Cover, centre, First);
    let bytes = write(&prepared, None);
    let document = part(&bytes, "word/document.xml");
    let first_id = reference_id(&document, "header", "first").unwrap();
    let default_id = reference_id(&document, "header", "default").unwrap();
    assert_ne!(first_id, default_id);
    let (first, rest) =
        (part(&bytes, "word/header1.xml"), part(&bytes, "word/header2.xml"));
    let found = anchors(&first);
    assert_eq!(found.len(), 1);
    assert!(anchors(&rest).is_empty());
    assert_eq!(first.replace(&found[0], ""), rest);

    // Without a header slot the picture gets a part of its own: page one only
    // for `first`, every page for `all`. Without a footer slot there is no
    // footer: Word adds no page number of its own (D72).
    prepared.design.page.header = None;
    prepared.design.page.footer = None;
    let bytes = write(&prepared, None);
    let document = part(&bytes, "word/document.xml");
    assert!(document.contains("<w:titlePg/>"));
    assert!(reference_id(&document, "header", "first").is_some());
    assert_eq!(reference_id(&document, "header", "default"), None);
    let header = part(&bytes, "word/header1.xml");
    assert_eq!(anchors(&header).len(), 1);
    assert!(header.contains(
        r#"<w:spacing w:before="0" w:after="0" w:line="14" w:lineRule="exact"/>"#
    ));
    assert!(!document.contains("<w:footerReference "));
    prepared.design.page.background =
        background(&wide, Fit::Cover, centre, All);
    let bytes = write(&prepared, None);
    let document = part(&bytes, "word/document.xml");
    assert!(!document.contains("<w:titlePg/>"));
    assert!(reference_id(&document, "header", "default").is_some());
    assert_eq!(reference_id(&document, "header", "first"), None);
    assert!(!document.contains("<w:footerReference "));

    // `cover` crops the overflow on the aligned side, `contain` shrinks the
    // extent and offsets it, `stretch` fills the page of the design paper.
    for (path, fit, align, paper, expected) in [
        (
            &wide,
            Fit::Cover,
            (Align::Left, VerticalAlign::Center),
            None,
            vec![r#"<a:srcRect l="0" r="52861"/>"#],
        ),
        (
            &tall,
            Fit::Cover,
            (Align::Center, VerticalAlign::Top),
            None,
            vec![r#"<a:srcRect t="0" b="52859"/>"#],
        ),
        (
            &wide,
            Fit::Contain,
            (Align::Center, VerticalAlign::Bottom),
            None,
            vec![
                r#"<wp:extent cx="7560310" cy="5040207"/>"#,
                r#"<wp:positionV relativeFrom="page"><wp:posOffset>5651923</wp:posOffset>"#,
                r#"<wp:positionH relativeFrom="page"><wp:posOffset>0</wp:posOffset>"#,
            ],
        ),
        (
            &tall,
            Fit::Contain,
            (Align::Right, VerticalAlign::Center),
            None,
            vec![
                r#"<wp:extent cx="3564043" cy="10692130"/>"#,
                r#"<wp:positionH relativeFrom="page"><wp:posOffset>3996267</wp:posOffset>"#,
            ],
        ),
        (
            &tall,
            Fit::Stretch,
            (Align::Right, VerticalAlign::Top),
            Some("us-letter"),
            vec![r#"<wp:extent cx="7772400" cy="10058400"/>"#],
        ),
    ] {
        prepared.design.page.paper = paper.map(Into::into);
        prepared.design.page.background = background(path, fit, align, First);
        let bytes = write(&prepared, None);
        let found = anchors(&part(&bytes, "word/header1.xml"));
        assert_eq!(found.len(), 1);
        for expected in expected {
            assert!(found[0].contains(expected), "{expected} in {}", found[0]);
        }
        assert_eq!(
            found[0].contains("a:srcRect"),
            fit == Fit::Cover,
            "{fit:?}"
        );
    }
}

/// A renderer that reads a 40 x 20 px raster at Typst's 72 px to the inch,
/// as the real one reads a GIF or WebP without a density.
struct PixelRenderer;
impl Renderer for PixelRenderer {
    fn equation(
        &mut self, _: &str, _: MathDialect, _: bool,
    ) -> Result<Picture> {
        Err(Error::Other("no equations in fixture".into()))
    }
    fn image(
        &mut self, _: &[u8], _: &str, width: Option<f64>, _: Option<&str>,
    ) -> Result<Picture> {
        let width = width.unwrap_or(40.0);
        Ok(Picture {
            png: png_header(40, 20),
            svg: None,
            width_pt: width,
            height_pt: width / 2.0,
            baseline_pt: width / 2.0,
        })
    }
    fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
        Err(Error::Other("no equations in fixture".into()))
    }
}

#[test]
fn gif_furniture_takes_the_natural_size_of_html_and_the_pdf() {
    // A GIF has no density: it takes the design's, 96 dpi unless set, as
    // the HTML margin box and the PDF's `natural_width` do (design.md
    // §4.5), not the renderer's 72 dpi.
    let directory = tempfile::tempdir().unwrap();
    let gif = directory.path().join("anim.gif");
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend(40_u16.to_le_bytes());
    bytes.extend(20_u16.to_le_bytes());
    bytes.extend([0, 0, 0, b';']);
    std::fs::write(&gif, bytes).unwrap();
    let mut prepared = letter();
    let header = prepared.design.page.header.as_mut().unwrap();
    let image = header.first.as_mut().unwrap().image.as_mut().unwrap();
    image.path = gif.clone();
    image.width = None;
    for (dpi, emu) in [(None, 381_000), (Some(150.0), 243_840)] {
        prepared.design.image.dpi = dpi;
        let sizing = writer::assets::natural_size::Sizing::new(
            &prepared.config, &prepared.design,
        );
        let natural =
            writer::assets::natural_size::design_image_size(&sizing, &gif)
                .unwrap();
        assert_eq!((natural.width.0 * 12700.0).round(), f64::from(emu));
        let options = DocxOptions {
            config: &prepared.config,
            design: &prepared.design,
            reference: None,
            source_date_epoch: None,
            all_styles: false,
        };
        let output = writer::docx::write(
            &prepared.document, &prepared.assets, &mut PixelRenderer, &options,
        )
        .unwrap();
        let first = part(&output.bytes, "word/header1.xml");
        let extent = format!("<wp:extent cx=\"{emu}\" cy=\"{}\"/>", emu / 2);
        assert!(first.contains(&extent), "{dpi:?}: {first}");
    }
}
