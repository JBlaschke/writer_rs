//! The PDF's list geometry, bullets and tags (T112; R13 §3.4 M11, D24, D25
//! and C7). The glyph positions are read from the pages that the PDF is
//! written from, Typst's frames, at layer 0's 11 pt: the text I (30.25 pt)
//! per level from its parent's, the marker's right edge G (8.25 pt) before
//! it, a definition's text at 1.5em and a quote's after its border and gap.
//! HTML's are measured through DevTools (docs/dev/xfmt-harness.md) and
//! Word's are its XML (tests/docx_lists.rs).

use std::fs;

use typst::layout::{Frame, FrameItem, Point, Transform};
use typst_layout::PagedDocument;
use writer::config::{Config, Target};
use writer::ir::{Block, ListKind, Parsed, SourceInfo, SourceKind};
use writer::pipeline::{self, BuildOptions, WorldSlot};
use writer::typst::compile::compile_document;
use writer::typst::emit::{AssetPaths, EmitOptions, emit};

const CONFIG: &str = concat!(
    "[build]\nout_dir = 'out'\n",
    "[pdf]\nsystem_fonts = false\ntimestamp = '2026-11-26T12:00:00Z'\n",
);
const TOLERANCE: f64 = 0.02;
/// Layer 0's I and G at 11 pt.
const INDENT: f64 = 30.25;
const GAP: f64 = 8.25;

/// A text run on a page: its text, left edge, right edge (the advances'
/// end), baseline and font family, in pt from the page's top left.
#[derive(Debug)]
struct Run {
    text: String,
    left: f64,
    right: f64,
    baseline: f64,
    family: String,
}

/// The PDF of `body` written to disk, and the pages it was written from.
fn build(body: &str) -> (Vec<u8>, PagedDocument) {
    build_with("", body)
}

/// [`build`] with `design`'s keys added to the configuration.
fn build_with(design: &str, body: &str) -> (Vec<u8>, PagedDocument) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("document.md"), body).unwrap();
    fs::write(dir.path().join("writer.toml"), format!("{CONFIG}{design}"))
        .unwrap();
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
    (bytes, document)
}

fn runs(frame: &Frame, transform: Transform, result: &mut Vec<Run>) {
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
                let origin = Point::zero().transform(transform);
                result.push(Run {
                    text: run.text.to_string(),
                    left: origin.x.to_pt(),
                    right: origin.x.to_pt() + run.width().to_pt(),
                    baseline: origin.y.to_pt(),
                    family: run.font.font().info().family.clone(),
                });
            }
            _ => {}
        }
    }
}

fn page_runs(document: &PagedDocument) -> Vec<Run> {
    let mut found = Vec::new();
    runs(&document.pages()[0].frame, Transform::identity(), &mut found);
    found
}

fn find<'a>(runs: &'a [Run], text: &str) -> &'a Run {
    runs.iter()
        .find(|run| run.text == text)
        .unwrap_or_else(|| panic!("no run {text:?}: {runs:#?}"))
}

/// The marker before the text run `text`: the run on its baseline that
/// ends left of it, nearest to it.
fn marker<'a>(runs: &'a [Run], text: &str) -> &'a Run {
    let item = find(runs, text);
    runs.iter()
        .filter(|run| (run.baseline - item.baseline).abs() < TOLERANCE)
        .filter(|run| run.right <= item.left + TOLERANCE)
        .max_by(|a, b| a.right.total_cmp(&b.right))
        .unwrap_or_else(|| panic!("no marker before {text:?}"))
}

/// The distance from the baseline of the run `from` to that of `to`.
fn gap(runs: &[Run], from: &str, to: &str) -> f64 {
    find(runs, to).baseline - find(runs, from).baseline
}

fn assert_at(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{what}: {actual:.3} pt, expected {expected:.3} pt"
    );
}

#[test]
fn text_and_markers_sit_at_i_and_g_per_level() {
    let (_, document) = build(concat!(
        "FLUSH\n\n",
        "- BULLETA\n  - BULLETB\n    - BULLETC\n      - BULLETD\n\n",
        "1. NUMBERA\n   1. NUMBERB\n\n",
        "- [ ] TASKA\n- [x] TASKB\n\n",
        "TERM\n:   DESCRIPTION\n\n",
        "> QUOTEA\n>\n> > QUOTEB\n",
    ));
    let runs = page_runs(&document);
    let margin = find(&runs, "FLUSH").left;
    for (level, text, bullet) in [
        (1, "BULLETA", "•"),
        (2, "BULLETB", "◦"),
        (3, "BULLETC", "‣"),
        (4, "BULLETD", "•"),
        (1, "NUMBERA", "1."),
        (2, "NUMBERB", "1."),
    ] {
        let left = margin + INDENT * f64::from(level);
        assert_at(find(&runs, text).left, left, text);
        let marker = marker(&runs, text);
        assert_eq!(marker.text, bullet, "{text}");
        assert_at(marker.right, left - GAP, &format!("{text}'s marker"));
        // D24 and C2: the body font's own bullets and digits.
        assert_eq!(marker.family, "Libertinus Serif", "{text}");
    }
    // D25: the box in the marker's place, with no bullet beside it.
    for (text, box_glyph) in [("TASKA", "☐"), ("TASKB", "☒")] {
        assert_at(find(&runs, text).left, margin + INDENT, text);
        let marker = marker(&runs, text);
        assert_eq!(marker.text, box_glyph, "{text}");
        assert_at(
            marker.right,
            margin + INDENT - GAP,
            &format!("{text}'s box"),
        );
    }
    // Definition's indent, 1.5em; Block Text's border and gap, 1.5 pt and
    // 1.25em, once per quote (D26).
    assert_at(find(&runs, "DESCRIPTION").left, margin + 16.5, "description");
    assert_at(find(&runs, "QUOTEA").left, margin + 15.25, "quote");
    assert_at(find(&runs, "QUOTEB").left, margin + 30.5, "nested quote");
}

#[test]
fn the_pdf_embeds_the_bullets_and_numbers_from_the_body_font() {
    let (bytes, document) =
        build("- BULLETA\n  - BULLETB\n    - BULLETC\n\n1. NUMBERA\n");
    let runs = page_runs(&document);
    for text in ["•", "◦", "‣", "1."] {
        assert_eq!(find(&runs, text).family, "Libertinus Serif", "{text}");
    }
    // The only font the PDF embeds is Libertinus Serif's subset, so the
    // three bullets' glyphs come from it.
    assert_eq!(
        embedded_fonts(&bytes),
        ["LibertinusSerif-Regular", "LibertinusSerif-Regular-Identity-H"]
    );
}

/// The `BaseFont` names of the fonts the PDF embeds, without their subset
/// tags.
fn embedded_fonts(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let fonts: std::collections::BTreeSet<_> = text
        .match_indices("/BaseFont/")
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
        .collect();
    fonts.into_iter().collect()
}

#[test]
fn both_task_boxes_come_from_one_embedded_font() {
    // Exception 19: the body font has neither box, so both come from the
    // design's mono font, DejaVu Sans Mono at layer 0, not one from it and
    // the other from Typst's fallback (New Computer Modern Math).
    let (bytes, document) = build(concat!(
        "FLUSH\n\n- [ ] TASKA\n- [x] TASKB\n\n",
        "1. [x] TASKC\n2. [ ] TASKD\n",
    ));
    let runs = page_runs(&document);
    for (text, glyph) in
        [("TASKA", "☐"), ("TASKB", "☒"), ("TASKC", "☒"), ("TASKD", "☐")]
    {
        let marker = marker(&runs, text);
        assert_eq!(marker.text, glyph, "{text}");
        assert_eq!(marker.family, "DejaVu Sans Mono", "{text}");
    }
    assert_eq!(
        embedded_fonts(&bytes),
        [
            "DejaVuSansMono",
            "LibertinusSerif-Regular",
            "LibertinusSerif-Regular-Identity-H",
        ]
    );
}

/// The number of structure elements of type `tag` in the PDF.
fn tags(bytes: &[u8], tag: &str) -> usize {
    String::from_utf8_lossy(bytes).matches(&format!("/S/{tag}/")).count()
}

#[test]
fn a_definition_list_keeps_its_list_tags() {
    // C7: Typst's own `terms`, so the PDF keeps a list of two items, each
    // with its term as the label and its description as the body.
    let (bytes, _) = build("TERMA\n:   DESCA\n\nTERMB\n:   DESCB\n");
    assert_eq!(tags(&bytes, "L"), 1);
    for tag in ["LI", "Lbl", "LBody"] {
        assert_eq!(tags(&bytes, tag), 2, "{tag}");
    }
}

#[test]
fn a_tasks_box_is_its_label() {
    // D25: the box is the item's label, not text in its body. The package
    // shows a task list as an enum, whose list sits inside the list's own
    // (L in L, a residual of the show rule; design.md §0.4).
    let (bytes, _) = build("- [ ] TASKA\n- [x] TASKB\n- [ ] TASKC\n");
    for tag in ["LI", "Lbl", "LBody"] {
        assert_eq!(tags(&bytes, tag), 3, "{tag}");
    }
    assert_eq!(tags(&bytes, "L"), 2);
}

#[test]
fn an_empty_task_item_keeps_its_box_as_its_label() {
    // An item with nothing after its box: the box is still its label.
    let (bytes, document) = build("- [x] TASKA\n- [ ] \n\nAFTER\n");
    for tag in ["LI", "Lbl", "LBody"] {
        assert_eq!(tags(&bytes, tag), 2, "{tag}");
    }
    assert_eq!(tags(&bytes, "L"), 2);
    let runs = page_runs(&document);
    assert_eq!(runs.iter().filter(|run| run.text == "☐").count(), 1);
}

#[test]
fn an_ordered_task_items_box_takes_its_numbers_place() {
    // D25 for numbers: the box where the number sits, the text at I, and
    // the other items keep their own numbers.
    let (bytes, document) =
        build("FLUSH\n\n1. [ ] TASKA\n2. [x] TASKB\n3. PLAIN\n");
    let runs = page_runs(&document);
    let margin = find(&runs, "FLUSH").left;
    for (text, label) in [("TASKA", "☐"), ("TASKB", "☒"), ("PLAIN", "3.")] {
        assert_at(find(&runs, text).left, margin + INDENT, text);
        let marker = marker(&runs, text);
        assert_eq!(marker.text, label, "{text}");
        assert_at(
            marker.right,
            margin + INDENT - GAP,
            &format!("{text}'s label"),
        );
    }
    assert!(!runs.iter().any(|run| run.text == "1." || run.text == "2."));
    for tag in ["LI", "Lbl", "LBody"] {
        assert_eq!(tags(&bytes, tag), 3, "{tag}");
    }
}

#[test]
fn a_task_lists_other_items_keep_their_bullets() {
    let (_, document) =
        build("- [ ] TASKA\n- PLAIN\n  - NESTED\n- [x] TASKB\n");
    let runs = page_runs(&document);
    assert_eq!(marker(&runs, "TASKA").text, "☐");
    assert_eq!(marker(&runs, "PLAIN").text, "•");
    assert_eq!(marker(&runs, "NESTED").text, "◦");
    assert_eq!(marker(&runs, "TASKB").text, "☒");
}

#[test]
fn repeated_bullets_cycle_by_depth() {
    // C1: the bullet of level k is the design's k-th, repeating, as in
    // Word's levels and HTML's selectors, even where a glyph repeats.
    let (_, document) = build_with(
        "[design.lists]\nbullets = ['a', 'a', 'b']\n",
        concat!(
            "- LEVELA\n  - LEVELB\n    - LEVELC\n      - LEVELD\n\n",
            "1. NUMBER\n   - UNDERA\n     - UNDERB\n",
        ),
    );
    let runs = page_runs(&document);
    for (text, bullet) in [
        ("LEVELA", "a"),
        ("LEVELB", "a"),
        ("LEVELC", "b"),
        ("LEVELD", "a"),
        ("UNDERA", "a"),
        ("UNDERB", "b"),
    ] {
        assert_eq!(marker(&runs, text).text, bullet, "{text}");
    }
}

#[test]
fn an_items_last_block_keeps_its_space_below() {
    // M4: a rule at the end of an item is as far from the next item, or
    // from what follows the list, as from a paragraph; so is one that ends
    // a nested list's last item.
    let (_, document) = build(concat!(
        "RULEA\n\n***\n\nRULEB\n\n",
        "- ITEMA\n\n  ***\n\n- ITEMB\n\n  ***\n\nAFTER\n\n",
        "- OUTER\n\n  - INNER\n\n    ***\n\n- NEXT\n",
    ));
    let runs = page_runs(&document);
    let rule = gap(&runs, "RULEA", "RULEB");
    assert_at(gap(&runs, "ITEMA", "ITEMB"), rule, "rule, next item");
    assert_at(gap(&runs, "ITEMB", "AFTER"), rule, "rule, paragraph");
    assert_at(gap(&runs, "INNER", "NEXT"), rule, "nested rule, next item");
}

#[test]
fn bullets_cycle_where_an_items_last_block_carries_its_space() {
    // C1 with M4: a list whose last item alone ends in a block with a
    // space below it (a loose nested list, a rule) is shown as it is and
    // still hands the next bullet to the lists inside it; one rebuilt for
    // an earlier item hands it on once, not twice.
    let (_, first) = build(concat!(
        "- EA1\n  - EB1\n\n  - EB2\n\nPARAA\n\n",
        "- EC1\n  - ED1\n- EC2\n\n  ***\n\nPARAB\n\n",
        "1. EE1\n   - EF1\n2. EE2\n\n   ***\n",
    ));
    let (_, second) = build(concat!(
        "- EG1\n  - EH1\n    - EI1\n\n    ***\n- EG2\n\nPARAD\n\n",
        "- EJ1\n  - EK1\n\n  ***\n- EJ2\n  - EL1\n",
    ));
    let (first, second) = (page_runs(&first), page_runs(&second));
    for (runs, text, bullet) in [
        (&first, "EA1", "•"),
        (&first, "EB1", "◦"),
        (&first, "EB2", "◦"),
        (&first, "ED1", "◦"),
        (&first, "EF1", "◦"),
        (&second, "EH1", "◦"),
        (&second, "EI1", "‣"),
        (&second, "EK1", "◦"),
        (&second, "EL1", "◦"),
    ] {
        assert_eq!(marker(runs, text).text, bullet, "{text}");
    }
}

#[test]
fn an_items_first_block_keeps_its_space_above() {
    // M4: a heading or a rule that starts an item is as far from the item
    // or the paragraph before it as it is at the top level, as in Word and
    // HTML: Typst lays the item out as a flow of its own, which drops the
    // space above its first block, so the package carries it out.
    let (_, document) = build(concat!(
        "PARAA\n\n# HEADA\n\nPARAB\n\n### HEADB\n\n",
        "PARAC\n\n***\n\nPARAD\n\n",
        "- > QUOTEA\n\n- # HEADC\n\nPARAE\n\n",
        "- ITEMA\n- # HEADD\n\nPARAF\n\n",
        "- ### HEADE\n- ITEMB\n\nPARAG\n\n",
        "- ITEMC\n- ***\n\n  ITEMD\n",
    ));
    let runs = page_runs(&document);
    let heading = gap(&runs, "PARAA", "HEADA");
    assert!(heading > 60.0, "Heading 1's space before holds: {heading}");
    assert_at(gap(&runs, "QUOTEA", "HEADC"), heading, "quote, heading");
    assert_at(gap(&runs, "ITEMA", "HEADD"), heading, "item, heading");
    let third = gap(&runs, "PARAB", "HEADB");
    assert_at(gap(&runs, "PARAF", "HEADE"), third, "paragraph, list");
    let rule = gap(&runs, "PARAC", "PARAD");
    assert_at(gap(&runs, "ITEMC", "ITEMD"), rule, "item, rule, text");
}

/// C97: the first term of a definition list takes Definition Term's
/// `space_before` when it is larger than the space above the list, as
/// the later terms do and HTML and Word set it; a list item that opens
/// with the terms carries it out.
#[test]
fn a_first_term_takes_its_space_before() {
    let body = concat!(
        "BEFORE\n\nTERMA\n:   DESCA\n\nTERMB\n:   DESCB\n\n",
        "ITEMS\n\n- TERMC\n  :   DESCC\n",
    );
    for (design, first) in [
        ("", 30.25),
        ("[design.styles.\"Definition Term\"]\nspace_before = '30pt'\n", 47.60),
    ] {
        let (_, document) = build_with(design, body);
        let runs = page_runs(&document);
        assert_at(gap(&runs, "BEFORE", "TERMA"), first, "first term");
        assert_at(gap(&runs, "DESCA", "TERMB"), first, "second term");
        assert_at(gap(&runs, "ITEMS", "TERMC"), first, "item's term");
    }
}

/// C148: a definition's last block keeps its space below before the next
/// term, as before the next paragraph and as an item's does before the
/// next item, where it is more than the terms' spacing: a callout's, a
/// rule's and a design div's; the list's last description's before what
/// follows the list.
#[test]
fn a_definition_carries_its_last_blocks_space_to_the_next_term() {
    let (_, document) = build(concat!(
        "> [!NOTE]\n> CALLA\n\nPARAA\n\n***\n\nPARAB\n\n",
        "TERMA\n:   DESCA\n\n    > [!NOTE]\n    > CALLB\n\n",
        "TERMB\n:   DESCB\n\n    ***\n\nTERMC\n:   DESCC\n",
    ));
    let runs = page_runs(&document);
    let callout = gap(&runs, "CALLA", "PARAA");
    assert!(callout > 20.0, "the callout's space below holds: {callout}");
    assert_at(gap(&runs, "CALLB", "TERMB"), callout, "callout, term");
    let rule = gap(&runs, "PARAA", "PARAB");
    assert_at(gap(&runs, "DESCB", "TERMC"), rule, "rule, term");
    let (_, document) = build_with(
        "[design.styles.forty]\nspace_before = '40pt'\nspace_after = '40pt'\n",
        concat!(
            "::: forty\nFORTYA\n:::\n\nPARAA\n\n",
            "TERMA\n:   DESCA\n\n    ::: forty\n    FORTYB\n    :::\n\n",
            "TERMB\n:   DESCB\n\n    ::: forty\n    FORTYC\n    :::\n\n",
            "AFTER\n",
        ),
    );
    let runs = page_runs(&document);
    let forty = gap(&runs, "FORTYA", "PARAA");
    assert!(forty > 40.0, "the div's space after holds: {forty}");
    assert_at(gap(&runs, "FORTYB", "TERMB"), forty, "div, term");
    assert_at(gap(&runs, "FORTYC", "AFTER"), forty, "div, after the list");
}

#[test]
fn a_code_written_enum_carries_its_items_spaces() {
    // An enum written in code has items without a number field: carrying a
    // rule's space out of one leaves the numbers to Typst.
    let (_, document) = build(concat!(
        "```{=typst}\n",
        "#enum(tight: false)[ENUMA\n\n#writer-rule()][ENUMB]\n",
        "```\n",
    ));
    let runs = page_runs(&document);
    assert_eq!(marker(&runs, "ENUMA").text, "1.");
    assert_eq!(marker(&runs, "ENUMB").text, "2.");
}

#[test]
fn a_divs_space_below_leaves_a_nested_tight_items_list() {
    // M4: a design div's space after ends a tight list's last item, nested
    // in a loose item: the next outer item is as far from the div's text as
    // a paragraph after the div is.
    let (_, document) = build_with(
        "[design.styles.box24]\nspace_after = '24pt'\n",
        concat!(
            "::: box24\nBOXA\n:::\n\nAFTERA\n\n",
            "- OUTER\n\n  - INNERA\n  - INNERB\n    ::: box24\n    BOXB\n",
            "    :::\n\n- NEXT\n",
        ),
    );
    let runs = page_runs(&document);
    let after = gap(&runs, "BOXA", "AFTERA");
    assert!(after > 30.0, "the div's space after is in force: {after}");
    assert_at(gap(&runs, "BOXB", "NEXT"), after, "div, next outer item");
}

#[test]
fn lists_and_descriptions_keep_p_where_word_and_html_do() {
    let (_, document) = build(concat!(
        "PARAA\n\nPARAB\n\n",
        // A tight list in a loose item, then the next item.
        "- LOOSEA\n\n  - TIGHTA\n  - TIGHTB\n\n- LOOSEB\n\n",
        "BETWEENA\n\n",
        // A one-item definition list with two paragraphs and a list.
        "TERMA\n:   DESCA\n\n    DESCB\n\nBETWEENB\n\n",
        "TERMB\n:   DESCC\n    - LISTED\n",
    ));
    let runs = page_runs(&document);
    let paragraphs = gap(&runs, "PARAA", "PARAB");
    for (from, to) in
        [("TIGHTB", "LOOSEB"), ("DESCA", "DESCB"), ("DESCC", "LISTED")]
    {
        assert_at(gap(&runs, from, to), paragraphs, &format!("{from}, {to}"));
    }
}

#[test]
fn a_tight_list_keeps_p_around_it_when_p_is_below_s() {
    // M4 with P (0 pt) below S (2.75 pt): the list is a block with P above
    // and below it, its items S apart.
    let (_, document) = build_with(
        "[design.text]\nparagraph_spacing = '0pt'\n",
        "PARAA\n\nPARAB\n\n- ITEMA\n- ITEMB\n\nAFTER\n",
    );
    let runs = page_runs(&document);
    let pitch = gap(&runs, "PARAA", "PARAB");
    assert_at(gap(&runs, "PARAB", "ITEMA"), pitch, "paragraph, list");
    assert_at(gap(&runs, "ITEMA", "ITEMB"), pitch + 2.75, "items");
    assert_at(gap(&runs, "ITEMB", "AFTER"), pitch, "list, paragraph");
}

#[test]
fn a_loose_list_in_a_tight_item_keeps_p_below_it() {
    // M4: a loose list keeps its paragraphs' P below it, nested in a tight
    // item too, so the next outer item is P under its last paragraph, as in
    // Word and HTML (30.26 and 30.25 pt), not S. The one-item list is
    // emitted as `#list(tight: false)[..]`, the others as markup.
    let (_, document) = build(concat!(
        "PARAA\n\nPARAB\n\n",
        "- TIGHTA\n- TIGHTB\n\nPARAC\n\n",
        "- OUTERA\n  - LOOSEA\n\n  - LOOSEB\n- OUTERB\n",
        "  1. NUMBERA\n\n  2. NUMBERB\n- OUTERC\n",
        "  - ONEA\n\n    ONEB\n- OUTERD\n- OUTERE\n",
    ));
    let runs = page_runs(&document);
    let paragraphs = gap(&runs, "PARAA", "PARAB");
    for (from, to) in [
        ("LOOSEA", "LOOSEB"),
        ("LOOSEB", "OUTERB"),
        ("NUMBERA", "NUMBERB"),
        ("NUMBERB", "OUTERC"),
        ("ONEA", "ONEB"),
        ("ONEB", "OUTERD"),
    ] {
        assert_at(gap(&runs, from, to), paragraphs, &format!("{from}, {to}"));
    }
    let items = gap(&runs, "TIGHTA", "TIGHTB");
    assert!(items < paragraphs - 5.0, "S, not P: {items}");
    assert_at(gap(&runs, "OUTERD", "OUTERE"), items, "OUTERD, OUTERE");
}

/// The Typst source writer emits for `parsed`, with layer 0's design.
fn emitted_source(parsed: &Parsed) -> String {
    let config = Config::default();
    emit(
        &parsed.document,
        &parsed.assets,
        &EmitOptions {
            config: &config,
            design: &Default::default(),
            assets: AssetPaths::Source,
            template: None,
            bibliography: Vec::new(),
            style: config.references.style.clone(),
            footnote_prefix: String::new(),
            fragment: false,
        },
    )
    .unwrap()
    .text
}

/// The Typst source writer emits for the Markdown `body`, and the shape
/// ([`shape`]) of the blocks of the Markdown and of that source read back by
/// the frontend.
fn emitted(body: &str) -> (String, String, String) {
    let config = Config::default();
    let markdown = SourceInfo {
        path: "/docs/document.md".into(),
        base_dir: "/docs".into(),
        kind: SourceKind::Markdown,
    };
    let parsed = writer::markdown::parse(&markdown, body, &config).unwrap();
    let source = emitted_source(&parsed);
    let typst = SourceInfo {
        path: "/docs/document.typ".into(),
        base_dir: "/docs".into(),
        kind: SourceKind::Typst,
    };
    let read =
        writer::typst::frontend::parse(&typst, &source, &config).unwrap();
    assert!(!read.diagnostics.has_errors(), "{:?}", read.diagnostics);
    let left = shape(&parsed.document.blocks);
    let right = shape(&read.document.blocks);
    (source, left, right)
}

/// The text of a JSON tree of inlines, spaces folded.
fn plain(value: &serde_json::Value, text: &mut String) {
    match value {
        serde_json::Value::Array(values) => {
            values.iter().for_each(|value| plain(value, text));
        }
        serde_json::Value::Object(fields) => {
            if let Some(serde_json::Value::String(value)) = fields.get("text") {
                text.push_str(value);
            } else if fields.get("type").and_then(|kind| kind.as_str())
                == Some("SoftBreak")
            {
                text.push(' ');
            }
            fields.values().for_each(|value| plain(value, text));
        }
        _ => {}
    }
}

/// Lists, paragraphs and code as a line of text: `bullet(loose)[..]`,
/// `enum 3(tight)[..]`, items in `{..}`, a task's box before its text
/// (the frontend reads a box as the item's text).
fn shape(blocks: &[Block]) -> String {
    let mut parts = Vec::new();
    for block in blocks {
        parts.push(match block {
            Block::Paragraph { inlines, .. } => {
                let mut text = String::new();
                plain(&serde_json::to_value(inlines).unwrap(), &mut text);
                text.split_whitespace().collect::<Vec<_>>().join(" ")
            }
            Block::List { kind, tight, items, .. } => {
                let kind = match kind {
                    ListKind::Bullet => "bullet".to_owned(),
                    ListKind::Ordered { start } => format!("enum {start}"),
                };
                let tight = if *tight { "tight" } else { "loose" };
                let items: Vec<_> = items
                    .iter()
                    .map(|item| {
                        let blocks = shape(&item.blocks);
                        let task = match item.checked {
                            Some(true) => "☒ ",
                            Some(false) => "☐ ",
                            None => "",
                        };
                        format!("{{{}}}", format!("{task}{blocks}").trim())
                    })
                    .collect();
                format!("{kind}({tight})[{}]", items.join(""))
            }
            Block::CodeBlock { .. } => "code".to_owned(),
            Block::DefinitionList { items, .. } => {
                let items: Vec<_> = items
                    .iter()
                    .map(|item| {
                        let mut term = String::new();
                        plain(
                            &serde_json::to_value(&item.term).unwrap(),
                            &mut term,
                        );
                        let definitions: Vec<_> =
                            item.definitions.iter().map(|d| shape(d)).collect();
                        format!("{{{term}: {}}}", definitions.join(" / "))
                    })
                    .collect();
                format!("terms[{}]", items.join(""))
            }
            Block::Heading { level, .. } => format!("heading {level}"),
            other => format!("{other:?}"),
        });
    }
    parts.join(" | ")
}

#[test]
fn a_loose_list_of_one_item_says_it_is_loose() {
    // Typst takes a list of one item as tight: a loose one says it is loose,
    // and the frontend reads that back.
    for (body, source, read) in [
        (
            "- KB1\n\n  KB2\n",
            "#list(tight: false)[KB1\n\n  KB2\n]\n",
            "bullet(loose)[{KB1 | KB2}]",
        ),
        (
            "3. KC1\n\n   KC2\n",
            "#enum(tight: false, start: 3)[KC1\n\n  KC2\n]\n",
            "enum 3(loose)[{KC1 | KC2}]",
        ),
        (
            "1. KC1\n\n   KC2\n",
            "#enum(tight: false)[KC1\n\n  KC2\n]\n",
            "enum 1(loose)[{KC1 | KC2}]",
        ),
        (
            "- KD1\n\n  ```\n  code\n  ```\n",
            "#list(tight: false)[KD1\n\n  ```\n  code\n  ```\n]\n",
            "bullet(loose)[{KD1 | code}]",
        ),
        (
            "- [ ] KE1\n\n  KE2\n",
            "#list(tight: false)[☐ KE1\n\n  KE2\n]\n",
            "bullet(loose)[{☐ KE1 | KE2}]",
        ),
        (
            "- KF1\n\n  - KF2\n\n    KF3\n",
            concat!(
                "#list(tight: false)[KF1\n",
                "  #list(tight: false)[KF2\n\n    KF3\n  ]\n]\n",
            ),
            "bullet(loose)[{KF1 | bullet(loose)[{KF2 | KF3}]}]",
        ),
    ] {
        let (emitted, left, right) = emitted(body);
        assert!(emitted.ends_with(source), "{body:?}:\n{emitted}");
        assert_eq!(left, read, "{body:?}");
        assert_eq!(right, read, "{body:?}");
    }
    // A tight list of one item, and lists of more, stay markup.
    let (emitted, left, right) = emitted("- KG1\n\n- KG2\n\nKG3\n\n- KG4\n");
    assert!(emitted.ends_with("- KG1\n\n- KG2\n\nKG3\n\n- KG4\n"));
    assert_eq!(left, right);
}

#[test]
fn a_loose_list_of_one_item_keeps_p_between_its_paragraphs() {
    // M4: a loose item's paragraphs are P apart, as in Word and HTML
    // (30.26 and 30.25 pt), not S.
    let (_, document) = build(concat!(
        "PARAA\n\nPARAB\n\n", "- LOOSEA\n\n  LOOSEB\n\n",
        "1. NUMBERA\n\n   NUMBERB\n\n", "- [x] TASKA\n\n  TASKB\n",
    ));
    let runs = page_runs(&document);
    let paragraphs = gap(&runs, "PARAA", "PARAB");
    for (from, to) in
        [("LOOSEA", "LOOSEB"), ("NUMBERA", "NUMBERB"), ("TASKA", "TASKB")]
    {
        assert_at(gap(&runs, from, to), paragraphs, &format!("{from}, {to}"));
    }
}

#[test]
fn every_item_starts_a_line_of_its_own() {
    // An empty item, an empty task item and an item whose first block is
    // not a paragraph end their line, so the next item is an item of its
    // own in the source and when read back.
    let (emitted, left, right) = emitted(concat!(
        "- [ ] \n- [x] DONE\n- \n- B\n-\n  ```\n  code\n  ```\n- C\n\n",
        "1. \n2. D\n",
    ));
    assert!(
        emitted.ends_with(concat!(
            "- ☐\n- ☒ DONE\n-\n- B\n-\n  ```\n  code\n  ```\n- C\n\n",
            "+\n+ D\n",
        )),
        "{emitted}"
    );
    assert_eq!(
        left,
        concat!(
            "bullet(tight)[{☐}{☒ DONE}{}{B}{code}{C}] | ",
            "enum 1(tight)[{}{D}]",
        )
    );
    assert_eq!(right, left);
}

#[test]
fn an_items_text_that_starts_like_markup_stays_text() {
    // Typst reads the text after an item's marker, a term's colon and a
    // call's `[` as the start of a line: a `-`, `+`, `=`, `/` or `1.` that
    // starts an item's text there is escaped, as at a line's start, so
    // that it stays text and is read back as text.
    for (body, source, read) in [
        ("- \\- NA\n", "- \\- NA\n", "bullet(tight)[{- NA}]"),
        ("- \\= NB\n", "- \\= NB\n", "bullet(tight)[{= NB}]"),
        ("- \\+ NC\n", "- \\+ NC\n", "bullet(tight)[{+ NC}]"),
        ("- 1\\. ND\n", "- 1\\. ND\n", "bullet(tight)[{1. ND}]"),
        ("- / NE: x\n", "- \\/ NE: x\n", "bullet(tight)[{/ NE: x}]"),
        ("1. \\- NF\n", "+ \\- NF\n", "enum 1(tight)[{- NF}]"),
        (
            "- \\- NG\n\n  NG2\n",
            "#list(tight: false)[\\- NG\n\n  NG2\n]\n",
            "bullet(loose)[{- NG | NG2}]",
        ),
        (
            "1. \\= NH\n\n   NH2\n",
            "#enum(tight: false)[\\= NH\n\n  NH2\n]\n",
            "enum 1(loose)[{= NH | NH2}]",
        ),
        ("- [ ] \\- NI\n", "- ☐ \\- NI\n", "bullet(tight)[{☐ - NI}]"),
        ("Term\n: \\- NJ\n", "/ Term: \\- NJ\n", "terms[{Term: - NJ}]"),
        ("Term\n: 1\\. NK\n", "/ Term: 1\\. NK\n", "terms[{Term: 1. NK}]"),
    ] {
        let (emitted, left, right) = emitted(body);
        assert!(emitted.ends_with(source), "{body:?}:\n{emitted}");
        assert_eq!(left, read, "{body:?}");
        assert_eq!(right, read, "{body:?}");
    }
}

/// C144: Typst joins a markup list into the one of its kind before it when
/// only blank lines, labels or empty content stand between them (numbered
/// on, and loose if a blank line parts two items), where HTML and Word
/// show two lists. Such a list takes the call form.
#[test]
fn a_list_never_joins_the_markup_list_before_it() {
    // Two lists in a row, the second loose.
    let (source, left, right) = emitted("- JA1\n- JA2\n* JA3\n\n* JA4\n");
    let expected = "- JA1\n- JA2\n\n#list(tight: false)[JA3\n][JA4\n]\n";
    assert!(source.ends_with(expected), "{source}");
    assert_eq!(left, "bullet(tight)[{JA1}{JA2}] | bullet(loose)[{JA3}{JA4}]");
    assert_eq!(right, left);
    // Around an empty named div, which writes no block (C143).
    let (source, _, right) =
        emitted("- JB1\n- JB2\n\n::: ten\n:::\n\n- JB3\n- JB4\n");
    let expected = concat!(
        "- JB1\n- JB2\n\n#writer-div(style: none, classes: (\"ten\",))[\n]\n\n",
        "#list(tight: true)[JB3\n][JB4\n]\n",
    );
    assert!(source.ends_with(expected), "{source}");
    assert!(right.starts_with("bullet(tight)[{JB1}{JB2}] | "), "{right}");
    assert!(right.ends_with(" | bullet(tight)[{JB3}{JB4}]"), "{right}");
    // A paragraph between them parts them in Typst too: both stay markup.
    let (source, left, right) =
        emitted("- JC1\n- JC2\n\nJC3\n\n- JC4\n- JC5\n");
    assert!(source.ends_with("- JC1\n- JC2\n\nJC3\n\n- JC4\n- JC5\n"));
    assert_eq!(right, left);
    // A list of the other kind does not join either.
    let (source, _, _) = emitted("- JD1\n- JD2\n\n1. JD3\n2. JD4\n");
    assert!(source.ends_with("- JD1\n- JD2\n\n+ JD3\n+ JD4\n"), "{source}");
    // An id-only div (a label) between two ordered lists: the second keeps
    // its start.
    let config = Config::default();
    let markdown = SourceInfo {
        path: "/docs/document.md".into(),
        base_dir: "/docs".into(),
        kind: SourceKind::Markdown,
    };
    let body = "1. JE1\n2. JE2\n\nJE3\n\n3. JE4\n4. JE5\n";
    let mut parsed = writer::markdown::parse(&markdown, body, &config).unwrap();
    let attrs =
        writer::ir::Attrs { id: Some("gap".into()), ..Default::default() };
    parsed.document.blocks[1] =
        Block::Div { attrs, blocks: Vec::new(), span: None };
    let source = emitted_source(&parsed);
    let expected = concat!(
        "+ JE1\n+ JE2\n\n#metadata(none) <gap>\n\n",
        "#enum(tight: true, start: 3)[JE4\n][JE5\n]\n",
    );
    assert!(source.ends_with(expected), "{source}");
}
