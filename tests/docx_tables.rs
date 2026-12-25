//! Editable DOCX tables and malformed-grid recovery contracts, and the
//! tables of the built-in design (design.md §0.4, T114; C35 to C40): the
//! Table style's rules, inset and head row from `[design.table]`, the
//! table's spaces on the paragraphs around it, its width, and its cells
//! at a container's text. At layer 0's 11 pt: the rules `w:sz` 12 and 6,
//! the inset 143 twips, the spaces 330 and Figure's 385.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use quick_xml::events::Event;
use serde_json::{Value, json};
use writer::assets::registry::AssetRegistry;
use writer::config::Config;
use writer::docx::{
    DocxOptions, DocxOutput, Picture, Renderer, ValidateOptions, validate,
    write,
};
use writer::error::{Error, Result};
use writer::ir::{Document, MathDialect};
use writer::pipeline::{self, BuildOptions, Prepared};
use writer::resolve::anchor;

const PNG: &[u8] = include_bytes!("fixtures/md/images/plot.png");

struct NoRenderer;

impl Renderer for NoRenderer {
    fn equation(
        &mut self, _: &str, _: MathDialect, _: bool,
    ) -> Result<Picture> {
        Err(Error::Other("table tests do not render equations".into()))
    }

    fn image(
        &mut self, _: &[u8], _: &str, _: Option<f64>, _: Option<&str>,
    ) -> Result<Picture> {
        Err(Error::Other("table tests only use native PNG images".into()))
    }

    fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
        Err(Error::Other("table tests do not render MathML".into()))
    }
}

fn document(blocks: Vec<Value>) -> Document {
    serde_json::from_value(json!({
        "meta": {}, "blocks": blocks, "features": {},
        "source": {
            "path": "/tables.md", "kind": "markdown", "base_dir": "/"
        },
        "assets": [], "includes": [], "resolved": {}
    }))
    .unwrap()
}

fn text(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

fn cell(text_value: &str) -> Value {
    json!({"inlines": [text(text_value)]})
}

/// A header cell (`<th>`) holding `text_value`.
fn header(text_value: &str) -> Value {
    json!({"inlines": [text(text_value)], "header": true})
}

fn table(columns: Vec<Value>, rows: Vec<Vec<Value>>) -> Value {
    let rows: Vec<_> =
        rows.into_iter().map(|cells| json!({"cells": cells})).collect();
    json!({
        "type": "table", "columns": columns,
        "head": [], "body": rows, "foot": [], "attrs": {}
    })
}

fn note(label: &str, number: u32, contents: &str) -> Value {
    json!({
        "type": "footnote", "label": label, "number": number,
        "blocks": [{"type": "paragraph", "inlines": [text(contents)]}]
    })
}

fn image() -> Value {
    json!({
        "type": "image", "url": "asset:32debefb8003",
        "alt": [text("plot")], "attrs": {"pairs": {"width": "100%"}}
    })
}

fn emit(doc: &Document) -> DocxOutput {
    let mut assets = AssetRegistry::new();
    assert_eq!(
        assets.register_bytes(PNG.to_vec(), "image/png", "plot.png"),
        "32debefb8003"
    );
    let output = write(
        doc,
        &assets,
        &mut NoRenderer,
        &DocxOptions {
            design: &Default::default(),
            config: &Config::default(),
            reference: None,
            source_date_epoch: Some("0".into()),
            all_styles: false,
        },
    )
    .unwrap();
    let violations =
        validate(&output.bytes, &ValidateOptions { builtin_styles: true });
    assert!(violations.is_empty(), "{violations:#?}");
    output
}

fn fixture() -> Document {
    serde_json::from_str(include_str!("fixtures/docx/ir/tables.json")).unwrap()
}

fn xml_parts(output: &DocxOutput) -> BTreeMap<String, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(&output.bytes)).unwrap();
    let mut parts = BTreeMap::new();
    for index in 0..archive.len() {
        let mut part = archive.by_index(index).unwrap();
        let name = part.name().unwrap().into_owned();
        if name.ends_with(".xml") || name.ends_with(".rels") {
            let mut xml = String::new();
            part.read_to_string(&mut xml).unwrap();
            parts.insert(name, xml);
        }
    }
    parts
}

fn elements<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let start = format!("<{tag}>");
    let end = format!("</{tag}>");
    xml.split(&start)
        .skip(1)
        .map(|rest| rest.split_once(&end).unwrap().0)
        .collect()
}

fn values(xml: &str, tag: &str, attribute: &str) -> Vec<String> {
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut values = Vec::new();
    loop {
        match reader.read_event().unwrap() {
            Event::Start(element) | Event::Empty(element)
                if element.name().as_ref() == tag =>
            {
                for value in element.attributes() {
                    let value = value.unwrap();
                    if value.key.as_ref() == attribute {
                        values.push(
                            value
                                .normalized_value(
                                    quick_xml::XmlVersion::Implicit1_0,
                                )
                                .unwrap()
                                .into_owned(),
                        );
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    values
}

fn numbers(xml: &str, tag: &str, attribute: &str) -> Vec<u32> {
    values(xml, tag, attribute)
        .iter()
        .map(|value| value.parse().unwrap())
        .collect()
}

/// The paragraph between two tables, or after a table that ends the body
/// or a footnote (C38).
fn separator(before: u32) -> String {
    format!(
        concat!(
            "<w:p><w:pPr><w:spacing w:before=\"{}\" w:after=\"0\" ",
            "w:line=\"14\" w:lineRule=\"exact\"/><w:rPr><w:sz w:val=\"2\"/>",
            "<w:szCs w:val=\"2\"/></w:rPr></w:pPr></w:p>"
        ),
        before
    )
}

fn usable_width(xml: &str) -> u32 {
    numbers(xml, "w:pgSz", "w:w")[0]
        - numbers(xml, "w:pgMar", "w:left")[0]
        - numbers(xml, "w:pgMar", "w:right")[0]
        - numbers(xml, "w:pgMar", "w:gutter")[0]
}

/// A document under the built-in design, layer 0.
const CONFIG: &str = "[document]\nlang = \"en-GB\"\n";

/// `body` prepared under `config`, with `files` beside it.
fn prepare(config: &str, files: &[(&str, &str)], body: &str) -> Prepared {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("writer.toml"), config).unwrap();
    for (name, text) in files {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    let input = dir.path().join("doc.md");
    std::fs::write(&input, body).unwrap();
    pipeline::prepare(&BuildOptions::new(input)).unwrap()
}

/// The XML parts of `doc` under the design and configuration `prepared`
/// resolved.
fn emit_prepared(
    doc: &Document, prepared: &Prepared,
) -> BTreeMap<String, String> {
    let output = write(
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
    let violations =
        validate(&output.bytes, &ValidateOptions { builtin_styles: true });
    assert!(violations.is_empty(), "{violations:#?}");
    xml_parts(&output)
}

/// The XML parts of the Markdown `body` built under `config`.
fn build(
    config: &str, files: &[(&str, &str)], body: &str,
) -> BTreeMap<String, String> {
    let prepared = prepare(config, files, body);
    emit_prepared(&prepared.document, &prepared)
}

/// The XML parts of `blocks` under the design `config` declares.
fn designed(config: &str, blocks: Vec<Value>) -> BTreeMap<String, String> {
    emit_prepared(&document(blocks), &prepare(config, &[], "x\n"))
}

/// The paragraph whose first text run starts with `text`.
fn paragraph<'a>(xml: &'a str, text: &str) -> &'a str {
    let marker = format!("xml:space=\"preserve\">{text}");
    let at = xml
        .find(&marker)
        .unwrap_or_else(|| panic!("no paragraph starts with {text:?}"));
    let start = xml[..at].rfind("<w:p>").unwrap();
    let end = at + xml[at..].find("</w:p>").unwrap();
    &xml[start..end]
}

/// The direct space before and after the paragraph that starts with
/// `text`.
fn spacing(xml: &str, text: &str) -> (Option<u32>, Option<u32>) {
    let found = paragraph(xml, text);
    let props = found.split_once("</w:pPr>").map_or("", |(props, _)| props);
    let side = |side| numbers(props, "w:spacing", side).first().copied();
    (side("w:before"), side("w:after"))
}

/// The style whose id is `id`, from its opening tag to its end.
fn style<'a>(styles: &'a str, id: &str) -> &'a str {
    let marker = format!("w:styleId=\"{id}\"");
    let at = styles.find(&marker).unwrap_or_else(|| panic!("no style {id}"));
    let start = styles[..at].rfind("<w:style ").unwrap();
    let end = at + styles[at..].find("</w:style>").unwrap();
    &styles[start..end]
}

/// A two-column table with a head row, in Markdown, indented by `prefix`.
fn pipe_table(prefix: &str, cells: [&str; 4]) -> String {
    let [a, b, c, d] = cells;
    format!("{prefix}| {a} | {b} |\n{prefix}|---|---|\n{prefix}| {c} | {d} |\n")
}

#[test]
fn table_fixture_is_valid_resolved_ir_and_emits_without_limitations() {
    let doc = fixture();
    assert_eq!(doc.invariant_violations(), Vec::<String>::new());
    let output = emit(&doc);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let parts = xml_parts(&output);
    assert_eq!(elements(&parts["word/document.xml"], "w:tbl").len(), 5);
    assert!(parts["word/footnotes.xml"].contains("Cell note text"));
}

#[test]
fn fractional_grids_normalize_only_when_the_sum_exceeds_one() {
    let doc = document(vec![
        table(
            vec![json!({"width": 0.25}), json!({"width": 0.5})],
            vec![vec![cell("quarter"), cell("half")]],
        ),
        table(
            vec![json!({"width": 2.0}), json!({"width": 1.0})],
            vec![vec![cell("two thirds"), cell("one third")]],
        ),
    ]);
    let output = emit(&doc);
    let parts = xml_parts(&output);
    let xml = &parts["word/document.xml"];
    let width = f64::from(usable_width(xml));
    let tables = elements(xml, "w:tbl");
    assert_eq!(
        numbers(tables[0], "w:gridCol", "w:w"),
        vec![(0.25 * width).round() as u32, (0.5 * width).round() as u32,]
    );
    assert_eq!(
        numbers(tables[1], "w:gridCol", "w:w"),
        vec![(2.0 / 3.0 * width).round() as u32, (width / 3.0).round() as u32,]
    );
    for (table, percent) in tables.iter().zip([3750, 5000]) {
        assert!(
            table.contains(&format!(
                "<w:tblW w:w=\"{percent}\" w:type=\"pct\"/>"
            ))
        );
        assert!(table.contains("<w:tblLayout w:type=\"fixed\"/>"));
        assert_eq!(
            numbers(table, "w:gridCol", "w:w"),
            numbers(table, "w:tcW", "w:w"),
        );
    }
}

#[test]
fn auto_columns_share_what_given_widths_leave_in_a_full_width_table() {
    let doc = document(vec![table(
        vec![json!({"width": 0.4}), json!({}), json!({}), json!({})],
        vec![vec![cell("A"), cell("B"), cell("C"), cell("D")]],
    )]);
    let output = emit(&doc);
    let parts = xml_parts(&output);
    let xml = &parts["word/document.xml"];
    let width = usable_width(xml);
    let grid = numbers(xml, "w:gridCol", "w:w");
    let given = (0.4 * f64::from(width)).round() as u32;
    let rest = width - given;
    assert_eq!(grid, vec![given, rest / 3, rest / 3, rest / 3 + rest % 3]);
    assert_eq!(grid.iter().sum::<u32>(), width);
    // D30, C37: the text width, autofit by content; the given width kept.
    assert!(xml.contains("<w:tblW w:w=\"5000\" w:type=\"pct\"/>"));
    assert!(!xml.contains("<w:tblLayout"));
    assert_eq!(values(xml, "w:tcW", "w:type"), ["dxa", "auto", "auto", "auto"]);
    assert_eq!(numbers(xml, "w:tcW", "w:w"), [given, 0, 0, 0]);
}

#[test]
fn table_styles_and_plain_caption_follow_precedence() {
    let output = emit(&fixture());
    let parts = xml_parts(&output);
    let xml = &parts["word/document.xml"];
    assert_eq!(
        values(xml, "w:tblStyle", "w:val"),
        ["CellGrid", "FigureGrid", "Table", "Table", "Table",]
    );
    let tables = elements(xml, "w:tbl");
    assert!(
        tables[0]
            .contains("<w:tblCaption w:val=\"Values &amp; &lt;units&gt;\"/>")
    );
    assert!(tables[1].contains("<w:tblCaption w:val=\"Inherited style\"/>"));
    assert!(!tables[2..].iter().any(|table| table.contains("w:tblCaption")));
    for style in ["CellGrid", "FigureGrid"] {
        assert!(parts["word/styles.xml"].contains(&format!(
            "w:type=\"table\" w:customStyle=\"1\" w:styleId=\"{style}\""
        )));
    }
    let doc = document(vec![json!({
        "type": "figure", "kind": "table", "caption": null, "attrs": {},
        "body": [table(vec![json!({})], vec![vec![cell("No caption")]])]
    })]);
    let output = emit(&doc);
    assert!(!xml_parts(&output)["word/document.xml"].contains("w:tblCaption"));
}

#[test]
fn headers_footers_spans_alignment_and_compact_cells_are_editable() {
    let output = emit(&fixture());
    let parts = xml_parts(&output);
    let xml = &parts["word/document.xml"];
    let table = elements(xml, "w:tbl")[0];
    assert_eq!(values(table, "w:tblLook", "w:val"), ["0060"]);
    assert_eq!(values(table, "w:tblLook", "w:firstRow"), ["1"]);
    assert_eq!(values(table, "w:tblLook", "w:lastRow"), ["1"]);
    assert_eq!(table.matches("<w:tblHeader/>").count(), 1);
    let rows = elements(table, "w:tr");
    assert_eq!(rows.len(), 5);
    let cells: Vec<_> = rows.iter().map(|row| elements(row, "w:tc")).collect();
    assert_eq!(cells.iter().map(Vec::len).collect::<Vec<_>>(), [3, 2, 2, 3, 1]);
    assert!(cells[1][0].contains("<w:gridSpan w:val=\"2\"/>"));
    assert!(cells[1][0].contains("<w:vMerge w:val=\"restart\"/>"));
    assert!(cells[2][0].contains("<w:gridSpan w:val=\"2\"/>"));
    assert!(cells[2][0].contains("<w:vMerge/>"));
    assert!(!cells[2][0].contains("<w:r>"));
    let grid = numbers(table, "w:gridCol", "w:w");
    assert_eq!(numbers(cells[1][0], "w:tcW", "w:w"), [grid[0] + grid[1]]);
    assert_eq!(
        numbers(cells[4][0], "w:tcW", "w:w"),
        [grid.iter().sum::<u32>()]
    );
    assert_eq!(values(rows[0], "w:jc", "w:val"), ["left", "center", "right"]);
    assert_eq!(values(cells[1][0], "w:jc", "w:val"), ["center"]);
    assert!(cells[1][0].contains("<w:b/><w:bCs/>"));
    assert!(cells[3][0].contains("<w:b/><w:bCs/>"));
    assert!(!rows[0].contains("<w:b/>"));
    assert!(!rows[4].contains("<w:b/>"));
    assert!(!cells[3][2].contains("<w:jc"));
    for cell in cells.into_iter().flatten() {
        assert_eq!(values(cell, "w:pStyle", "w:val"), ["Compact"]);
        assert!(cell.ends_with("</w:p>"));
    }
}

#[test]
fn rich_cell_content_preserves_links_notes_images_and_forward_bookmarks() {
    let output = emit(&fixture());
    let parts = xml_parts(&output);
    let xml = &parts["word/document.xml"];
    let target = anchor("tbl-rich");
    assert!(xml.contains(&format!("w:anchor=\"{target}\"")));
    assert!(xml.contains(&format!("w:name=\"{target}\"")));
    assert!(xml.contains("<w:footnoteReference w:id=\"1\"/>"));
    assert!(xml.contains("<w:drawing>"));
    assert!(
        parts["word/_rels/document.xml.rels"]
            .contains("Target=\"https://example.com/table?a=1&amp;b=2\"")
    );
    assert!(
        parts["word/footnotes.xml"].contains(&format!("w:anchor=\"{target}\""))
    );
    assert!(!parts["word/_rels/document.xml.rels"].contains("Target=\"#"));
}

#[test]
fn ragged_rows_pad_around_rowspans_until_the_merge_expires() {
    let doc = document(vec![table(
        vec![json!({}); 3],
        vec![
            vec![
                json!({"inlines": [text("three rows")], "rowspan": 3}),
                json!({"inlines": [text("two columns")], "colspan": 2}),
            ],
            vec![cell("middle")],
            vec![],
            vec![json!({"inlines": [text("whole row")], "colspan": 3})],
        ],
    )]);
    let output = emit(&doc);
    assert!(output.diagnostics.is_empty());
    let parts = xml_parts(&output);
    let rows = elements(&parts["word/document.xml"], "w:tr");
    assert_eq!(
        rows.iter().map(|row| elements(row, "w:tc").len()).collect::<Vec<_>>(),
        [2, 3, 3, 1]
    );
    assert_eq!(rows[0].matches("<w:vMerge w:val=\"restart\"/>").count(), 1);
    assert_eq!(rows[1].matches("<w:vMerge/>").count(), 1);
    assert_eq!(rows[2].matches("<w:vMerge/>").count(), 1);
    assert!(!rows[3].contains("w:vMerge"));
    for row in &rows[1..3] {
        for cell in elements(row, "w:tc") {
            assert!(cell.contains("<w:pStyle w:val=\"Compact\"/>"));
        }
    }
}

#[test]
fn dropped_cells_do_not_allocate_notes_or_bookmarks_and_warn_at_the_table() {
    let mut malformed = table(
        vec![json!({}); 2],
        vec![vec![
            json!({"inlines": [text("retained")], "colspan": 2}),
            json!({"inlines": [
                {"type": "span", "attrs": {"id": "discarded"},
                    "inlines": [text("DISCARDED CELL")]},
                note("discarded-note", 1, "DISCARDED NOTE")
            ]}),
        ]],
    );
    malformed["span"] = json!({
        "start_line": 34, "end_line": 38, "cell": 2,
        "file": "/included/tables.md"
    });
    let doc = document(vec![
        malformed,
        json!({
            "type": "paragraph", "inlines": [note("retained-note", 2, "Retained note")]
        }),
    ]);
    let output = emit(&doc);
    assert_eq!(output.diagnostics.len(), 1);
    let warning = output.diagnostics.iter().next().unwrap();
    assert_eq!(warning.code, "unsupported-construct");
    assert_eq!(warning.span.as_ref().unwrap().start_line, 34);
    assert_eq!(warning.span.as_ref().unwrap().cell, Some(2));
    assert_eq!(
        warning.path.as_deref(),
        Some(std::path::Path::new("/included/tables.md"))
    );
    let parts = xml_parts(&output);
    assert!(!parts["word/document.xml"].contains("DISCARDED"));
    assert!(!parts["word/document.xml"].contains(&anchor("discarded")));
    assert_eq!(
        parts["word/document.xml"].matches("<w:footnoteReference ").count(),
        1
    );
    assert!(parts["word/footnotes.xml"].contains("Retained note"));
    assert!(!parts["word/footnotes.xml"].contains("DISCARDED NOTE"));
}

#[test]
fn crossing_a_rowspan_drops_only_the_conflicting_cell() {
    let doc = document(vec![table(
        vec![json!({}); 3],
        vec![
            vec![
                cell("left"),
                json!({"inlines": [text("merge")], "rowspan": 2}),
                cell("right"),
            ],
            vec![
                json!({"inlines": [text("DROPPED OVERLAP")], "colspan": 2}),
                cell("next left"),
                cell("next right"),
            ],
        ],
    )]);
    let output = emit(&doc);
    assert_eq!(output.diagnostics.len(), 1);
    let parts = xml_parts(&output);
    let xml = &parts["word/document.xml"];
    assert!(!xml.contains("DROPPED OVERLAP"));
    let rows = elements(xml, "w:tr");
    let cells = elements(rows[1], "w:tc");
    assert_eq!(cells.len(), 3);
    assert!(cells[0].contains("next left"));
    assert!(cells[1].contains("<w:vMerge/>"));
    assert!(cells[2].contains("next right"));
}

#[test]
fn rowspans_do_not_cross_head_body_or_foot_groups() {
    let mut value = table(
        vec![json!({})],
        vec![vec![json!({
            "inlines": [text("body")], "rowspan": 2
        })]],
    );
    value["head"] =
        json!([{"cells": [{"inlines": [text("head")], "rowspan": 2}]}]);
    value["foot"] = json!([{"cells": [cell("foot")]}]);
    let doc = document(vec![value]);
    assert!(doc.invariant_violations().is_empty());
    let output = emit(&doc);
    assert!(output.diagnostics.is_empty());
    let parts = xml_parts(&output);
    let rows = elements(&parts["word/document.xml"], "w:tr");
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].matches("w:vMerge").count(), 1);
    assert_eq!(rows[1].matches("w:vMerge").count(), 1);
    assert!(!rows[2].contains("w:vMerge"));
}

#[test]
fn table_look_bits_and_repeated_header_rows_match_each_row_group() {
    let mut blocks = Vec::new();
    for (head, foot) in
        [(false, false), (true, false), (false, true), (true, true)]
    {
        let mut value = table(vec![json!({})], vec![vec![cell("body")]]);
        if head {
            value["head"] = json!([
                {"cells": [cell("first header")]},
                {"cells": [cell("second header")]},
            ]);
        }
        if foot {
            value["foot"] = json!([{"cells": [cell("footer")]}]);
        }
        blocks.push(value);
    }
    let output = emit(&document(blocks));
    let parts = xml_parts(&output);
    let tables = elements(&parts["word/document.xml"], "w:tbl");
    for (table, expected, headers) in [
        (tables[0], "0000", 0),
        (tables[1], "0020", 2),
        (tables[2], "0040", 0),
        (tables[3], "0060", 2),
    ] {
        assert_eq!(values(table, "w:tblLook", "w:val"), [expected]);
        assert_eq!(table.matches("<w:tblHeader/>").count(), headers);
        assert_eq!(values(table, "w:tblLook", "w:firstColumn"), ["0"]);
        assert_eq!(values(table, "w:tblLook", "w:lastColumn"), ["0"]);
        assert_eq!(values(table, "w:tblLook", "w:noHBand"), ["0"]);
        assert_eq!(values(table, "w:tblLook", "w:noVBand"), ["0"]);
    }
}

#[test]
fn excessive_colspan_drops_without_expanding_the_column_grid() {
    let doc = document(vec![table(
        vec![json!({}); 2],
        vec![vec![
            json!({
                "inlines": [text("DROPPED HUGE SPAN")], "colspan": u32::MAX
            }),
            cell("first"),
            cell("second"),
        ]],
    )]);
    let output = emit(&doc);
    assert_eq!(output.diagnostics.len(), 1);
    let parts = xml_parts(&output);
    let xml = &parts["word/document.xml"];
    assert_eq!(values(xml, "w:gridCol", "w:w").len(), 2);
    assert_eq!(elements(xml, "w:tc").len(), 2);
    assert!(!xml.contains("DROPPED HUGE SPAN"));
    assert!(xml.contains("first"));
    assert!(xml.contains("second"));
}

#[test]
fn cell_images_use_spanned_width_minus_margins_and_restore_page_width() {
    let doc = document(vec![
        table(
            vec![json!({}); 3],
            vec![vec![
                json!({"inlines": [image()], "colspan": 2}),
                cell("last"),
            ]],
        ),
        json!({"type": "paragraph", "inlines": [image()]}),
    ]);
    let output = emit(&doc);
    let parts = xml_parts(&output);
    let xml = &parts["word/document.xml"];
    let grid = numbers(xml, "w:gridCol", "w:w");
    let widths = numbers(xml, "wp:extent", "cx");
    // Less the Table style's cell margins, inset_x (143 twips) a side.
    assert_eq!(
        widths,
        [(grid[0] + grid[1] - 286) * 635, usable_width(xml) * 635]
    );
}

#[test]
fn table_cells_do_not_inherit_outer_list_numbering_and_tables_end_in_paragraphs()
 {
    let value = table(vec![json!({})], vec![vec![cell("listed table")]]);
    let doc = document(vec![
        json!({
            "type": "list", "kind": {"kind": "ordered", "start": 1},
            "tight": false, "items": [{"blocks": [value.clone()]}]
        }),
        value.clone(),
        value.clone(),
        json!({"type": "paragraph", "inlines": [{
            "type": "footnote", "label": "table-note", "number": 1,
            "blocks": [value]
        }]}),
    ]);
    let output = emit(&doc);
    let parts = xml_parts(&output);
    let xml = &parts["word/document.xml"];
    assert!(xml.contains("<w:numPr>"));
    for table in elements(xml, "w:tbl") {
        assert!(!table.contains("<w:numPr>"));
        assert!(!table.contains("<w:ind"));
        assert!(table.contains("<w:pStyle w:val=\"Compact\"/>"));
    }
    // C38: two tables 1.5em apart (330 twips), the separator's exact line
    // of 0.7 pt included; none past the end of the body or a footnote.
    assert!(xml.contains(&format!("</w:tbl>{}<w:tbl>", separator(316))));
    assert!(
        parts["word/footnotes.xml"]
            .contains(&format!("</w:tbl>{}</w:footnote>", separator(0)))
    );
    let trailing =
        emit(&document(vec![table(vec![json!({})], vec![vec![cell("last")]])]));
    assert!(
        xml_parts(&trailing)["word/document.xml"]
            .contains(&format!("</w:tbl>{}<w:sectPr>", separator(0)))
    );
}

#[test]
fn a_table_that_opens_the_document_keeps_its_space_before() {
    // design.md §0.3 "Page tops", C38: the first block keeps its space
    // before on page 1, as in the PDF and HTML; a separator holds a
    // table's (330 twips, its exact line included), a design div's own
    // where the table opens a div that opens the document (30 pt), and
    // none a quote's, which has no space before (tests/xfmt/case-s.md).
    let table = pipe_table("", ["TA", "TB", "TC", "TD"]);
    let parts = build(CONFIG, &[], &format!("{table}\nAFTER\n"));
    let xml = &parts["word/document.xml"];
    assert!(xml.contains(&format!("<w:body>{}<w:tbl>", separator(316))));
    assert_eq!(xml.matches("w:lineRule=\"exact\"").count(), 1);
    let config = concat!(
        "[document]\nlang = \"en-GB\"\n",
        "[design.styles.box]\nspace_before = \"30pt\"\n",
    );
    let parts = build(config, &[], &format!("::: box\n{table}:::\n"));
    let xml = &parts["word/document.xml"];
    assert!(xml.contains(&format!("<w:body>{}<w:tbl>", separator(586))));
    let quoted = pipe_table("> ", ["QA", "QB", "QC", "QD"]);
    let parts = build(CONFIG, &[], &format!("{quoted}\nAFTER\n"));
    assert!(parts["word/document.xml"].contains("<w:body><w:tbl>"));
    // A table after a paragraph has none: the paragraph holds its space.
    let parts = build(CONFIG, &[], &format!("BEFORE\n\n{table}"));
    let xml = &parts["word/document.xml"];
    assert!(!xml.contains(&format!("{}<w:tbl>", separator(316))));
    assert_eq!(spacing(xml, "BEFORE").1, Some(330));
}

#[test]
fn the_table_style_holds_the_designs_rules_inset_and_head_row() {
    let body = pipe_table("", ["HEADA", "HEADB", "BODYA", "BODYB"]);
    let parts = build(CONFIG, &[], &body);
    let styles = &parts["word/styles.xml"];
    let table = style(styles, "Table");
    // C35: the outer rules above and below the table and the header rule
    // under its head row, in the text colour; the cells inset_x (0.65em)
    // in; the head row bold, and no fill and no vertical alignment.
    assert_eq!(numbers(table, "w:top", "w:sz"), [12]);
    assert_eq!(numbers(table, "w:bottom", "w:sz"), [12, 6]);
    assert_eq!(values(table, "w:bottom", "w:color"), ["23262B", "23262B"]);
    assert_eq!(values(table, "w:bottom", "w:space"), ["0", "0"]);
    // Acceptance 3: the cell margins hold x only; Compact's spaces are the
    // cells' y inset.
    assert_eq!(numbers(table, "w:left", "w:w"), [143]);
    assert_eq!(numbers(table, "w:right", "w:w"), [143]);
    assert_eq!(numbers(table, "w:top", "w:w"), [0]);
    assert_eq!(numbers(table, "w:bottom", "w:w"), [0]);
    // The head row in its weight's face, Libertinus Serif's bold (T117,
    // C77).
    let bold = concat!(
        "<w:tblStylePr w:type=\"firstRow\"><w:rPr><w:rFonts ",
        "w:ascii=\"Libertinus Serif\" w:cs=\"Libertinus Serif\" ",
        "w:hAnsi=\"Libertinus Serif\"/><w:b/><w:bCs/>",
    );
    assert!(table.contains(bold), "{table}");
    assert!(!table.contains("w:shd"));
    assert!(!table.contains("w:vAlign"));
    // Word's own table style keeps its margins, which math.rs's frame uses.
    let normal = style(styles, "TableNormal");
    assert_eq!(numbers(normal, "w:left", "w:w"), [108]);
    assert_eq!(numbers(normal, "w:right", "w:w"), [108]);
    // The style draws the head row: its cells carry no rule or weight.
    let xml = &parts["word/document.xml"];
    assert!(!xml.contains("w:tcBorders"));
    assert!(!xml.contains("<w:b/>"));

    let config = concat!(
        "[document]\nlang = \"en-GB\"\n[design.table]\n",
        "rules = { outer = \"2pt\", header = \"1pt\" }\n",
        "rule_color = \"#336699\"\ninset_x = \"6pt\"\n",
        "header_weight = \"normal\"\nheader_fill = \"#E0E0E0\"\n",
    );
    let parts = build(config, &[], &body);
    let table = style(&parts["word/styles.xml"], "Table");
    assert_eq!(numbers(table, "w:top", "w:sz"), [16]);
    assert_eq!(numbers(table, "w:bottom", "w:sz"), [16, 8]);
    assert_eq!(values(table, "w:bottom", "w:color"), ["336699", "336699"]);
    assert_eq!(numbers(table, "w:left", "w:w"), [120]);
    assert_eq!(values(table, "w:shd", "w:fill"), ["E0E0E0"]);
    assert!(!table.contains("<w:b/>"));
}

#[test]
fn tables_take_their_spaces_from_the_paragraphs_around_them() {
    let body = [
        "BEFORE\n\n".to_string(),
        pipe_table("", ["A", "B", "C", "D"]),
        "\nAFTER\n\n".to_string(),
        pipe_table("", ["E", "F", "G", "H"]),
        "\n".to_string(),
        pipe_table("", ["K", "L", "M", "N"]),
        "\nTable: CAPTION\n\n".to_string(),
        pipe_table("", ["P", "Q", "R", "S"]),
        "\nLAST\n".to_string(),
    ]
    .concat();
    let parts = build(CONFIG, &[], &body);
    let xml = &parts["word/document.xml"];
    // C38: the paragraph above holds space_before (1.5em), the one below
    // space_after; two tables are space_before apart, the separator's
    // exact line included; a captioned table keeps Figure's space below.
    assert_eq!(spacing(xml, "BEFORE"), (None, Some(330)));
    assert_eq!(spacing(xml, "AFTER"), (Some(330), Some(330)));
    assert!(xml.contains(&format!("</w:tbl>{}<w:tbl>", separator(316))));
    assert_eq!(spacing(xml, "LAST").0, Some(385));
    // Each space is the larger of the paragraph's own and the table's.
    let config = concat!(
        "[document]\nlang = \"en-GB\"\n[design.table]\n",
        "space_before = \"18pt\"\nspace_after = \"9pt\"\n",
    );
    let parts = build(config, &[], &body);
    let xml = &parts["word/document.xml"];
    assert_eq!(spacing(xml, "BEFORE"), (None, Some(360)));
    assert_eq!(spacing(xml, "AFTER"), (Some(180), Some(360)));
    assert!(xml.contains(&format!("</w:tbl>{}<w:tbl>", separator(346))));
}

#[test]
fn a_containers_table_starts_its_cells_at_the_containers_text() {
    let body = [
        "- ITEM\n\n".to_string(),
        pipe_table("  ", ["IA", "IB", "IC", "ID"]),
        "\n- NEXT\n\nQUOTED\n\n".to_string(),
        pipe_table("> ", ["QA", "QB", "QC", "QD"]),
        "\nBETWEEN\n\n> [!NOTE]\n> NOTED\n>\n".to_string(),
        pipe_table("> ", ["NA", "NB", "NC", "ND"]),
        "\nAFTER\n\n::: box\n".to_string(),
        pipe_table("", ["DA", "DB", "DC", "DD"]),
        ":::\n".to_string(),
    ]
    .concat();
    let config = concat!(
        "[document]\nlang = \"en-GB\"\n",
        "[design.styles.box]\nindent = { left = \"2em\" }\n",
    );
    let parts = build(config, &[], &body);
    let xml = &parts["word/document.xml"];
    let width = usable_width(xml);
    // C39: the cells inset_x into the item's text (605 twips), the
    // quote's (305) and the callout's (308, 253 short of the right
    // margin), the table as wide as what is left; in a design div the
    // table starts at the div's text (2em, 440), as the div's paragraphs
    // do.
    let tables = elements(xml, "w:tbl");
    assert_eq!(tables.len(), 4);
    for (table, (indent, right)) in
        tables.iter().zip([(605, 0), (305, 0), (308, 253), (440, 0)])
    {
        assert_eq!(numbers(table, "w:tblInd", "w:w"), [indent]);
        assert_eq!(numbers(table, "w:tblW", "w:w"), [width - indent - right]);
        assert_eq!(values(table, "w:tblW", "w:type"), ["dxa"]);
    }
    // An item carries the table's spaces; a quote's edges keep the
    // quote's own (Block Text's 253 below it).
    assert_eq!(spacing(xml, "ITEM").1, Some(330));
    assert_eq!(spacing(xml, "NEXT").0, Some(330));
    assert_eq!(spacing(xml, "QUOTED"), (None, None));
    assert_eq!(spacing(xml, "BETWEEN").0, Some(253));
    // In a callout the text above holds space_before; past a table that
    // ends the callout, the callout's bottom padding (187) and its space
    // after (330).
    assert_eq!(spacing(xml, "NOTED").1, Some(330));
    assert_eq!(spacing(xml, "AFTER").0, Some(517));
}

#[test]
fn head_rows_take_the_header_weight_rule_and_fill() {
    let mut value =
        table(vec![json!({}); 2], vec![vec![header("ROWHEAD"), cell("BODY")]]);
    value["head"] = json!([
        {"cells": [header("HEADA"), header("HEADB")]},
        {"cells": [header("HEADC"), header("HEADD")]},
    ]);
    value["foot"] = json!([{"cells": [cell("FOOTA"), cell("FOOTB")]}]);
    let mut only = table(vec![json!({}); 2], vec![]);
    only["head"] = json!([{"cells": [header("ONLYA"), header("ONLYB")]}]);
    let config = concat!(
        "[document]\nlang = \"en-GB\"\n[design.table]\n",
        "header_fill = \"#E0E0E0\"\n",
    );
    let parts = designed(config, vec![value, only]);
    let xml = &parts["word/document.xml"];
    let tables = elements(xml, "w:tbl");
    let rows = elements(tables[0], "w:tr");
    assert_eq!(rows.len(), 4);
    // D31, C36: Word's first row takes the style's look; a second head
    // row the same directly, the header rule under the last head row
    // only, and none under the foot.
    assert_eq!(values(rows[0], "w:bottom", "w:val"), ["nil", "nil"]);
    assert!(!rows[0].contains("<w:b/>"));
    assert!(!rows[0].contains("w:shd"));
    assert_eq!(numbers(rows[1], "w:bottom", "w:sz"), [6, 6]);
    assert_eq!(values(rows[1], "w:shd", "w:fill"), ["E0E0E0", "E0E0E0"]);
    assert_eq!(rows[1].matches("<w:b/><w:bCs/>").count(), 2);
    // A header cell in a body row is bold, the rest is not.
    let cells = elements(rows[2], "w:tc");
    assert!(cells[0].contains("<w:b/>"));
    assert!(!cells[1].contains("<w:b/>"));
    assert!(!rows[2].contains("w:tcBorders"));
    assert!(!rows[3].contains("w:tcBorders"));
    assert!(!rows[3].contains("<w:b/>"));
    // A table of head rows alone ends in the outer rule.
    let rows = elements(tables[1], "w:tr");
    assert_eq!(numbers(rows[0], "w:bottom", "w:sz"), [12, 12]);
}

#[test]
fn a_content_width_table_autofits_to_its_columns() {
    let config = concat!(
        "[document]\nlang = \"en-GB\"\n",
        "[design.table]\nwidth = \"content\"\n",
    );
    let body = pipe_table("", ["A", "B", "C", "D"]);
    let parts = build(config, &[], &body);
    let xml = &parts["word/document.xml"];
    // D30, C37: no width, so Word sizes the columns by their content.
    assert!(xml.contains("<w:tblW w:w=\"0\" w:type=\"auto\"/>"));
    assert!(!xml.contains("<w:tblLayout"));
    assert_eq!(values(xml, "w:tcW", "w:type"), ["auto"; 4]);
}

#[test]
fn a_table_that_starts_a_list_item_follows_the_items_marker() {
    let value = table(vec![json!({}); 2], vec![vec![cell("FIRST"), cell("B")]]);
    let parts = designed(
        CONFIG,
        vec![
            json!({"type": "paragraph", "inlines": [text("BEFORE")]}),
            json!({
                "type": "list", "kind": {"kind": "bullet"}, "tight": false,
                "items": [{"blocks": [value]}]
            }),
        ],
    );
    let xml = &parts["word/document.xml"];
    // C40: an empty numbered paragraph holds the marker, with the item's
    // spaces, and the table follows it with no space of its own.
    let (above, _) = xml.split_once("<w:tbl>").unwrap();
    let marker = &above[above.rfind("<w:p>").unwrap()..];
    assert!(marker.contains("<w:numPr>"), "{marker}");
    assert!(!marker.contains("<w:r>"), "{marker}");
    assert!(!marker.contains("w:spacing"), "{marker}");
    assert_eq!(spacing(xml, "BEFORE"), (None, None));
}

const NOTEBOOK: &str = r#"{
 "cells": [{
  "cell_type": "code", "execution_count": 1, "id": "a",
  "metadata": {"tags": ["hide-input"]},
  "outputs": [{
   "data": {"text/html": [
    "<table><thead><tr><th></th><th>HEADB</th></tr></thead>",
    "<tbody><tr><th>ROWA</th><td>CELLA</td></tr></tbody></table>"
   ]},
   "metadata": {}, "output_type": "display_data"
  }],
  "source": ["t"]
 }],
 "metadata": {"language_info": {"name": "python"}},
 "nbformat": 4, "nbformat_minor": 5
}"#;

#[test]
fn a_notebook_outputs_table_has_the_cells_spaces() {
    let body = "BEFORE\n\n:::include cell.ipynb\n\nAFTER\n";
    let parts = build(CONFIG, &[("cell.ipynb", NOTEBOOK)], body);
    let xml = &parts["word/document.xml"];
    // C39: a cell's output is P (253 twips) from its neighbours, the
    // table's own spaces not raising them; its row headers are bold (D31).
    assert_eq!(spacing(xml, "BEFORE"), (None, None));
    assert_eq!(spacing(xml, "AFTER").0, Some(253));
    assert!(paragraph(xml, "ROWA").contains("<w:b/>"));
    assert!(!paragraph(xml, "CELLA").contains("<w:b/>"));
}
