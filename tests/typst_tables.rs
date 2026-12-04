//! The PDF's tables (T114; R13 §3.4 M10, D30, D31 and the coordinator's C31
//! to C43): the package's `writer-table`, which the emitter calls and the
//! frontend reads back. The glyph and rule positions are read from the pages
//! that the PDF is written from, Typst's frames, at layer 0's 11 pt: three
//! rules in `rule_color`, 1.5, 0.75 and 1.5 pt, that count in the row pitch,
//! cells 7.15 pt in and Compact's 5.5 pt above and below their line box,
//! and 16.5 pt around the table. HTML's are measured through DevTools and
//! Word's are its XML (docs/dev/xfmt-harness.md).

use std::fs;

use typst::layout::{Frame, FrameItem, Point, Transform};
use typst::visualize::{Geometry, Paint};
use typst_layout::PagedDocument;
use writer::assets::registry::AssetRegistry;
use writer::config::{Config, Target};
use writer::design::Design;
use writer::ir::{Align, Block, ColumnSpec, Row, SourceInfo, SourceKind};
use writer::pipeline::{self, BuildOptions, WorldSlot};
use writer::typst::compile::compile_document;
use writer::typst::emit::{AssetPaths, EmitOptions, emit};

const CONFIG: &str = concat!(
    "[build]\nout_dir = 'out'\n",
    "[pdf]\nsystem_fonts = false\ntimestamp = '2026-11-28T12:00:00Z'\n",
);
const TOLERANCE: f64 = 0.02;
/// Layer 0's `[design.table]`: the outer and header rules, their colour
/// and the cells' x inset (C35).
const OUTER: f64 = 1.5;
const HEADER: f64 = 0.75;
const RULE: &str = "#23262b";
const INSET: f64 = 7.15;
/// Compact's space above and below a cell's line box, and the body's line
/// box at 11 pt with its part above the baseline.
const PAD: f64 = 5.5;
const LINE: f64 = 17.6;
const ASCENT: f64 = 9.834;

/// A text run on a page: its text, edges, baseline (pt from the page's top
/// left) and weight.
#[derive(Debug)]
struct Run {
    text: String,
    left: f64,
    right: f64,
    baseline: f64,
    weight: u16,
}

/// A stroked line on a page: its ends, its thickness and its paint.
#[derive(Debug)]
struct Stroke {
    start: Point,
    end: Point,
    thickness: f64,
    paint: Option<String>,
}

impl Stroke {
    fn horizontal(&self) -> bool {
        (self.start.y - self.end.y).to_pt().abs() < TOLERANCE
    }
    fn y(&self) -> f64 {
        self.start.y.to_pt()
    }
    fn left(&self) -> f64 {
        self.start.x.to_pt().min(self.end.x.to_pt())
    }
    fn right(&self) -> f64 {
        self.start.x.to_pt().max(self.end.x.to_pt())
    }
}

/// A page's runs and strokes, and its width.
struct Page {
    runs: Vec<Run>,
    strokes: Vec<Stroke>,
    width: f64,
}

/// The PDF of `body` written to disk, and its first page.
fn build(body: &str) -> (Vec<u8>, Page) {
    build_with(&[], body)
}

/// [`build`] with `files` written beside the document.
fn build_with(files: &[(&str, &str)], body: &str) -> (Vec<u8>, Page) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("document.md"), body).unwrap();
    fs::write(dir.path().join("writer.toml"), CONFIG).unwrap();
    for (name, text) in files {
        fs::write(dir.path().join(name), text).unwrap();
    }
    let opts = BuildOptions::new(dir.path().join("document.md"));
    let mut worlds = WorldSlot::new();
    let report = pipeline::build_targets(&opts, &[Target::Pdf], &mut worlds);
    assert!(!report.diagnostics.has_errors(), "{:?}", report.diagnostics);
    let target =
        report.targets.iter().find(|t| t.target == Target::Pdf).unwrap();
    let bytes = fs::read(&target.written.as_ref().unwrap()[0]).unwrap();
    let prepared = report.prepared.as_ref().unwrap();
    let world = worlds.get(Some(prepared), &opts).unwrap();
    world.reset();
    pipeline::load_typst_main(prepared, &opts, world).unwrap();
    let document = compile_document(world).output.unwrap();
    (bytes, page(&document))
}

fn page(document: &PagedDocument) -> Page {
    let frame = &document.pages()[0].frame;
    let mut page = Page {
        runs: Vec::new(),
        strokes: Vec::new(),
        width: frame.width().to_pt(),
    };
    walk(frame, Transform::identity(), &mut page);
    page
}

fn hex(paint: &Paint) -> Option<String> {
    match paint {
        Paint::Solid(color) => Some(color.to_hex().to_string()),
        _ => None,
    }
}

fn walk(frame: &Frame, transform: Transform, page: &mut Page) {
    for (position, item) in frame.items() {
        let transform =
            transform.pre_concat(Transform::translate(position.x, position.y));
        match item {
            FrameItem::Group(group) => {
                walk(&group.frame, transform.pre_concat(group.transform), page)
            }
            FrameItem::Text(run) => {
                let origin = Point::zero().transform(transform);
                page.runs.push(Run {
                    text: run.text.to_string(),
                    left: origin.x.to_pt(),
                    right: origin.x.to_pt() + run.width().to_pt(),
                    baseline: origin.y.to_pt(),
                    weight: run.font.font().info().variant.weight.to_number(),
                });
            }
            FrameItem::Shape(shape, _) => {
                if let (Geometry::Line(to), Some(stroke)) =
                    (&shape.geometry, &shape.stroke)
                {
                    page.strokes.push(Stroke {
                        start: Point::zero().transform(transform),
                        end: to.transform(transform),
                        thickness: stroke.thickness.to_pt(),
                        paint: hex(&stroke.paint),
                    });
                }
            }
            _ => {}
        }
    }
}

/// The run of `text`, less the spaces that may start or end it.
fn find<'a>(runs: &'a [Run], text: &str) -> &'a Run {
    runs.iter()
        .find(|run| run.text.trim() == text)
        .unwrap_or_else(|| panic!("no run {text:?}: {runs:#?}"))
}

/// The distance from the baseline of the run `from` to that of `to`.
fn gap(runs: &[Run], from: &str, to: &str) -> f64 {
    find(runs, to).baseline - find(runs, from).baseline
}

/// The horizontal strokes between the baselines of `from` and `to`, top
/// to bottom.
fn rules<'a>(page: &'a Page, from: &str, to: &str) -> Vec<&'a Stroke> {
    let top = find(&page.runs, from).baseline;
    let bottom = find(&page.runs, to).baseline;
    let mut found: Vec<_> = page
        .strokes
        .iter()
        .filter(|stroke| {
            stroke.horizontal() && top < stroke.y() && stroke.y() < bottom
        })
        .collect();
    found.sort_by(|a, b| a.y().total_cmp(&b.y()));
    found
}

fn assert_at(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{what}: {actual:.3} pt, expected {expected:.3} pt"
    );
}

/// The number of structure elements of type `tag` in the PDF.
fn tags(bytes: &[u8], tag: &str) -> usize {
    String::from_utf8_lossy(bytes).matches(&format!("/S/{tag}/")).count()
}

const TABLE: &str = concat!(
    "| HEADA | HEADB |\n|-------|-------|\n",
    "| BODYA | BODYB |\n| BODYC | BODYD |\n",
);

#[test]
fn three_rules_in_the_rule_colour_count_in_the_pitch() {
    let (_, page) = build(&format!("BEFORE\n\n{TABLE}\nAFTER\n"));
    let found = rules(&page, "BEFORE", "AFTER");
    // C35: no grid, the outer rule above the head row and under the last,
    // the header rule under the head row, all in `rule_color`.
    let widths: Vec<_> = found.iter().map(|rule| rule.thickness).collect();
    assert_eq!(widths, [OUTER, HEADER, OUTER], "{found:#?}");
    assert!(found.iter().all(|rule| rule.paint.as_deref() == Some(RULE)));
    assert!(page.strokes.iter().all(Stroke::horizontal), "no vertical rule");
    // A rule's ink sits between the rows' Compact spaces (C36): the top
    // rule's lower edge 5.5 pt over the head row's line box, the header
    // rule's halves on the rows beside it, the bottom rule's upper edge 5.5
    // pt under the last row's line box.
    let head = find(&page.runs, "HEADA").baseline;
    let last = find(&page.runs, "BODYC").baseline;
    assert_at(found[0].y() + OUTER / 2.0, head - ASCENT - PAD, "top rule");
    assert_at(
        found[1].y(),
        head - ASCENT + LINE + PAD + HEADER / 2.0,
        "header rule",
    );
    assert_at(
        found[2].y() - OUTER / 2.0,
        last - ASCENT + LINE + PAD,
        "bottom rule",
    );
    // The rules span the text width; Typst draws each half its thickness
    // past both ends (the residual of C35).
    let margin = find(&page.runs, "BEFORE").left;
    for rule in &found {
        let half = rule.thickness / 2.0;
        assert_at(rule.left(), margin - half, "rule's start");
        assert_at(rule.right(), page.width - margin + half, "rule's end");
    }
    // The cells' text starts 7.15 pt in.
    for text in ["HEADA", "BODYA", "BODYC"] {
        assert_at(find(&page.runs, text).left, margin + INSET, text);
    }
}

#[test]
fn rows_and_the_spaces_around_follow_the_line_model() {
    // C43, case-p: the space around a table reaches the rule's ink, the
    // larger of it and a neighbour's holds, and a rule counts in the pitch.
    let (_, page) = build(&format!(
        "BEFORE\n\n{TABLE}\nBETWEEN\n\n{}\n{}\n## HEADING\n\n{}\nAFTER\n",
        "| HEADE | HEADF |\n|---|---|\n| BODYE | BODYF |\n",
        "| HEADG | HEADH |\n|---|---|\n| BODYG | BODYH |\n",
        "| HEADK | HEADL |\n|---|---|\n| BODYK | BODYL |\n",
    ));
    let runs = &page.runs;
    assert_at(gap(runs, "BEFORE", "HEADA"), 41.10, "paragraph, table");
    assert_at(gap(runs, "HEADA", "BODYA"), 29.35, "head row, body row");
    assert_at(gap(runs, "BODYA", "BODYC"), 28.60, "body row, body row");
    assert_at(gap(runs, "BODYC", "BETWEEN"), 41.10, "table, paragraph");
    assert_at(gap(runs, "BODYE", "HEADG"), 48.10, "table, table");
    assert_at(gap(runs, "BODYG", "HEADING"), 61.07, "table, Heading 2");
    assert_at(gap(runs, "HEADING", "HEADK"), 39.03, "Heading 2, table");
}

#[test]
fn a_captioned_table_keeps_the_figures_spaces_and_its_cells_left() {
    // C31 and C33: Figure's spaces around it, Table Caption's under the
    // caption, and cells at the start of their columns.
    let (bytes, page) = build(&format!(
        "BEFORE\n\nTable: CAPTION {{#tbl-a}}\n\n{TABLE}\nAFTER\n"
    ));
    let runs = &page.runs;
    assert_at(gap(runs, "CAPTION", "HEADA"), 29.83, "caption, table");
    assert_at(gap(runs, "BODYC", "AFTER"), 43.85, "table, paragraph");
    let margin = find(runs, "BEFORE").left;
    assert_at(find(runs, "BODYA").left, margin + INSET, "first column");
    assert_eq!(tags(&bytes, "Table"), 1);
}

/// C97: above a caption over a table or a listing, the larger of Figure's
/// space and the caption style's `space_before`, as HTML and Word set it;
/// a list item that opens with such a figure carries the space out. A
/// space smaller than Figure's, as at layer 0, changes nothing.
#[test]
fn a_caption_s_space_before_goes_above_its_figure() {
    let body = concat!(
        "BEFORE\n\nTable: CAPTION {#tbl-a}\n\n| HA | HB |\n|---|---|\n",
        "| BA | BB |\n\nMIDDLE\n\n```text {#lst-a caption=\"LISTING\"}\n",
        "CODE\n```\n\nITEMS\n\n- Table: INNER {#tbl-b}\n\n",
        "  | IA | IB |\n  |---|---|\n  | IC | ID |\n",
    );
    // The list's item stands 0.89 pt lower, its marker's line included.
    for (space, top, item) in [
        (None, 35.96, 36.85),
        (Some(6), 35.96, 36.85),
        (Some(30), 46.71, 47.60),
    ] {
        let config = space.map_or(CONFIG.to_string(), |space| {
            format!(
                "{CONFIG}[design.styles.\"Table Caption\"]\nspace_before = \"{space}pt\"\n[design.styles.Caption]\nspace_before = \"{space}pt\"\n"
            )
        });
        let (_, page) = build_with(&[("writer.toml", &config)], body);
        let runs = &page.runs;
        let what = format!("at {space:?} pt");
        assert_at(gap(runs, "BEFORE", "CAPTION"), top, &what);
        assert_at(gap(runs, "MIDDLE", "LISTING"), top, &what);
        assert_at(gap(runs, "ITEMS", "INNER"), item, &what);
    }
}

/// C105, the mirror of C97 below an image: the larger of Figure's space
/// and Image Caption's `space_after` under a caption that stands below its
/// image, at the top level and at the end of a list item.
#[test]
fn an_image_caption_s_space_after_goes_below_its_figure() {
    let svg = concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"60\" ",
        "height=\"40\"><rect width=\"60\" height=\"40\"/></svg>",
    );
    let body = concat!(
        "BEFORE\n\n![IMAGEA](image.svg){#fig-a}\n\nAFTER\n\n",
        "- ITEM\n\n  ![IMAGEB](image.svg){#fig-b}\n\nLAST\n",
    );
    for (space, expected) in [(None, 36.14), (Some(30), 46.89)] {
        let config = space.map_or(CONFIG.to_string(), |space| {
            format!(
                "{CONFIG}[design.styles.\"Image Caption\"]\nspace_after = \"{space}pt\"\n"
            )
        });
        let files = [("writer.toml", config.as_str()), ("image.svg", svg)];
        let (_, page) = build_with(&files, body);
        let runs = &page.runs;
        let what = format!("at {space:?} pt");
        assert_at(gap(runs, "IMAGEA", "AFTER"), expected, &what);
        assert_at(gap(runs, "IMAGEB", "LAST"), expected, &what);
    }
}

#[test]
fn head_rows_and_header_cells_are_bold() {
    // D31: every head row in `header_weight`, a header cell in a body row
    // too (`writer-th`), the rest and a foot row in the body's.
    let (_, page) = build(concat!(
        "```{=typst}\n",
        "#writer-table(head: 2, body: 2, foot: 1, columns: 2,\n",
        "  table.header([HEADA], [HEADB], [HEADC], [HEADD]),\n",
        "  writer-th[BODYA], [BODYB], writer-th(table.cell[BODYC]), [BODYD],\n",
        "  table.footer([FOOTA], [FOOTB]))\n",
        "```\n",
    ));
    let runs = &page.runs;
    for text in ["HEADA", "HEADB", "HEADC", "HEADD", "BODYA", "BODYC"] {
        assert_eq!(find(runs, text).weight, 700, "{text}");
    }
    for text in ["BODYB", "BODYD", "FOOTA", "FOOTB"] {
        assert_eq!(find(runs, text).weight, 400, "{text}");
    }
    // The header rule is under the last head row, and a foot has no
    // divider (C36).
    let found = rules(&page, "HEADA", "FOOTA");
    let widths: Vec<_> = found.iter().map(|rule| rule.thickness).collect();
    assert_eq!(widths, [HEADER], "{found:#?}");
    assert!(find(runs, "HEADC").baseline < found[0].y());
    assert_at(gap(runs, "HEADA", "HEADC"), 28.60, "head row, head row");
    assert_at(gap(runs, "BODYC", "FOOTA"), 28.60, "body row, foot row");
}

#[test]
fn a_table_without_a_head_row_or_a_body_keeps_its_outer_rules() {
    // C36: no header rule without a head row or without a body, and the
    // lines of a cell one line box apart.
    let (_, page) = build(concat!(
        "BEFORE\n\n```{=typst}\n",
        "#writer-table(columns: 2, [ROWA], [TWOA \\ TWOB], [ROWB], [CELL])\n\n",
        "#writer-table(head: 1, columns: 2, table.header([ONLYA], [ONLYB]))\n",
        "```\n\nAFTER\n",
    ));
    let runs = &page.runs;
    assert_at(gap(runs, "ROWA", "TWOB"), LINE, "a cell's two lines");
    assert_at(gap(runs, "TWOB", "ROWB"), 28.60, "pitch without a head row");
    assert_eq!(find(runs, "ROWA").weight, 400);
    assert_eq!(find(runs, "ONLYA").weight, 700);
    let found = rules(&page, "BEFORE", "AFTER");
    let widths: Vec<_> = found.iter().map(|rule| rule.thickness).collect();
    assert_eq!(widths, [OUTER, OUTER, OUTER, OUTER], "{found:#?}");
}

#[test]
fn each_table_is_one_table_in_the_tagged_pdf() {
    // C35: the package lays the table out once, so the PDF has one Table
    // structure element per table, with its head row's header cells.
    let (bytes, _) = build(&format!("{TABLE}\nBETWEEN\n\n{TABLE}"));
    assert_eq!(tags(&bytes, "Table"), 2);
    assert_eq!(tags(&bytes, "TH"), 4);
    assert_eq!(tags(&bytes, "TD"), 8);
}

#[test]
fn columns_share_the_width_by_their_content() {
    // D30: a column's share of the text width is its widest line's, its
    // insets included, while the content fits on one line; Typst's own
    // automatic columns otherwise, the short column as wide as its text.
    let (_, page) = build(concat!(
        "BEFORE\n\n| SHORT | WIDER WIDER WIDER |\n|---|---|\n| A | B |\n\n",
        "BETWEEN\n\n| TINY | LONG long long long long long long long long ",
        "long long long long long long long long long long long long long ",
        "long long long long long long long long long LAST |\n|---|---|\n",
        "| C | D |\n\nAFTER\n",
    ));
    let runs = &page.runs;
    let margin = find(runs, "BEFORE").left;
    let width = page.width - 2.0 * margin;
    // The width of the runs that hold `text`, a line's.
    let extent = |text: &str| {
        let parts = runs.iter().filter(|run| run.text.contains(text));
        let (left, right) = parts.fold((f64::MAX, f64::MIN), |(l, r), run| {
            (l.min(run.left), r.max(run.right))
        });
        right - left
    };
    let first = extent("SHORT") + 2.0 * INSET;
    let second = extent("WIDER") + 2.0 * INSET;
    let share = width * first / (first + second);
    assert_at(find(runs, "B").left, margin + share + INSET, "shared");
    let column = extent("TINY") + 2.0 * INSET;
    assert_at(find(runs, "D").left, margin + column + INSET, "auto column");
    let last = runs.iter().find(|run| run.text.contains("LAST")).unwrap();
    assert!(
        last.baseline > find(runs, "TINY").baseline,
        "the long column wraps"
    );
}

#[test]
fn given_widths_and_alignments_are_kept() {
    // C33 and C37: a source's widths and column alignments win; the
    // columns without a width share the rest, and widths under 100% make
    // the table their sum wide.
    let (_, page) = build(concat!(
        "BEFORE\n\n```{=typst}\n",
        "#writer-table(columns: (30%, auto), [GIVENA], [GIVENB])\n\n",
        "#writer-table(columns: (20%, 30%), [HALFA], [HALFB])\n",
        "```\n\n| LEFT | RIGHT |\n|---|---:|\n| L | R |\n\nAFTER\n",
    ));
    let runs = &page.runs;
    let margin = find(runs, "BEFORE").left;
    let width = page.width - 2.0 * margin;
    assert_at(find(runs, "GIVENB").left, margin + 0.3 * width + INSET, "30%");
    assert_at(find(runs, "HALFB").left, margin + 0.2 * width + INSET, "20%");
    // The half-wide table's bottom rule, then the next table's top rule.
    let half = rules(&page, "HALFA", "LEFT");
    assert_eq!(half.len(), 2, "{half:#?}");
    assert_at(half[0].right(), margin + 0.5 * width + OUTER / 2.0, "50%");
    assert_at(half[1].right(), margin + width + OUTER / 2.0, "100%");
    // A right-aligned column's cells end 7.15 pt before the table's end.
    let end = page.width - margin - INSET;
    assert_at(find(runs, "RIGHT").right, end, "right-aligned head");
    assert_at(find(runs, "R").right, end, "right-aligned body");
    assert_at(find(runs, "L").left, margin + INSET, "default column");
}

#[test]
fn list_items_carry_the_spaces_and_containers_keep_theirs() {
    // C39 and C43: a tight item's text S above a table in it, a loose
    // item's P; an item carries a table's space out of it; a quote's edges
    // keep the quote's spaces; the cells start 7.15 pt into the item's or
    // the quote's text.
    let (_, page) = build(concat!(
        "BEFORE\n\n```{=typst}\n",
        "- TIGHT\n",
        "  #writer-table(head: 1, columns: 2, table.header([TA], [TB]), ",
        "[TC], [TD])\n",
        "- NEXT\n",
        "```\n\nBETWEEN\n\n",
        "- LOOSE\n\n  | LA | LB |\n  |---|---|\n  | LC | LD |\n\n",
        "- AFTERITEM\n\nQUOTED\n\n> | QA | QB |\n> |---|---|\n> | QC | QD |\n\n",
        "AFTER\n",
    ));
    let runs = &page.runs;
    assert_at(gap(runs, "TIGHT", "TA"), 27.35, "tight item, table");
    assert_at(gap(runs, "TC", "NEXT"), 41.10, "table, next item");
    assert_at(gap(runs, "LOOSE", "LA"), 41.10, "loose item, table");
    assert_at(gap(runs, "LC", "AFTERITEM"), 41.10, "table, next item");
    assert_at(gap(runs, "QUOTED", "QA"), 37.25, "quote's edge above");
    assert_at(gap(runs, "QC", "AFTER"), 37.25, "quote's edge below");
    let text = find(runs, "TIGHT").left;
    assert_at(find(runs, "TA").left, text + INSET, "cell in an item");
}

const NOTEBOOK: &str = r#"{
 "cells": [{
  "cell_type": "code", "execution_count": 1, "id": "a",
  "metadata": {"tags": ["hide-input"]},
  "outputs": [{
   "data": {"text/html": [
    "<table><thead><tr><th></th><th>HEADB</th></tr></thead>",
    "<tbody><tr><th>ROWA</th><td>CELLA</td></tr>",
    "<tr><th>ROWB</th><td>CELLB</td></tr></tbody></table>"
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
    // C39: a table that is a cell's output is P from its neighbours, as a
    // code block is, and its row headers are bold (D31).
    let body = "BEFORE\n\n:::include cell.ipynb\n\nAFTER\n";
    let (_, page) = build_with(&[("cell.ipynb", NOTEBOOK)], body);
    let runs = &page.runs;
    assert_at(gap(runs, "BEFORE", "HEADB"), 37.25, "paragraph, output");
    assert_at(gap(runs, "ROWB", "AFTER"), 37.25, "output, paragraph");
    assert_at(gap(runs, "HEADB", "ROWA"), 29.35, "head row, body row");
    assert_eq!(find(runs, "ROWA").weight, 700);
    assert_eq!(find(runs, "CELLA").weight, 400);
}

const TWO_TABLES: &str = r#"{
 "cells": [{
  "cell_type": "code", "execution_count": 1, "id": "a",
  "metadata": {"tags": ["hide-input"]},
  "outputs": [{
   "data": {"text/markdown": [
    "| FIRSTA | FIRSTB |\n|---|---|\n| FIRSTC | FIRSTD |\n\nMIDDLE\n\n",
    "| LASTA | LASTB |\n|---|---|\n| LASTC | LASTD |\n"
   ]},
   "metadata": {}, "output_type": "display_data"
  }],
  "source": ["t"]
 }],
 "metadata": {"language_info": {"name": "python"}},
 "nbformat": 4, "nbformat_minor": 5
}"#;

#[test]
fn only_the_tables_at_an_outputs_edges_take_the_cells_spaces() {
    // C39: the first table of an output is P below the text above the
    // cell and the last P above the text below it; inside the output each
    // keeps `[design.table]`'s 16.5 pt beside the paragraph between them,
    // as in Word and HTML (the harness).
    let body = "BEFORE\n\n:::include cell.ipynb\n\nAFTER\n";
    let (_, page) = build_with(&[("cell.ipynb", TWO_TABLES)], body);
    let runs = &page.runs;
    assert_at(gap(runs, "BEFORE", "FIRSTA"), 37.25, "paragraph, output");
    assert_at(gap(runs, "FIRSTC", "MIDDLE"), 41.10, "table, paragraph");
    assert_at(gap(runs, "MIDDLE", "LASTA"), 41.10, "paragraph, table");
    assert_at(gap(runs, "LASTC", "AFTER"), 37.25, "output, paragraph");
}

const SPANS: &str = r#"{
 "cells": [{
  "cell_type": "code", "execution_count": 1, "id": "a",
  "metadata": {"tags": ["hide-input"]},
  "outputs": [{
   "data": {"text/html": [
    "<table><tbody><tr><td>MA1</td>",
    "<td colspan=\"2\">MB1 across two columns here</td></tr>",
    "<tr><td>MC1</td><td colspan=\"2\">MD1 spanned</td></tr>",
    "</tbody></table>"
   ]},
   "metadata": {}, "output_type": "display_data"
  }, {
   "data": {"text/html": [
    "<table><tbody><tr><td>NA</td><td>NB</td><td>NC</td></tr>",
    "<tr><td colspan=\"3\">NOTE a note wider than the cells above it ",
    "that stays on its line</td></tr></tbody></table>"
   ]},
   "metadata": {}, "output_type": "display_data"
  }],
  "source": ["t"]
 }],
 "metadata": {"language_info": {"name": "python"}},
 "nbformat": 4, "nbformat_minor": 5
}"#;

#[test]
fn spanning_cells_widen_the_columns_they_cover() {
    // D30: a column that only cells spanning columns cover takes its share
    // of the width from them, as CSS's automatic layout gives it, rather
    // than none; a span wider than the cells under it widens each of its
    // columns, and stays on its line.
    let body = "BEFORE\n\n:::include cell.ipynb\n\nAFTER\n";
    let (_, page) = build_with(&[("cell.ipynb", SPANS)], body);
    let runs = &page.runs;
    // The run that holds `word`.
    let holding = |word: &str| {
        runs.iter()
            .find(|run| run.text.contains(word))
            .unwrap_or_else(|| panic!("no run of {word:?}: {runs:#?}"))
    };
    let margin = find(runs, "BEFORE").left;
    let end = page.width - margin;
    for (first, words) in [
        ("MA1", ["MB1", "across", "here"]),
        ("NOTE", ["NOTE", "wider", "line"]),
    ] {
        let baseline = holding(first).baseline;
        for word in words {
            let run = holding(word);
            assert_at(run.baseline, baseline, word);
            assert!(run.right <= end + TOLERANCE, "{word}: {run:?}");
        }
    }
    for (single, span) in [("MA1", "MB1"), ("MC1", "MD1")] {
        let (single, span) = (holding(single), holding(span));
        assert!(span.left >= single.right + 2.0 * INSET, "{span:?}");
    }
}

/// The first table among `blocks`: its columns and rows.
fn table(blocks: &[Block]) -> (Vec<ColumnSpec>, Vec<Row>, Vec<Row>, Vec<Row>) {
    blocks
        .iter()
        .find_map(|block| match block {
            Block::Table { columns, head, body, foot, .. } => Some((
                columns.clone(),
                head.clone(),
                body.clone(),
                foot.clone(),
            )),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no table: {blocks:#?}"))
}

#[test]
fn the_call_reads_back_as_the_table() {
    // C35: writer writes `writer-table` with the row counts, and the
    // frontend reads it back with its widths, alignments and header cells.
    let config = Config::default();
    let typst = SourceInfo {
        path: "document.typ".into(),
        base_dir: ".".into(),
        kind: SourceKind::Typst,
    };
    let initial = format!(
        "#import \"@writer/doc:{}\": *\n\
         #writer-table(head: 1, body: 2, foot: 1,\n\
           columns: (30%, auto), align: (left, right),\n\
           table.header([HA], [HB]),\n\
           writer-th[BA], [BB], writer-th(table.cell(align: center)[BC]),\n\
           [BD], table.footer([FA], [FB]))\n",
        writer::typst::WRITER_DOC_VERSION,
    );
    let parsed =
        writer::typst::frontend::parse(&typst, &initial, &config).unwrap();
    assert!(!parsed.diagnostics.has_errors(), "{:?}", parsed.diagnostics);
    let (columns, head, body, foot) = table(&parsed.document.blocks);
    assert_eq!(
        columns,
        [
            ColumnSpec { align: Align::Left, width: Some(0.3) },
            ColumnSpec { align: Align::Right, width: None },
        ]
    );
    assert_eq!((head.len(), body.len(), foot.len()), (1, 2, 1));
    assert!(head[0].cells.iter().all(|cell| cell.header));
    let cells = body.iter().flat_map(|row| &row.cells);
    let headers: Vec<_> = cells.map(|cell| cell.header).collect();
    assert_eq!(headers, [true, false, true, false]);
    assert_eq!(body[1].cells[0].align, Some(Align::Center));
    let design = Design::default();
    let options = EmitOptions {
        config: &config,
        design: &design,
        assets: AssetPaths::Virtual,
        template: None,
        bibliography: Vec::new(),
        style: "ieee".into(),
        footnote_prefix: String::new(),
        fragment: false,
    };
    let emitted =
        emit(&parsed.document, &AssetRegistry::new(), &options).unwrap();
    for part in [
        "#writer-table(\n  head: 1, body: 2, foot: 1,\n",
        "writer-th([BA]),",
        "writer-th(table.cell(align: center)[BC]),",
    ] {
        assert!(emitted.text.contains(part), "{part:?}: {}", emitted.text);
    }
    let again =
        writer::typst::frontend::parse(&typst, &emitted.text, &config).unwrap();
    assert!(!again.diagnostics.has_errors(), "{:?}", again.diagnostics);
    assert_eq!(table(&again.document.blocks), (columns, head, body, foot));
}

#[test]
fn a_header_cell_takes_one_positional_cell() {
    // typst-dialect.md §2.4: a named argument to `writer-th` is ignored
    // with a warning, as for any call; two cells or none are an error.
    let config = Config::default();
    let typst = SourceInfo {
        path: "document.typ".into(),
        base_dir: ".".into(),
        kind: SourceKind::Typst,
    };
    let parse = |cell: &str| {
        let source = format!(
            "#import \"@writer/doc:{}\": *\n\
             #writer-table(head: 0, body: 1, columns: 2, {cell}, [B])\n",
            writer::typst::WRITER_DOC_VERSION,
        );
        writer::typst::frontend::parse(&typst, &source, &config).unwrap()
    };
    let codes = |cell: &str| -> Vec<&'static str> {
        let parsed = parse(cell);
        parsed.diagnostics.iter().map(|found| found.code).collect()
    };
    let named = parse("writer-th(foo: 1)[A]");
    assert!(!named.diagnostics.has_errors(), "{:?}", named.diagnostics);
    let found: Vec<_> = named.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(found, ["W-TYP-ARG-IGNORED"]);
    let (_, _, body, _) = table(&named.document.blocks);
    assert!(body[0].cells[0].header);
    for cell in ["writer-th([A], [Z])", "writer-th()"] {
        assert!(codes(cell).contains(&"E-TYP-ARG-INVALID"), "{cell}");
    }
}
