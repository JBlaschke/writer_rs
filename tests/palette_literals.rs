//! Colour literals outside the design (T111; R13 §3.4 M8, §4.2). Every
//! colour of the document's palette comes from `[design.colors]`; the
//! literals that remain are named here, with the task or reason that keeps
//! them (design.md §0.4's named exceptions).

use std::collections::BTreeSet;
use std::path::Path;

use regex::Regex;

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The `#rgb` and `#rrggbb` colours of a CSS or Typst source.
fn hexes(text: &str) -> Vec<String> {
    Regex::new(r"#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{3})\b")
        .unwrap()
        .find_iter(text)
        .map(|found| found.as_str().to_ascii_lowercase())
        .collect()
}

/// `text` without the block that opens with `opening` and its contents.
fn without_block(text: &str, opening: &str) -> String {
    let start = text.find(opening).unwrap_or_else(|| panic!("{opening}"));
    let mut depth = 0;
    for (offset, character) in text[start..].char_indices() {
        match character {
            '{' => depth += 1,
            '}' if depth == 1 => {
                let end = start + offset + 1;
                return format!("{}{}", &text[..start], &text[end..]);
            }
            '}' => depth -= 1,
            _ => {}
        }
    }
    panic!("unclosed {opening}")
}

/// The Word styles name no colour (T113): the palette's properties, the
/// syntax theme's token looks (C18) and the callout bars and fills (C24)
/// are written from the design.
#[test]
fn word_styles_name_no_colours() {
    let styles = read("assets/docx/styles.xml");
    let colour = Regex::new(r#"(w:[A-Za-z]+)="([0-9A-Fa-f]{6})""#).unwrap();
    let found: Vec<_> =
        colour.find_iter(&styles).map(|found| found.as_str()).collect();
    assert_eq!(found, Vec::<&str>::new());
}

/// Word's `Table` style names no rule, colour or inset (T114, R13 M10):
/// `[design.table]` writes its borders, margins and head row
/// (`paint_table`), so `styles.xml` keeps no table colour literal.
#[test]
fn the_word_table_style_names_no_rules() {
    let styles = read("assets/docx/styles.xml");
    let table = styles
        .lines()
        .find(|line| line.contains("w:styleId=\"Table\""))
        .unwrap();
    for property in ["w:tblBorders", "w:tblCellMar", "w:tblStylePr"] {
        assert!(!table.contains(property), "{property}: {table}");
    }
}

/// The theme's light colours are the design's tokens: only the dark
/// scheme's tokens and the 16 ANSI colours stay literal.
#[test]
fn the_theme_names_only_dark_tokens_and_ansi_colours() {
    let theme = read("assets/themes/default/styles/theme.css");
    let light = without_block(&theme, "@media (prefers-color-scheme: dark) {");
    assert_eq!(hexes(&light), Vec::<String>::new());
    assert_eq!(hexes(&theme).len(), 16, "the dark scheme's tokens");

    let notebook = read("assets/themes/default/styles/notebook.css");
    let ansi = Regex::new(
        r"\.ansi-[a-z]+(?:-intense)?-(?:fg|bg) \{ (?:background-)?color: #[0-9a-f]{6}; \}",
    )
    .unwrap();
    let rest = ansi.replace_all(&notebook, "");
    assert_eq!(hexes(&rest), Vec::<String>::new());
    let colours: BTreeSet<_> = hexes(&notebook).into_iter().collect();
    assert_eq!(colours.len(), 16, "{colours:?}");

    let print = read("assets/themes/default/styles/print.css");
    assert_eq!(hexes(&print), Vec::<String>::new());
    assert!(!print.contains("rgb("));
}

/// The Typst package reads its colours from the design; the template's
/// heading colour is a user's example (design.md §0.4).
#[test]
fn the_typst_package_names_no_colours() {
    let literal = Regex::new(r#"rgb\(\s*"|luma\(\s*\d|cmyk\(\s*\d"#).unwrap();
    for file in ["callout.typ", "cells.typ", "design.typ", "lib.typ"] {
        let source = read(&format!("assets/typst/writer-doc/{file}"));
        assert_eq!(hexes(&source), Vec::<String>::new(), "{file}");
        assert!(!literal.is_match(&source), "{file}");
    }
    let template = read("assets/typst/writer-doc/template.typ");
    assert_eq!(hexes(&template), ["#1a3a8a"]);
}

/// LaTeX defines every colour from the design (D22): no literal colour
/// and no mix of named colours behind a `writer…` name.
#[test]
fn the_latex_template_names_no_colours() {
    let template = read("assets/latex/writer-template.tex");
    let literal = Regex::new(r"\{HTML\}\{[0-9A-Fa-f]{6}\}").unwrap();
    assert!(!literal.is_match(&template));
    let named = Regex::new(r"\\colorlet\{[^}]+\}\{([^}]+)\}").unwrap();
    for captures in named.captures_iter(&template) {
        assert!(captures[1].starts_with("writer"), "{}", &captures[0]);
    }
    // The callout's back colour and title stay (T113): `white` is the only
    // named colour, in exactly these two places.
    assert_eq!(template.matches("white").count(), 2);
    assert!(template.contains("colback=writercalloutcurrent!5!white,"));
    assert!(template.contains("coltitle=white,"));
}

/// Literal colours in the Rust sources, outside their tests: only the
/// LaTeX syntax colours (T113) and serve mode's own pages.
#[test]
fn the_sources_name_only_allowed_colours() {
    const ALLOWED: [&str; 3] =
        ["src/latex/preamble.rs", "src/serve/pages.rs", "src/serve/server.rs"];
    let literal =
        Regex::new(r##""[0-9A-Fa-f]{6}"|#[0-9A-Fa-f]{6}\b|rgb\("#"##).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pending = vec![root.join("src")];
    let mut found = BTreeSet::new();
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            let code = source.split("#[cfg(test)]").next().unwrap();
            let relative = path.strip_prefix(root).unwrap();
            for line in code.lines() {
                if !line.trim_start().starts_with("//")
                    && literal.is_match(line)
                {
                    found.insert(relative.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    assert_eq!(found, BTreeSet::from(ALLOWED.map(str::to_owned)));
}

/// The Word parts of a build of `body` with `files` beside it, under
/// `config`: `word/styles.xml` and `word/footnotes.xml`.
fn word_parts(config: &str, body: &str, files: &[(&str, &str)]) -> [String; 2] {
    use std::io::{Cursor, Read};

    use writer::docx::{DocxOptions, Picture, Renderer};
    use writer::error::{Error, Result};
    use writer::ir::MathDialect;
    use writer::pipeline::{self, BuildOptions};

    struct NoRenderer;
    impl Renderer for NoRenderer {
        fn equation(
            &mut self, _: &str, _: MathDialect, _: bool,
        ) -> Result<Picture> {
            Err(Error::Other("no equations here".into()))
        }
        fn image(
            &mut self, _: &[u8], _: &str, _: Option<f64>, _: Option<&str>,
        ) -> Result<Picture> {
            Err(Error::Other("no images here".into()))
        }
        fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
            Err(Error::Other("no Typst math here".into()))
        }
    }

    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("writer.toml"), config).unwrap();
    for (name, contents) in files {
        std::fs::write(dir.path().join(name), contents).unwrap();
    }
    let input = dir.path().join("doc.md");
    std::fs::write(&input, body).unwrap();
    let prepared = pipeline::prepare(&BuildOptions::new(input)).unwrap();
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
    let mut archive = zip::ZipArchive::new(Cursor::new(&output.bytes)).unwrap();
    ["word/styles.xml", "word/footnotes.xml"].map(|name| {
        let mut xml = String::new();
        archive.by_name(name).unwrap().read_to_string(&mut xml).unwrap();
        xml
    })
}

/// The footnotes and the styles of the notes and the bibliography take
/// their colours from the palette (T115): with every token of layer 0's
/// palette replaced, `footnotes.xml` and `styles.xml` name none of layer
/// 0's colours, and the separator is the design's border colour (C49).
#[test]
fn word_notes_name_only_the_design_s_colours() {
    let palette = read("src/design/defaults/colors.toml");
    let token = Regex::new(r##"^(\w+)\s*=\s*"#([0-9a-f]{6})""##).unwrap();
    let mut config = String::new();
    let mut layer = BTreeSet::new();
    for (index, line) in palette.lines().enumerate() {
        if line.starts_with('[') {
            config.push_str(line);
            config.push('\n');
        } else if let Some(found) = token.captures(line) {
            layer.insert(found[2].to_ascii_uppercase());
            config.push_str(&format!("{} = \"#0a{index:02}b0\"\n", &found[1]));
        }
    }
    let colours =
        Regex::new(r#"w:(?:color|fill|val)="([0-9A-Fa-f]{6})""#).unwrap();
    let body = concat!(
        "Text[^1] [@a].\n\n",
        "[^1]: Note.\n\n    > A quote in a note.\n\n",
        "::: bibliography\n:::\n",
    );
    let config = format!(
        "{config}\n[markdown]\nreferences = true\n\n[references]\nbibliography = [\"refs.bib\"]\n"
    );
    let bib = "@book{a, author = {A, Anne}, title = {T}, year = {2001}}\n";
    let [styles, footnotes] = word_parts(&config, body, &[("refs.bib", bib)]);
    for (name, xml) in [("styles.xml", &styles), ("footnotes.xml", &footnotes)]
    {
        let found: Vec<_> = colours
            .captures_iter(xml)
            .map(|found| found[1].to_ascii_uppercase())
            .filter(|colour| layer.contains(colour))
            .collect();
        assert_eq!(found, Vec::<String>::new(), "{name}");
    }
    let border =
        palette.lines().position(|line| line.starts_with("border")).unwrap();
    assert!(footnotes.contains(&format!("w:color=\"0A{border:02}B0\"")));
}
