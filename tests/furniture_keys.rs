//! T116's document keys (D38): a header or footer line's `{title}`,
//! `{subtitle}`, `{author}`, `{date}` and `{meta.KEY}` are filled once per
//! document, before `{page}` and `{pages}` are split, so that HTML on
//! screen and in print, Word, the PDF and the Typst package's design input
//! all show the same text, each escaped as its format needs. Any other
//! `{...}` stays literal.

use std::fs;
use std::io::{Cursor, Read};
use std::path::PathBuf;

use typst::layout::{Frame, FrameItem};
use writer::assets::registry::AssetRegistry;
use writer::config::Target;
use writer::design::PathMode;
use writer::pipeline::{self, BuildOptions, WorldSlot};
use writer::typst::compile::compile_document;
use writer::typst::world::design_input;

const CONFIG: &str = concat!(
    "[build]\nout_dir = 'out'\n",
    "[pdf]\nsystem_fonts = false\ntimestamp = '2026-11-29T12:00:00Z'\n",
    "[design.page.header]\n",
    "lines = ['{title} by {author}', '{meta.client} {other} {meta.none}.']\n",
    "[design.page.footer]\n",
    "lines = ['Page {page} of {pages}, {date}']\n",
);
const DOCUMENT: &str = concat!(
    "---\n", "title: R&D <draft>\n", "author:\n  - Ada\n  - Grace\n",
    "date: 29 November 2026\n", "client: [EIT, 2]\n", "---\n\n", "Body.\n",
);
const HEADER: &str = "R&D <draft> by Ada, Grace";
const META: &str = "EIT, 2 {other} .";
const FOOTER: &str = ", 29 November 2026";

/// What one build of the three formats wrote, and the Typst design input.
struct Outputs {
    html: String,
    headers: String,
    footers: String,
    pdf: String,
    input: serde_json::Value,
}

fn text(frame: &Frame, out: &mut String) {
    for (_, item) in frame.items() {
        match item {
            FrameItem::Group(group) => text(&group.frame, out),
            FrameItem::Text(run) => {
                out.push_str(&run.text);
                out.push('\n');
            }
            _ => {}
        }
    }
}

fn build() -> Outputs {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("document.md"), DOCUMENT).unwrap();
    fs::write(dir.path().join("writer.toml"), CONFIG).unwrap();
    let opts = BuildOptions::new(dir.path().join("document.md"));
    let mut worlds = WorldSlot::new();
    let targets = [Target::Html, Target::Pdf, Target::Docx];
    let report = pipeline::build_targets(&opts, &targets, &mut worlds);
    assert!(!report.diagnostics.has_errors(), "{:?}", report.diagnostics);
    let written = |target: Target| -> PathBuf {
        let result = report.targets.iter().find(|t| t.target == target);
        result.unwrap().written.as_ref().unwrap()[0].clone()
    };
    let docx = fs::read(written(Target::Docx)).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(docx)).unwrap();
    let mut parts = |prefix: &str| {
        let names: Vec<String> = (0..archive.len())
            .map(|index| {
                archive.by_index(index).unwrap().name().unwrap().into_owned()
            })
            .filter(|name| name.starts_with(prefix))
            .collect();
        let mut xml = String::new();
        for name in names {
            archive.by_name(&name).unwrap().read_to_string(&mut xml).unwrap();
        }
        xml
    };
    let headers = parts("word/header");
    let footers = parts("word/footer");
    let prepared = report.prepared.as_ref().unwrap();
    let registry = AssetRegistry::new();
    let input = design_input(
        &prepared.config,
        &prepared.design,
        PathMode::Virtual(&registry),
    );
    let world = worlds.get(Some(prepared), &opts).unwrap();
    world.reset();
    pipeline::load_typst_main(prepared, &opts, world).unwrap();
    let document = compile_document(world).output.unwrap();
    let mut pdf = String::new();
    text(&document.pages()[0].frame, &mut pdf);
    Outputs {
        html: fs::read_to_string(written(Target::Html)).unwrap(),
        headers,
        footers,
        pdf,
        input,
    }
}

#[test]
fn document_keys_are_filled_in_every_format() {
    let out = build();
    // The Typst package's design input carries the filled text, `{page}`
    // and `{pages}` left for the package.
    let line = |slot: &str, index: usize| {
        out.input["page"][slot]["rest"]["lines"][index]["text"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(line("header", 0), HEADER);
    assert_eq!(line("header", 1), META);
    assert_eq!(
        line("footer", 0),
        format!("Page {{page}} of {{pages}}{FOOTER}")
    );
    // The PDF draws it.
    assert!(out.pdf.contains(HEADER), "{}", out.pdf);
    assert!(out.pdf.contains("EIT, 2 {other} ."), "{}", out.pdf);
    // Word: XML-escaped text beside the PAGE and NUMPAGES fields.
    assert!(
        out.headers.contains("R&amp;D &lt;draft&gt; by Ada, Grace"),
        "{}",
        out.headers
    );
    assert!(out.headers.contains("EIT, 2 {other} ."), "{}", out.headers);
    assert!(out.footers.contains(FOOTER), "{}", out.footers);
    assert!(out.footers.contains(" PAGE "), "{}", out.footers);
    assert!(out.footers.contains(" NUMPAGES "), "{}", out.footers);
    // HTML on screen: escaped text in the furniture's lines.
    assert!(
        out.html.contains(
            "<p class=\"w-furniture-line\">R&amp;D &lt;draft&gt; by Ada, \
             Grace</p>"
        ),
        "{}",
        out.html
    );
    // HTML in print: a CSS string in the margin box's content, the page
    // counters split out after the keys are filled.
    assert!(
        out.html.contains("\"R&D <draft> by Ada, Grace\\A "),
        "{}",
        out.html
    );
    assert!(
        out.html.contains(
            "\"Page \" counter(page) \" of \" counter(pages) \", 29 November \
             2026\""
        ),
        "{}",
        out.html
    );
    for text in ["{title}", "{author}", "{date}", "{meta."] {
        assert!(!out.html.contains(text), "{text}");
        assert!(!out.headers.contains(text), "{text}");
        assert!(!out.footers.contains(text), "{text}");
        assert!(!out.pdf.contains(text), "{text}");
    }
}

/// `writer check`'s findings of `code` for `document` under `config`.
fn check(config: &str, document: &str, code: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("document.md"), document).unwrap();
    let config = format!("[build]\ntargets = ['html']\n{config}");
    fs::write(dir.path().join("writer.toml"), config).unwrap();
    let opts = BuildOptions::new(dir.path().join("document.md"));
    let options = writer::check::CheckOptions::default();
    let diagnostics = writer::check::run(&opts, &options)
        .unwrap_or_else(|failure| panic!("{}", failure.error));
    diagnostics
        .iter()
        .filter(|finding| finding.code == code)
        .map(|finding| finding.message.clone())
        .collect()
}

/// C67: a key the document lacks or leaves empty is named once per
/// variant; a key it sets is not, nor is any other `{...}`.
#[test]
fn check_warns_on_a_document_key_that_prints_nothing() {
    let config = concat!(
        "[design.page.header]\n",
        "lines = ['{title} {meta.client}', '{title} {other} {page}']\n",
        "right_lines = ['{meta.client}']\n",
        "[design.page.footer]\n",
        "lines = ['{date}']\n",
        "[design.page.footer.first]\n",
        "lines = ['{author}']\n",
    );
    let document = "---\ntitle: T\nclient: ''\n---\n\nBody.\n";
    let found = check(config, document, "design-furniture-key");
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found[0].contains("page.header names {meta.client}"));
    assert!(found[0].contains("leaves empty"), "{}", found[0]);
    assert!(found[1].contains("page.footer.first names {author}"));
    assert!(found[1].contains("does not set"), "{}", found[1]);
    assert!(found[2].contains("page.footer.rest names {date}"));
    let document =
        "---\ntitle: T\nauthor: A\ndate: D\nclient: C\n---\n\nBody.\n";
    assert!(check(config, document, "design-furniture-key").is_empty());
    // The keys the frontend keeps apart from the other front matter count
    // as set too.
    let config = concat!(
        "[design.page.footer]\n",
        "lines = ['{meta.keywords} {meta.description} {meta.lang}']\n",
    );
    let document = concat!(
        "---\nkeywords: [alpha, beta]\ndescription: D\nlang: en-GB\n---\n\n",
        "Body.\n",
    );
    assert!(check(config, document, "design-furniture-key").is_empty());
}

/// D41: furniture whose image, gap, lines and rule reach past its margin
/// from its offset is named per slot and variant.
#[test]
fn check_warns_when_furniture_reaches_past_its_margin() {
    let config = concat!(
        "[design.page.margin]\ntop = '15mm'\n",
        "[design.page.header]\n",
        "lines = ['One', 'Two', 'Three']\n",
        "rule = true\n",
        "[design.page.header.first]\n",
        "lines = ['One']\n",
    );
    let found = check(config, "Body.\n", "design-furniture-overflow");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("design page.header.rest reaches"));
    assert!(found[0].contains("past the top margin"), "{}", found[0]);
    // An explicit offset counts as given: one line fits 7.5mm from the
    // edge, half the margin, but not 12mm.
    let config = concat!(
        "[design.page]\nheader_offset = '12mm'\n",
        "[design.page.margin]\ntop = '15mm'\n",
        "[design.page.header]\nlines = ['One']\n",
    );
    let found = check(config, "Body.\n", "design-furniture-overflow");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("design page.header reaches"));
}

/// Layer 0 alone, the page number on every page, triggers neither warning.
#[test]
fn the_built_in_page_number_triggers_neither_warning() {
    for code in ["design-furniture-key", "design-furniture-overflow"] {
        assert!(check("", "Body.\n", code).is_empty(), "{code}");
        let document = "---\ntitle: T\n---\n\nBody.\n";
        assert!(check("", document, code).is_empty(), "{code}");
    }
}
