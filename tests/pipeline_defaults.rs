//! A document without `[design]` gets writer's built-in design in Word and
//! the PDF (R13 §4.1, T108): Libertinus Serif at 11 pt on a 1.6 pitch,
//! 12.65 pt between paragraphs, 25 mm margins, the built-in text colour,
//! nothing justified; `[pdf] paper` still names the paper.

use std::io::{Cursor, Read};
use std::path::Path;

use typst::layout::{Frame, FrameItem, Point, Transform};
use typst::visualize::Paint;
use writer::docx::{DocxOptions, Picture, Renderer};
use writer::error::{Error, Result};
use writer::ir::MathDialect;
use writer::pipeline::{self, BuildOptions, Prepared, WorldSlot};
use writer::typst::compile::compile_document;

const TOLERANCE: f64 = 0.01;

/// Two lines of one paragraph and a second paragraph.
const BODY: &str = "LINEONE\\\nLINETWO\n\nPARATWO\n";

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

/// Prepares `BODY` under a `writer.toml` with `extra` and no `[design]`.
fn prepare(root: &Path, extra: &str) -> (Prepared, BuildOptions) {
    std::fs::write(
        root.join("writer.toml"),
        format!("[pdf]\nsystem_fonts = false\n{extra}"),
    )
    .unwrap();
    let input = root.join("doc.md");
    std::fs::write(&input, BODY).unwrap();
    let options = BuildOptions::new(input);
    let prepared = pipeline::prepare(&options).unwrap();
    assert!(prepared.design.declared && !prepared.design.user_declared);
    (prepared, options)
}

/// `word/document.xml` and `word/styles.xml`.
fn word(prepared: &Prepared) -> (String, String) {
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
    let mut archive = zip::ZipArchive::new(Cursor::new(&output.bytes)).unwrap();
    let mut part = |name: &str| {
        let mut xml = String::new();
        archive.by_name(name).unwrap().read_to_string(&mut xml).unwrap();
        xml
    };
    (part("word/document.xml"), part("word/styles.xml"))
}

/// Every text run of `frame`: its text, the page position of the start of
/// its baseline in pt, and its fill as `#rrggbb`.
fn runs(
    frame: &Frame, transform: Transform,
    result: &mut Vec<(String, f64, f64, String)>,
) {
    for (position, item) in frame.items() {
        let transform =
            transform.pre_concat(Transform::translate(position.x, position.y));
        match item {
            FrameItem::Group(group) => runs(
                &group.frame,
                transform.pre_concat(group.transform),
                result,
            ),
            FrameItem::Text(run) => {
                let at = Point::zero().transform(transform);
                let fill = match &run.fill {
                    Paint::Solid(color) => color.to_hex().to_string(),
                    other => format!("{other:?}"),
                };
                result.push((
                    run.text.to_string(),
                    at.x.to_pt(),
                    at.y.to_pt(),
                    fill,
                ));
            }
            _ => {}
        }
    }
}

#[test]
fn word_gets_the_built_in_text_and_page() {
    let directory = tempfile::tempdir().unwrap();
    let (prepared, _) = prepare(directory.path(), "");
    let (document, styles) = word(&prepared);
    let defaults = styles
        .split_once("<w:docDefaults>")
        .and_then(|(_, rest)| rest.split_once("</w:docDefaults>"))
        .unwrap()
        .0;
    for expected in [
        "<w:rFonts w:ascii=\"Libertinus Serif\" w:hAnsi=\"Libertinus Serif\"",
        "<w:color w:val=\"23262B\"/>",
        "<w:sz w:val=\"22\"/>",
        // 12.65 pt after each paragraph; 1.6 / 1.14 of Libertinus's single
        // line is Word's multiple (design.md §0.3).
        "<w:spacing w:after=\"253\" w:line=\"337\" w:lineRule=\"auto\"/>",
        "<w:jc w:val=\"left\"/>",
    ] {
        assert!(defaults.contains(expected), "{expected} in {defaults}");
    }
    assert!(!styles.contains("Calibri"), "{styles}");
    // A4 with 25 mm (1417 twips) on every side.
    assert!(document.contains("<w:pgSz w:w=\"11906\" w:h=\"16838\"/>"));
    assert!(document.contains(
        "<w:pgMar w:top=\"1417\" w:right=\"1417\" w:bottom=\"1417\" w:left=\"1417\""
    ));

    let (prepared, _) = prepare(directory.path(), "paper = \"us-letter\"\n");
    assert_eq!(prepared.design.page.paper.as_deref(), Some("us-letter"));
    let (document, _) = word(&prepared);
    assert!(document.contains("<w:pgSz w:w=\"12240\" w:h=\"15840\"/>"));
}

#[test]
fn the_pdf_gets_the_built_in_line_boxes_page_and_colour() {
    let directory = tempfile::tempdir().unwrap();
    let (prepared, options) = prepare(directory.path(), "");
    let mut worlds = WorldSlot::new();
    let world = worlds.get(Some(&prepared), &options).unwrap();
    pipeline::load_typst_main(&prepared, &options, world).unwrap();
    let (document, diagnostics) =
        compile_document(world).into_result().unwrap();
    assert!(!diagnostics.has_errors(), "{diagnostics:?}");
    let page = &document.pages()[0];
    // A4.
    assert!((page.frame.width().to_pt() - 595.276).abs() < TOLERANCE);
    let mut found = Vec::new();
    runs(&page.frame, Transform::identity(), &mut found);
    // The first baseline is 0.894 em below the 25 mm margin; the pitch is
    // 1.6 × 11 pt; the next paragraph is the line's 7.766 pt below the
    // baseline, 12.65 pt and 9.834 pt further.
    for (marker, y) in
        [("LINEONE", 80.700), ("LINETWO", 98.3), ("PARATWO", 128.55)]
    {
        let (_, x, actual, fill) = found
            .iter()
            .find(|(text, ..)| text == marker)
            .unwrap_or_else(|| panic!("no {marker}: {found:?}"));
        assert!((actual - y).abs() < TOLERANCE, "{marker}: {actual} pt");
        assert!((x - 70.866).abs() < TOLERANCE, "{marker}: x {x} pt");
        assert_eq!(fill, "#23262b", "{marker}");
    }
}
