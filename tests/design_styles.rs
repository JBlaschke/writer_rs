//! Named paragraph styles share the same selection across output formats.

use std::io::{Cursor, Read};
use std::path::Path;

use writer::config::Target;
use writer::design::{Design, Layer, Origin, merge};
use writer::pipeline::{self, BuildOptions, WorldSlot};

fn part(bytes: &[u8], name: &str) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut text = String::new();
    archive.by_name(name).unwrap().read_to_string(&mut text).unwrap();
    text
}

fn design(value: serde_json::Value, root: &Path) -> Design {
    merge(&[Layer {
        table: value.as_object().unwrap().clone(),
        base_dir: root,
        origin: Origin::FrontMatter,
    }])
    .unwrap()
}

#[test]
fn class_and_attribute_routes_share_html_typst_and_word_styles() {
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("document.md");
    std::fs::write(&input, concat!(
        ":::recipient\nFirst recipient\n:::\n\n",
        ":::x {custom-style=\"recipient\"}\nSecond recipient\n:::\n\n",
        ":::inside-address\nInside address\n:::\n\n",
        "::::closing\n:::signoff {custom-style=\"Closing\"}\nYours sincerely\n:::\n",
        ":::signature\nA Writer\n:::\n::::\n\n",
        ":::date\n1 November 2026\n:::\n\n:::salutation\nDear colleague\n:::\n",
    )).unwrap();
    std::fs::write(
        root.path().join("writer.toml"),
        "[pdf]\nsystem_fonts = false\n",
    )
    .unwrap();
    let mut opts = BuildOptions::new(&input);
    opts.cli.theme = Some(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/design/letter/theme")
            .to_string_lossy()
            .into(),
    );
    let report = pipeline::build_targets(
        &opts,
        &[Target::Html, Target::Docx, Target::Typst, Target::Pdf],
        &mut WorldSlot::new(),
    );
    assert!(report.prepared.is_ok());
    for result in &report.targets {
        assert!(result.written.is_ok(), "{:?}", result.written);
    }
    let html = std::fs::read_to_string(root.path().join("dist/document.html"))
        .unwrap();
    assert!(
        html.contains("<div class=\"recipient\" data-style=\"Recipient\">")
    );
    assert!(html.contains("<div class=\"x\" data-style=\"Recipient\">"));
    let prepared = report.prepared.unwrap();
    insta::assert_snapshot!(
        "named_styles_css",
        writer::html::design::styles_css(&prepared.design)
    );
    let source =
        std::fs::read_to_string(root.path().join("dist/document.typ")).unwrap();
    assert!(source.contains("writer-div(style: \"Recipient\""));
    assert!(source.contains("writer-div(style: \"Closing\""));
    let bytes = std::fs::read(root.path().join("dist/document.docx")).unwrap();
    assert!(writer::docx::validate(&bytes, &Default::default()).is_empty());
    let styles = part(&bytes, "word/styles.xml");
    let document = part(&bytes, "word/document.xml");
    insta::assert_snapshot!("named_styles_word", styles);
    assert_eq!(document.matches("w:pStyle w:val=\"Recipient\"").count(), 2);
    assert!(styles.contains("w:after=\"340\""));
    assert!(styles.contains("w:line=\"242\""));
    // A div's paragraphs keep their own space between themselves, which the
    // emitter writes on them (design.md §8.5): no style merges it away.
    assert!(!styles.contains("w:contextualSpacing"));
    assert_eq!(styles.matches("w:styleId=\"Date\"").count(), 1);
    let date = styles
        .split_once("<w:name w:val=\"Date\"/>")
        .unwrap()
        .1
        .split_once("</w:style>")
        .unwrap()
        .0;
    assert!(date.contains("<w:sz w:val=\"20\"/>"));
    // Layer 0's Date (T109) stays underneath the theme's two keys: its
    // space before, centring and muted colour; the body's face.
    assert!(date.contains("<w:basedOn w:val=\"Normal\"/>"));
    assert!(date.contains("<w:spacing w:before=\"200\" w:after=\"170\"/>"));
    assert!(date.contains("<w:jc w:val=\"center\"/>"));
    assert!(date.contains("<w:color w:val=\"575757\"/>"));
    assert!(!date.contains("w:rFonts"));
    let findings = writer::check::design::unused_styles(
        &prepared.design, &prepared.document,
    );
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn unused_styles_warn_once_and_unknown_attributes_can_fall_back_to_class() {
    use serde_json::json;
    let root = tempfile::tempdir().unwrap();
    let value = design(
        json!({"styles":{"Postscript":{}, "Recipient":{}}}),
        root.path(),
    );
    let mut attrs = writer::ir::Attrs::default();
    attrs.classes.push("recipient".into());
    attrs.pairs.insert("custom-style".into(), "Other".into());
    assert_eq!(writer::design::style_for(&value, &attrs), Some("Recipient"));
    let mut document: writer::ir::Document = serde_json::from_value(json!({
        "meta": {}, "blocks": [], "features": {}, "assets": [],
        "source": {"path": "document.md", "kind": "markdown", "base_dir": "."},
    }))
    .unwrap();
    document.blocks.push(writer::ir::Block::Div {
        attrs,
        blocks: Vec::new(),
        span: None,
    });
    let findings = writer::check::design::unused_styles(&value, &document);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code, "design-style-unused");
    assert!(findings[0].message.contains("Postscript"));
    // Writer's own paragraphs and runs carry Word vocabulary names and the
    // header furniture's Header: never unused (D70: the character names
    // too, such as a notebook panel's Subcaption).
    let value = design(
        json!({"styles":{
            "Date":{}, "Heading-1":{}, "Header":{}, "Subcaption":{},
            "Verbatim Char":{}
        }}),
        root.path(),
    );
    let findings = writer::check::design::unused_styles(&value, &document);
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn list_items_spaces_warn_that_only_word_applies_them() {
    use serde_json::json;
    let root = tempfile::tempdir().unwrap();
    // `[design.lists] tight_spacing` is the one key for a tight list's
    // spaces (C3); `List Item` is Word's style for it, which the design
    // writes.
    let value = design(
        json!({"styles":{"List-Item":{"space_after":"2pt"}}}),
        root.path(),
    );
    let findings = writer::check::design::list_item_spaces(&value);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code, "design-list-item-spaces");
    assert!(findings[0].message.contains("tight_spacing"));
    let value = design(
        json!({"styles":{"List Item":{"color":"#336699"}}}),
        root.path(),
    );
    assert!(writer::check::design::list_item_spaces(&value).is_empty());
    let builtin =
        merge(&[writer::design::defaults::layer(writer::design::APPLIED)])
            .unwrap();
    assert!(writer::check::design::list_item_spaces(&builtin).is_empty());
}

#[test]
fn style_selectors_and_families_are_escaped_and_explicit_false_is_preserved() {
    use serde_json::json;
    let root = tempfile::tempdir().unwrap();
    let value = design(
        json!({"styles":{"A\"B\\C":{
            "font":"Family\"Name", "italic":false, "weight":400, "align":"justify",
        }}}),
        root.path(),
    );
    let css = writer::html::design::styles_css(&value);
    assert!(css.contains("[data-style=\"A\\\"B\\\\C\"]"));
    assert!(css.contains("font-family:\"Family\\\"Name\""));
    assert!(css.contains("font-style:normal"));
    assert!(css.contains("text-align:justify"));
    assert!(css.contains(" p{text-align:inherit}"));
    let styles = writer::docx::StyleTable::generated(&value).to_xml();
    assert!(styles.contains("<w:b w:val=\"0\"/>"));
    assert!(styles.contains("<w:i w:val=\"0\"/>"));
}

#[test]
fn normalized_reference_vocabulary_styles_keep_their_definition() {
    use serde_json::json;
    use writer::docx::{StyleKind, StyleTable};
    let root = tempfile::tempdir().unwrap();
    let value =
        design(json!({"styles":{"Heading-1":{"size":"12pt"}}}), root.path());
    let reference = r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:type="paragraph" w:styleId="LocalizedHeading"><w:name w:val="heading 1"/><w:rPr><w:sz w:val="62"/></w:rPr></w:style></w:styles>"#;
    let table =
        StyleTable::from_reference_with_design(reference, &value).unwrap();
    assert_eq!(
        table.id_for("Heading-1", StyleKind::Paragraph),
        Some("LocalizedHeading")
    );
    let xml = table.to_xml();
    assert!(xml.contains("w:val=\"62\""));
    assert!(!xml.contains("w:val=\"24\""));
}

#[test]
fn a_div_that_names_two_styles_warns_that_only_the_first_applies() {
    // D49, C81: a div takes one design style, the first its custom-style
    // and classes name; nesting divs combines them.
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("document.md");
    std::fs::write(
        &input,
        concat!(
            "::: {.center .small}\nOne\n:::\n\n",
            ":::: small\n::: {.center .Center .aside}\nTwo\n:::\n::::\n\n",
            "Three[^1]\n\n",
            "[^1]: Note.\n\n    ::: {.large .right}\n    Four\n    :::\n",
        ),
    )
    .unwrap();
    let prepared = pipeline::prepare(&BuildOptions::new(&input)).unwrap();
    let findings = writer::check::design::combined_styles(
        &prepared.design, &prepared.document,
    );
    let messages: Vec<_> = findings
        .iter()
        .map(|finding| {
            assert_eq!(finding.code, "design-style-multiple");
            (
                finding.span.as_ref().map(|span| span.start_line),
                &finding.message,
            )
        })
        .collect();
    assert_eq!(
        messages,
        [
            (
                Some(1),
                &"a div names the design styles \"center\" and \"small\": \
                  only \"center\" applies in HTML, the PDF and Word; nest \
                  one div in another to combine them"
                    .to_owned()
            ),
            (
                Some(15),
                &"a div names the design styles \"large\" and \"right\": \
                  only \"large\" applies in HTML, the PDF and Word; nest \
                  one div in another to combine them"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn an_empty_div_takes_its_style_only_when_the_style_draws() {
    // C139: an empty div whose style draws nothing is no block, so HTML and
    // the PDF leave its style and spaces out, as Word writes only its
    // bookmark; a top border draws, so that div keeps its style, and so
    // does a left bar over top padding (C142), not one without. A div
    // that holds only a raw block of another format or an empty div holds
    // nothing too (C141). Each keeps its id, and the PDF's source keeps its
    // classes in a `writer-div` with `style: none` (C143).
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("document.md");
    std::fs::write(
        &input,
        concat!(
            "Before\n\n::: ten {#gap}\n:::\n\n",
            "::: ruled {#line}\n:::\n\n::: bar\n:::\n\n::: flat\n:::\n\n",
            "::: ten\n```{=latex}\n\\relax\n```\n:::\n\n",
            ":::: ten\n::: foo\n:::\n::::\n\nAfter\n",
        ),
    )
    .unwrap();
    std::fs::write(root.path().join("writer.toml"), concat!(
        "[design.styles.ten]\nspace_before = '10pt'\nspace_after = '10pt'\n",
        "[design.styles.ruled]\nspace_before = '10pt'\n",
        "border = { side = 'top', width = '1pt' }\n",
        "[design.styles.bar]\nspace_before = '10pt'\n",
        "border = { side = 'left', width = '2pt' }\n",
        "padding = { top = '6pt' }\n",
        "[design.styles.flat]\nspace_before = '10pt'\n",
        "border = { side = 'left', width = '2pt' }\n",
    ))
    .unwrap();
    let report = pipeline::build_targets(
        &BuildOptions::new(&input),
        &[Target::Html, Target::Typst],
        &mut WorldSlot::new(),
    );
    for result in &report.targets {
        assert!(result.written.is_ok(), "{:?}", result.written);
    }
    let html = std::fs::read_to_string(root.path().join("dist/document.html"))
        .unwrap();
    assert!(html.contains("<div id=\"gap\" class=\"ten\"></div>"), "{html}");
    assert!(html.contains("class=\"ruled\" data-style=\"ruled\">"));
    assert!(html.contains("<div class=\"bar\" data-style=\"bar\"></div>"));
    assert!(html.contains("<div class=\"flat\"></div>"), "{html}");
    assert!(html.contains("<div class=\"ten\">\n<div class=\"foo\"></div>"));
    let main = &html[html.find("<main").unwrap()..];
    assert!(!main.contains("data-style=\"ten\""), "{main}");
    let source =
        std::fs::read_to_string(root.path().join("dist/document.typ")).unwrap();
    assert!(source.contains("<gap>"), "{source}");
    assert!(source.contains("<line>"), "{source}");
    assert!(!source.contains("writer-div(style: \"ten\""), "{source}");
    assert!(source.contains(
        "#metadata(none) <gap>\n#writer-div(style: none, classes: (\"ten\",))[\n]"
    ));
    assert_eq!(
        source.matches("#writer-div(style: none, classes: (\"ten\",))").count(),
        3,
        "{source}"
    );
    assert!(source.contains("writer-div(style: \"ruled\""), "{source}");
    assert!(source.contains("writer-div(style: \"bar\""), "{source}");
    assert!(source.contains("#writer-div(style: none, classes: (\"flat\",))"));
}
