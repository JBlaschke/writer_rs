//! Typography in the PDF (T118): superscripts and subscripts at the
//! design's size and shifts (D54), the highlight's fill (D55), the overline
//! at the ascender (D56), hyphenation as a key of its own (D60), text that
//! runs right to left (D61, D62), emphasis inside italic text (C92), a
//! heading that ends a block kept together (C91) and the title block's
//! contact lines (D57, C89). Positions are read from Typst's frames on A4
//! with layer 0's 25 mm margins and 11 pt text.

use std::fs;
use std::path::Path;

use typst::layout::{Frame, FrameItem, Point, Transform};
use typst::text::FontStyle;
use typst::visualize::{Geometry, Paint};
use typst_layout::PagedDocument;
use writer::config::Target;
use writer::pipeline::{self, BuildOptions, WorldSlot};
use writer::typst::compile::compile_document;

const CONFIG: &str = "[pdf]\nsystem_fonts = false\n";
const SCRIPTS: &str = "[markdown]\nsuperscript = true\nsubscript = true\n";
const TOLERANCE: f64 = 0.02;
/// The text's edges on A4 with 25 mm margins.
const LEFT: f64 = 70.866;
const RIGHT: f64 = 524.409;
/// Layer 0's body line pitch, which no script may grow.
const PITCH: f64 = 30.25;
/// The filler paragraphs that leave room for the kept block alone.
const FILLER: usize = 20;

/// A text run: its text, page, edges, baseline, size and whether it is set
/// in an italic face.
#[derive(Debug)]
struct Run {
    text: String,
    page: usize,
    left: f64,
    right: f64,
    baseline: f64,
    size: f64,
    italic: bool,
    ascender: f64,
}

/// A shape: its bounding box's top left corner and width, its fill and
/// whether it is a line.
#[derive(Debug)]
struct Shape {
    y: f64,
    left: f64,
    width: f64,
    fill: Option<String>,
    line: bool,
}

#[derive(Default)]
struct Layout {
    runs: Vec<Run>,
    shapes: Vec<Shape>,
}

/// The PDF's layout of `body`, written to `name` (`document.md` or
/// `document.typ`) beside a `writer.toml` of `CONFIG` and `extra`.
fn layout(name: &str, body: &str, extra: &str) -> Layout {
    let directory = tempfile::tempdir().unwrap();
    layout_in(directory.path(), name, body, extra)
}

/// `layout` in `directory`, which holds the project's other files.
fn layout_in(directory: &Path, name: &str, body: &str, extra: &str) -> Layout {
    fs::write(directory.join("writer.toml"), format!("{CONFIG}{extra}"))
        .unwrap();
    let input = directory.join(name);
    fs::write(&input, body).unwrap();
    let opts = BuildOptions::new(&input);
    let prepared = pipeline::prepare(&opts).unwrap();
    let mut worlds = WorldSlot::new();
    let world = worlds.get(Some(&prepared), &opts).unwrap();
    pipeline::pdf::load_typst_main(&prepared, &opts, world).unwrap();
    read(&compile_document(world).into_result().unwrap().0)
}

/// The PDF that writer builds of `body`, written to `name`.
fn pdf(name: &str, body: &str) -> Vec<u8> {
    let directory = tempfile::tempdir().unwrap();
    fs::write(directory.path().join("writer.toml"), CONFIG).unwrap();
    let input = directory.path().join(name);
    fs::write(&input, body).unwrap();
    let opts = BuildOptions::new(&input);
    let mut worlds = WorldSlot::new();
    let report = pipeline::build_targets(&opts, &[Target::Pdf], &mut worlds);
    assert!(!report.diagnostics.has_errors(), "{:?}", report.diagnostics);
    let target = report.targets.iter().find(|t| t.target == Target::Pdf);
    fs::read(&target.unwrap().written.as_ref().unwrap()[0]).unwrap()
}

fn read(document: &PagedDocument) -> Layout {
    let mut layout = Layout::default();
    for (index, page) in document.pages().iter().enumerate() {
        walk(&page.frame, Transform::identity(), index + 1, &mut layout);
    }
    layout
}

fn hex(paint: &Paint) -> Option<String> {
    match paint {
        Paint::Solid(color) => Some(color.to_hex().to_string()),
        _ => None,
    }
}

fn walk(frame: &Frame, transform: Transform, page: usize, out: &mut Layout) {
    for (position, item) in frame.items() {
        let transform =
            transform.pre_concat(Transform::translate(position.x, position.y));
        let origin = Point::zero().transform(transform);
        match item {
            FrameItem::Group(group) => walk(
                &group.frame,
                transform.pre_concat(group.transform),
                page,
                out,
            ),
            FrameItem::Text(run) => out.runs.push(Run {
                text: run.text.to_string(),
                page,
                left: origin.x.to_pt(),
                right: origin.x.to_pt() + run.width().to_pt(),
                baseline: origin.y.to_pt(),
                size: run.size.to_pt(),
                italic: run.font.info().variant.style == FontStyle::Italic,
                ascender: run.font.metrics().ascender.at(run.size).to_pt(),
            }),
            FrameItem::Shape(shape, _) => {
                let bounds = shape.bbox(false);
                out.shapes.push(Shape {
                    y: (origin.y + bounds.min.y).to_pt(),
                    left: (origin.x + bounds.min.x).to_pt(),
                    width: (bounds.max.x - bounds.min.x).to_pt(),
                    fill: shape.fill.as_ref().and_then(hex),
                    line: matches!(shape.geometry, Geometry::Line(_)),
                });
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

/// The runs of exactly `text` within 6 pt of `line`'s baseline, after its
/// start, in their order.
fn on_line<'a>(runs: &'a [Run], line: &str, text: &str) -> Vec<&'a Run> {
    let head = find(runs, line);
    runs.iter()
        .filter(|run| {
            run.text == text
                && run.page == head.page
                && (run.baseline - head.baseline).abs() < 6.0
                && run.left > head.left
        })
        .collect()
}

/// The left and right edges of every run on `line`'s baseline.
fn extent(runs: &[Run], line: &str) -> (f64, f64) {
    let head = find(runs, line);
    let row = runs.iter().filter(|run| {
        run.page == head.page && (run.baseline - head.baseline).abs() < 0.01
    });
    row.fold((f64::MAX, f64::MIN), |(left, right), run| {
        (left.min(run.left), right.max(run.right))
    })
}

fn assert_at(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{what}: {actual:.3} pt, expected {expected:.3} pt"
    );
}

/// A superscript and a subscript after `line`'s text: their size and how
/// far each sits above and below the line's baseline.
fn assert_scripts(runs: &[Run], line: &str, size: f64, up: f64, down: f64) {
    let baseline = find(runs, line).baseline;
    let scripts = on_line(runs, line, "2");
    assert_eq!(scripts.len(), 2, "{line}'s scripts: {scripts:#?}");
    for script in &scripts {
        assert_at(script.size, size, &format!("{line}'s script size"));
    }
    assert_at(baseline - scripts[0].baseline, up, &format!("{line}'s raise"));
    assert_at(scripts[1].baseline - baseline, down, &format!("{line}'s drop"));
}

/// Scripts take 0.65 of the text around them, raised 0.25em and lowered
/// 0.15em of it, each rounded to 0.5 pt (D54): in a paragraph, both
/// headings, a quote, a table's head and body and a note, as printed HTML
/// and Word set them. No line grows.
#[test]
fn scripts_take_the_design_s_size_and_shifts_everywhere() {
    let body = concat!(
        "# HA1 2 x^2^ H~2~O\n\n",
        "BA1 2 x^2^ H~2~O EFH[^1]\n\n",
        "BA2 EFH\n\n",
        "> QA1 2 x^2^ H~2~O\n\n",
        "| CA1 2 x^2^ H~2~O |\n|---|\n| CB1 2 x^2^ H~2~O |\n\n",
        "## HB1 2 x^2^ H~2~O\n\n",
        "[^1]: NA1 2 x^2^ H~2~O\n",
    );
    let runs = layout("document.md", body, SCRIPTS).runs;
    assert_scripts(&runs, "HA1", 13.5, 5.0, 3.0);
    assert_scripts(&runs, "HB1", 10.5, 4.0, 2.5);
    for line in ["BA1", "QA1", "CA1", "CB1"] {
        assert_scripts(&runs, line, 7.0, 3.0, 1.5);
    }
    assert_scripts(&runs, "NA1", 6.5, 2.5, 1.5);
    let pitch = find(&runs, "BA2").baseline - find(&runs, "BA1").baseline;
    assert_at(pitch, PITCH, "the pitch under a line with scripts");
}

/// A script whose source sets its size or baseline, or turns `typographic`
/// off, is Typst's own; an unset one in the same text takes the design's.
#[test]
fn a_script_that_sets_its_own_look_keeps_it() {
    let body = concat!(
        "#import \"@writer/doc:0.7.0\": *\n",
        "#show: writer-doc\n",
        "TA1 #super[2] #super(typographic: false, size: 9pt)[3] ",
        "#sub(typographic: false, baseline: 1pt)[4] #super(size: 9pt)[5]\n",
    );
    let runs = layout("document.typ", body, "").runs;
    let baseline = find(&runs, "TA1").baseline;
    let script = |text| on_line(&runs, "TA1", text)[0];
    assert_at(script("2").size, 7.0, "the design's size");
    assert_at(baseline - script("2").baseline, 3.0, "the design's raise");
    assert_at(script("3").size, 9.0, "an explicit size");
    assert_at(script("4").baseline - baseline, 1.0, "an explicit baseline");
    // Typst's own superscript glyph, at the text's size on its baseline.
    assert_at(script("5").size, 11.0, "a typographic superscript");
    assert_at(script("5").baseline, baseline, "its baseline");
}

/// A highlight fills in `colors.highlight` (D55), and an overline lies at
/// the font's ascender, where CSS draws one, unless it has its own offset
/// (D56).
#[test]
fn highlights_take_the_palette_and_overlines_the_ascender() {
    let body = concat!(
        "#import \"@writer/doc:0.7.0\": *\n",
        "#show: writer-doc\n",
        "TA1 #highlight[marked]\n\n",
        "TB1 #overline[over]\n\n",
        "TC1 #overline(offset: -10pt)[own]\n",
    );
    let Layout { runs, shapes } = layout("document.typ", body, "");
    let marked = find(&runs, "marked");
    let fill = shapes.iter().find(|shape| {
        !shape.line && (shape.left - marked.left).abs() < TOLERANCE
    });
    let fill = fill.unwrap_or_else(|| panic!("no highlight: {shapes:#?}"));
    assert_eq!(fill.fill.as_deref(), Some("#fff0b3"));
    for (text, offset) in [("over", None), ("own", Some(10.0))] {
        let run = find(&runs, text);
        let line = shapes.iter().find(|shape| {
            shape.line
                && (shape.left - run.left).abs() < TOLERANCE
                && run.baseline - shape.y < 20.0
        });
        let line = line.unwrap_or_else(|| panic!("no line: {shapes:#?}"));
        let height = offset.unwrap_or(run.ascender);
        assert_at(run.baseline - line.y, height, &format!("{text}'s line"));
        assert!(line.width > 0.0);
    }
}

/// Emphasis is italic inside italic text too, as in HTML and Word, where
/// Typst's own turns it upright (C92); it keeps its tag.
#[test]
fn emphasis_inside_italic_text_stays_italic() {
    let body = concat!(
        "#import \"@writer/doc:0.7.0\": *\n",
        "#show: writer-doc\n",
        "TA1 _outer #emph[inner] outer_ plain #emph[alone]\n\n",
        "#text(style: \"italic\")[TB1 #emph[inside]]\n",
    );
    let runs = layout("document.typ", body, "").runs;
    for text in ["outer", "inner", "alone", "inside"] {
        assert!(find(&runs, text).italic, "{text} is italic");
    }
    assert!(!find(&runs, "plain").italic, "plain stays upright");
    let bytes = pdf("document.typ", body);
    let tags = String::from_utf8_lossy(&bytes).matches("/S/Em/").count();
    // As many as Typst's own rule writes: the outer emphasis around the
    // nested one in two parts.
    assert_eq!(tags, 5, "each emphasis keeps its tag");
}

/// Emphasis nested in emphasis in a Markdown source stays italic too, as
/// in HTML and Word (C92): writer writes the inner one as a call, since
/// Typst closes a bare `_` at the next one.
#[test]
fn markdown_emphasis_nested_in_emphasis_stays_italic() {
    let body = concat!(
        "MA1 *EB1 _EC1_ ED1* EE1\n\n",
        "MB1 _FB1 *FC1* FD1_ FE1\n\n",
        "MC1 *GB1 **GC1 _GD1_ GE1** GF1* GG1\n",
    );
    let runs = layout("document.md", body, "").runs;
    for text in ["EB1", "EC1", "ED1", "FB1", "FC1", "FD1", "GB1", "GD1"] {
        assert!(find(&runs, text).italic, "{text} is italic: {runs:#?}");
    }
    for text in ["EE1", "FE1", "GG1"] {
        assert!(!find(&runs, text).italic, "{text} stays upright");
    }
}

/// Hyphenation is its own key (D60): off at layer 0 whether or not the
/// text is justified, on when the key says so, and never in code.
#[test]
fn hyphenation_follows_its_own_key_and_never_reaches_code() {
    let words = concat!(
        "Die Donaudampfschifffahrtsgesellschaftskapitänsmütze liegt neben ",
        "der Rechtsschutzversicherungsgesellschaftsvertragsurkunde, während ",
        "das Bundesverfassungsgericht über die ",
        "Kraftfahrzeughaftpflichtversicherungsbedingungen und die ",
        "Arbeitsunfähigkeitsbescheinigungsvorschriften entscheidet.",
    );
    let body = format!(
        "---\nlang: de\n---\n\n{words}\n\n{words}\n\n```\n{}\n```\n",
        words.replace(' ', "")
    );
    let hyphens = |extra: &str, code: bool| {
        let runs = layout("document.md", &body, extra).runs;
        let start = find(&runs, "DieDonau").baseline;
        runs.iter()
            .filter(|run| (run.baseline >= start) == code)
            .filter(|run| run.text.contains('\u{ad}'))
            .count()
    };
    let key = "[design.text]\nhyphenate = true\n";
    assert_eq!(hyphens("", false), 0, "off by default");
    assert_eq!(hyphens("[design.text]\njustify = true\n", false), 0);
    assert!(hyphens(key, false) > 0, "on with the key");
    assert_eq!(hyphens(key, true), 0, "code never hyphenates");
}

/// Links, references and contents entries stay whole (D65) in German text
/// that is hyphenated and justified: the same words hyphenate as plain
/// text, and not as a link's text, a reference's supplement or a contents
/// entry, alone on the first page.
#[test]
fn links_references_and_contents_entries_never_hyphenate() {
    let words = concat!(
        "Donaudampfschifffahrtsgesellschaftskapitänsmütze ",
        "Rechtsschutzversicherungsgesellschaftsvertragsurkunde ",
        "Bundesverfassungsgericht ",
        "Kraftfahrzeughaftpflichtversicherungsbedingungen ",
        "Arbeitsunfähigkeitsbescheinigungsvorschriften",
    );
    let body = format!(
        "---\nlang: de\n---\n\n:::toc\n:::\n\n:::pagebreak\n:::\n\n# Kurz\n\nPLAIN {words} {words}\n\nLINK [{words} {words}](https://example.com)\n\n| CELL |\n|---|\n| 1 |\n\nTable: CAPTION {{#tbl-a}}\n\nREF @tbl-a[{words} {words}]\n\nAFTER\n\n## {words}\n"
    );
    let extra = "[design.text]\njustify = true\nhyphenate = true\n";
    let runs = layout("document.md", &body, extra).runs;
    let at = |run: &Run| (run.page, run.baseline);
    let hyphens = |from: &str, to: &str| {
        let (start, end) = (at(find(&runs, from)), at(find(&runs, to)));
        runs.iter()
            .filter(|run| (start..end).contains(&at(run)))
            .filter(|run| run.text.contains('\u{ad}'))
            .count()
    };
    assert!(hyphens("PLAIN", "LINK") > 0, "plain text hyphenates");
    assert_eq!(hyphens("LINK", "CELL"), 0, "a link");
    assert_eq!(hyphens("REF", "AFTER"), 0, "a reference");
    // The contents fill the first page; its entry for the second heading
    // wraps.
    let contents: Vec<_> = runs.iter().filter(|run| run.page == 1).collect();
    assert!(contents.iter().any(|run| run.text.contains("Donau")));
    assert!(!contents.iter().any(|run| run.text.contains('\u{ad}')));
}

/// The left and right edges of each line from `first`'s baseline down to
/// the line before `next`'s.
fn lines(runs: &[Run], first: &str, next: &str) -> Vec<(f64, f64)> {
    let top = find(runs, first).baseline - 0.01;
    let bottom = find(runs, next).baseline - 0.01;
    let mut baselines: Vec<f64> = runs
        .iter()
        .map(|run| run.baseline)
        .filter(|baseline| (top..bottom).contains(baseline))
        .collect();
    baselines.sort_by(f64::total_cmp);
    baselines.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    baselines
        .into_iter()
        .map(|baseline| {
            let row = runs
                .iter()
                .filter(|run| (run.baseline - baseline).abs() < 0.01);
            row.fold((f64::MAX, f64::MIN), |(left, right), run| {
                (left.min(run.left), right.max(run.right))
            })
        })
        .collect()
}

/// Headings are never justified (D64): Typst lays a heading out as wide
/// as its widest line, so a wrapped one would spread. A heading in a
/// centred div stays centred, and a heading style that names `justify`
/// itself keeps it (C110).
#[test]
fn headings_are_never_justified() {
    let heading = concat!(
        "A heading that runs on over three lines of the page because it ",
        "says a great deal more than any heading ought to say in a short ",
        "document about very little at all",
    );
    let body = format!(
        "# {heading}\n\nFIRST\n\n:::center\n## {heading}\n\nSECOND\n:::\n"
    );
    let justify = "[design.text]\njustify = true\n";
    let runs = layout("document.md", &body, justify).runs;
    let wrapped = lines(&runs, "A heading", "FIRST");
    assert!(wrapped.len() >= 3, "{wrapped:?}");
    for (left, _) in &wrapped {
        assert_at(*left, LEFT, "a heading line's start");
    }
    let (first, second) = (wrapped[0].1, wrapped[1].1);
    assert!((first - second).abs() > 1.0, "ragged: {wrapped:?}");
    let lines_in_div = lines(&runs, "FIRST", "SECOND");
    assert!(lines_in_div.len() >= 4, "{lines_in_div:?}");
    for (left, right) in &lines_in_div[1..] {
        assert_at(*left - LEFT, RIGHT - *right, "a centred heading line");
    }
    let style = "[design.styles.\"Heading 1\"]\nalign = \"justify\"\n";
    let runs = layout("document.md", &body, &format!("{justify}{style}")).runs;
    let wrapped = lines(&runs, "A heading", "FIRST");
    assert_at(wrapped[0].1, wrapped[1].1, "a justified heading's lines");
}

/// Text that runs right to left (D61) starts at the right margin, and a
/// style's sides mirror with it (D62): the list markers end next to the
/// text, a quote's bar and a definition's indent are on the right and a
/// bibliography's label starts its line. Code stays left to right at its
/// own inset, and the page furniture keeps its physical sides (D38).
#[test]
fn right_to_left_text_starts_at_the_right_margin() {
    let body = concat!(
        "---\nlang: ar\n---\n\n",
        "# HA1 مقدمة\n\n",
        "BA1 هذه فقرة عربية [@alpha].\n\n",
        "- LA1 البند\n\n",
        "1. EA1 الخطوة\n\n",
        "> QA1 اقتباس\n\n",
        "DA1 مصطلح\n:   DB1 تعريف\n\n",
        "```\nKA1 code\n```\n",
    );
    let extra = concat!(
        "[markdown]\nreferences = true\n",
        "[references]\nbibliography = ['refs.bib']\nstyle = 'ieee'\n",
        "[design.page.footer]\nlines = ['FL1 x']\nright_lines = ['FR1 y']\n",
    );
    let directory = tempfile::tempdir().unwrap();
    let bib = "@book{alpha, author = {Lovelace, Ada}, title = {Engines}, \
               year = {1843}, publisher = {Institute}}\n";
    fs::write(directory.path().join("refs.bib"), bib).unwrap();
    let Layout { runs, shapes } =
        layout_in(directory.path(), "document.md", body, extra);
    for line in ["HA1", "BA1", "LA1", "EA1", "DA1"] {
        let (_, right) = extent(&runs, line);
        let what = format!("{line}'s right edge");
        if line == "LA1" || line == "EA1" {
            // The marker ends next to the text, as the bullet's and the
            // number's box ends do in LTR text.
            let gap = if line == "LA1" { 18.14 } else { 14.47 };
            assert!((RIGHT - right - gap).abs() < 0.01, "{what}: {right}");
        } else {
            assert_at(right, RIGHT, &what);
        }
    }
    let (_, quote) = extent(&runs, "QA1");
    assert_at(RIGHT - quote, 15.25, "the quote's text from the right");
    let bar = shapes.iter().find(|shape| {
        shape.width < 5.0 && shape.left > quote && shape.left <= RIGHT
    });
    assert!(bar.is_some(), "the quote's bar on the right: {shapes:#?}");
    let (_, description) = extent(&runs, "DB1");
    assert_at(RIGHT - description, 16.5, "the definition's indent");
    // The bibliography's label starts its entry's line, at the right; its
    // brackets and number are runs of their own there.
    let entry = find(&runs, "Engines").baseline;
    let label = runs
        .iter()
        .filter(|run| (run.baseline - entry).abs() < 0.01)
        .max_by(|a, b| a.right.total_cmp(&b.right))
        .unwrap();
    assert!(label.text.starts_with('['), "{label:?}");
    assert_at(label.right, RIGHT, "the bibliography's label");
    let code = find(&runs, "KA1");
    assert_at(code.left - LEFT, 9.5, "the code's inset from the left");
    assert_at(find(&runs, "FL1").left, LEFT, "the footer's lines");
    assert_at(find(&runs, "FR1").right, RIGHT, "the footer's right lines");
}

/// A Markdown column's alignment is a physical side in right-to-left text
/// too (D62), as HTML's `text-align` and Word's swapped `w:jc` are: a
/// `:---` column's text at its left, a `---:` column's at its right, and a
/// column without one at its start, the right. The first column is the
/// rightmost.
#[test]
fn right_to_left_table_columns_keep_their_physical_sides() {
    let body = "---\nlang: ar\n---\n\n\
                | CA | CB | CC |\n|:---|---:|---|\n\
                | TA1 | TB1 | TC1 |\n\
                | TA2WWWWWWWW | TB2WWWWWWWW | TC2WWWWWWWW |\n";
    let runs = layout("document.md", body, "").runs;
    let cells = |column: &str| {
        let short = find(&runs, &format!("T{column}1"));
        let long = find(&runs, &format!("T{column}2"));
        (short, long)
    };
    let (a1, a2) = cells("A");
    assert_at(a1.left, a2.left, "a left column's text");
    assert!(a1.right < a2.right - 10.0, "{a1:?} {a2:?}");
    for column in ["B", "C"] {
        let (short, long) = cells(column);
        assert_at(short.right, long.right, &format!("column {column}'s end"));
        assert!(short.left > long.left + 10.0, "{short:?} {long:?}");
    }
    let (_, b2) = cells("B");
    let (_, c2) = cells("C");
    assert!(a2.left > b2.right && b2.left > c2.right, "{runs:#?}");
}

/// A block kept together that ends with a heading keeps with the next
/// block, as the heading does on its own (C91): when the next paragraph
/// does not fit under it, the block moves to the next page with it. With
/// the heading's `keep_with_next` off it stays where it fits.
#[test]
fn a_kept_block_ending_with_a_heading_keeps_with_the_next() {
    let filler: String =
        (1..=FILLER).map(|line| format!("F{line:02} EFH\n\n")).collect();
    let body = format!(
        "{filler}::: together\nKA1 EFH\n\n## KH1 EFH\n:::\n\n\
         KB1 EFH\n\nKB2 EFH\n"
    );
    let together = "[design.styles.together]\nkeep_together = true\n";
    let page = |extra: &str| {
        let runs = layout("document.md", &body, extra).runs;
        (find(&runs, "KA1").page, find(&runs, "KB1").page)
    };
    let loose = "[design.styles.\"Heading 2\"]\nkeep_with_next = false\n";
    assert_eq!(page(&format!("{together}{loose}")), (1, 2), "it fits");
    assert_eq!(page(together), (2, 2), "it goes with the next paragraph");
}

/// C140: a heading keeps with the next because its style does, so a
/// heading style with `keep_with_next = false` may end a page, as it may
/// in HTML and Word.
#[test]
fn a_heading_style_that_does_not_keep_lets_its_heading_end_a_page() {
    let filler: String =
        (1..=FILLER).map(|line| format!("F{line:02} EFH\n\n")).collect();
    let body = format!("{filler}KA1 EFH\n\n## KH1 EFH\n\nKB1 EFH\n\nKB2 EFH\n");
    let page = |extra: &str| {
        let runs = layout("document.md", &body, extra).runs;
        (find(&runs, "KH1").page, find(&runs, "KB1").page)
    };
    let loose = "[design.styles.\"Heading 2\"]\nkeep_with_next = false\n";
    assert_eq!(page(loose), (1, 2), "it ends the page");
    assert_eq!(page(""), (2, 2), "it goes with the next paragraph");
}

/// C140, C156: a term keeps with its description because `Definition
/// Term` does, so a term style with `keep_with_next = false` may end a
/// page, as a heading's may.
#[test]
fn a_term_style_that_does_not_keep_lets_its_term_end_a_page() {
    // A term is shorter than a heading: one line more brings it to the
    // page's last line.
    let filler: String =
        (0..=FILLER).map(|line| format!("F{line:02} EFH\n\n")).collect();
    let body =
        format!("{filler}KA1 EFH\n\nKT1 EFH\n:   KB1 EFH\n\n    KB2 EFH\n");
    let page = |extra: &str| {
        let runs = layout("document.md", &body, extra).runs;
        (find(&runs, "KT1").page, find(&runs, "KB1").page)
    };
    let loose = "[design.styles.\"Definition Term\"]\nkeep_with_next = false\n";
    assert_eq!(page(loose), (1, 2), "it ends the page");
    assert_eq!(page(""), (2, 2), "it goes with its description");
}

/// Each author's affiliation, email and id stand on lines of their own
/// (D57), and a contact key without text draws no line (C89).
#[test]
fn the_title_block_shows_the_id_and_skips_keys_without_text() {
    let body = concat!(
        "#import \"@writer/doc:0.7.0\": *\n",
        "#show: writer-doc.with(title: [Title], authors: ((\n",
        "    name: \"Ada\", affiliation: auto, email: \"ada@example.org\",\n",
        "    id: \"0000-0001-5109-3700\",\n",
        "),))\n",
        "Body.\n",
    );
    let runs = layout("document.typ", body, "").runs;
    let name = find(&runs, "Ada").baseline;
    let email = find(&runs, "ada@").baseline;
    let id = find(&runs, "0000-0001").baseline;
    assert!(name < email && email < id, "{runs:#?}");
    assert_at(find(&runs, "0000-0001").size, 10.0, "the id's size");
    assert!(!runs.iter().any(|run| run.text.contains("auto")));
}

/// `authors: none` or `auto` is no author, as in HTML, rather than an
/// error in the PDF alone; `author` then stands alone.
#[test]
fn no_authors_leave_the_author_alone() {
    for authors in ["none", "auto"] {
        let body = format!(
            "#import \"@writer/doc:0.7.0\": *\n\
             #show: writer-doc.with(title: [TT1], author: \"AU1\", \
             authors: {authors})\nBody.\n"
        );
        let runs = layout("document.typ", &body, "").runs;
        assert!(find(&runs, "TT1").baseline < find(&runs, "AU1").baseline);
        let alone = body.replace("author: \"AU1\", ", "");
        let runs = layout("document.typ", &alone, "").runs;
        find(&runs, "TT1");
        assert!(!runs.iter().any(|run| run.text.contains("AU1")), "{authors}");
    }
}
