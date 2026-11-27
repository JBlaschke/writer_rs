//! The PDF's code, inline code, listings, math, callouts and notebook cells
//! (T113; R13 §3.4 M7, D16, D26 to D29; the coordinator's C12 to C30). The
//! glyph and shape positions are read from the pages that the PDF is written
//! from, Typst's frames, at layer 0's 11 pt: Source Code at 9.5 pt on a
//! 14.25 pt pitch with 9.5 pt of padding, Verbatim Char at 10 pt, Cell
//! Prompt at 8.5 pt in `colors.muted`, a callout's text 15.40 pt in, and
//! C30's gaps between baselines. HTML's are measured through DevTools and
//! Word's are its XML (docs/dev/xfmt-harness.md).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use typst::foundations::Datetime;
use typst::layout::{Frame, FrameItem, Point, Transform};
use typst::visualize::Paint;
use typst_layout::PagedDocument;
use writer::config::Target;
use writer::ir::MathDialect;
use writer::pipeline::{self, BuildOptions, WorldSlot};
use writer::typst::compile::compile_document;
use writer::typst::render::equation;
use writer::typst::world::{MainFile, WorldOptions, WriterWorld};

const CONFIG: &str = concat!(
    "[build]\nout_dir = 'out'\n",
    "[pdf]\nsystem_fonts = false\ntimestamp = '2026-11-26T12:00:00Z'\n",
);
const TOLERANCE: f64 = 0.02;
/// Source Code's size and pitch, and `[design.code]`'s padding (C12).
const CODE_SIZE: f64 = 9.5;
const PITCH: f64 = 14.25;
const PADDING: f64 = 9.5;
/// Layer 0's colours: `code_bg`, `highlight`, `muted`, `error` and the
/// note's edge.
const CODE_BG: &str = "#f2f1ec";
const HIGHLIGHT: &str = "#fff0b3";
const MUTED: &str = "#5c626d";
const ERROR: &str = "#cc0000";
const NOTE: &str = "#326b9a";

/// A text run on a page: its text, edges, baseline (pt from the page's top
/// left), size, font family and weight, and fill.
#[derive(Debug)]
struct Run {
    text: String,
    left: f64,
    right: f64,
    baseline: f64,
    size: f64,
    family: String,
    weight: u16,
    fill: String,
}

/// A filled shape on a page: its bounding box and fill. Typst draws a
/// block's border as one too.
#[derive(Debug)]
struct Shape {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    fill: Option<String>,
}

/// The first page of a build: its runs, shapes and width.
struct Page {
    runs: Vec<Run>,
    shapes: Vec<Shape>,
    width: f64,
}

/// The PDF of `body` written to disk, and its first page.
fn build(body: &str) -> (Vec<u8>, Page) {
    build_with("", &[], body)
}

/// [`build`] with `config` added to the configuration and `files` written
/// beside the document.
fn build_with(
    config: &str, files: &[(&str, &str)], body: &str,
) -> (Vec<u8>, Page) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("document.md"), body).unwrap();
    fs::write(dir.path().join("writer.toml"), format!("{CONFIG}{config}"))
        .unwrap();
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
        shapes: Vec::new(),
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
                let info = run.font.font().info();
                page.runs.push(Run {
                    text: run.text.to_string(),
                    left: origin.x.to_pt(),
                    right: origin.x.to_pt() + run.width().to_pt(),
                    baseline: origin.y.to_pt(),
                    size: run.size.to_pt(),
                    family: info.family.clone(),
                    weight: info.variant.weight.to_number(),
                    fill: hex(&run.fill).unwrap_or_default(),
                });
            }
            FrameItem::Shape(shape, _) => {
                let bounds = shape.bbox(false);
                let min = bounds.min.transform(transform);
                let max = bounds.max.transform(transform);
                page.shapes.push(Shape {
                    left: min.x.to_pt(),
                    top: min.y.to_pt(),
                    right: max.x.to_pt(),
                    bottom: max.y.to_pt(),
                    fill: shape.fill.as_ref().and_then(hex),
                });
            }
            _ => {}
        }
    }
}

/// The run of `text`, less the space that may end it.
fn find<'a>(runs: &'a [Run], text: &str) -> &'a Run {
    runs.iter()
        .find(|run| run.text.trim_end() == text)
        .unwrap_or_else(|| panic!("no run {text:?}: {runs:#?}"))
}

/// The distance from the baseline of the run `from` to that of `to`.
fn gap(runs: &[Run], from: &str, to: &str) -> f64 {
    find(runs, to).baseline - find(runs, from).baseline
}

/// The shapes filled in `colour`.
fn filled<'a>(shapes: &'a [Shape], colour: &str) -> Vec<&'a Shape> {
    shapes
        .iter()
        .filter(|shape| shape.fill.as_deref() == Some(colour))
        .collect()
}

fn assert_at(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{what}: {actual:.3} pt, expected {expected:.3} pt"
    );
}

/// The `BaseFont` names of the fonts the PDF embeds, without their subset
/// tags.
fn embedded_fonts(bytes: &[u8]) -> BTreeSet<String> {
    let text = String::from_utf8_lossy(bytes);
    text.match_indices("/BaseFont/")
        .map(|(at, _)| {
            let name = &text[at + "/BaseFont/".len()..];
            let end = name
                .find(|c: char| {
                    !(c.is_ascii_alphanumeric() || "+-".contains(c))
                })
                .unwrap();
            let name = &name[..end];
            name.split_once('+').map_or(name, |(_, name)| name).to_owned()
        })
        .collect()
}

#[test]
fn code_blocks_sit_on_the_line_model() {
    // C30's layer-0 row: 38.73 from a paragraph to the first line, the
    // 14.25 pitch, 37.42 to the next paragraph and 45.90 between two
    // blocks, whose spaces do not add up (C22).
    let (bytes, page) = build(concat!(
        "BEFORE\n\n```\nCODEA\nCODEB\n```\n\n",
        "```\nCODEC\n```\n\nAFTER\n",
    ));
    let runs = &page.runs;
    assert_at(gap(runs, "BEFORE", "CODEA"), 38.73, "paragraph to code");
    assert_at(gap(runs, "CODEA", "CODEB"), PITCH, "pitch");
    assert_at(gap(runs, "CODEB", "CODEC"), 45.90, "code to code");
    assert_at(gap(runs, "CODEC", "AFTER"), 37.42, "code to paragraph");
    let margin = find(runs, "BEFORE").left;
    let ink = &find(runs, "BEFORE").fill;
    for text in ["CODEA", "CODEB", "CODEC"] {
        let run = find(runs, text);
        assert_at(run.size, CODE_SIZE, text);
        assert_eq!(run.family, "DejaVu Sans Mono", "{text}");
        // C17: plain code takes `colors.text`, as the paragraph does.
        assert_eq!(&run.fill, ink, "{text}");
        assert_at(run.left, margin + PADDING, text);
    }
    // Two boxes in `code_bg`, each as wide as the text and the padding
    // above the first line's top edge and below the last line's bottom.
    let boxes = filled(&page.shapes, CODE_BG);
    assert_eq!(boxes.len(), 2, "{:#?}", page.shapes);
    for shape in boxes {
        assert_at(shape.left, margin, "box's left");
        assert_at(shape.right, page.width - margin, "box's right");
    }
    assert!(embedded_fonts(&bytes).contains("DejaVuSansMono"));
}

#[test]
fn inline_code_takes_verbatim_char_without_moving_the_lines() {
    let (_, plain) = build("LINEA\n\nLINEB\n\nLINEC\n");
    let (_, page) = build("LINEA\n\nLINEB `CODE` TEXT\n\nLINEC\n");
    for (from, to) in [("LINEA", "LINEB"), ("LINEB", "LINEC")] {
        assert_at(
            gap(&page.runs, from, to),
            gap(&plain.runs, from, to),
            &format!("{from} to {to}"),
        );
    }
    let code = find(&page.runs, "CODE");
    assert_at(code.size, 10.0, "Verbatim Char");
    assert_eq!(code.family, "DejaVu Sans Mono");
    // Its box in `code_bg` reaches past the glyphs on both sides.
    let boxes = filled(&page.shapes, CODE_BG);
    assert_eq!(boxes.len(), 1, "{:#?}", page.shapes);
    assert!(boxes[0].left < code.left && code.right < boxes[0].right);
    assert!(boxes[0].top < code.baseline && code.baseline < boxes[0].bottom);
}

#[test]
fn a_numbered_listing_keeps_the_codes_size_and_pitch() {
    let (_, page) = build(concat!(
        "BEFORE\n\n```text {.numbered highlight=\"2\"}\n",
        "LINEA\nLINEB\nLINEC\n```\n\nAFTER\n",
    ));
    let runs = &page.runs;
    assert_at(gap(runs, "BEFORE", "LINEA"), 38.73, "paragraph to code");
    assert_at(gap(runs, "LINEA", "LINEB"), PITCH, "pitch");
    assert_at(gap(runs, "LINEB", "LINEC"), PITCH, "pitch");
    assert_at(gap(runs, "LINEC", "AFTER"), 37.42, "code to paragraph");
    let margin = find(runs, "BEFORE").left;
    let code = find(runs, "LINEA");
    assert_at(code.size, CODE_SIZE, "numbered code");
    // The numbers: Source Code's size in `colors.muted`, right-aligned 1.5
    // "0"s before the code, in a column of three "0"s.
    let ch = (code.right - code.left) / 5.0;
    assert_at(code.left, margin + PADDING + 4.5 * ch, "code after numbers");
    for (number, text) in [("1", "LINEA"), ("2", "LINEB"), ("3", "LINEC")] {
        let run = runs
            .iter()
            .find(|run| {
                run.text == number
                    && (run.baseline - find(runs, text).baseline).abs()
                        < TOLERANCE
            })
            .unwrap_or_else(|| panic!("no number {number}: {runs:#?}"));
        assert_at(run.size, CODE_SIZE, number);
        assert_eq!(run.fill, MUTED, "{number}");
        assert_at(run.right, code.left - 1.5 * ch, number);
    }
    // The highlight bar spans the box, its padding included, one line box
    // high, on the second line.
    let bars = filled(&page.shapes, HIGHLIGHT);
    assert_eq!(bars.len(), 1, "{:#?}", page.shapes);
    let bar = bars[0];
    assert_at(bar.left, margin, "bar's left");
    assert_at(bar.right, page.width - margin, "bar's right");
    assert_at(bar.bottom - bar.top, PITCH, "bar's height");
    let line = find(runs, "LINEB").baseline;
    assert!(bar.top < line && line < bar.bottom, "{bar:?}");
}

#[test]
fn a_tab_is_four_columns() {
    // C25: Typst's default is 2.
    let (_, page) = build("```\n\tTABBED\nFLUSH\n```\n");
    let tabbed = find(&page.runs, "    TABBED");
    assert_at(tabbed.left, find(&page.runs, "FLUSH").left, "the line");
}

#[test]
fn the_theme_colours_tokens_and_none_turns_them_off() {
    // C16 and C17: writer's InspiredGitHub colours the keyword and the
    // number and leaves a name in `colors.text`; "none" leaves every
    // token in it.
    let body = "BEFORE\n\n```python\nvalue = 1 if flag else 2\n```\n";
    let colours = |config: &str| {
        let (_, page) = build_with(config, &[], body);
        let ink = find(&page.runs, "BEFORE").fill.clone();
        let fills = page
            .runs
            .iter()
            .filter(|run| run.family == "DejaVu Sans Mono")
            .map(|run| (run.text.trim().to_owned(), run.fill.clone()))
            .filter(|(text, _)| !text.is_empty())
            .collect::<Vec<_>>();
        (ink, fills)
    };
    let (ink, themed) = colours("");
    let fill = |fills: &[(String, String)], text: &str| {
        fills
            .iter()
            .find(|(run, _)| run == text)
            .unwrap_or_else(|| panic!("no token {text}: {fills:?}"))
            .1
            .clone()
    };
    assert_eq!(fill(&themed, "value"), ink);
    assert_ne!(fill(&themed, "if"), ink);
    assert_ne!(fill(&themed, "1"), ink);
    let (ink, plain) = colours("[design.code]\ntheme = 'none'\n");
    assert!(plain.iter().all(|(_, fill)| *fill == ink), "{plain:?}");
}

#[test]
fn math_takes_fonts_math() {
    let body = "BEFORE\n\n$$\nx + 1\n$$\n\nAFTER\n";
    let (bytes, page) = build(body);
    // The families of the runs between the two paragraphs.
    let math = |page: &Page| {
        let (top, bottom) = (
            find(&page.runs, "BEFORE").baseline,
            find(&page.runs, "AFTER").baseline,
        );
        page.runs
            .iter()
            .filter(|run| top < run.baseline && run.baseline < bottom)
            .map(|run| run.family.clone())
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(
        math(&page),
        BTreeSet::from(["New Computer Modern Math".into()])
    );
    assert!(embedded_fonts(&bytes).contains("NewCMMath-Book"));
    let (_, page) =
        build_with("[design.fonts]\nmath = 'DejaVu Sans Mono'\n", &[], body);
    // Typst takes the glyphs the family lacks, the math italic x among
    // them, from its own math font.
    assert!(math(&page).contains("DejaVu Sans Mono"), "{:?}", math(&page));
}

#[test]
fn callouts_are_d26s_box() {
    let (_, page) = build(concat!(
        "BEFORE\n\n> [!NOTE] TITLEA\n> BODYA\n\n",
        "> [!TIP] TITLEB\n> BODYB\n\nAFTER\n",
    ));
    let runs = &page.runs;
    // C30: 43.45 above and below, 22.00 from the title to the body, 52.80
    // between two callouts.
    assert_at(gap(runs, "BEFORE", "TITLEA"), 43.45, "paragraph to title");
    assert_at(gap(runs, "TITLEA", "BODYA"), 22.00, "title to body");
    assert_at(gap(runs, "BODYA", "TITLEB"), 52.80, "callout to callout");
    assert_at(gap(runs, "BODYB", "AFTER"), 43.45, "callout to paragraph");
    let margin = find(runs, "BEFORE").left;
    for text in ["TITLEA", "BODYA", "TITLEB", "BODYB"] {
        assert_at(find(runs, text).left, margin + 15.40, text);
    }
    // C24: the title in the heading font, bold, the text colour.
    let title = find(runs, "TITLEA");
    assert_eq!(title.family, "Libertinus Serif");
    assert_eq!(title.weight, 700);
    assert_eq!(title.fill, find(runs, "BEFORE").fill);
    // The 2.75 pt border in the kind's colour at the margin, from the box's
    // top to its bottom, padding included, and no fill: the borders are the
    // only shapes.
    let border = filled(&page.shapes, NOTE);
    assert_eq!(border.len(), 1, "{:#?}", page.shapes);
    assert_at(border[0].left, margin, "border's left");
    assert_at(border[0].right, margin + 2.75, "border's right");
    assert!(border[0].top < find(runs, "TITLEA").baseline - 9.35);
    assert!(border[0].bottom > find(runs, "BODYA").baseline + 9.35);
    assert_eq!(page.shapes.len(), 2, "{:#?}", page.shapes);
}

const NOTEBOOK: &str = r#"{
 "cells": [{
  "cell_type": "code", "execution_count": 3, "id": "a", "metadata": {},
  "outputs": [
   {"name": "stderr", "output_type": "stream", "text": ["WARNED\n"]},
   {"data": {"text/plain": ["RESULT"]}, "execution_count": 3,
    "metadata": {}, "output_type": "execute_result"},
   {"ename": "ValueError", "evalue": "x", "output_type": "error",
    "traceback": ["FAILED"]}
  ],
  "source": ["INPUT"]
 }],
 "metadata": {"language_info": {"name": "python"}},
 "nbformat": 4, "nbformat_minor": 5
}"#;

#[test]
fn a_cell_shows_its_prompts_and_frames_its_errors() {
    let body = "BEFORE\n\n:::include cell.ipynb\n\nAFTER\n";
    let files = [("cell.ipynb", NOTEBOOK)];
    let (_, page) = build_with("", &files, body);
    let runs = &page.runs;
    let margin = find(runs, "BEFORE").left;
    // D29: Cell Prompt, mono at 8.5 pt in `colors.muted`, at the margin,
    // above the input and the result.
    for (prompt, next) in [("In [3]:", "INPUT"), ("Out [3]:", "RESULT")] {
        let run = find(runs, prompt);
        assert_eq!(run.family, "DejaVu Sans Mono", "{prompt}");
        assert_at(run.size, 8.5, prompt);
        assert_eq!(run.fill, MUTED, "{prompt}");
        assert_at(run.left, margin, prompt);
        assert!(gap(runs, prompt, next) > 0.0, "{prompt} above {next}");
    }
    // P between the parts: 45.90 from an output's last line to the next
    // output's first.
    assert_at(gap(runs, "RESULT", "FAILED"), 45.90, "output to output");
    // C23: standard error and the error on a 7% tint of `colors.error`
    // over the page, a 1.5 pt rule in `colors.error` at the margin, the
    // text the padding beyond the rule.
    assert_eq!(filled(&page.shapes, CODE_BG).len(), 2, "{:#?}", page.shapes);
    let tints = filled(&page.shapes, "#fbeded");
    let rules = filled(&page.shapes, ERROR);
    assert_eq!(tints.len(), 2, "{:#?}", page.shapes);
    assert_eq!(rules.len(), 2, "{:#?}", page.shapes);
    for (tint, rule) in tints.iter().zip(rules) {
        assert_at(rule.left, margin, "rule's left");
        assert_at(rule.right, margin + 1.5, "rule's right");
        assert_at(rule.top, tint.top, "rule's top");
        assert_at(rule.bottom, tint.bottom, "rule's bottom");
        assert_at(tint.right, page.width - margin, "tint's right");
    }
    for text in ["WARNED", "FAILED"] {
        assert_at(find(runs, text).left, margin + PADDING + 1.5, text);
    }
    assert_at(find(runs, "INPUT").left, margin + PADDING, "input");
    assert_at(find(runs, "RESULT").left, margin + PADDING, "result");
    // Without prompts the input follows the paragraph as a code block does.
    let config = "[notebook]\nshow_prompts = false\n";
    let (_, page) = build_with(config, &files, body);
    assert!(!page.runs.iter().any(|run| run.text.starts_with("In [")));
    assert!(!page.runs.iter().any(|run| run.text.starts_with("Out [")));
    assert_at(gap(&page.runs, "BEFORE", "INPUT"), 38.73, "paragraph to input");
}

fn render_world(design: &str) -> WriterWorld {
    let dir = tempfile::tempdir().unwrap();
    let mut inputs = BTreeMap::new();
    if !design.is_empty() {
        inputs.insert("writer-design".to_owned(), design.to_owned());
    }
    WriterWorld::new(WorldOptions {
        root: dir.path().to_path_buf(),
        main: MainFile::Virtual,
        today: Datetime::from_ymd(2026, 11, 27).unwrap(),
        system_fonts: false,
        font_paths: Vec::new(),
        font_files: Vec::new(),
        package_paths: Vec::new(),
        allow_packages: false,
        inputs,
    })
    .unwrap()
}

#[test]
fn equation_renditions_take_the_designs_math_font_and_size() {
    let render = |design: &str| {
        equation(&mut render_world(design), "x + 1", MathDialect::Typst, false)
            .unwrap()
    };
    let plain = render("");
    // Typst's 11 pt is layer 0's text size.
    let layer0 = render(r#"{"text": {"size": 11.0}}"#);
    assert_at(layer0.height_pt, plain.height_pt, "11 pt");
    let double = render(r#"{"text": {"size": 22.0}}"#);
    assert_at(double.height_pt, 2.0 * plain.height_pt, "22 pt");
    assert_at(double.width_pt, 2.0 * plain.width_pt, "22 pt");
    let mono = render(r#"{"fonts": {"math": {"family": "DejaVu Sans Mono"}}}"#);
    assert!(
        (mono.width_pt - plain.width_pt).abs() > 0.1,
        "{} pt against {} pt",
        mono.width_pt,
        plain.width_pt
    );
}
