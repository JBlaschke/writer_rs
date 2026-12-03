//! The PDF's footnotes and bibliography (T115; R13 §3.4 M12, D32 to D34
//! and the coordinator's C44 to C57). Notes at `Footnote Text`'s 10 pt on
//! a 16 pt pitch, the design's 5.5 pt gap between notes and between the
//! paragraphs of one note, its separator, the note number 1em in and both
//! markers at `Footnote Reference`'s 7 pt, raised by `[design.footnotes]
//! raise` at the size of their text (D36); the bibliography as writer's
//! own entries (`writer-bibliography`, `writer-bib-entry`) at 10.5 pt, its
//! label column and hanging indent `Bibliography`'s 21 pt, and one link per
//! cited item (`writer-cite`). Positions are read from Typst's frames at
//! layer 0's 11 pt, as in tests/typst_tables.rs; the harness measures the
//! same probes (tests/xfmt/case-t, case-u, case-v).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use regex::Regex;
use typst::foundations::{Datetime, Label};
use typst::introspection::{Introspector, Location};
use typst::layout::{Frame, FrameItem, Point, Transform};
use typst::model::Destination;
use typst::utils::PicoStr;
use typst::visualize::{Geometry, Paint};
use typst_layout::PagedDocument;
use writer::assets::registry::AssetRegistry;
use writer::check::{CheckOptions, run};
use writer::cite::render::{ITEM_CLASS, ITEM_KEY};
use writer::config::{Config, Target};
use writer::ir::{
    Attrs, BibEntry, Bibliography, Block, DocMeta, Document, Features, Inline,
    Resolved, SourceInfo, SourceKind,
};
use writer::pipeline::{self, BuildOptions, WorldSlot};
use writer::typst::compile::compile_document;
use writer::typst::emit::{AssetPaths, EmitOptions, emit};
use writer::typst::package;
use writer::typst::world::{MainFile, WriterWorld};

const CONFIG: &str = concat!(
    "[build]\nout_dir = 'out'\n",
    "[pdf]\nsystem_fonts = false\ntimestamp = '2026-11-28T12:00:00Z'\n",
);
const TOLERANCE: f64 = 0.02;
/// The text's left edge on A4 with 25 mm margins.
const EDGE: f64 = 70.866;
/// `Footnote Text` and `Footnote Reference` at layer 0 (C45, C48, D36),
/// the note's line pitch at line height 1.6 and `[design.footnotes]`'s gap.
const NOTE_SIZE: f64 = 10.0;
const MARK_SIZE: f64 = 7.0;
const NOTE_PITCH: f64 = 16.0;
const NOTE_GAP: f64 = 5.5;
/// `Bibliography` at layer 0 (C47, C50): its size, line pitch, space after
/// and hanging indent, which is also the label column.
const BIB_SIZE: f64 = 10.5;
const BIB_PITCH: f64 = 16.8;
const BIB_AFTER: f64 = 7.875;
const HANGING: f64 = 21.0;
const IEEE: &str = include_str!("xfmt/case-u.bib");
const APA: &str = include_str!("xfmt/case-v.bib");

/// A text run on a page: its text, edges, baseline (pt from the page's top
/// left), size and fill.
#[derive(Debug)]
struct Run {
    text: String,
    left: f64,
    baseline: f64,
    size: f64,
    fill: Option<String>,
}

/// A stroked horizontal line on a page.
#[derive(Debug)]
struct Stroke {
    y: f64,
    left: f64,
    right: f64,
    thickness: f64,
    paint: Option<String>,
}

/// A link on a page: its top left corner and where it goes.
#[derive(Debug)]
struct Link {
    origin: Point,
    location: Location,
}

#[derive(Default)]
struct Page {
    runs: Vec<Run>,
    strokes: Vec<Stroke>,
    links: Vec<Link>,
}

/// The project of `body` with `files` beside it, built to `targets`.
fn project(files: &[(&str, &str)], body: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("document.md"), body).unwrap();
    fs::write(dir.path().join("writer.toml"), CONFIG).unwrap();
    for (name, text) in files {
        fs::write(dir.path().join(name), text).unwrap();
    }
    dir
}

/// A `writer.toml` naming `refs.bib` in `style`.
fn references(style: &str) -> String {
    format!(
        "{CONFIG}[references]\nbibliography = ['refs.bib']\nstyle = '{style}'\n"
    )
}

/// The PDF of `body` with `files` beside it: its bytes, the compiled
/// document and its first page.
fn build_with(
    files: &[(&str, &str)], body: &str,
) -> (Vec<u8>, PagedDocument, Page, pipeline::BuildReport) {
    let dir = project(files, body);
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
    let page = page(&document);
    (bytes, document, page, report)
}

fn page(document: &PagedDocument) -> Page {
    let mut page = Page::default();
    walk(&document.pages()[0].frame, Transform::identity(), &mut page);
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
        let origin = Point::zero().transform(transform);
        match item {
            FrameItem::Group(group) => {
                walk(&group.frame, transform.pre_concat(group.transform), page)
            }
            FrameItem::Text(run) => page.runs.push(Run {
                text: run.text.to_string(),
                left: origin.x.to_pt(),
                baseline: origin.y.to_pt(),
                size: run.size.to_pt(),
                fill: hex(&run.fill),
            }),
            FrameItem::Shape(shape, _) => {
                if let (Geometry::Line(to), Some(stroke)) =
                    (&shape.geometry, &shape.stroke)
                {
                    let end = to.transform(transform);
                    if (end.y - origin.y).to_pt().abs() < TOLERANCE {
                        page.strokes.push(Stroke {
                            y: origin.y.to_pt(),
                            left: origin.x.to_pt().min(end.x.to_pt()),
                            right: origin.x.to_pt().max(end.x.to_pt()),
                            thickness: stroke.thickness.to_pt(),
                            paint: hex(&stroke.paint),
                        });
                    }
                }
            }
            FrameItem::Link(Destination::Location(location), _) => {
                page.links.push(Link { origin, location: *location })
            }
            _ => {}
        }
    }
}

/// The first run whose text, less its spaces, starts with `text`.
fn find<'a>(runs: &'a [Run], text: &str) -> &'a Run {
    runs.iter()
        .find(|run| run.text.trim().starts_with(text))
        .unwrap_or_else(|| panic!("no run {text:?}: {runs:#?}"))
}

/// The distance from the baseline of the run `from` to that of `to`.
fn gap(runs: &[Run], from: &str, to: &str) -> f64 {
    find(runs, to).baseline - find(runs, from).baseline
}

/// The run of exactly `text` whose baseline lies less than `above` pt
/// above that of `line`'s run: a marker or a note's number on that line.
fn raised<'a>(runs: &'a [Run], line: &str, text: &str) -> &'a Run {
    let baseline = find(runs, line).baseline;
    runs.iter()
        .find(|run| {
            run.text == text
                && run.baseline < baseline
                && run.baseline > baseline - 6.0
        })
        .unwrap_or_else(|| panic!("no {text:?} above {line:?}: {runs:#?}"))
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

/// case-t's notes: one-line notes, a note of two lines, a note of two
/// paragraphs, a note with a quote and an inline note.
const NOTES: &str = "\
TA1 EFH EFH EFH EFH EFH[^1]

TB1 EFH EFH EFH EFH EFH[^2]

TC1 EFH EFH EFH EFH EFH[^3]

TD1 EFH EFH EFH EFH EFH[^4]

TE1 EFH EFH EFH EFH EFH^[NF1 EFH]

TF1 EFH

[^1]: NA1 EFH

[^2]: NB1 EFH\\
NB2 EFH

[^3]: NC1 EFH

    ND1 EFH

[^4]: NE1 EFH

    > NQ1 EFH
    >
    > NQ2 EFH

    NR1 EFH
";

#[test]
fn notes_have_the_note_size_pitch_and_gap() {
    let (_, _, page, _) = build_with(&[], NOTES);
    let runs = &page.runs;
    let notes = ["NA1", "NB1", "NB2", "NC1", "ND1", "NE1", "NQ1", "NQ2", "NF1"];
    for text in notes {
        assert_at(find(runs, text).size, NOTE_SIZE, text);
    }
    assert_at(gap(runs, "NB1", "NB2"), NOTE_PITCH, "a note's line pitch");
    let step = NOTE_PITCH + NOTE_GAP;
    assert_at(gap(runs, "NA1", "NB1"), step, "note to note");
    // Two paragraphs of one note, a quote and a paragraph after it in one
    // note, and two paragraphs of that quote are the gap apart too (D33,
    // C52).
    assert_at(gap(runs, "NC1", "ND1"), step, "a note's two paragraphs");
    assert_at(gap(runs, "NE1", "NQ1"), step, "a paragraph and a quote");
    assert_at(gap(runs, "NQ1", "NQ2"), step, "a quote's two paragraphs");
    assert_at(gap(runs, "NQ2", "NR1"), step, "a quote and a paragraph");
    assert_at(gap(runs, "NR1", "NF1"), step, "the quote note to the next");
    // The last note's line box ends on the bottom margin (C57).
    assert_at(find(runs, "NF1").baseline, 763.96, "the last note");
}

#[test]
fn the_separator_is_the_design_rule_a_gap_above_the_first_note() {
    let (_, _, page, _) = build_with(&[], NOTES);
    let rules: Vec<_> =
        page.strokes.iter().filter(|s| s.paint.is_some()).collect();
    assert_eq!(rules.len(), 1, "{:#?}", page.strokes);
    let rule = rules[0];
    assert_eq!(rule.paint.as_deref(), Some("#c8c9c3"));
    assert_at(rule.thickness, 0.5, "the separator's width");
    assert_at(rule.left, EDGE, "the separator's left end");
    // A third of the 159.25 mm column (C48).
    assert_at(rule.right - rule.left, 149.67, "the separator's length");
    // The gap from the rule to the top of the first note's 16 pt line box,
    // whose part above the baseline is 8.94 pt.
    let first = find(&page.runs, "NA1").baseline;
    assert_at(first - rule.y, NOTE_GAP + 8.94, "the rule to the first note");
}

#[test]
fn markers_and_note_numbers_are_the_reference_size_and_one_em_in() {
    let (_, _, page, _) = build_with(&[], NOTES);
    let runs = &page.runs;
    let marker = raised(runs, "TA1", "1");
    assert_at(marker.size, MARK_SIZE, "the body's marker");
    let number = raised(runs, "NA1", "1");
    assert_at(number.size, MARK_SIZE, "the note's number");
    // 0.25 em of the text around each, rounded to half a point (D36): 3 pt
    // over the body's 11 pt, 2.5 pt over the note's 10 pt.
    let lift = |run: &Run, line: &str| find(runs, line).baseline - run.baseline;
    assert_at(lift(marker, "TA1"), 3.0, "the body's marker's raise");
    assert_at(lift(number, "NA1"), 2.5, "the note number's raise");
    // `Footnote Text`'s first-line indent, 1em of 10 pt, before the
    // number; the note's later lines and paragraphs start at the edge.
    assert_at(number.left, EDGE + 10.0, "the note number's x");
    // The text after the number's advance, 0.465 em of 7 pt in Libertinus
    // Serif, and the 0.05 em gap of 10 pt (C49).
    let text = EDGE + 10.0 + 0.465 * MARK_SIZE + 0.5;
    assert_at(find(runs, "NA1").left, text, "the note text's x");
    assert_at(find(runs, "NB2").left, EDGE, "a note's second line");
    assert_at(find(runs, "ND1").left, EDGE, "a note's second paragraph");
    // Markers grow no line: the body's paragraphs keep their pitch, line
    // box and paragraph space, with a marker or without (TF1).
    for (from, to) in [("TA1", "TB1"), ("TD1", "TE1"), ("TE1", "TF1")] {
        assert_at(gap(runs, from, to), 17.6 + 12.65, "the body's pitch");
    }
}

/// A raise in em follows the text a mark sits in (D36): a table caption's
/// 10 pt raises its mark 2.5 pt where the body's 11 pt raises one 3 pt,
/// and a length raises every mark and number alike, growing no line.
#[test]
fn the_raise_follows_the_text_around_the_mark() {
    let body = "\
TA1 EFH[^1]

Table: CA1 EFH[^2]

| a | b |
|---|---|
| 1 | 2 |

TB1 EFH

TC1 EFH

[^1]: NA1 EFH

[^2]: NB1 EFH
";
    let (_, _, page, _) = build_with(&[], body);
    let runs = &page.runs;
    let lift = |line: &str, text: &str| {
        find(runs, line).baseline - raised(runs, line, text).baseline
    };
    assert_at(lift("TA1", "1"), 3.0, "the body's marker");
    assert_at(lift("CA1", "2"), 2.5, "the caption's marker");
    assert_at(lift("NB1", "2"), 2.5, "the note's number");
    let config = format!("{CONFIG}[design.footnotes]\nraise = \"4pt\"\n");
    let (_, _, page, _) = build_with(&[("writer.toml", &config)], body);
    let runs = &page.runs;
    let lift = |line: &str, text: &str| {
        find(runs, line).baseline - raised(runs, line, text).baseline
    };
    for (line, text) in [("TA1", "1"), ("CA1", "2"), ("NA1", "1")] {
        assert_at(lift(line, text), 4.0, &format!("{text} on {line}"));
    }
    assert_at(gap(runs, "TB1", "TC1"), 17.6 + 12.65, "the body's pitch");
    assert_at(gap(runs, "NA1", "NB1"), NOTE_PITCH + NOTE_GAP, "the notes");
}

/// A template's `design:` dictionary may give the raise as the design
/// JSON does, `(em: n)` or `(pt: n)` (design.md §3.3), or as a Typst length
/// or a number of points; an em raise is of the text around the mark (D36).
#[test]
fn a_design_dictionary_s_raise_takes_every_form() {
    let directory = tempfile::tempdir().unwrap();
    let mut config = Config::default();
    config.pdf.system_fonts = false;
    let cases = [
        ("(em: 0.25)", 3.0, 2.5),
        ("(pt: 4.0)", 4.0, 4.0),
        ("4pt", 4.0, 4.0),
        ("4", 4.0, 4.0),
        ("0.5em", 5.5, 5.0),
    ];
    for (raise, body, note) in cases {
        let input = directory.path().join("native.typ");
        let source = format!(
            concat!(
                "#import \"@writer/doc:{}\": writer-doc\n",
                "#show: writer-doc.with(design: (footnotes: (raise: {}),))\n",
                "TA1 EFH#footnote[NA1 EFH]\n",
            ),
            writer::typst::WRITER_DOC_VERSION,
            raise
        );
        fs::write(&input, source).unwrap();
        let mut world = WriterWorld::from_config(
            &config,
            directory.path(),
            MainFile::Path(input),
            Datetime::from_ymd(2026, 11, 29).unwrap(),
        )
        .unwrap();
        let (document, _) = compile_document(&mut world).into_result().unwrap();
        let page = page(&document);
        let runs = &page.runs;
        let lift = |line: &str| {
            find(runs, line).baseline - raised(runs, line, "1").baseline
        };
        assert_at(lift("TA1"), body, &format!("the marker, raise: {raise}"));
        assert_at(lift("NA1"), note, &format!("the number, raise: {raise}"));
    }
}

/// A superscript takes the scripts' look at the size of its text (D54):
/// 7 pt raised 3 pt in the body and 6.5 pt raised 2.5 pt in a note, as in
/// Word and HTML; the note's own number keeps `Footnote Reference`'s 7 pt
/// (D36). So does a citation of a superscript style.
#[test]
fn superscripts_in_a_note_take_the_scripts_look() {
    let config =
        format!("{}[markdown]\nsuperscript = true\n", references("nature"));
    let body = "TA1 m^2^ EFH [@ua].[^1]\n\n[^1]: NA1 m^2^ EFH [@ua].\n";
    let (_, _, page, _) =
        build_with(&[("refs.bib", IEEE), ("writer.toml", &config)], body);
    let runs = &page.runs;
    let number = raised(runs, "NA1", "1");
    assert_at(number.size, MARK_SIZE, "the note's number");
    assert_at(number.left, EDGE + 10.0, "the note number's x");
    for (line, size, raise) in [("TA1", 7.0, 3.0), ("NA1", 6.5, 2.5)] {
        let start = find(runs, line);
        for text in ["2", "1"] {
            let script = runs.iter().find(|run| {
                run.text.trim() == text
                    && run.left > start.left
                    && (start.baseline - run.baseline - raise).abs() < TOLERANCE
            });
            let run = script.unwrap_or_else(|| {
                panic!("no {text:?} {raise} pt above {line:?}: {runs:#?}")
            });
            assert_at(run.size, size, &format!("{text} on {line}"));
        }
    }
}

/// `Footnote Text`'s indents as Word reads them (tests/docx_notes.rs
/// `footnote_text_s_indents_reach_the_note`): an indent without a
/// first-line indent puts the number at the text's edge, and a left indent
/// moves the whole note, the number 1em further in.
#[test]
fn footnote_text_s_indents_place_the_note_as_in_word() {
    for (indent, left, number) in
        [("\"0pt\"", 0.0, 0.0), ("{ left = \"15pt\" }", 15.0, 25.0)]
    {
        let config = format!(
            "{CONFIG}[design.styles.\"Footnote Text\"]\nindent = {indent}\n"
        );
        let (_, _, page, _) = build_with(&[("writer.toml", &config)], NOTES);
        let runs = &page.runs;
        let at = raised(runs, "NA1", "1").left;
        assert_at(at, EDGE + number, &format!("{indent}: the number"));
        assert_at(find(runs, "NB2").left, EDGE + left, "a second line");
        assert_at(find(runs, "ND1").left, EDGE + left, "a second paragraph");
        // The page foot keeps its place.
        assert_at(find(runs, "NF1").baseline, 763.96, "the last note");
    }
}

/// Lists in notes (D33; case-t2): a tight list the gap from the note's
/// paragraphs and its items, a nested one's too, S (2.75 pt) apart; a
/// loose list's items the gap apart, as paragraphs of the note.
#[test]
fn lists_in_notes_keep_the_note_gap() {
    let body = "\
TA1 EFH[^1]

TB1 EFH[^2]

[^1]: NA1 EFH

    - NL1 EFH
        - NN1 EFH
    - NL2 EFH

    NB1 EFH

[^2]: NC1 EFH

    1. NM1 EFH

    2. NM2 EFH

    ND1 EFH
";
    let (_, _, page, _) = build_with(&[], body);
    let gap = |from, to| gap(&page.runs, from, to);
    let tight = NOTE_PITCH + 2.75;
    assert_at(gap("NA1", "NL1"), NOTE_PITCH + NOTE_GAP, "paragraph → list");
    assert_at(gap("NL1", "NN1"), tight, "item → nested item");
    assert_at(gap("NN1", "NL2"), tight, "nested item → item");
    assert_at(gap("NL2", "NB1"), NOTE_PITCH + NOTE_GAP, "list → paragraph");
    assert_at(gap("NC1", "NM1"), NOTE_PITCH + NOTE_GAP, "paragraph → list");
    assert_at(gap("NM1", "NM2"), NOTE_PITCH + NOTE_GAP, "loose items");
    assert_at(gap("NM2", "ND1"), NOTE_PITCH + NOTE_GAP, "list → paragraph");
}

/// case-u: an IEEE bibliography of eleven entries, cited as a group, with a
/// prefix and a locator, alone and as a group of seven.
const CITES: &str = "\
UA1 EFH EFH EFH EFH EFH [@ua; @ub].

UB1 EFH EFH EFH EFH EFH [see @uc, p. 4].

UC1 EFH EFH EFH EFH EFH @ud.

UE1 EFH EFH EFH EFH EFH [@ue; @uf; @ug; @uh; @ui; @uj; @uk].

::: bibliography
:::

UZ1 EFH
";

fn ieee() -> (Vec<u8>, PagedDocument, Page, pipeline::BuildReport) {
    let config = references("ieee");
    build_with(&[("refs.bib", IEEE), ("writer.toml", &config)], CITES)
}

#[test]
fn ieee_labels_sit_in_the_hanging_column() {
    let (_, _, page, _) = ieee();
    let runs = &page.runs;
    let heading = find(runs, "Bibliography");
    let entries = runs
        .iter()
        .filter(|run| run.baseline > heading.baseline && run.text == "[1]")
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 1, "{runs:#?}");
    // Heading 1's space below and the entry's line box (C57).
    assert_at(entries[0].baseline - heading.baseline, 30.01, "the heading");
    for (label, text) in [("[1]", "A. Ua"), ("[10]", "A. Uj")] {
        let label = runs
            .iter()
            .find(|run| run.baseline > heading.baseline && run.text == label)
            .unwrap();
        let text = find(runs, text);
        assert_at(label.left, EDGE, "a label's x");
        assert_at(label.size, BIB_SIZE, "a label's size");
        assert_at(text.left, EDGE + HANGING, "an entry's text");
        assert_at(text.baseline, label.baseline, "an entry's first line");
        assert_at(text.size, BIB_SIZE, "an entry's size");
    }
    // [3]'s second line hangs at the column.
    assert_at(find(runs, "BC2").left, EDGE + HANGING, "a continuation");
    assert_at(gap(runs, "A. Uc", "BC2"), BIB_PITCH, "an entry's pitch");
    assert_at(gap(runs, "A. Ua", "A. Ub"), BIB_PITCH + BIB_AFTER, "a step");
    assert_at(gap(runs, "A. Ui", "A. Uj"), BIB_PITCH + BIB_AFTER, "a step");
}

#[test]
fn author_date_entries_hang_without_a_label() {
    let config = references("apa");
    let body = "\
VA1 EFH [@va; @vb].

VB1 EFH [see @vc, p. 4].

VC1 EFH @vd.
";
    let (_, _, page, _) =
        build_with(&[("refs.bib", APA), ("writer.toml", &config)], body);
    let runs = &page.runs;
    assert_at(find(runs, "Va, A.").left, EDGE, "an entry's first line");
    assert_at(find(runs, "Vc, A.").left, EDGE, "an entry's first line");
    assert_at(find(runs, "BC2").left, EDGE + HANGING, "a continuation");
    assert_at(gap(runs, "Vc, A.", "BC2"), BIB_PITCH, "an entry's pitch");
    assert_at(gap(runs, "Va, A.", "Vb, A."), BIB_PITCH + BIB_AFTER, "a step");
}

/// The location of each entry's `ref-KEY` label.
fn entries(
    document: &PagedDocument, keys: &[&str],
) -> HashMap<Location, String> {
    keys.iter()
        .map(|key| {
            let name = PicoStr::intern(&format!("ref-{key}"));
            let label = Label::new(name).unwrap();
            let entry = document.introspector().query_label(label).unwrap();
            (entry.location().unwrap(), key.to_string())
        })
        .collect()
}

#[test]
fn each_cited_item_links_to_its_entry_in_the_text_colour() {
    let (bytes, document, page, _) = ieee();
    let keys =
        ["ua", "ub", "uc", "ud", "ue", "uf", "ug", "uh", "ui", "uj", "uk"];
    let entries = entries(&document, &keys);
    // One link per cited item, a group's items each their own, in reading
    // order, and none back from an entry (D34).
    let mut links = page.links.iter().collect::<Vec<_>>();
    links.sort_by(|a, b| {
        (a.origin.y, a.origin.x).partial_cmp(&(b.origin.y, b.origin.x)).unwrap()
    });
    let targets = links
        .iter()
        .map(|link| entries.get(&link.location).map(String::as_str))
        .collect::<Vec<_>>();
    assert_eq!(targets, keys.map(Some), "{links:#?}");
    let heading = find(&page.runs, "Bibliography").baseline;
    assert!(links.iter().all(|link| link.origin.y.to_pt() < heading));
    // A citation keeps the text's colour (D20, C44).
    let text = find(&page.runs, "UA1").fill.clone();
    let cited = page
        .runs
        .iter()
        .filter(|run| run.baseline < heading && run.text.contains("[1]"))
        .collect::<Vec<_>>();
    assert!(!cited.is_empty());
    assert!(cited.iter().all(|run| run.fill == text), "{cited:#?}");
    assert!(tags(&bytes, "Link") >= keys.len());
}

/// A link annotation of the PDF: its rectangle's top and left, and the
/// point its `/Dest` names, in pt from the page's top left.
#[derive(Debug)]
struct Annotation {
    top: f64,
    left: f64,
    to: (f64, f64),
}

/// The numbers of a PDF array, less its object references.
fn numbers(array: &str) -> Vec<f64> {
    let array = Regex::new(r"\d+ \d+ R").unwrap().replace_all(array, "");
    array.split([' ', '/']).filter_map(|word| word.parse().ok()).collect()
}

/// Each `/Link` annotation in the PDF's bytes whose `/Dest` is an
/// `[page /XYZ x y zoom]` array, written in place or as an object of its
/// own; `height` is the page's.
fn annotations(bytes: &[u8], height: f64) -> Vec<Annotation> {
    let text = String::from_utf8_lossy(bytes);
    let link = Regex::new(concat!(
        r"/Subtype/Link/Rect\[([^\]]*)\][^>]*?",
        r"/Dest(?: (\d+) 0 R|\[([^\]]*)\])"
    ))
    .unwrap();
    link.captures_iter(&text)
        .map(|link| {
            let rect = numbers(&link[1]);
            let dest = match (link.get(2), link.get(3)) {
                (Some(object), _) => {
                    let pattern =
                        format!(r"\n{} 0 obj\n\[([^\]]*)\]", object.as_str());
                    let object = Regex::new(&pattern).unwrap();
                    numbers(&object.captures(&text).unwrap()[1])
                }
                (_, Some(array)) => numbers(array.as_str()),
                _ => unreachable!(),
            };
            // `/XYZ left top zoom`, in PDF space (y up).
            Annotation {
                top: height - rect[1].max(rect[3]),
                left: rect[0].min(rect[2]),
                to: (dest[0], height - dest[1]),
            }
        })
        .collect()
}

/// Acceptance 3 read from the PDF's bytes: each cited item's link
/// annotation goes to the first line of its entry, whose label is there.
#[test]
fn each_link_annotation_goes_to_its_entry() {
    let (bytes, document, page, _) = ieee();
    let height = document.pages()[0].frame.height().to_pt();
    let mut links = annotations(&bytes, height);
    links
        .sort_by(|a, b| (a.top, a.left).partial_cmp(&(b.top, b.left)).unwrap());
    let heading = find(&page.runs, "Bibliography").baseline;
    assert!(links.iter().all(|link| link.top < heading), "{links:#?}");
    // The run at the destination's x whose baseline is the first below it,
    // within one line of the entry.
    let found = links
        .iter()
        .map(|link| {
            let (x, y) = link.to;
            page.runs
                .iter()
                .filter(|run| (run.left - x).abs() < TOLERANCE)
                .filter(|run| run.baseline > y && run.baseline <= y + BIB_PITCH)
                .map(|run| run.text.trim().to_string())
                .next()
        })
        .collect::<Vec<_>>();
    let labels = (1..=11).map(|n| Some(format!("[{n}]"))).collect::<Vec<_>>();
    assert_eq!(found, labels, "{links:#?}");
}

/// Raw Typst that cites places its own bibliography (C54): it compiles
/// beside writer's, which it does not number.
#[test]
fn raw_typst_that_places_its_own_bibliography_compiles() {
    let config = references("ieee");
    let body = concat!(
        "UA1 [@ua; @ub].\n\n",
        "```{=typst}\nRaw #cite(<uc>) and @ud.\n\n",
        "#bibliography(\"refs.bib\", title: [Raw])\n```\n\n",
        "::: bibliography\n:::\n",
    );
    let (_, document, page, report) =
        build_with(&[("refs.bib", IEEE), ("writer.toml", &config)], body);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let runs = &page.runs;
    let raw = find(runs, "Raw").baseline;
    let ours = find(runs, "Bibliography").baseline;
    // Typst's entries for the raw citations, then writer's for its own.
    assert!(find(runs, "A. Uc").baseline > raw);
    assert!(find(runs, "A. Uc").baseline < ours);
    assert!(find(runs, "A. Ua").baseline > ours);
    // writer's two citations reach its entries; Typst's own bibliography
    // links the raw ones and back from its entries.
    let entries = entries(&document, &["ua", "ub"]);
    let ours = page
        .links
        .iter()
        .filter(|link| entries.contains_key(&link.location))
        .count();
    assert_eq!(ours, 2, "{:#?}", page.links);
}

/// The Typst of a paragraph of `inlines` with a bibliography of `ua`
/// only, as the emitter writes it.
fn emitted(inlines: Vec<Inline>) -> String {
    let mut document = Document {
        meta: DocMeta::default(),
        blocks: vec![Block::Paragraph { inlines, span: None }],
        features: Features::default(),
        source: SourceInfo {
            path: "/document.md".into(),
            kind: SourceKind::Markdown,
            base_dir: "/".into(),
        },
        assets: Vec::new(),
        includes: Vec::new(),
        resolved: Resolved::default(),
    };
    document.resolved.bibliography = Some(Bibliography {
        style: "ieee".into(),
        hanging_indent: false,
        entries: vec![BibEntry {
            key: "ua".into(),
            prefix: None,
            inlines: vec![Inline::text("BA1")],
        }],
    });
    let config = Config::default();
    let opts = EmitOptions {
        config: &config,
        design: &Default::default(),
        assets: AssetPaths::Source,
        template: None,
        bibliography: Vec::new(),
        style: "ieee".into(),
        footnote_prefix: String::new(),
        fragment: false,
    };
    let text = emit(&document, &AssetRegistry::new(), &opts).unwrap().text;
    text.split_once(")\n\n").unwrap().1.trim_end().to_string()
}

/// A cited item as the citation renderer writes it.
fn item(key: &str, inlines: Vec<Inline>) -> Inline {
    let attrs = Attrs {
        classes: vec![ITEM_CLASS.into()],
        pairs: [(ITEM_KEY.into(), key.into())].into(),
        ..Attrs::default()
    };
    Inline::Span { attrs, inlines }
}

fn link(inlines: Vec<Inline>) -> Inline {
    Inline::Link {
        inlines,
        url: "https://example.org".into(),
        title: None,
        attrs: Attrs::default(),
    }
}

/// D34 in the PDF as in HTML and Word: an item links only to an entry the
/// document writes, and neither inside a link nor around one. (`#h(0pt)`
/// follows a paragraph's lone link, the tagging workaround.)
#[test]
fn an_item_links_only_to_an_entry_and_never_inside_a_link() {
    let one = |key| item(key, vec![Inline::text("1")]);
    assert_eq!(
        emitted(vec![one("ua")]),
        "#link(label(\"ref-ua\"))[1]<writer-plain>"
    );
    assert_eq!(emitted(vec![one("zz")]), "1");
    assert_eq!(
        emitted(vec![link(vec![one("ua")])]),
        "#link(\"https://example.org\")[1]#h(0pt)"
    );
    let holding = item("ua", vec![link(vec![Inline::text("here")])]);
    assert_eq!(
        emitted(vec![holding]),
        "#link(\"https://example.org\")[here]#h(0pt)"
    );
}

/// A note's text lies at the page foot, outside the link its marker sits
/// in: its citations link to their entries (D34), as in HTML and Word.
#[test]
fn a_note_s_citation_links_though_its_marker_sits_in_a_link() {
    let note = Inline::Footnote {
        blocks: vec![Block::Paragraph {
            inlines: vec![
                Inline::text("A note citing "),
                item("ua", vec![Inline::text("1")]),
            ],
            span: None,
        }],
        label: None,
        number: Some(1),
    };
    let typst = emitted(vec![link(vec![Inline::text("site"), note])]);
    assert!(
        typst.contains(concat!(
            "#footnote[A note citing ",
            "#link(label(\"ref-ua\"))[1]<writer-plain>]"
        )),
        "{typst}"
    );
    // A link inside the note still keeps its citations unlinked.
    let note = Inline::Footnote {
        blocks: vec![Block::Paragraph {
            inlines: vec![link(vec![item("ua", vec![Inline::text("1")])])],
            span: None,
        }],
        label: None,
        number: Some(1),
    };
    let typst = emitted(vec![Inline::text("Text"), note]);
    assert!(!typst.contains("ref-ua"), "{typst}");
}

#[test]
fn lone_citations_in_a_paragraph_and_a_note_build_tagged() {
    let config = references("ieee");
    let body = "Text.[^1]\n\n@ua\n\n[^1]: @ub\n";
    let (bytes, _, page, report) =
        build_with(&[("refs.bib", IEEE), ("writer.toml", &config)], body);
    let untagged = report
        .diagnostics
        .iter()
        .filter(|finding| finding.code == "pdf-untagged")
        .count();
    assert_eq!(untagged, 0, "{:?}", report.diagnostics);
    assert!(tags(&bytes, "Link") >= 2);
    assert_eq!(page.links.len(), 4, "{:#?}", page.links);
    // The paragraph's citation is followed by `#h(0pt)` (C55); the note's,
    // cited first, needs none.
    let prepared = report.prepared.as_ref().unwrap();
    let opts = BuildOptions::new(prepared.document.source.path.clone());
    let (source, _) = pipeline::pdf::dump(prepared, &opts).unwrap();
    assert!(
        source.contains(concat!(
            "#writer-cite[@ua][#link(label(\"ref-ua\"))[\\[2\\]]",
            "<writer-plain>]#h(0pt)\n"
        )),
        "{source}"
    );
}

/// Ejects the packages beside an exported tree and compiles its `main`
/// with nothing else: no mounts, no assets and no virtual main.
fn compile_export(root: &Path, main: &str) -> PagedDocument {
    package::eject(&root.join("packages")).unwrap();
    let mut config = Config::default();
    config.pdf.system_fonts = false;
    config.pdf.allow_packages = false;
    config.typst.package_paths = vec![root.join("packages")];
    let mut world = WriterWorld::from_config(
        &config,
        root,
        MainFile::Path(root.join(main)),
        Datetime::from_ymd(2026, 11, 28).unwrap(),
    )
    .unwrap();
    let compiled = compile_document(&mut world);
    let (document, diagnostics) = compiled.into_result().unwrap();
    assert!(!diagnostics.has_errors(), "{diagnostics:?}");
    document
}

#[test]
fn the_export_compiles_and_reads_back() {
    let config = references("ieee");
    let dir = project(&[("refs.bib", IEEE), ("writer.toml", &config)], CITES);
    let opts = BuildOptions::new(dir.path().join("document.md"));
    let mut worlds = WorldSlot::new();
    let report = pipeline::build_targets(&opts, &[Target::Typst], &mut worlds);
    assert!(!report.diagnostics.has_errors(), "{:?}", report.diagnostics);
    let out = dir.path().join("out");
    let main = fs::read_to_string(out.join("document.typ")).unwrap();
    // No Typst bibliography: writer's entries, the sources and style they
    // were rendered from and a copy of the source (C46, C54).
    assert!(!main.contains("#bibliography("), "{main}");
    assert!(
        main.contains(concat!(
            "#writer-bibliography(sources: (\"document_assets/refs.bib\",), ",
            "style: \"ieee\", title: [Bibliography])["
        )),
        "{main}"
    );
    assert!(out.join("document_assets/refs.bib").is_file());
    let document = compile_export(&out, "document.typ");
    let page = page(&document);
    assert_eq!(page.links.len(), 11);
    assert_at(find(&page.runs, "A. Uj").left, EDGE + HANGING, "[10]'s text");

    // The frontend reads the citations' sources and the bibliography's
    // sources and style back; the rendered text and the entries are not
    // read (C46).
    fs::write(out.join("writer.toml"), CONFIG).unwrap();
    let opts = BuildOptions::new(out.join("document.typ"));
    let prepared = pipeline::prepare(&opts).unwrap();
    assert!(!prepared.diagnostics.has_errors(), "{:?}", prepared.diagnostics);
    let cited = prepared
        .document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph { inlines, .. } => Some(inlines),
            _ => None,
        })
        .flatten()
        .filter_map(|inline| match inline {
            Inline::Cite { items, .. } => {
                Some(items.iter().map(|i| i.key.as_str()).collect::<Vec<_>>())
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        cited,
        [
            vec!["ua", "ub"],
            vec!["uc"],
            vec!["ud"],
            vec!["ue", "uf", "ug", "uh", "ui", "uj", "uk"],
        ]
    );
    let bibliographies = prepared
        .document
        .blocks
        .iter()
        .filter(|block| matches!(block, Block::Bibliography { .. }))
        .count();
    assert_eq!(bibliographies, 1);
    assert_eq!(prepared.config.references.style, "ieee");
    assert_eq!(
        prepared.config.references.bibliography,
        [out.join("document_assets/refs.bib")]
    );
    let resolved = prepared.document.resolved.bibliography.as_ref().unwrap();
    assert_eq!(resolved.entries.len(), 11);
}

/// `writer check` on `body` for the PDF.
fn check(body: &str) -> Vec<String> {
    let config = references("ieee");
    let dir = project(&[("refs.bib", IEEE), ("writer.toml", &config)], body);
    let mut opts = BuildOptions::new(dir.path().join("document.md"));
    opts.cli.targets = Some(vec![Target::Pdf]);
    let diagnostics = run(&opts, &CheckOptions::default())
        .unwrap_or_else(|failure| panic!("{}", failure.error));
    diagnostics
        .iter()
        .filter(|finding| finding.code == "W-TYP-RAW-CITE")
        .map(|finding| finding.message.clone())
        .collect()
}

#[test]
fn raw_typst_that_cites_without_its_own_bibliography_is_reported() {
    let cites = "Text @ua.\n\n```{=typst}\n#cite(<ub>) and @uc\n```\n";
    assert_eq!(
        check(cites),
        [concat!(
            "pdf: raw Typst that cites needs its own #bibliography: ",
            "writer's bibliography is not Typst's"
        )]
    );
    let inline = "Text `@ub`{=typst}.\n";
    assert_eq!(check(inline).len(), 1);
    // A reference to a document label is not a citation, and raw Typst
    // that places its own bibliography is complete.
    let labelled = "# Top {#sec-top}\n\n```{=typst}\nSee @sec-top.\n```\n";
    assert!(check(labelled).is_empty());
    let placed = concat!(
        "Text @ua.\n\n```{=typst}\n#cite(<ub>)\n```\n\n",
        "```{=typst}\n#bibliography(\"refs.bib\")\n```\n",
    );
    assert!(check(placed).is_empty());
}
