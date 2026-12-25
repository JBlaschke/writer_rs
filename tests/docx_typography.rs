//! Word's typography, direction, scripts, highlight and author lines
//! (T118): `[design.text]`'s switches in the document defaults and the
//! settings, a right-to-left language's paragraphs and tables, superscripts
//! and subscripts at the size of their text, and the author's id line.

use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};
use std::path::Path;

use serde_json::{Value, json};
use writer::assets::registry::AssetRegistry;
use writer::design::{Design, Domains, Layer, Origin, defaults, merge};
use writer::docx::{DocxOptions, Picture, Renderer, ValidateOptions, validate};
use writer::error::{Error, Result};
use writer::ir::MathDialect;
use writer::pipeline::{self, BuildOptions};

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
        Err(Error::Other("no body images in this fixture".into()))
    }
    fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
        Err(Error::Other("no equations in this fixture".into()))
    }
}

/// The XML parts of a package.
fn parts(bytes: &[u8]) -> BTreeMap<String, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut parts = BTreeMap::new();
    for index in 0..archive.len() {
        let mut part = archive.by_index(index).unwrap();
        let name = part.name().unwrap().into_owned();
        let mut text = String::new();
        if part.read_to_string(&mut text).is_ok() {
            parts.insert(name, text);
        }
    }
    parts
}

/// `source`, saved as `name` beside `config` as its writer.toml, built
/// to Word as the pipeline builds it, with `reference` if given.
fn build_with(
    name: &str, source: &str, config: &str, reference: Option<&Path>,
) -> BTreeMap<String, String> {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join(name);
    std::fs::write(&input, source).unwrap();
    std::fs::write(dir.path().join("writer.toml"), config).unwrap();
    let prepared = pipeline::prepare(&BuildOptions::new(&input)).unwrap();
    let output = writer::docx::write(
        &prepared.document,
        &AssetRegistry::new(),
        &mut NoRenderer,
        &DocxOptions {
            design: &prepared.design,
            config: &prepared.config,
            reference,
            source_date_epoch: Some("0".into()),
            all_styles: false,
        },
    )
    .unwrap();
    let options = ValidateOptions { builtin_styles: reference.is_none() };
    let violations = validate(&output.bytes, &options);
    assert!(violations.is_empty(), "{violations:#?}");
    parts(&output.bytes)
}

fn build(markdown: &str, config: &str) -> BTreeMap<String, String> {
    build_with("doc.md", markdown, config, None)
}

/// The text of `xml` between the first `start` and the `end` after it.
fn between<'a>(xml: &'a str, start: &str, end: &str) -> &'a str {
    let tail = xml.split_once(start).unwrap_or_else(|| panic!("{start}")).1;
    tail.split_once(end).unwrap_or_else(|| panic!("{end}")).0
}

/// The run whose text holds `text`.
fn run<'a>(xml: &'a str, text: &str) -> &'a str {
    xml.split("<w:r>")
        .skip(1)
        .map(|tail| tail.split("</w:r>").next().unwrap())
        .find(|part| part.contains(text))
        .unwrap_or_else(|| panic!("missing run containing {text:?}"))
}

/// The paragraph whose text holds `text`.
fn paragraph<'a>(xml: &'a str, text: &str) -> &'a str {
    xml.split("<w:p>")
        .skip(1)
        .map(|tail| tail.split("</w:p>").next().unwrap())
        .find(|part| part.contains(text))
        .unwrap_or_else(|| panic!("missing paragraph containing {text:?}"))
}

/// The definition of the style `id`.
fn style<'a>(styles: &'a str, id: &str) -> &'a str {
    let start = format!("w:styleId=\"{id}\"");
    between(styles, &start, "</w:style>")
}

const DOCUMENT: &str = "# Heading\n\nBody text.\n";

/// T118: the text keys reach Word's document defaults and settings, each
/// written explicitly; `w14` is bound and ignorable for older readers.
#[test]
fn text_keys_reach_document_defaults_and_settings() {
    let parts = build(DOCUMENT, "");
    let styles = &parts["word/styles.xml"];
    let root = between(styles, "<w:styles", ">");
    for binding in [
        r#"xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml""#,
        r#"xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006""#,
        r#"mc:Ignorable="w14""#,
    ] {
        assert!(root.contains(binding), "{binding}: {root}");
    }
    let runs = between(styles, "<w:rPrDefault>", "</w:rPrDefault>");
    assert!(runs.contains(
        r#"<w:color w:val="23262B"/><w:kern w:val="2"/><w:sz w:val="22"/>"#
    ));
    assert!(runs.ends_with(
        r#"<w:lang w:val="en-US"/><w14:ligatures w14:val="standardContextual"/></w:rPr>"#
    ));
    let paragraphs = between(styles, "<w:pPrDefault>", "</w:pPrDefault>");
    assert!(paragraphs.starts_with("<w:pPr><w:widowControl/><w:spacing "));
    let settings = &parts["word/settings.xml"];
    assert!(settings.contains(
        r#"<w:defaultTabStop w:val="720"/><w:autoHyphenation w:val="false"/>"#
    ));
    // Code never hyphenates (D60).
    let code = style(styles, "SourceCode");
    assert!(
        code.contains("<w:suppressAutoHyphens/><w:wordWrap w:val=\"off\"/>")
    );

    let config = "[design.text]\nhyphenate = true\nkerning = false\n\
                  ligatures = false\nwidows = 1\norphans = 1\n";
    let parts = build(DOCUMENT, config);
    let styles = &parts["word/styles.xml"];
    let defaults = between(styles, "<w:docDefaults>", "</w:docDefaults>");
    assert!(!defaults.contains("w:kern"), "{defaults}");
    assert!(!defaults.contains("w14:ligatures"), "{defaults}");
    assert!(defaults.contains(r#"<w:pPr><w:widowControl w:val="0"/>"#));
    assert!(
        parts["word/settings.xml"]
            .contains(r#"<w:autoHyphenation w:val="true"/>"#)
    );

    // One key at 2 keeps Word's one switch on (D59, exception 46).
    let parts = build(DOCUMENT, "[design.text]\nwidows = 1\norphans = 2\n");
    let defaults =
        between(&parts["word/styles.xml"], "<w:pPrDefault>", "</w:pPr>");
    assert!(defaults.starts_with("<w:pPr><w:widowControl/>"), "{defaults}");
}

/// D61: a right-to-left language turns the default paragraph and every
/// table and names the complex scripts' language; code stays left to
/// right, and no style turns runs with `w:rtl`. A left-to-right language
/// gets none of it.
#[test]
fn right_to_left_language_turns_paragraphs_and_tables() {
    let source = |lang: &str| {
        format!(
            "---\nlang: {lang}\n---\n\nText.\n\n\
             | A | B |\n|---|---|\n| 1 | 2 |\n\n\
             ```python\nprint(1)\n```\n\n$$x = 1$$ {{#eq:one}}\n"
        )
    };
    let parts = build(&source("ar"), "");
    let styles = &parts["word/styles.xml"];
    let document = &parts["word/document.xml"];
    let defaults = between(styles, "<w:docDefaults>", "</w:docDefaults>");
    assert!(defaults.contains(r#"<w:lang w:val="ar" w:bidi="ar"/>"#));
    assert!(defaults.contains("<w:widowControl/><w:bidi/><w:spacing "));
    assert!(!styles.contains("<w:rtl"), "{defaults}");
    assert!(
        style(styles, "SourceCode").contains(
            r#"<w:suppressAutoHyphens/><w:wordWrap w:val="off"/><w:bidi w:val="0"/>"#
        )
    );
    // The data table and the numbered equation's table.
    let tables: Vec<_> = document
        .split("<w:tblPr>")
        .skip(1)
        .map(|tail| tail.split_once("</w:tblPr>").unwrap().0)
        .collect();
    assert_eq!(tables.len(), 2);
    for table in tables {
        let style = table.split_once("/>").unwrap().0;
        assert!(style.starts_with("<w:tblStyle "), "{table}");
        let rest = &table[style.len() + 2..];
        assert!(rest.starts_with("<w:bidiVisual/>"), "{table}");
    }

    let parts = build(&source("de"), "");
    let styles = &parts["word/styles.xml"];
    // Word hyphenates German only under a region (T118's Word record).
    assert!(styles.contains(r#"<w:lang w:val="de-DE"/>"#));
    assert!(!styles.contains("w:bidi"), "{styles}");
    assert!(!parts["word/document.xml"].contains("w:bidiVisual"));
}

/// A Markdown column's alignment is a physical side in every format (D62):
/// the PDF's `left` and `right` and HTML's `text-align`. Word reads a
/// cell's `w:jc` as start and end under the default paragraph's `w:bidi`,
/// so a right-to-left document swaps them; a column without an alignment
/// keeps its style's start.
#[test]
fn right_to_left_table_columns_keep_their_physical_sides() {
    let source = |lang: &str| {
        format!(
            "---\nlang: {lang}\n---\n\n\
             | CA | CB | CC | CD |\n|:---|:---:|---:|---|\n\
             | CA1 | CB1 | CC1 | CD1 |\n"
        )
    };
    let sides = |lang: &str| {
        let parts = build(&source(lang), "");
        let document = &parts["word/document.xml"];
        ["CA1", "CB1", "CC1", "CD1"].map(|cell| {
            let cell = paragraph(document, cell);
            cell.split_once("<w:jc w:val=\"")
                .map(|(_, rest)| rest.split_once('"').unwrap().0.to_owned())
        })
    };
    let side = |value: &str| Some(value.to_owned());
    assert_eq!(
        sides("ar"),
        [side("right"), side("center"), side("left"), None]
    );
    assert_eq!(
        sides("en"),
        [side("left"), side("center"), side("right"), None]
    );
}

/// T118's Word record: Word orders a right-to-left document's words by the
/// runs' `w:rtl`, so the Arabic pieces get it, the neutrals between Latin
/// words stay Latin and inline code stays Latin whole; the quote and
/// callout bars move to `w:pBdr`'s right, which Word draws where it says;
/// and the furniture is written mirrored, so that it stays where the PDF
/// puts it (D38): the header's `w:jc` swapped, the footer's right column
/// before the tab.
#[test]
fn right_to_left_runs_bars_and_furniture() {
    let source = "---\nlang: ar\n---\n\n\
                  نص HTML/PDF/Word و `f(x);` نص.\n\n> اقتباس نص\n>\n\
                  > ### بند\n\n::: note\nملاحظة\n:::\n";
    let config = "[design.page.header]\nlines = [\"رأس HDR\"]\n\
                  align = \"left\"\n[design.page.footer]\n\
                  lines = [\"تذييل FL\"]\nright_lines = [\"يمين FR\"]\n";
    let parts = build(source, config);
    let rtl = |text: &str| {
        format!(
            "<w:r><w:rPr><w:rtl/></w:rPr><w:t xml:space=\"preserve\">{text}</w:t></w:r>"
        )
    };
    let document = &parts["word/document.xml"];
    let text = paragraph(document, "HTML/PDF/Word");
    let code = concat!(
        "<w:r><w:rPr><w:rStyle w:val=\"VerbatimChar\"/></w:rPr>",
        "<w:t xml:space=\"preserve\">f(x);</w:t></w:r>",
    );
    let expected = [
        rtl("نص "),
        "<w:r><w:t xml:space=\"preserve\">HTML/PDF/Word</w:t></w:r>".into(),
        rtl(" و "),
        code.into(),
        rtl(" نص."),
    ]
    .concat();
    assert!(text.ends_with(&expected), "{text}");
    assert!(paragraph(document, "اقتباس").ends_with(&rtl("اقتباس نص")));

    // A heading in the quote carries the quote's bar as its own.
    let item = paragraph(document, "بند");
    assert!(item.contains("<w:pBdr><w:right "), "{item}");
    let styles = &parts["word/styles.xml"];
    for id in ["BlockText", "Callout", "CalloutNote"] {
        let bar = between(style(styles, id), "<w:pBdr>", "</w:pBdr>");
        assert!(bar.starts_with("<w:right "), "{id}: {bar}");
    }

    let header = &parts["word/header1.xml"];
    assert!(header.contains(r#"<w:jc w:val="right"/>"#), "{header}");
    let footer = &parts["word/footer1.xml"];
    assert!(footer.contains(r#"<w:jc w:val="left"/>"#), "{footer}");
    let (right, left) = footer.split_once("<w:tab/>").unwrap();
    assert!(right.contains("يمين") && !right.contains("تذييل"), "{footer}");
    assert!(left.contains("تذييل"), "{footer}");

    // A left-to-right document keeps its runs, bars and furniture.
    let parts = build(&source.replace("lang: ar", "lang: en"), config);
    assert!(!parts["word/document.xml"].contains("<w:rtl"));
    let bar = style(&parts["word/styles.xml"], "BlockText");
    assert!(bar.contains("<w:pBdr><w:left "), "{bar}");
    let item = paragraph(&parts["word/document.xml"], "بند");
    assert!(item.contains("<w:pBdr><w:left "), "{item}");
    assert!(parts["word/header1.xml"].contains(r#"<w:jc w:val="left"/>"#));
    let footer = &parts["word/footer1.xml"];
    let (left, _) = footer.split_once("<w:tab/>").unwrap();
    assert!(left.contains("تذييل") && !left.contains("يمين"), "{footer}");
}

/// T118's Word record: Word hyphenates inline code unless it is
/// `w:noProof`, and a justified document would justify a wrapped code
/// line, so Source Code keeps its start, as the PDF's raw and HTML's `pre`.
#[test]
fn code_never_hyphenates_nor_justifies() {
    let source = "Text with `code`.\n\n```python\nprint(1)\n```\n";
    let parts = build(source, "");
    let styles = &parts["word/styles.xml"];
    assert!(style(styles, "VerbatimChar").contains("<w:noProof/>"));
    assert!(!style(styles, "SourceCode").contains("<w:jc "));
    let parts = build(source, "[design.text]\njustify = true\n");
    let styles = &parts["word/styles.xml"];
    let code = style(styles, "SourceCode");
    assert!(code.contains(r#"<w:jc w:val="left"/>"#), "{code}");
    let defaults = between(styles, "<w:pPrDefault>", "</w:pPrDefault>");
    assert!(defaults.contains(r#"<w:jc w:val="both"/>"#), "{defaults}");
}

/// D65, C102: a link never hyphenates in Word: the Hyperlink style keeps
/// its text whole beside its colour and underline, and so does the title
/// block's email, which has no Hyperlink style; a contents entry's
/// paragraph style suppresses hyphenation, whatever the design.
#[test]
fn links_emails_and_contents_entries_never_hyphenate() {
    let markdown = concat!(
        "---\ntitle: Links\nauthors:\n  - name: Ada\n",
        "    email: ada@example.org\n---\n\n",
        "# Section\n\nSee [the site](https://example.org).\n",
    );
    for config in [
        "[document]\ntoc = true\n",
        "[document]\ntoc = true\n\n[design.text]\nhyphenate = true\n",
    ] {
        let parts = build(markdown, config);
        let styles = &parts["word/styles.xml"];
        let hyperlink = style(styles, "Hyperlink");
        assert!(
            hyperlink.contains("<w:rPr><w:noProof/><w:color "),
            "{hyperlink}"
        );
        assert!(hyperlink.contains("<w:u w:val=\"single\"/>"), "{hyperlink}");
        let document = &parts["word/document.xml"];
        let email = run(document, "ada@example.org");
        assert!(email.contains("<w:noProof/>"), "{email}");
        assert!(!email.contains("Hyperlink"), "{email}");
        let entry = style(styles, "TOC1");
        assert!(entry.contains("<w:suppressAutoHyphens/>"), "{entry}");
        assert!(document.contains("<w:pStyle w:val=\"TOC1\"/>"));
    }
}

/// D64, C103: under justified text Heading 1-6 and toc 1-6 are aligned
/// left, the start under `w:bidi`, unless the design aligns the style
/// itself (C110); text that is not justified leaves them as they were.
#[test]
fn headings_and_contents_entries_stay_ragged_under_justify() {
    let markdown = "# One\n\n## Two\n\nBody text.\n";
    let toc = "[document]\ntoc = true\n\n";
    let parts = build(
        markdown,
        &format!(
            "{toc}[design.text]\njustify = true\n\n\
             [design.styles.\"Heading 2\"]\nalign = \"center\"\n"
        ),
    );
    let styles = &parts["word/styles.xml"];
    let left = r#"<w:jc w:val="left"/>"#;
    for id in ["Heading1", "Heading3", "TOC1", "TOC2"] {
        let style = style(styles, id);
        assert!(style.contains(left), "{id}: {style}");
    }
    let centred = style(styles, "Heading2");
    assert!(centred.contains(r#"<w:jc w:val="center"/>"#), "{centred}");
    let defaults = between(styles, "<w:pPrDefault>", "</w:pPrDefault>");
    assert!(defaults.contains(r#"<w:jc w:val="both"/>"#), "{defaults}");

    let parts = build(markdown, toc);
    let styles = &parts["word/styles.xml"];
    for id in ["Heading1", "Heading2", "TOC1"] {
        assert!(!style(styles, id).contains("<w:jc "), "{id}");
    }
}

/// D54: a superscript or a subscript takes `text.script_size` of the text
/// around it and moves by `text.superscript_raise` or
/// `text.subscript_lower` of that text, in half-points, never Word's
/// `w:vertAlign`.
#[test]
fn scripts_take_size_and_position_from_their_text() {
    let markdown = "# Head x^hup^ y~hdown~\n\n## Two x^tup^ y~tdown~\n\n\
                    ### Three x^rup^ y~rdown~\n\n\
                    Body x^bup^ y~bdown~.[^1]\n\n\
                    | A x^cup^ | B y~cdown~ |\n|---|---|\n| 1 | 2 |\n\n\
                    [^1]: Note x^nup^ y~ndown~.\n";
    let config = "[markdown]\nsuperscript = true\nsubscript = true\n";
    let parts = build(markdown, config);
    let document = &parts["word/document.xml"];
    let notes = &parts["word/footnotes.xml"];
    let script = |size: u32, position: i32| {
        format!(
            "<w:rPr><w:position w:val=\"{position}\"/><w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/></w:rPr>"
        )
    };
    for (xml, text, size, position) in [
        (document, "hup", 27, 10),
        (document, "hdown", 27, -6),
        (document, "tup", 21, 8),
        (document, "tdown", 21, -5),
        (document, "rup", 17, 7),
        (document, "rdown", 17, -4),
        (document, "bup", 14, 6),
        (document, "bdown", 14, -3),
        (document, "cup", 14, 6),
        (document, "cdown", 14, -3),
        (notes, "nup", 13, 5),
        (notes, "ndown", 13, -3),
    ] {
        let expected = script(size, position);
        assert!(run(xml, text).starts_with(&expected), "{text}: {expected}");
    }
    assert!(!document.contains("w:vertAlign"));
    assert!(!notes.contains("w:vertAlign"));
}

/// D55: a highlight is run shading in `colors.highlight`.
#[test]
fn highlight_is_run_shading() {
    let source = "#import \"@writer/doc:0.7.0\": *\n\
                  #show: writer-doc.with(title: \"Highlight\", toc: false)\n\n\
                  Text with #highlight[marked words].\n";
    let parts = build_with("doc.typ", source, "", None);
    let marked = run(&parts["word/document.xml"], "marked words");
    assert!(marked.starts_with(
        r#"<w:rPr><w:shd w:val="clear" w:color="auto" w:fill="FFF0B3"/></w:rPr>"#
    ));
}

/// D57: the author's id is plain text on a line of its own in the contact
/// look, and the paragraph mark takes that look when only an id follows
/// the name.
#[test]
fn author_id_has_its_own_line_and_mark() {
    let markdown = "---\ntitle: Ids\nauthors:\n  - name: Only Id\n    \
                    id: 0000-0002-1825-0097\n  - name: All Lines\n    \
                    affiliation: Somewhere\n    email: all@example.org\n    \
                    id: https://orcid.org/0000-0001-5109-3700\n---\n\nText.\n";
    let parts = build(markdown, "");
    let document = &parts["word/document.xml"];
    let contact = r#"<w:rPr><w:color w:val="5C626D"/><w:sz w:val="20"/><w:szCs w:val="20"/></w:rPr>"#;
    let only = paragraph(document, "Only Id");
    assert!(only.contains(&format!("{contact}</w:pPr>")), "{only}");
    assert!(only.ends_with(&format!(
        "<w:br/></w:r><w:r>{contact}<w:t xml:space=\"preserve\">0000-0002-1825-0097</w:t></w:r>"
    )));
    assert_eq!(only.matches("<w:br/>").count(), 1);
    let all = paragraph(document, "All Lines");
    assert_eq!(all.matches("<w:br/>").count(), 3);
    assert!(all.ends_with(&format!(
        "<w:r>{contact}<w:br/></w:r><w:r>{contact}<w:t xml:space=\"preserve\">https://orcid.org/0000-0001-5109-3700</w:t></w:r>"
    )));
    assert!(!all.contains("orcid.org/0000-0001-5109-3700\"/>"));
}

/// writer's ejected reference document with `<w:autoHyphenation/>` in its
/// settings, as a user's reference may have.
fn hyphenated_reference(path: &Path) {
    let bytes = writer::docx::custom_style::reference_docx().unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for index in 0..archive.len() {
        let mut part = archive.by_index(index).unwrap();
        let name = part.name().unwrap().into_owned();
        let mut data = Vec::new();
        part.read_to_end(&mut data).unwrap();
        if name == "word/settings.xml" {
            let xml = String::from_utf8(data).unwrap();
            assert!(!xml.contains("w:autoHyphenation"), "{xml}");
            let tab = r#"<w:defaultTabStop w:val="720"/>"#;
            data = xml
                .replacen(tab, &format!("{tab}<w:autoHyphenation/>"), 1)
                .into_bytes();
        }
        zip.start_file(name, options).unwrap();
        zip.write_all(&data).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    std::fs::write(path, bytes).unwrap();
}

/// C85: a reference document's own automatic hyphenation wins, and
/// `writer check` says so when the user set `text.hyphenate`.
#[test]
fn reference_hyphenation_wins_and_check_reports_it() {
    use writer::check::design::docx_shadowed;
    let dir = tempfile::tempdir().unwrap();
    let reference = dir.path().join("reference.docx");
    hyphenated_reference(&reference);
    let parts = build_with("doc.md", DOCUMENT, "", Some(&reference));
    let settings = &parts["word/settings.xml"];
    assert_eq!(settings.matches("w:autoHyphenation").count(), 1);
    assert!(settings.contains("<w:autoHyphenation/>"), "{settings}");

    let design = |user: Value| -> Design {
        merge(&[
            defaults::layer(Domains::ALL),
            Layer {
                table: user.as_object().unwrap().clone(),
                base_dir: Path::new("/"),
                origin: Origin::FrontMatter,
            },
        ])
        .unwrap()
    };
    let message = |design: &Design, path: &Path| {
        docx_shadowed(design, path)
            .into_iter()
            .map(|note| note.message)
            .collect::<Vec<_>>()
            .join("\n")
    };
    let hyphenate = design(json!({"text": {"hyphenate": true}}));
    assert!(message(&hyphenate, &reference).contains("hyphenation"));
    // Layer 0's value alone shadows nothing the user declared.
    let other = design(json!({"colors": {"accent": "#112233"}}));
    assert!(!message(&other, &reference).contains("hyphenation"));
    // writer's ejected reference sets none, so the key holds.
    let ejected = dir.path().join("ejected.docx");
    let bytes = writer::docx::custom_style::reference_docx().unwrap();
    std::fs::write(&ejected, bytes).unwrap();
    assert!(!message(&hyphenate, &ejected).contains("hyphenation"));
}
