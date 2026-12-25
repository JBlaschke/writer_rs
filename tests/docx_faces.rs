//! Word's faces (T117, C77, C78, D52): a weight names the face Typst
//! selects for it, by the family Word reaches that face by (its name ID 1)
//! and its own bold and italic bits. Source Sans 3 at 600 is "Source Sans
//! 3 SemiBold", not bold; Libertinus Serif and New Computer Modern at 700
//! are their own family, bold; a family with no readable file keeps `w:b`
//! from 600 up. Styles, the title block's name, a caption's label, the
//! furniture's lines, the head rows and header cells take the face, and
//! Strong inside them the face 300 heavier.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use serde_json::{Value, json};
use writer::docx::{DocxOptions, Picture, Renderer, ValidateOptions};
use writer::error::{Error, Result};
use writer::ir::{Document, MathDialect};
use writer::pipeline::{self, BuildOptions, Prepared};

/// r12's four faces of Source Sans 3: Regular, Italic, SemiBold, Bold.
const FONTS: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/xfmt/r12/theme/assets/fonts");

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

/// A `writer.toml` setting the text in Source Sans 3 from r12's files, with
/// no system fonts, then `extra`.
fn source_sans(extra: &str) -> String {
    let files = ["Regular", "Italic", "SemiBold", "Bold"]
        .map(|face| format!("'{FONTS}/SourceSans3-{face}.ttf'"))
        .join(", ");
    format!(
        "[pdf]\nsystem_fonts = false\n\n[design.fonts]\n\
         body = {{ family = \"Source Sans 3\", files = [{files}] }}\n\
         heading = \"Source Sans 3\"\n\n{extra}"
    )
}

/// `body` prepared under `config`.
fn prepare(config: &str, body: &str) -> Prepared {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("writer.toml"), config).unwrap();
    let input = dir.path().join("doc.md");
    std::fs::write(&input, body).unwrap();
    pipeline::prepare(&BuildOptions::new(input)).unwrap()
}

/// The XML parts of `doc` under the design and configuration `prepared`
/// holds, validated.
fn emit(doc: &Document, prepared: &Prepared) -> BTreeMap<String, String> {
    let output = writer::docx::write(
        doc,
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
    let mut parts = BTreeMap::new();
    for index in 0..archive.len() {
        let mut part = archive.by_index(index).unwrap();
        let name = part.name().unwrap().into_owned();
        if name.ends_with(".xml") {
            let mut xml = String::new();
            part.read_to_string(&mut xml).unwrap();
            parts.insert(name, xml);
        }
    }
    parts
}

/// The XML parts of the Markdown `body` under `config`.
fn build(config: &str, body: &str) -> BTreeMap<String, String> {
    let prepared = prepare(config, body);
    emit(&prepared.document, &prepared)
}

/// The XML parts of the IR `blocks` under `config`.
fn designed(config: &str, blocks: Vec<Value>) -> BTreeMap<String, String> {
    let doc = serde_json::from_value(json!({
        "meta": {}, "blocks": blocks, "features": {},
        "source": {"path": "/faces.md", "kind": "markdown", "base_dir": "/"},
        "assets": [], "includes": [], "resolved": {}
    }))
    .unwrap();
    emit(&doc, &prepare(config, "x\n"))
}

/// The style whose id is `id`, from its opening tag to its end.
fn style<'a>(styles: &'a str, id: &str) -> &'a str {
    let marker = format!("w:styleId=\"{id}\"");
    let at = styles.find(&marker).unwrap_or_else(|| panic!("no style {id}"));
    let start = styles[..at].rfind("<w:style ").unwrap();
    let end = at + styles[at..].find("</w:style>").unwrap();
    &styles[start..end]
}

/// The run whose text starts with `text`, from `<w:r>` to that text.
fn run<'a>(xml: &'a str, text: &str) -> &'a str {
    let marker = format!("xml:space=\"preserve\">{text}");
    let at = xml.find(&marker).unwrap_or_else(|| panic!("no run {text:?}"));
    &xml[xml[..at].rfind("<w:r>").unwrap()..at]
}

/// The `w:rFonts` naming `family`.
fn fonts(family: &str) -> String {
    format!(
        "<w:rFonts w:ascii=\"{family}\" w:hAnsi=\"{family}\" \
         w:cs=\"{family}\"/>"
    )
}

const NOT_BOLD: &str = "<w:b w:val=\"0\"/><w:bCs w:val=\"0\"/>";
const BOLD: &str = "<w:b/><w:bCs/>";

#[test]
fn source_sans_3_at_600_is_its_semibold_face_not_bold() {
    let config = source_sans("[design.styles.\"Heading 2\"]\nweight = 600\n");
    let parts = build(&config, "# One\n\n## Two\n\nText.\n");
    let styles = &parts["word/styles.xml"];
    let two = style(styles, "Heading2");
    assert!(two.contains(&fonts("Source Sans 3 SemiBold")), "{two}");
    assert!(two.contains(NOT_BOLD), "{two}");
    // At 700 the face is the family's bold.
    let one = style(styles, "Heading1");
    assert!(one.contains(&fonts("Source Sans 3")), "{one}");
    assert!(one.contains(BOLD), "{one}");
}

#[test]
fn libertinus_and_new_computer_modern_keep_their_family_and_w_b() {
    let parts = build("", "# One\n\nText.\n");
    let one = style(&parts["word/styles.xml"], "Heading1");
    assert!(one.contains(&fonts("Libertinus Serif")), "{one}");
    assert!(one.contains(BOLD), "{one}");
    // Libertinus Serif's semibold is a family of its own to Word.
    let config = "[design.styles.\"Heading 1\"]\nweight = 600\n";
    let parts = build(config, "# One\n\nText.\n");
    let one = style(&parts["word/styles.xml"], "Heading1");
    assert!(one.contains(&fonts("Libertinus Serif Semibold")), "{one}");
    assert!(one.contains(NOT_BOLD), "{one}");
    // New Computer Modern's faces share name ID 1, "NewComputerModern10",
    // with its regular: the design's family, bold.
    let config = concat!(
        "[design.fonts]\nbody = \"New Computer Modern\"\n",
        "heading = \"New Computer Modern\"\n",
    );
    let parts = build(config, "# One\n\nText.\n");
    let styles = &parts["word/styles.xml"];
    let one = style(styles, "Heading1");
    assert!(one.contains(&fonts("New Computer Modern")), "{one}");
    assert!(one.contains(BOLD), "{one}");
    assert!(!styles.contains("NewComputerModern10"));
}

#[test]
fn a_family_without_a_readable_file_keeps_w_b_from_600() {
    let config = concat!(
        "[pdf]\nsystem_fonts = false\n\n[design.fonts]\n",
        "body = \"Source Sans 3\"\nheading = \"Source Sans 3\"\n\n",
        "[design.styles.\"Heading 2\"]\nweight = 600\n",
    );
    let parts = build(config, "## Two **STRONG**\n\nText.\n");
    let styles = &parts["word/styles.xml"];
    let two = style(styles, "Heading2");
    assert!(two.contains(BOLD), "{two}");
    assert!(!styles.contains("SemiBold"));
    // D52: Strong is bold, in the paragraph's family.
    let strong = run(&parts["word/document.xml"], "STRONG");
    assert_eq!(strong, "<w:r><w:rPr><w:b/><w:bCs/></w:rPr><w:t ");
}

#[test]
fn strong_takes_the_face_300_heavier_than_the_text_around_it() {
    let config = source_sans(concat!(
        "[design.styles.\"Heading 2\"]\nweight = 600\n\n",
        "[design.styles.\"Heading 3\"]\nweight = 300\n",
    ));
    let body = concat!(
        "## Two **TWOSTRONG**\n\n### Three **THREESTRONG**\n\n",
        "Text **BODYSTRONG**.\n",
    );
    let parts = build(&config, body);
    let xml = &parts["word/document.xml"];
    // C78: 600 + 300 is the bold, 300 + 300 the semibold (r12 has no
    // light face: Heading 3 is set in the regular).
    let two = run(xml, "TWOSTRONG");
    assert!(two.contains(&fonts("Source Sans 3")), "{two}");
    assert!(two.contains(BOLD), "{two}");
    let three = run(xml, "THREESTRONG");
    assert!(three.contains(&fonts("Source Sans 3 SemiBold")), "{three}");
    assert!(three.contains(NOT_BOLD), "{three}");
    // Body text sets no weight: Strong is bold, as it was.
    let body = run(xml, "BODYSTRONG");
    assert_eq!(body, "<w:r><w:rPr><w:b/><w:bCs/></w:rPr><w:t ");
}

#[test]
fn emphasis_in_a_semibold_face_takes_its_italic() {
    // C78: Emph inside a face Word reaches by a family of its own takes
    // that weight's italic face by name, as the PDF and HTML set it; where
    // `w:i` on the face around reaches the italic, it stays `w:i`.
    let config = concat!(
        "[design.styles.\"Heading 2\"]\nweight = 600\n\n",
        "[design.styles.semiit]\nweight = 600\n",
    );
    let body = concat!(
        "# One *EMONE*\n\n## Two *EMTWO*\n\n",
        "::: semiit\nSemi *EMSEMI*\n:::\n",
    );
    let parts = build(config, body);
    let xml = &parts["word/document.xml"];
    // Libertinus Serif's semibold italic is a family of its own to Word,
    // without the italic bit.
    let semibold_italic = fonts("Libertinus Serif Semibold Italic");
    for text in ["EMTWO", "EMSEMI"] {
        let found = run(xml, text);
        assert!(found.contains(&semibold_italic), "{found}");
        assert!(found.contains(NOT_BOLD), "{found}");
        assert!(found.contains("<w:i w:val=\"0\"/>"), "{found}");
        assert!(!found.contains("<w:i/>"), "{found}");
    }
    // Heading 1 is Libertinus Serif with `w:b`: `w:i` reaches its italic.
    let one = run(xml, "EMONE");
    assert_eq!(one, "<w:r><w:rPr><w:i/><w:iCs/></w:rPr><w:t ");
}

#[test]
fn the_name_the_label_and_the_furniture_lines_take_the_face() {
    let config = source_sans(concat!(
        "[design.title_block]\nname_weight = 600\n\n",
        "[design.caption]\nlabel_weight = 600\n\n",
        "[design.page.footer]\n",
        "lines = [{ text = \"FOOTLINE\", weight = 600 }, \"PLAINLINE\"]\n",
    ));
    let body = concat!(
        "---\ntitle: Faces\nauthor: NAMEX\n---\n\n",
        "Table: CAPTIONX {#tbl-a}\n\n",
        "| a | b |\n|---|---|\n| 1 | 2 |\n",
    );
    let parts = build(&config, body);
    let xml = &parts["word/document.xml"];
    let semibold = format!("{}{NOT_BOLD}", fonts("Source Sans 3 SemiBold"));
    let name = run(xml, "NAMEX");
    assert!(name.contains(&semibold), "{name}");
    let label = run(xml, "Table\u{a0}");
    assert!(label.contains(&semibold), "{label}");
    let footer = parts
        .iter()
        .find(|(name, xml)| name.contains("footer") && xml.contains("FOOTLINE"))
        .map(|(_, xml)| xml.as_str())
        .expect("a footer part");
    let line = run(footer, "FOOTLINE");
    assert!(line.contains(&semibold), "{line}");
    // A line at the furniture's own 400 is the family's regular.
    let plain = run(footer, "PLAINLINE");
    assert!(plain.contains(&fonts("Source Sans 3")), "{plain}");
    assert!(plain.contains(NOT_BOLD), "{plain}");
}

fn text(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

/// A cell holding `inlines`, a header cell (`<th>`) where `header` says.
fn cell(inlines: Vec<Value>, header: bool) -> Value {
    json!({"inlines": inlines, "header": header})
}

#[test]
fn head_rows_and_header_cells_take_the_face() {
    let config = source_sans("[design.table]\nheader_weight = 600\n");
    let strong =
        |label: &str| json!({"type": "strong", "inlines": [text(label)]});
    let table = json!({
        "type": "table", "columns": [{}, {}],
        "head": [
            {"cells": [cell(vec![text("HEADA")], true),
                       cell(vec![strong("HEADSTRONG")], true)]},
            {"cells": [cell(vec![text("HEADC")], true),
                       cell(vec![text("HEADD")], true)]},
        ],
        "body": [{"cells": [cell(vec![text("ROWHEAD")], true),
                            cell(vec![text("BODY")], false)]}],
        "foot": [], "attrs": {}
    });
    let parts = designed(&config, vec![table]);
    let semibold = format!("{}{NOT_BOLD}", fonts("Source Sans 3 SemiBold"));
    // The first head row takes the face from the Table style's firstRow.
    let table = style(&parts["word/styles.xml"], "Table");
    let first = &table[table.find("w:type=\"firstRow\"").unwrap()..];
    let rpr = &first[..first.find("</w:rPr>").unwrap()];
    assert!(rpr.contains("w:ascii=\"Source Sans 3 SemiBold\""), "{rpr}");
    assert!(rpr.ends_with(NOT_BOLD), "{rpr}");
    let xml = &parts["word/document.xml"];
    assert_eq!(run(xml, "HEADA"), "<w:r><w:t ");
    // The other head rows and a header cell in the body, directly.
    for text in ["HEADC", "HEADD", "ROWHEAD"] {
        let found = run(xml, text);
        assert!(found.contains(&semibold), "{text}: {found}");
    }
    assert_eq!(run(xml, "BODY"), "<w:r><w:t ");
    // C78: Strong in the first head row is 900, the bold.
    let strong = run(xml, "HEADSTRONG");
    assert!(strong.contains(&fonts("Source Sans 3")), "{strong}");
    assert!(strong.contains(BOLD), "{strong}");
}
