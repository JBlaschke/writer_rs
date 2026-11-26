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

/// Syntax token colours (T113) and callout fills (T113) stay in the Word
/// styles; the palette's properties are written from the design.
#[test]
fn word_styles_name_only_syntax_colours_and_callout_fills() {
    const SYNTAX: [&str; 15] = [
        "007020", "008000", "06287E", "19177C", "4070A0", "40A070", "60A0B0",
        "666666", "7D9029", "880000", "902000", "BA2121", "BB6688", "BC7A00",
        "FF0000",
    ];
    const CALLOUT_FILLS: [&str; 6] =
        ["F6F8FA", "DDF4FF", "DAFBE1", "FBEFFF", "FFF8C5", "FFEBE9"];
    let styles = read("assets/docx/styles.xml");
    let style = Regex::new(r#"(?s)<w:style\b[^>]*>.*?</w:style>"#).unwrap();
    let id = Regex::new(r#"w:styleId="([^"]+)""#).unwrap();
    let colour = Regex::new(r#"(w:[A-Za-z]+)="([0-9A-Fa-f]{6})""#).unwrap();
    let mut syntax = BTreeSet::new();
    let mut fills = BTreeSet::new();
    for found in style.find_iter(&styles) {
        let id = &id.captures(found.as_str()).unwrap()[1];
        for captures in colour.captures_iter(found.as_str()) {
            let (attribute, value) = (&captures[1], &captures[2]);
            if id.ends_with("Tok") {
                syntax.insert(value.to_owned());
            } else if id.starts_with("Callout") && attribute == "w:fill" {
                fills.insert(value.to_owned());
            } else {
                panic!("{id} names {attribute}=\"{value}\"");
            }
        }
    }
    assert_eq!(syntax, SYNTAX.map(str::to_owned).into());
    assert_eq!(fills, CALLOUT_FILLS.map(str::to_owned).into());
    let outside = style.replace_all(&styles, "");
    assert!(!colour.is_match(&outside), "a colour outside the styles");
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
    assert_eq!(found, ALLOWED.map(str::to_owned).into());
}
