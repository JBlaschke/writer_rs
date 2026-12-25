//! Footnotes and the bibliography in Word follow the built-in design
//! (T115): the separator paragraph (C49), Footnote Text and Footnote
//! Reference (C45, C49), the note's first-line indent on its first
//! paragraph only (D32), the gap between notes and between a note's
//! paragraphs (D33), Footnote Block Text (C52), the bibliography's label
//! column and hanging indent (C47, C50), and a link from every cited item
//! to its entry (D34), the raise of a mark and a note's number (D36), and
//! the settings that make Word draw writer's separators. At layer 0 on A4
//! with 25 mm margins: a text width of 9072 twips, the gap 5.5 pt (110
//! twips), the clearance 11 pt.

use std::collections::BTreeSet;
use std::io::{Cursor, Read};

use regex::Regex;
use writer::docx::{DocxOptions, Picture, Renderer, ValidateOptions};
use writer::error::{Error, Result};
use writer::ir::MathDialect;
use writer::pipeline::{self, BuildOptions, Prepared};

struct NoRenderer;

impl Renderer for NoRenderer {
    fn equation(
        &mut self, _: &str, _: MathDialect, _: bool,
    ) -> Result<Picture> {
        Err(Error::Other("no equation pictures in this fixture".into()))
    }
    fn image(
        &mut self, _: &[u8], _: &str, _: Option<f64>, _: Option<&str>,
    ) -> Result<Picture> {
        Err(Error::Other("no images in this fixture".into()))
    }
    fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
        Err(Error::Other("no Typst math in this fixture".into()))
    }
}

/// The document, styles, settings and footnotes parts of a build.
struct Parts {
    document: String,
    styles: String,
    settings: String,
    /// Empty when the build has no footnotes.
    footnotes: String,
}

/// Prepares `body` under `config`, with `files` beside it.
fn prepare(config: &str, body: &str, files: &[(&str, &str)]) -> Prepared {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("writer.toml"), config).unwrap();
    for (name, contents) in files {
        std::fs::write(dir.path().join(name), contents).unwrap();
    }
    let input = dir.path().join("doc.md");
    std::fs::write(&input, body).unwrap();
    pipeline::prepare(&BuildOptions::new(input)).unwrap()
}

/// Writes a prepared document, which passes the validator (V12 among its
/// rules, which takes writer's separators by type and id).
fn write(prepared: &Prepared) -> Parts {
    let output = writer::docx::write(
        &prepared.document,
        &prepared.assets,
        &mut NoRenderer,
        &DocxOptions {
            design: &prepared.design,
            config: &prepared.config,
            reference: None,
            source_date_epoch: Some("0".into()),
            all_styles: true,
        },
    )
    .unwrap();
    let violations = writer::docx::validate(
        &output.bytes,
        &ValidateOptions { builtin_styles: true },
    );
    assert!(violations.is_empty(), "{violations:#?}");
    let mut archive = zip::ZipArchive::new(Cursor::new(&output.bytes)).unwrap();
    let mut part = |name: &str| {
        let mut xml = String::new();
        if let Ok(mut file) = archive.by_name(name) {
            file.read_to_string(&mut xml).unwrap();
        }
        xml
    };
    Parts {
        document: part("word/document.xml"),
        styles: part("word/styles.xml"),
        settings: part("word/settings.xml"),
        footnotes: part("word/footnotes.xml"),
    }
}

fn build_with(config: &str, body: &str, files: &[(&str, &str)]) -> Parts {
    write(&prepare(config, body, files))
}

fn build(body: &str) -> Parts {
    build_with("", body, &[])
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

/// The properties of a paragraph, without the enclosing `w:pPr` tags.
fn props(paragraph: &str) -> &str {
    paragraph
        .split_once("<w:pPr>")
        .and_then(|(_, rest)| rest.split_once("</w:pPr>"))
        .map_or("", |(props, _)| props)
}

/// The style whose id is `id`, from its opening tag to its end.
fn style<'a>(styles: &'a str, id: &str) -> &'a str {
    let marker = format!("w:styleId=\"{id}\"");
    let at = styles.find(&marker).unwrap_or_else(|| panic!("no {id}"));
    let start = styles[..at].rfind("<w:style ").unwrap();
    let end = at + styles[at..].find("</w:style>").unwrap();
    &styles[start..end]
}

/// The separator and continuation separator notes, in that order.
fn separators(footnotes: &str) -> [&str; 2] {
    ["separator", "continuationSeparator"].map(|kind| {
        let marker = format!("<w:footnote w:type=\"{kind}\"");
        let at = footnotes.find(&marker).unwrap_or_else(|| panic!("{kind}"));
        let end = at + footnotes[at..].find("</w:footnote>").unwrap();
        &footnotes[at..end]
    })
}

/// The note whose id is `id`.
fn note(footnotes: &str, id: u32) -> &str {
    let marker = format!("<w:footnote w:id=\"{id}\">");
    let at = footnotes.find(&marker).unwrap_or_else(|| panic!("note {id}"));
    let end = at + footnotes[at..].find("</w:footnote>").unwrap();
    &footnotes[at..end]
}

const NOTES: &str = "\
TA1 EFH[^1] and TB1[^2].

[^1]: NA1 EFH

    NB1 EFH

[^2]: NC1 EFH

    > NQ1 EFH
";

#[test]
fn the_separator_is_a_paragraph_of_the_design() {
    let parts = build(NOTES);
    for separator in separators(&parts.footnotes) {
        assert!(!separator.contains("<w:separator/>"));
        assert!(!separator.contains("<w:continuationSeparator/>"));
        // The rule 11 pt below the paragraph's top: 9.8 pt of space, the
        // 0.7 pt line and the 0.5 pt stroke; then no space, since Word adds
        // it to the first note's gap.
        assert!(separator.contains(concat!(
            "<w:pBdr><w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"0\" ",
            "w:color=\"C8C9C3\"/></w:pBdr>",
            "<w:spacing w:before=\"196\" w:after=\"0\" w:line=\"14\" ",
            "w:lineRule=\"exact\"/>"
        )));
        // 33% of 9072 twips is 2994; the rest is the right indent.
        assert!(separator.contains("<w:ind w:right=\"6078\"/>"));
        assert!(separator.contains("<w:sz w:val=\"2\"/>"));
    }
}

#[test]
fn the_separator_follows_design_footnotes() {
    let config = concat!(
        "[design.footnotes]\n",
        "gap       = \"4pt\"\n",
        "clearance = \"12pt\"\n",
        "separator = { length = \"50%\", width = \"1pt\", color = \"#336699\" }\n",
    );
    let parts = build_with(config, NOTES, &[]);
    let [separator, continuation] = separators(&parts.footnotes);
    assert_eq!(
        props(separator.split_once("<w:p>").unwrap().1),
        props(continuation.split_once("<w:p>").unwrap().1)
    );
    // 240 - 14 - 20 twips above the stroke; half of 9072 twips.
    assert!(separator.contains(concat!(
        "<w:bottom w:val=\"single\" w:sz=\"8\" w:space=\"0\" ",
        "w:color=\"336699\"/>"
    )));
    assert!(separator.contains("w:before=\"206\" w:after=\"0\""));
    assert!(separator.contains("<w:ind w:right=\"4536\"/>"));
    let text = style(&parts.styles, "FootnoteText");
    assert!(text.contains("<w:spacing w:before=\"80\" w:after=\"0\"/>"));
}

#[test]
fn footnote_text_and_reference_take_their_sizes_and_spaces() {
    let parts = build(NOTES);
    let text = style(&parts.styles, "FootnoteText");
    assert!(text.contains("<w:spacing w:before=\"110\" w:after=\"0\"/>"));
    assert!(!text.contains("w:line="));
    assert!(text.contains("<w:sz w:val=\"20\"/>"));
    // The first line is indented on the note's first paragraph alone.
    assert!(!text.contains("w:firstLine"));
    let reference = style(&parts.styles, "FootnoteReference");
    // 7 pt (0.65 em of the body's 11 pt), raised 3 pt (0.25 em of it,
    // 2.75 rounded to half a point), in the text colour (D36).
    assert!(reference.contains(concat!(
        "<w:rPr><w:position w:val=\"6\"/><w:sz w:val=\"14\"/>",
        "<w:szCs w:val=\"14\"/></w:rPr>"
    )));
    assert!(!reference.contains("w:vertAlign"));
    assert!(!reference.contains("w:color"));
    // The body's marker takes the style alone.
    assert!(parts.document.contains(concat!(
        "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr>",
        "<w:footnoteReference w:id=\"1\"/></w:r>"
    )));
}

#[test]
fn a_note_s_first_paragraph_holds_the_number_and_the_indent() {
    let parts = build(NOTES);
    let first = paragraph(&parts.footnotes, "NA1");
    assert!(props(first).contains("<w:ind w:firstLine=\"200\"/>"));
    // The number raised 2.5 pt over the note's 10 pt (D36), then the
    // 0.5 pt gap: a hair space, 0.26 pt in Libertinus Serif, and 5 twips
    // of spacing (C49). No space run.
    assert!(first.contains(concat!(
        "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/>",
        "<w:position w:val=\"5\"/></w:rPr><w:footnoteRef/></w:r>",
        "<w:r><w:rPr><w:spacing w:val=\"5\"/></w:rPr>",
        "<w:t xml:space=\"preserve\">\u{200A}</w:t></w:r><w:r>"
    )));
    assert!(!first.contains("> </w:t>"));
    // A later paragraph of the note is not indented and is the gap below
    // the first, from Footnote Text (D33).
    let second = paragraph(&parts.footnotes, "NB1");
    assert_eq!(props(second), "<w:pStyle w:val=\"FootnoteText\"/>");
    assert_eq!(
        props(paragraph(&parts.footnotes, "NC1")),
        "<w:pStyle w:val=\"FootnoteText\"/><w:ind w:firstLine=\"200\"/>"
    );
}

/// Word draws footnotes.xml's separators only when settings.xml names them
/// (T115's follow-up Word reading); a document without notes names none.
#[test]
fn settings_name_the_separators_of_a_document_with_notes() {
    let parts = build(NOTES);
    assert!(parts.settings.contains(concat!(
        "<w:footnotePr><w:footnote w:id=\"-1\"/><w:footnote w:id=\"0\"/>",
        "</w:footnotePr><w:compat>"
    )));
    let plain = build("TA1 EFH.\n");
    assert!(plain.footnotes.is_empty());
    assert!(!plain.settings.contains("w:footnotePr"));
}

/// `[design.footnotes] raise` is em of the text a mark sits in (D36): the
/// body's 11 pt raises Footnote Reference 3 pt, and a mark in a table's
/// caption, at 10 pt, rises 2.5 pt by a position of its own, while one in
/// the table's cells, Compact at the body's size, keeps the style's. A
/// length raises every mark alike, so none needs one.
#[test]
fn a_mark_rises_by_the_raise_at_its_text_s_size() {
    let body = "\
TA1 EFH[^1].

Table: CA1 EFH[^2]

| a | b |
|---|---|
| CE1 EFH[^3] | 2 |

[^1]: NA1 EFH

[^2]: NB1 EFH

[^3]: NC1 EFH
";
    let parts = build(body);
    let caption = paragraph(&parts.document, "CA1");
    assert!(caption.contains(concat!(
        "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/>",
        "<w:position w:val=\"5\"/></w:rPr><w:footnoteReference w:id=\"2\"/>"
    )));
    assert!(paragraph(&parts.document, "TA1").contains(concat!(
        "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr>",
        "<w:footnoteReference w:id=\"1\"/>"
    )));
    // The cell's paragraph follows the caption's; its mark is the body's.
    assert!(paragraph(&parts.document, "CE1").contains(concat!(
        "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr>",
        "<w:footnoteReference w:id=\"3\"/>"
    )));
    let parts = build_with("[design.footnotes]\nraise = \"4pt\"\n", body, &[]);
    let reference = style(&parts.styles, "FootnoteReference");
    assert!(reference.contains("<w:position w:val=\"8\"/>"));
    assert!(paragraph(&parts.document, "CA1").contains(concat!(
        "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr>",
        "<w:footnoteReference w:id=\"2\"/>"
    )));
    assert!(paragraph(&parts.footnotes, "NA1").contains(
        "<w:rStyle w:val=\"FootnoteReference\"/><w:position w:val=\"8\"/>"
    ));
}

/// Footnote Text's indents in Word, which the PDF follows
/// (tests/typst_notes.rs `footnote_text_s_indents_place_the_note_as_in_word`):
/// an indent without a first-line indent puts the number at the margin,
/// and a left indent moves the whole note, the first-line indent kept.
#[test]
fn footnote_text_s_indents_reach_the_note() {
    let style_of = |config: &str| {
        let parts = build_with(config, NOTES, &[]);
        let style = style(&parts.styles, "FootnoteText").to_string();
        (style, props(paragraph(&parts.footnotes, "NA1")).to_string())
    };
    let (style, first) = style_of(concat!(
        "[design.styles.\"Footnote Text\"]\n",
        "indent = \"0pt\"\n",
    ));
    assert!(style.contains("<w:ind w:left=\"0\" w:right=\"0\"/>"), "{style}");
    assert_eq!(first, "<w:pStyle w:val=\"FootnoteText\"/>");
    let (style, first) = style_of(concat!(
        "[design.styles.\"Footnote Text\"]\n",
        "indent = { left = \"15pt\" }\n",
    ));
    assert!(style.contains("<w:ind w:left=\"300\"/>"), "{style}");
    assert!(first.contains("<w:ind w:firstLine=\"200\"/>"), "{first}");
}

#[test]
fn a_quote_in_a_note_is_block_text_at_the_note_s_size() {
    let parts = build(NOTES);
    assert_eq!(
        props(paragraph(&parts.footnotes, "NQ1")),
        "<w:pStyle w:val=\"FootnoteBlockText\"/>"
    );
    let quote = style(&parts.styles, "FootnoteBlockText");
    assert!(quote.contains("<w:basedOn w:val=\"FootnoteText\"/>"));
    // Block Text's 1.5 pt bar 13.75 pt from the text, 15.25 pt in.
    for attribute in [
        "w:color=\"C8C9C3\"", "w:space=\"12\"", "w:sz=\"12\"",
        "w:val=\"single\"",
    ] {
        assert!(quote.contains(attribute), "{attribute}: {quote}");
    }
    assert!(quote.contains("<w:ind w:left=\"305\" w:right=\"0\"/>"));
    assert!(quote.contains("<w:color w:val=\"5C626D\"/>"));
    assert!(!quote.contains("w:sz w:val"), "the note's size: {quote}");
    assert!(!quote.contains("w:spacing"), "the note's spaces: {quote}");
}

#[test]
fn a_note_after_a_note_that_ends_with_a_table_keeps_the_gap() {
    let body = "\
TA1[^1] and TB1[^2].

[^1]: NA1 EFH

    | x | y |
    |---|---|
    | 1 | 2 |

[^2]: NC1 EFH
";
    let parts = build(body);
    // The table's separator paragraph holds 0.7 pt of the 5.5 pt gap.
    assert!(note(&parts.footnotes, 1).contains("w:line=\"14\""));
    assert_eq!(
        props(paragraph(&parts.footnotes, "NC1")),
        concat!(
            "<w:pStyle w:val=\"FootnoteText\"/><w:spacing w:before=\"96\"/>",
            "<w:ind w:firstLine=\"200\"/>"
        )
    );
}

#[test]
fn a_tight_list_in_a_note_keeps_its_items_s_apart() {
    let body = "\
TA1[^1] and TB1[^2].

[^1]: NA1 EFH

    - NL1 EFH
        - NN1 EFH
    - NL2 EFH

    NB1 EFH

[^2]: NC1 EFH

    1. NM1 EFH

    2. NM2 EFH
";
    let parts = build(body);
    let spacing = |text| {
        let props = props(paragraph(&parts.footnotes, text));
        Regex::new(r"<w:spacing [^>]*/>")
            .unwrap()
            .find(props)
            .map(|spacing| spacing.as_str().to_string())
    };
    // The list opens the gap below the paragraph, Footnote Text's space
    // before; its other items, nested ones too, are S (2.75 pt) apart, as
    // in the PDF and HTML, and the paragraph after it is the gap below.
    assert_eq!(spacing("NL1"), None);
    let item = Some("<w:spacing w:before=\"55\" w:after=\"0\"/>".into());
    assert_eq!(spacing("NN1"), item);
    assert_eq!(spacing("NL2"), item);
    assert_eq!(spacing("NB1"), None);
    // A loose list's items are paragraphs of the note: the gap apart.
    assert_eq!(spacing("NM1"), None);
    assert_eq!(spacing("NM2"), None);
}

const BIB: &str = "\
@book{ua, author = {Ua, Anne}, title = {BA1 EFH}, publisher = {Pub},
  year = {2001}}
@book{ub, author = {Ub, Anne}, title = {BB1 EFH}, publisher = {Pub},
  year = {2002}}
@book{uc, author = {Uc, Anne}, title = {BC1 EFH}, publisher = {Pub},
  year = {2003}}
";

const CITES: &str = "\
CA1 EFH [@ua; @ub].

CB1 EFH [see @uc, p. 4].

CC1 EFH @ua.

CD1 EFH.[^1]

[^1]: ND1 EFH [@uc].

::: bibliography
:::
";

fn cited(style: Option<&str>) -> Prepared {
    let mut config = String::from(concat!(
        "[markdown]\nreferences = true\n\n",
        "[references]\nbibliography = [\"refs.bib\"]\n",
    ));
    if let Some(style) = style {
        config.push_str(&format!("style = \"{style}\"\n"));
    }
    prepare(&config, CITES, &[("refs.bib", BIB)])
}

/// The bibliography's entry paragraphs, in order.
fn entries(document: &str) -> Vec<&str> {
    document
        .split("<w:p>")
        .filter(|paragraph| {
            paragraph.contains("<w:pStyle w:val=\"Bibliography\"/>")
        })
        .map(|paragraph| paragraph.split("</w:p>").next().unwrap())
        .collect()
}

#[test]
fn the_label_column_is_the_hanging_indent() {
    let parts = write(&cited(None));
    let bibliography = style(&parts.styles, "Bibliography");
    // 2em of 10.5 pt: 420 twips (C47, C50).
    assert!(bibliography.contains("<w:ind w:hanging=\"420\" w:left=\"420\"/>"));
    assert!(bibliography.contains("<w:spacing w:after=\"158\"/>"));
    assert!(bibliography.contains("<w:sz w:val=\"21\"/>"));
    let entries = entries(&parts.document);
    assert_eq!(entries.len(), 3);
    let tab = "<w:tabs><w:tab w:val=\"left\" w:pos=\"420\"/></w:tabs>";
    for entry in entries {
        assert!(entry.contains(tab));
        assert!(entry.contains("<w:ind w:left=\"420\" w:hanging=\"420\"/>"));
        assert!(entry.contains("<w:r><w:tab/></w:r>"));
    }
}

#[test]
fn an_author_date_entry_hangs_without_a_label() {
    let parts = write(&cited(Some("apa")));
    let entries = entries(&parts.document);
    assert_eq!(entries.len(), 3);
    for entry in entries {
        assert!(!entry.contains("<w:tabs>"));
        assert!(entry.contains("<w:ind w:left=\"420\" w:hanging=\"420\"/>"));
    }
}

#[test]
fn an_unlabelled_entry_without_a_hanging_indent_is_flush() {
    let mut prepared = cited(Some("apa"));
    let bibliography = prepared.document.resolved.bibliography.as_mut();
    let bibliography = bibliography.unwrap();
    bibliography.hanging_indent = false;
    for entry in &mut bibliography.entries {
        entry.prefix = None;
    }
    let parts = write(&prepared);
    for entry in entries(&parts.document) {
        // The style's hanging indent is undone.
        assert!(entry.contains("<w:ind w:left=\"0\" w:hanging=\"0\"/>"));
        assert!(!entry.contains("<w:tabs>"));
    }
}

/// The anchors of the document's internal hyperlinks, each with its runs.
fn anchors(document: &str) -> Vec<(String, String)> {
    Regex::new(r#"<w:hyperlink w:anchor="([^"]+)"[^>]*>(.*?)</w:hyperlink>"#)
        .unwrap()
        .captures_iter(document)
        .map(|found| (found[1].to_owned(), found[2].to_owned()))
        .collect()
}

/// The text of some runs.
fn text(runs: &str) -> String {
    Regex::new(r"<w:t[^>]*>([^<]*)</w:t>")
        .unwrap()
        .captures_iter(runs)
        .map(|found| found[1].to_owned())
        .collect()
}

#[test]
fn every_cited_item_links_to_its_entry() {
    let bookmark =
        Regex::new(r#"<w:bookmarkStart w:id="\d+" w:name="([^"]+)"/>"#)
            .unwrap();
    for (style, items, note) in [
        (None, vec!["[1]", "[2]", "[3, p. 4]", "[1]"], "[3]"),
        (
            Some("apa"),
            vec!["Ua, 2001", "Ub, 2002", "Uc, 2003, p. 4", "Ua, 2001"],
            "Uc, 2003",
        ),
    ] {
        let parts = write(&cited(style));
        let bookmarks: BTreeSet<_> = bookmark
            .captures_iter(&parts.document)
            .map(|found| found[1].to_owned())
            .collect();
        let links: Vec<_> = anchors(&parts.document)
            .into_iter()
            .filter(|(anchor, _)| anchor != "_refs")
            .collect();
        let texts: Vec<_> = links.iter().map(|(_, runs)| text(runs)).collect();
        assert_eq!(texts, items, "{style:?}");
        for (anchor, runs) in &links {
            assert!(bookmarks.contains(anchor), "{anchor}");
            assert!(anchor.len() <= 40, "{anchor}");
            // The text's own look: no link style, colour or underline.
            assert!(!runs.contains("w:rStyle"), "{runs}");
            assert!(!runs.contains("<w:color"), "{runs}");
            assert!(!runs.contains("<w:u "), "{runs}");
        }
        // One bookmark per entry, around the entry's runs.
        let first = &entries(&parts.document)[0];
        assert!(first.contains(&format!("w:name=\"{}\"", links[0].0)));
        assert_eq!(links[0].0, links[3].0, "two citations of one entry");
        // A note's citation links to the entry in the document part.
        let noted = anchors(&parts.footnotes);
        let texts: Vec<_> = noted.iter().map(|(_, runs)| text(runs)).collect();
        assert_eq!(texts, [note], "{style:?}");
        assert_eq!(noted[0].0, links[2].0, "{style:?}");
        assert!(bookmarks.contains(&noted[0].0), "{style:?}");
    }
}
