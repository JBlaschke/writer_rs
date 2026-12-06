//! Colour and length literals outside the design (T121; R13 §6.2).
//!
//! writer's built-in design, layer 0 (`src/design/defaults/*.toml`), is
//! the one source of the values a document is drawn with, and every format
//! takes its colours and lengths from the resolved design (design.md §0.4).
//! This test scans each backend's presentational code and assets for colour
//! and length literals and fails on any that the backend's allowlist does
//! not name, at the count the allowlist gives: a new literal fails, and so
//! does another copy of an allowed one.
//!
//! A failure names the file, the line and the literal. Take the value from
//! `[design]` (a key in the defaults, added if none exists), or add a row to
//! the backend's allowlist under a comment that says why the literal stays:
//! - an R12 constant (design.md §0.3);
//! - an exception of design.md §0.4, by number, or its "Colour literals that
//!   stay";
//! - a fallback for a design built without layer 0;
//! - a unit conversion;
//! - structure: a carrier, an epsilon, a grid track, a message's example;
//! - a spec constant: one value the spec fixes for every format, with no key
//!   (the choice that fixed it, Cnn);
//! - `open:` and what would settle it, for a literal its owner decides.
//!
//! What counts as a literal, after comments are blanked:
//! - a length: a number with a CSS, Typst or TeX unit, in any case, or a
//!   percentage. Not zero, not an unsigned `100%` (a full extent), and not
//!   a unit of one beside `*` or `/` (`size * 1pt`, a design number's
//!   conversion);
//! - a bare decimal in CSS, Typst code, TeX and Rust strings, and a float in
//!   Rust code that is not a unit factor ([`UNIT_FACTORS`]) or is the whole
//!   argument of `Pt(..)`. In a Rust string `{x:.2}` is a `format!`
//!   argument, but a lone `{` after a selector's last character, or an even
//!   run of `{`, is CSS (`.dim{opacity:.7}`);
//! - a `#rgb` hex colour, a colour function with a literal first argument
//!   (`rgb(1,2,3)`, `rgb("#1a3a8a")`, `luma(40)`, in any case), a named
//!   colour (any of CSS's 148 and Typst's `eastern`, in any case; in CSS
//!   only in a declaration's value, in TeX only where a colour goes), a
//!   TeX colour model (`{HTML}{336699}`) or mix (`!5`), a Rust string of
//!   six hex digits and a Rust `Color([..])` of numbers;
//! - in Word XML, a non-zero length attribute (`w:after`, `w:sz`, `w:val`
//!   of `w:sz`, ...) and a colour attribute other than `auto`, keyed by
//!   element and attribute (`w:spacing w:after=120`); in Word's Rust, also
//!   a `("w:after", "160")` pair on one line and, outside [`NO_LAYOUT`]'s
//!   files, every integer from 10 up that is not a unit factor beside `*`,
//!   `/` or `%` and not inside an integer `const` or `Color(..)` (Word's
//!   twips, half points and eighths are integers);
//! - in any Rust code, an integer `const` that is not an EMU factor
//!   ([`EMU_FACTORS`]).
//!
//! `currentColor`, `transparent` and Word's `auto` are keywords, not
//! literals. Not seen: integers below 10 in Word's Rust code, integers in
//! other backends' Rust code but their `const`s, a float equal to a unit
//! factor, a number string on another line than its attribute, a number
//! that `format!` joins to a unit, a TeX length with a space before its
//! unit, named colours inside Typst strings, JavaScript, and code after a
//! Rust file's first column-0 `#[cfg(test)]` (only test modules may follow
//! it: [`code_part`] checks that).
//! `tests/palette_literals.rs` checks the palette's colours by meaning (the
//! dark tokens, the ANSI colours, Word's styles); this test is the complete
//! list.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

/// Literals in a scanned text: each one's byte offset and key, the literal
/// as an allowlist row names it.
type Found = Vec<(usize, String)>;

/// How a file, or the string literals of a Rust file, is scanned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A stylesheet.
    Css,
    /// An HTML template: lengths and colours, and CSS in `style` attributes.
    Template,
    /// Typst source.
    Typst,
    /// TeX, or the minijinja TeX template.
    Tex,
    /// Word XML.
    Xml,
    /// Text with no markup of its own (Rust messages and keys).
    Plain,
}

/// A set of scanned files: every file under a directory, or one file,
/// whose path ends with a suffix, scanned as a kind (a Rust file's string
/// literals as that kind).
type Set = (&'static str, &'static str, Kind);

/// An allowlist row: a file, a literal's key, and how often it may appear.
type Row = (&'static str, &'static str, usize);

/// Floats in Rust code that convert units or round, not values: points to
/// twips (20), half points (2) and eighths (8), EMU (635, 9 525, 12 700,
/// 36 000, 360 000, 914 400), inches (72, 25.4, 2.54, 0.0254), percent
/// (100) and decimal places (10, 1 000, 10 000, 100 000).
const UNIT_FACTORS: [f64; 19] = [
    1.0, 2.0, 8.0, 10.0, 20.0, 72.0, 100.0, 635.0, 1000.0, 9525.0, 10_000.0,
    12_700.0, 36_000.0, 100_000.0, 360_000.0, 914_400.0, 25.4, 2.54, 0.0254,
];

/// Integer constants that convert to EMU, not values: per twip, pixel,
/// point, millimetre, centimetre and inch. Any other integer `const` is a
/// literal (Word's twips, half points and eighths are integers).
const EMU_FACTORS: [f64; 6] =
    [635.0, 9525.0, 12_700.0, 36_000.0, 360_000.0, 914_400.0];

/// Word XML attributes whose number is a length (by local name).
const XML_LENGTHS: [&str; 31] = [
    "before", "after", "line", "beforeLines", "afterLines", "left", "right",
    "start", "end", "hanging", "firstLine", "top", "bottom", "header",
    "footer", "gutter", "space", "sz", "w", "h", "pos", "hSpace", "vSpace",
    "x", "y", "cx", "cy", "distT", "distB", "distL", "distR",
];

/// Word XML elements whose `w:val` or `m:val` is a length.
const XML_LENGTH_ELEMENTS: [&str; 14] = [
    "w:sz", "w:szCs", "w:kern", "w:position", "w:spacing", "w:defaultTabStop",
    "w:trHeight", "m:wrapIndent", "m:lMargin", "m:rMargin", "m:preSp",
    "m:postSp", "m:interSp", "m:intraSp",
];

static LENGTH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(-?)(\d[\d_]*(?:\.\d+)?|\.\d+)",
        r"(vmin|vmax|rem|rlh|px|pt|pc|bp|mm|cm|in|em|ex|ch|lh|vw|vh|fr|dd",
        r"|cc|sp|mu|%)",
    ))
    .unwrap()
});
static DECIMAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d[\d_]*\.\d[\d_]*|\.\d+").unwrap());
static FLOAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\d[\d_]*\.\d[\d_]*(?:[eE][+-]?\d+)?").unwrap()
});
static INTEGER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d[\d_]*").unwrap());
static HEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})").unwrap()
});
static CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(?:rgba?|hsla?|hwb|oklab|oklch|lab|lch|luma|cmyk|color\.hsl",
        r"|color\.hsv|color\.linear-rgb)\(\s*[-+.\d#\x22]",
    ))
    .unwrap()
});
/// CSS's 148 named colours, which hold xcolor's base names and every Typst
/// name but `eastern`, and `eastern` too, in any case. A whole name wins
/// over a shorter one inside it (`orangered`, `darkblue`).
static NAMED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b(?:aliceblue|antiquewhite|aqua|aquamarine|azure|beige|bisque",
        r"|black|blanchedalmond|blue|blueviolet|brown|burlywood|cadetblue",
        r"|chartreuse|chocolate|coral|cornflowerblue|cornsilk|crimson|cyan",
        r"|darkblue|darkcyan|darkgoldenrod|darkgray|darkgreen|darkgrey",
        r"|darkkhaki|darkmagenta|darkolivegreen|darkorange|darkorchid|darkred",
        r"|darksalmon|darkseagreen|darkslateblue|darkslategray|darkslategrey",
        r"|darkturquoise|darkviolet|deeppink|deepskyblue|dimgray|dimgrey",
        r"|dodgerblue|firebrick|floralwhite|forestgreen|fuchsia|gainsboro",
        r"|ghostwhite|gold|goldenrod|gray|green|greenyellow|grey|honeydew",
        r"|hotpink|indianred|indigo|ivory|khaki|lavender|lavenderblush",
        r"|lawngreen|lemonchiffon|lightblue|lightcoral|lightcyan",
        r"|lightgoldenrodyellow|lightgray|lightgreen|lightgrey|lightpink",
        r"|lightsalmon|lightseagreen|lightskyblue|lightslategray",
        r"|lightslategrey|lightsteelblue|lightyellow|lime|limegreen|linen",
        r"|magenta|maroon|mediumaquamarine|mediumblue|mediumorchid",
        r"|mediumpurple|mediumseagreen|mediumslateblue|mediumspringgreen",
        r"|mediumturquoise|mediumvioletred|midnightblue|mintcream|mistyrose",
        r"|moccasin|navajowhite|navy|oldlace|olive|olivedrab|orange|orangered",
        r"|orchid|palegoldenrod|palegreen|paleturquoise|palevioletred",
        r"|papayawhip|peachpuff|peru|pink|plum|powderblue|purple|rebeccapurple",
        r"|red|rosybrown|royalblue|saddlebrown|salmon|sandybrown|seagreen",
        r"|seashell|sienna|silver|skyblue|slateblue|slategray|slategrey|snow",
        r"|springgreen|steelblue|tan|teal|thistle|tomato|turquoise|violet",
        r"|wheat|white|whitesmoke|yellow|yellowgreen|eastern)\b",
    ))
    .unwrap()
});
static TEX_RELATIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(-?)(\d+(?:\.\d+)?|\.\d+)\\(linewidth|textwidth|textheight",
        r"|columnwidth|paperwidth|paperheight|hsize|vsize|baselineskip",
        r"|tabcolsep)",
    ))
    .unwrap()
});
static TEX_MODEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"[\[{](?:HTML|rgb|RGB|cmyk|gray|Gray|hsb)[\]}]",
        r"\{[0-9A-Fa-f.][0-9A-Fa-f.,\s]*\}",
    ))
    .unwrap()
});
static TEX_MIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"!(\d+)").unwrap());
static TEX_TEMPLATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\#\{[^}]*\}|\\(?:VAR|BLOCK)\{[^}]*\}").unwrap()
});
static CSS_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/").unwrap());
static MARKUP_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->|\{#.*?#\}").unwrap());
static STYLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"style="([^"]*)""#).unwrap());
static FORMAT_SPEC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\{[A-Za-z0-9_]*:(?:.?[<^>])?[+-]?#?0?\d*(?:\.\d+)?[?xXoebE]?\}",
    )
    .unwrap()
});
static XML_ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"([A-Za-z0-9]+:[A-Za-z0-9]+|cx|cy|val|dist[TBLR])="([^"]*)""#)
        .unwrap()
});
static XML_ELEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^<([A-Za-z0-9]+:[A-Za-z0-9]+)").unwrap());
static XML_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[wm]:[A-Za-z]+$").unwrap());
static NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^-?\d+(?:\.\d+)?$").unwrap());
static SIX_HEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9A-Fa-f]{6}$").unwrap());
static COLOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bColor\(\s*\[[0-9_;,\s]*\]\s*\)").unwrap());
static CONST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?m)^\s*(?:pub(?:\([a-z]+\))?\s+)?const\s+[A-Z_0-9]+\s*:\s*",
        r"(?:u8|u16|u32|u64|usize|i32|i64)\s*=\s*(\d[\d_]*)\s*;",
    ))
    .unwrap()
});
static TEST_MODULE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:pub(?:\([a-z]+\))?\s+)?mod\s+\w+\s*(?:\{|;)$").unwrap()
});

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The files of a set, as paths from the repository's root, sorted.
fn files(root: &str, suffix: &str) -> Vec<String> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found: Vec<String> = walkdir::WalkDir::new(base.join(root))
        .into_iter()
        .map(Result::unwrap)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            let path = entry.path().strip_prefix(base).unwrap();
            path.to_string_lossy().replace('\\', "/")
        })
        .filter(|path| path.ends_with(suffix))
        .collect();
    found.sort();
    found
}

/// Line starts, for an offset's 1-based line.
struct Lines(Vec<usize>);

impl Lines {
    fn new(text: &str) -> Self {
        let starts = text.match_indices('\n').map(|(index, _)| index + 1);
        Self(std::iter::once(0).chain(starts).collect())
    }

    fn line(&self, offset: usize) -> usize {
        self.0.partition_point(|&start| start <= offset)
    }
}

/// `text` with each range's characters, other than newlines, made spaces:
/// offsets and lines stay the source's.
fn blanked(
    text: &str, ranges: impl IntoIterator<Item = Range<usize>>,
) -> String {
    let mut bytes = text.as_bytes().to_vec();
    for range in ranges {
        for byte in &mut bytes[range] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    }
    String::from_utf8(bytes).unwrap()
}

fn before(text: &str, offset: usize) -> Option<char> {
    text[..offset].chars().next_back()
}

fn after(text: &str, offset: usize) -> Option<char> {
    text[offset..].chars().next()
}

/// Whether the `{` at `start` opens a `format!` argument rather than a
/// literal brace: an even run of `{` is escaped (`{{opacity:.7}}`), and a
/// lone `{` after a selector's last character opens a CSS rule
/// (`.dim{opacity:.7}`); `{{{width:.2}` is an argument.
fn is_format_spec(text: &str, start: usize) -> bool {
    let run = text[..=start].bytes().rev().take_while(|&b| b == b'{').count();
    let selector = before(text, start).is_some_and(|character| {
        character.is_alphanumeric()
            || matches!(character, '_' | '-' | ']' | ')' | '*')
    });
    run % 2 == 1 && (run > 1 || !selector)
}

/// The nearest characters before and after a span, past spaces.
fn neighbours(text: &str, span: Range<usize>) -> [Option<char>; 2] {
    [
        text[..span.start].trim_end().chars().next_back(),
        text[span.end..].trim_start().chars().next(),
    ]
}

fn is_word(character: Option<char>) -> bool {
    character.is_some_and(|character| {
        character.is_alphanumeric() || character == '_'
    })
}

fn value(number: &str) -> f64 {
    number.replace('_', "").parse().unwrap()
}

/// Lengths: a number and its unit. `tex` lets a control word come right
/// before the number (`\kern2pt`).
fn lengths(text: &str, tex: bool) -> Found {
    let mut found = Found::new();
    for captures in LENGTH.captures_iter(text) {
        let whole = captures.get(0).unwrap();
        let previous = before(text, whole.start());
        let blocked = |character: char| {
            character.is_ascii_digit()
                || matches!(character, '_' | '.' | '#')
                || (!tex && character.is_alphabetic())
        };
        let unit = &captures[3];
        let next = after(text, whole.end());
        if previous.is_some_and(blocked)
            || is_word(next)
            || (unit != "%" && next == Some('-'))
        {
            continue;
        }
        let number = value(&captures[2]);
        let signed = !captures[1].is_empty();
        let factor = (number == 1.0 && unit != "%") || number == 100.0;
        let beside = neighbours(text, whole.range())
            .iter()
            .any(|character| matches!(character, Some('*' | '/')));
        if number == 0.0
            || (unit == "%" && number == 100.0 && !signed)
            || (factor && beside)
        {
            continue;
        }
        found.push((whole.start(), whole.as_str().to_owned()));
    }
    found
}

/// Bare decimals: a number with no unit.
fn decimals(text: &str) -> Found {
    DECIMAL
        .find_iter(text)
        .filter(|found| {
            let previous = before(text, found.start());
            let next = after(text, found.end());
            !is_word(previous)
                && previous != Some('.')
                && !is_word(next)
                && !matches!(next, Some('.' | '%'))
                && value(found.as_str()) != 0.0
        })
        .map(|found| (found.start(), found.as_str().to_owned()))
        .collect()
}

/// `#rgb`, `#rgba`, `#rrggbb` and `#rrggbbaa` colours.
fn hexes(text: &str) -> Found {
    HEX.find_iter(text)
        .filter(|found| {
            let previous = before(text, found.start());
            let next = after(text, found.end());
            !is_word(previous)
                && !matches!(previous, Some('&' | '{'))
                && !is_word(next)
                && next != Some('-')
        })
        .map(|found| (found.start(), found.as_str().to_owned()))
        .collect()
}

/// Colour functions with a literal first argument, keyed by the whole call
/// without spaces, and the span each one covers.
fn calls(text: &str) -> Vec<(Range<usize>, String)> {
    let mut found = Vec::new();
    for call in CALL.find_iter(text) {
        let previous = before(text, call.start());
        if is_word(previous) || matches!(previous, Some('.' | '-')) {
            continue;
        }
        let mut depth = 0;
        let mut end = text.len();
        for (offset, character) in text[call.start()..].char_indices() {
            match character {
                '(' => depth += 1,
                ')' if depth == 1 => {
                    end = call.start() + offset + 1;
                    break;
                }
                ')' => depth -= 1,
                _ => {}
            }
        }
        let key: String = text[call.start()..end]
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect();
        found.push((call.start()..end, key));
    }
    found
}

/// Named colours in `ranges`, or anywhere when there are none. `tex` takes
/// only a colour's place in TeX: after `{`, `!`, `=`, `,` or `[`.
fn named(text: &str, ranges: Option<&[Range<usize>]>, tex: bool) -> Found {
    NAMED
        .find_iter(text)
        .filter(|found| {
            ranges.is_none_or(|ranges| {
                ranges.iter().any(|range| range.contains(&found.start()))
            })
        })
        .filter(|found| {
            let previous = before(text, found.start());
            let next = after(text, found.end());
            let [_, following] = neighbours(text, found.range());
            !is_word(previous)
                && !matches!(previous, Some('.' | '-'))
                && !is_word(next)
                && next != Some('-')
                && following != Some(':')
                && (!tex
                    || matches!(previous, Some('{' | '!' | '=' | ',' | '[')))
        })
        .map(|found| (found.start(), found.as_str().to_owned()))
        .collect()
}

/// `found`, less what lies inside a span, with the spans' own keys.
fn merged(found: Found, spans: Vec<(Range<usize>, String)>) -> Found {
    let mut merged: Found = found
        .into_iter()
        .filter(|(offset, _)| {
            !spans.iter().any(|(span, _)| span.contains(offset))
        })
        .collect();
    merged.extend(spans.into_iter().map(|(span, key)| (span.start, key)));
    merged.sort();
    merged
}

/// The values of a stylesheet's declarations: the text after the first `:`
/// of each part between `{`, `}` and `;` that does not open a block.
fn declaration_values(text: &str) -> Vec<Range<usize>> {
    let mut values = Vec::new();
    let mut start = 0;
    let ends = text.char_indices().chain([(text.len(), ';')]);
    for (index, character) in ends {
        if matches!(character, '{' | '}' | ';') {
            if character != '{'
                && let Some(colon) = text[start..index].find(':')
            {
                values.push(start + colon + 1..index);
            }
            start = index + 1;
        }
    }
    values
}

/// Lengths, decimals, hex colours, colour functions and the named colours
/// in `values`, or anywhere when there are none.
fn styled(text: &str, values: Option<&[Range<usize>]>) -> Found {
    let mut found = lengths(text, false);
    found.extend(decimals(text));
    found.extend(hexes(text));
    found.extend(named(text, values, false));
    merged(found, calls(text))
}

fn css(text: &str) -> Found {
    let text = blanked(text, CSS_COMMENT.find_iter(text).map(|c| c.range()));
    styled(&text, Some(&declaration_values(&text)))
}

fn template(text: &str) -> Found {
    let comments = MARKUP_COMMENT.find_iter(text).map(|c| c.range());
    let text = blanked(text, comments);
    let mut values = Vec::new();
    for style in STYLE.captures_iter(&text) {
        let content = style.get(1).unwrap();
        let inner = declaration_values(content.as_str());
        let shift = |range: Range<usize>| {
            content.start() + range.start..content.start() + range.end
        };
        values.extend(inner.into_iter().map(shift));
    }
    styled(&text, Some(&values))
}

/// A Typst source with its comments blanked, and its code: that text with
/// its strings blanked too.
fn typst_parts(text: &str) -> [String; 2] {
    let bytes = text.as_bytes();
    let mut comments = Vec::new();
    let mut strings = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let start = index;
        if bytes[index..].starts_with(b"//") {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            comments.push(start..index);
        } else if bytes[index..].starts_with(b"/*") {
            let mut depth = 0;
            while index < bytes.len() {
                if bytes[index..].starts_with(b"/*") {
                    depth += 1;
                    index += 2;
                } else if bytes[index..].starts_with(b"*/") {
                    depth -= 1;
                    index += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    index += 1;
                }
            }
            comments.push(start..index);
        } else if bytes[index] == b'"' {
            index += 1;
            while index < bytes.len() && bytes[index] != b'"' {
                index += if bytes[index] == b'\\' { 2 } else { 1 };
            }
            index = (index + 1).min(bytes.len());
            strings.push(start..index);
        } else {
            index += 1;
        }
    }
    let full = blanked(text, comments);
    let code = blanked(&full, strings);
    [full, code]
}

fn typst(text: &str) -> Found {
    let [full, code] = typst_parts(text);
    let mut found = lengths(&full, false);
    found.extend(hexes(&full));
    found.extend(decimals(&code));
    found.extend(named(&code, None, false));
    merged(found, calls(&full))
}

/// TeX with its `%` comments blanked.
fn tex_code(text: &str) -> String {
    let mut comments = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let percent = line
            .char_indices()
            .find(|&(index, character)| {
                character == '%' && !line[..index].ends_with('\\')
            })
            .map(|(index, _)| index);
        if let Some(percent) = percent {
            let end = offset + line.trim_end_matches('\n').len();
            comments.push(offset + percent..end);
        }
        offset += line.len();
    }
    blanked(text, comments)
}

fn tex(text: &str) -> Found {
    let mut found = lengths(text, true);
    found.extend(hexes(text));
    found.extend(decimals(text));
    found.extend(named(text, None, true));
    for mix in TEX_MIX.captures_iter(text) {
        if value(&mix[1]) != 0.0 {
            let whole = mix.get(0).unwrap();
            found.push((whole.start(), whole.as_str().to_owned()));
        }
    }
    let mut spans: Vec<_> = TEX_MODEL
        .find_iter(text)
        .map(|model| (model.range(), model.as_str().to_owned()))
        .collect();
    for relative in TEX_RELATIVE.captures_iter(text) {
        let whole = relative.get(0).unwrap();
        let previous = before(text, whole.start());
        let number = value(&relative[2]);
        if !is_word(previous)
            && previous != Some('.')
            && !is_word(after(text, whole.end()))
            && number != 0.0
            && number != 1.0
        {
            spans.push((whole.range(), whole.as_str().to_owned()));
        }
    }
    merged(found, spans)
}

fn tex_file(text: &str) -> Found {
    let text = blanked(text, TEX_TEMPLATE.find_iter(text).map(|t| t.range()));
    tex(&tex_code(&text))
}

/// Word XML's lengths and colours. `open` is the element whose tag an
/// earlier piece of a Rust string left open, and the one this text leaves
/// open.
fn xml(text: &str, open: &mut Option<String>) -> Found {
    let mut found = Found::new();
    for attribute in XML_ATTRIBUTE.captures_iter(text) {
        let whole = attribute.get(0).unwrap();
        let previous = before(text, whole.start());
        if previous.is_some_and(|c| c.is_ascii_alphanumeric() || c == ':') {
            continue;
        }
        let (name, content) = (&attribute[1], &attribute[2]);
        if content.contains('{') {
            continue;
        }
        let head = &text[..whole.start()];
        let tag_start = head.rfind('<');
        let closed = head.rfind('>');
        let element = match (tag_start, closed) {
            (Some(tag), closed) if closed.is_none_or(|end| end < tag) => {
                XML_ELEMENT.captures(&text[tag..]).map(|c| c[1].to_owned())
            }
            (None, None) => open.clone(),
            _ => None,
        };
        let tag_end = text[whole.end()..]
            .find('>')
            .map_or(text.len(), |end| whole.end() + end);
        let tag = &text[tag_start.unwrap_or(0)..tag_end];
        let local = name.rsplit(':').next().unwrap();
        let element_name = element.as_deref().unwrap_or("");
        let colour =
            matches!(local, "color" | "fill" | "themeColor" | "themeFill")
                || (local == "val"
                    && matches!(element_name, "a:srgbClr" | "w:highlight"));
        let length = XML_LENGTHS.contains(&local)
            || (local == "val" && XML_LENGTH_ELEMENTS.contains(&element_name));
        let number = NUMBER.is_match(content);
        let percent = name == "w:w" && tag.contains("w:type=\"pct\"");
        let hit = if colour {
            content != "auto"
        } else if number && length {
            value(content) != 0.0 && !(percent && content == "5000")
        } else {
            SIX_HEX.is_match(content) && !matches!(name, "w:nsid" | "w:tplc")
        };
        if hit {
            let key = match &element {
                Some(element) => format!("{element} {name}={content}"),
                None => format!("{name}={content}"),
            };
            found.push((whole.start(), key));
        }
    }
    match (text.rfind('<'), text.rfind('>')) {
        (Some(tag), closed) if closed.is_none_or(|end| end < tag) => {
            *open = XML_ELEMENT.captures(&text[tag..]).map(|c| c[1].to_owned());
        }
        (None, None) => {}
        _ => *open = None,
    }
    found
}

fn xml_file(text: &str) -> Found {
    let comments = MARKUP_COMMENT.find_iter(text).map(|c| c.range());
    xml(&blanked(text, comments), &mut None)
}

/// A Rust string literal: its text, unescaped unless raw, and the source
/// offset of each of its bytes.
struct Literal {
    text: String,
    origin: Vec<usize>,
}

/// A Rust source's code, with its comments, character literals and string
/// literals blanked, and its string literals in order.
struct Lexed {
    code: String,
    literals: Vec<Literal>,
}

/// Where a string literal starts at `index`: the offset of its opening
/// quote and, for a raw string, its number of `#`.
fn string_start(bytes: &[u8], index: usize) -> Option<(usize, Option<usize>)> {
    let identifier = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    if bytes[index] == b'"' {
        return Some((index, None));
    }
    if !matches!(bytes[index], b'r' | b'b' | b'c')
        || (index > 0 && identifier(bytes[index - 1]))
    {
        return None;
    }
    let mut next = index + 1;
    let raw = bytes[index] == b'r' || bytes.get(next) == Some(&b'r');
    if bytes[index] != b'r' && raw {
        next += 1;
    }
    let hashes = if raw {
        let count = bytes[next..].iter().take_while(|&&b| b == b'#').count();
        next += count;
        Some(count)
    } else {
        None
    };
    (bytes.get(next) == Some(&b'"')).then_some((next, hashes))
}

/// The end of a character literal at `index`, or `index + 1` for a lifetime.
fn char_end(source: &str, index: usize) -> usize {
    let bytes = source.as_bytes();
    if bytes.get(index + 1) == Some(&b'\\') {
        let mut end = index + 3;
        while end < bytes.len() && bytes[end] != b'\'' {
            end += 1;
        }
        return end + 1;
    }
    let Some(character) = source[index + 1..].chars().next() else {
        return index + 1;
    };
    let close = index + 1 + character.len_utf8();
    if bytes.get(close) == Some(&b'\'') {
        close + 1
    } else {
        index + 1
    }
}

/// A plain string literal whose quote is at `quote`: its text, unescaped,
/// and the offset after its closing quote.
fn plain_string(source: &str, quote: usize) -> (Literal, usize) {
    let bytes = source.as_bytes();
    let mut literal = Literal { text: String::new(), origin: Vec::new() };
    let push = |literal: &mut Literal, character: char, at: usize| {
        literal.text.push(character);
        literal.origin.extend(std::iter::repeat_n(at, character.len_utf8()));
    };
    let mut index = quote + 1;
    while index < bytes.len() && bytes[index] != b'"' {
        if bytes[index] != b'\\' {
            let character = source[index..].chars().next().unwrap();
            push(&mut literal, character, index);
            index += character.len_utf8();
            continue;
        }
        let escape = bytes[index + 1];
        let simple = match escape {
            b'n' => Some('\n'),
            b't' => Some('\t'),
            b'r' => Some('\r'),
            b'0' => Some('\0'),
            b'\\' | b'"' | b'\'' => Some(escape as char),
            _ => None,
        };
        if let Some(character) = simple {
            push(&mut literal, character, index);
            index += 2;
        } else if escape == b'x' {
            let code = u32::from_str_radix(&source[index + 2..index + 4], 16);
            push(&mut literal, char::from_u32(code.unwrap()).unwrap(), index);
            index += 4;
        } else if escape == b'u' {
            let close = index + source[index..].find('}').unwrap();
            let code = u32::from_str_radix(&source[index + 3..close], 16);
            push(&mut literal, char::from_u32(code.unwrap()).unwrap(), index);
            index = close + 1;
        } else {
            index += 1;
            while index < bytes.len() && bytes[index].is_ascii_whitespace() {
                index += 1;
            }
        }
    }
    (literal, index + 1)
}

fn lex(source: &str) -> Lexed {
    let bytes = source.as_bytes();
    let mut blank = Vec::new();
    let mut literals = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let start = index;
        if bytes[index..].starts_with(b"//") {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
        } else if bytes[index..].starts_with(b"/*") {
            let mut depth = 0;
            while index < bytes.len() {
                if bytes[index..].starts_with(b"/*") {
                    depth += 1;
                    index += 2;
                } else if bytes[index..].starts_with(b"*/") {
                    depth -= 1;
                    index += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    index += 1;
                }
            }
        } else if bytes[index] == b'\'' {
            index = char_end(source, index);
            if index == start + 1 {
                continue;
            }
        } else if let Some((quote, hashes)) = string_start(bytes, index) {
            if let Some(hashes) = hashes {
                let close = format!("\"{}", "#".repeat(hashes));
                let end = quote + 1 + source[quote + 1..].find(&close).unwrap();
                literals.push(Literal {
                    text: source[quote + 1..end].to_owned(),
                    origin: (quote + 1..end).collect(),
                });
                index = end + close.len();
            } else {
                let (literal, end) = plain_string(source, quote);
                literals.push(literal);
                index = end;
            }
        } else {
            index += 1;
            continue;
        }
        blank.push(start..index.min(bytes.len()));
    }
    Lexed { code: blanked(source, blank), literals }
}

/// A Rust file's code before its first column-0 `#[cfg(test)]`. After it,
/// each line of code at column 0 must be blank, `}`, an attribute, or a
/// `mod` under its own `#[cfg(test)]`, so that no code hides below the
/// tests.
fn code_part<'a>(path: &str, source: &'a str) -> &'a str {
    let code = lex(source).code;
    let Some(cut) = code
        .match_indices("#[cfg(test)]")
        .map(|(index, _)| index)
        .find(|&index| index == 0 || code.as_bytes()[index - 1] == b'\n')
    else {
        return source;
    };
    let mut test = false;
    for line in code[cut..].lines() {
        let top = !line.starts_with([' ', '\t']);
        test |= line == "#[cfg(test)]";
        let module = TEST_MODULE.is_match(line);
        let allowed = line.is_empty()
            || line == "}"
            || line.starts_with("#[")
            || (test && module);
        assert!(!top || allowed, "{path}: code after its tests: {line}");
        test &= !(top && module);
    }
    &source[..cut]
}

/// Floats, integer constants and `Color([..])` in Rust code, and with
/// `integers`, every integer from 10 up that is not a unit factor beside
/// `*`, `/` or `%` (Word's twips, half points and eighths).
fn rust_code(code: &str, integers: bool) -> Found {
    let mut found = Found::new();
    let mut keyed: Vec<Range<usize>> =
        CONST.find_iter(code).map(|c| c.range()).collect();
    keyed.extend(COLOR.find_iter(code).map(|c| c.range()));
    for integer in INTEGER.find_iter(code).filter(|_| integers) {
        let previous = before(code, integer.start());
        let mut next = code[integer.end()..].chars();
        let following = next.next();
        let fraction = following == Some('.')
            && next.next().is_some_and(|c| c.is_ascii_digit());
        let number = value(integer.as_str());
        let factor = neighbours(code, integer.range())
            .iter()
            .any(|character| matches!(character, Some('*' | '/' | '%')));
        if is_word(previous)
            || matches!(previous, Some('.' | '\''))
            || is_word(following)
            || fraction
            || number < 10.0
            || (factor && UNIT_FACTORS.contains(&number))
            || keyed.iter().any(|span| span.contains(&integer.start()))
        {
            continue;
        }
        found.push((integer.start(), integer.as_str().to_owned()));
    }
    for float in FLOAT.find_iter(code) {
        let previous = before(code, float.start());
        let rest = &code[float.end()..];
        let mut next = rest.chars();
        let following = next.next();
        let method = following == Some('.')
            && next.next().is_some_and(|c| c.is_ascii_digit());
        if is_word(previous)
            || previous == Some('.')
            || is_word(following)
            || method
        {
            continue;
        }
        let number = value(float.as_str());
        let argument = code[..float.start()].trim_end().ends_with("Pt(")
            && rest.trim_start().starts_with(')');
        if number == 0.0 || (UNIT_FACTORS.contains(&number) && !argument) {
            continue;
        }
        found.push((float.start(), float.as_str().to_owned()));
    }
    for constant in CONST.captures_iter(code) {
        let number = constant.get(1).unwrap();
        let integer = value(number.as_str());
        if integer != 0.0 && !EMU_FACTORS.contains(&integer) {
            found.push((number.start(), number.as_str().to_owned()));
        }
    }
    for colour in COLOR.find_iter(code) {
        let key = colour.as_str().split_whitespace().collect::<Vec<_>>();
        found.push((colour.start(), key.join(" ")));
    }
    found
}

/// `("w:after", "160")`: an attribute string and a number string, next to
/// each other on one line of Rust code. A `w:val` takes its element from
/// an earlier string on the line.
fn xml_pairs(literals: &[Literal], lines: &Lines) -> Found {
    let mut by_line: BTreeMap<usize, Vec<&Literal>> = BTreeMap::new();
    for literal in literals.iter().filter(|literal| !literal.text.is_empty()) {
        by_line.entry(lines.line(literal.origin[0])).or_default().push(literal);
    }
    let mut found = Found::new();
    for strings in by_line.values() {
        for (index, pair) in strings.windows(2).enumerate() {
            let (name, number) = (&pair[0].text, &pair[1].text);
            if !XML_NAME.is_match(name)
                || !NUMBER.is_match(number)
                || value(number) == 0.0
            {
                continue;
            }
            let local = name.rsplit(':').next().unwrap();
            let key = if XML_LENGTHS.contains(&local) {
                format!("{name}={number}")
            } else if local == "val"
                && let Some(element) = strings[..index]
                    .iter()
                    .rev()
                    .find(|s| XML_LENGTH_ELEMENTS.contains(&s.text.as_str()))
            {
                format!("{} {name}={number}", element.text)
            } else {
                continue;
            };
            found.push((pair[0].origin[0], key));
        }
    }
    found
}

/// A Rust source: its code's literals and its strings', each string
/// scanned as `kind`.
fn rust(path: &str, source: &str, kind: Kind) -> Found {
    let code = code_part(path, source);
    let lexed = lex(code);
    let integers = kind == Kind::Xml && !NO_LAYOUT.contains(&path);
    let mut found = rust_code(&lexed.code, integers);
    let mut open = None;
    for literal in &lexed.literals {
        if SIX_HEX.is_match(&literal.text) {
            found.push((literal.origin[0], literal.text.clone()));
            continue;
        }
        let specs = FORMAT_SPEC
            .find_iter(&literal.text)
            .filter(|spec| is_format_spec(&literal.text, spec.start()))
            .map(|spec| spec.range());
        let text = blanked(&literal.text, specs);
        let inner = match kind {
            Kind::Xml => xml(&literal.text, &mut open),
            Kind::Tex => tex(&tex_code(&text)),
            Kind::Css | Kind::Template | Kind::Typst | Kind::Plain => {
                styled(&text, None)
            }
        };
        let origin =
            |(offset, key): (usize, String)| (literal.origin[offset], key);
        found.extend(inner.into_iter().map(origin));
    }
    if kind == Kind::Xml {
        found.extend(xml_pairs(&lexed.literals, &Lines::new(source)));
    }
    found.sort();
    found
}

/// The literals of a source named `path`, scanned as `kind`.
fn literals(path: &str, source: &str, kind: Kind) -> Found {
    if path.ends_with(".rs") {
        return rust(path, source, kind);
    }
    let mut found = match kind {
        Kind::Css | Kind::Plain => css(source),
        Kind::Template => template(source),
        Kind::Typst => typst(source),
        Kind::Tex => tex_file(source),
        Kind::Xml => xml_file(source),
    };
    found.sort();
    found
}

/// Scans the sets and compares each file's literals with `allowed`.
fn check(name: &str, sets: &[Set], allowed: &[Row]) {
    let mut found: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    let mut scanned = BTreeSet::new();
    for &(root, suffix, kind) in sets {
        for path in files(root, suffix) {
            let source = read(&path);
            let lines = Lines::new(&source);
            for (offset, key) in literals(&path, &source, kind) {
                let at = found.entry((path.clone(), key)).or_default();
                at.push(lines.line(offset));
            }
            scanned.insert(path);
        }
    }
    let mut allows: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut messages = Vec::new();
    for &(file, key, count) in allowed {
        if !scanned.contains(file) {
            messages.push(format!(
                "{name} allows {key:?} in {file}, a file this test does not \
                 scan."
            ));
        }
        *allows.entry((file.to_owned(), key.to_owned())).or_default() += count;
    }
    let keys: BTreeSet<_> = found.keys().chain(allows.keys()).collect();
    for entry in keys {
        let (file, key) = entry;
        let lines = found.get(entry).map_or(&[][..], Vec::as_slice);
        let allowed = allows.get(entry).copied().unwrap_or(0);
        let list = lines.iter().map(usize::to_string).collect::<Vec<_>>();
        let list = list.join(", ");
        if allowed == 0 {
            let count = lines.len();
            messages.push(format!(
                "{file}:{list}: {key:?} is a colour or length literal \
                 outside the design. Take it from [design] \
                 (src/design/defaults/*.toml), or add ({file:?}, {key:?}, \
                 {count}) to {name} under a comment that says why it stays."
            ));
        } else if lines.is_empty() {
            messages.push(format!(
                "{name} allows {key:?} in {file}, which no longer holds it: \
                 remove the row."
            ));
        } else if lines.len() != allowed {
            let advice = if lines.len() > allowed {
                "take the new one from [design], or raise the count under a \
                 reason that covers it"
            } else {
                "lower the count"
            };
            messages.push(format!(
                "{file}: {key:?} appears {} times (lines {list}); {name} \
                 allows {allowed}: {advice}.",
                lines.len()
            ));
        }
    }
    assert!(messages.is_empty(), "\n{}\n", messages.join("\n"));
}

const HTML_FILES: &[Set] = &[
    ("assets/themes", ".css", Kind::Css),
    ("assets/themes", ".html", Kind::Template),
    ("assets/scaffold", ".css", Kind::Css),
    ("src/html", ".rs", Kind::Css),
];

const PDF_FILES: &[Set] = &[
    ("assets/typst/writer-doc", ".typ", Kind::Typst),
    ("assets/scaffold", ".typ", Kind::Typst),
    ("src/typst", ".rs", Kind::Typst),
];

const WORD_FILES: &[Set] =
    &[("assets/docx", ".xml", Kind::Xml), ("src/docx", ".rs", Kind::Xml)];

/// Word's Rust files that write no layout, whose integers are not lengths:
/// the package's zip and timestamps, and the checks.
const NO_LAYOUT: [&str; 2] = ["src/docx/package.rs", "src/docx/validate.rs"];

const LATEX_FILES: &[Set] =
    &[("assets/latex", ".tex", Kind::Tex), ("src/latex", ".rs", Kind::Tex)];

const SHARED_FILES: &[Set] = &[
    ("src/design", ".rs", Kind::Plain),
    ("src/assets/natural_size.rs", ".rs", Kind::Plain),
];

const HTML: &[Row] = &[
    // §0.4's colours that stay: the dark scheme's tokens (exception 2).
    ("assets/themes/default/styles/theme.css", "#e9e6de", 1),
    ("assets/themes/default/styles/theme.css", "#181c20", 1),
    ("assets/themes/default/styles/theme.css", "#acb3ba", 2),
    ("assets/themes/default/styles/theme.css", "#a0c7cf", 1),
    ("assets/themes/default/styles/theme.css", "#8abbe8", 1),
    ("assets/themes/default/styles/theme.css", "#515b63", 1),
    ("assets/themes/default/styles/theme.css", "#22282d", 1),
    ("assets/themes/default/styles/theme.css", "#4b422b", 1),
    ("assets/themes/default/styles/theme.css", "#8dbce3", 1),
    ("assets/themes/default/styles/theme.css", "#91c8a9", 1),
    ("assets/themes/default/styles/theme.css", "#c0a8e0", 1),
    ("assets/themes/default/styles/theme.css", "#e1bf80", 1),
    ("assets/themes/default/styles/theme.css", "#e5a098", 1),
    ("assets/themes/default/styles/theme.css", "#ff8a80", 1),
    ("assets/themes/default/styles/theme.css", "#3f2828", 1),
    // Spec constant (C23): the error output's 7% tint, the PDF's and Word's.
    ("assets/themes/default/styles/theme.css", "7%", 1),
    ("assets/themes/default/styles/print.css", "7%", 1),
    // Exception 10: the screen's page padding and the narrow screen's
    // breakpoint and padding (print.css sets the padding to 0).
    ("assets/themes/default/styles/theme.css", "3rem", 2),
    ("assets/themes/default/styles/theme.css", "1.5rem", 1),
    ("assets/themes/default/styles/theme.css", "5rem", 1),
    ("assets/themes/default/styles/theme.css", "40rem", 1),
    ("assets/themes/default/styles/theme.css", "1.75rem", 1),
    ("assets/themes/default/styles/theme.css", "1rem", 1),
    // Structure, screen only: a heading's scroll margin below the window's
    // top, and the focus outline's width and offset.
    ("assets/themes/default/styles/theme.css", "1rem", 1),
    ("assets/themes/default/styles/theme.css", "2px", 1),
    ("assets/themes/default/styles/theme.css", "3px", 1),
    // Exception 19: HTML draws the browser's checkbox, here on the item's
    // first line.
    ("assets/themes/default/styles/theme.css", ".45em", 1),
    // Structure: the least gap between a display equation and its number
    // (a flex gap; the PDF places the number by Typst's own numbering).
    ("assets/themes/default/styles/theme.css", "1em", 1),
    // Structure: a display equation's clip guard, a margin and a padding
    // that cancel.
    ("assets/themes/default/styles/theme.css", "-.5em", 1),
    ("assets/themes/default/styles/theme.css", ".5em", 1),
    // Exception 50: `.columns` is laid out side by side in HTML only (the
    // PDF and Word stack it): its tracks and gap.
    ("assets/themes/default/styles/theme.css", "1fr", 2),
    ("assets/themes/default/styles/theme.css", "1.5em", 1),
    // open (point 22): the narrow screen's title size overrides the design's
    // Title (2.4em) there; drop it, or extend exception 10 to it.
    ("assets/themes/default/styles/theme.css", "2em", 1),
    // open (point 25): `.math-source` restates Verbatim Char's 0.9em, while
    // its `<code>` takes the design's size; drop it.
    ("assets/themes/default/styles/theme.css", ".9em", 1),
    // §0.4's colours that stay: the 16 ANSI colours, as text and background.
    ("assets/themes/default/styles/notebook.css", "#3e424d", 2),
    ("assets/themes/default/styles/notebook.css", "#e75c58", 2),
    ("assets/themes/default/styles/notebook.css", "#00a250", 2),
    ("assets/themes/default/styles/notebook.css", "#ddb62b", 2),
    ("assets/themes/default/styles/notebook.css", "#208ffb", 2),
    ("assets/themes/default/styles/notebook.css", "#d160c4", 2),
    ("assets/themes/default/styles/notebook.css", "#60c6c8", 2),
    ("assets/themes/default/styles/notebook.css", "#c5c1b4", 2),
    ("assets/themes/default/styles/notebook.css", "#282c36", 2),
    ("assets/themes/default/styles/notebook.css", "#b22b31", 2),
    ("assets/themes/default/styles/notebook.css", "#007427", 2),
    ("assets/themes/default/styles/notebook.css", "#b27d12", 2),
    ("assets/themes/default/styles/notebook.css", "#0065ca", 2),
    ("assets/themes/default/styles/notebook.css", "#a03196", 2),
    ("assets/themes/default/styles/notebook.css", "#258f8f", 2),
    ("assets/themes/default/styles/notebook.css", "#a1a6b2", 2),
    // Structure: ANSI dim (SGR 2), with the ANSI colours.
    ("assets/themes/default/styles/notebook.css", ".7", 1),
    // Exception 10: on a wide screen a cell's prompt sits in the left
    // margin (print takes Cell Prompt): its offsets, width and breakpoint.
    ("assets/themes/default/styles/notebook.css", ".75rem", 2),
    ("assets/themes/default/styles/notebook.css", "6rem", 1),
    ("assets/themes/default/styles/notebook.css", "64rem", 1),
    // open (point 21): a notebook panel's subcaption has no key (the PDF's
    // 0.85em, LaTeX's \small, Word's body size); a Subcaption style would
    // settle it.
    ("assets/themes/default/styles/notebook.css", ".85em", 1),
    // open (point 19): `writer init`'s theme restates text.measure and
    // overrides [design.text] measure in every new project; drop it (and
    // tests/cli_init.rs's and customization.md's copies).
    ("assets/scaffold/theme/styles/custom.css", "46rem", 1),
    // Unit conversion (D8): the root holds text.size, 12 pt as 16 px.
    ("src/html/design.rs", "1rem", 1),
    ("src/html/design.rs", "12.0", 1),
    // Spec constant (D11, §5.3): a printed link's URL at 85%.
    ("src/html/design.rs", "85%", 1),
    // Spec constant (§2.2): a border's unset width, the PDF's and Word's.
    ("src/html/design.rs", "0.75", 1),
    // Unit conversion: a px is 0.75 pt.
    ("src/html/design.rs", "0.75", 2),
    // Fallback: a furniture slot's size, which resolve.rs always sets.
    ("src/html/design.rs", "0.75", 1),
    ("src/html/design.rs", "0.75em", 1),
    // Spec constant (C12): the line-number column's 1.5-digit gap.
    ("src/html/design.rs", "1.5ch", 1),
    // Spec constant (C23): the error output's rule and tint.
    ("src/html/design.rs", "1.5pt", 1),
    ("src/html/design.rs", "7%", 1),
    // Spec constant (C15): inline code's padding and corner radius.
    ("src/html/design.rs", "0.1em", 1),
    ("src/html/design.rs", "0.3em", 1),
    ("src/html/design.rs", "0.2em", 1),
    // Structure (C87): the scripts' base size and the nudge that rounds a
    // tie up.
    ("src/html/design.rs", "1em", 1),
    ("src/html/design.rs", "0.001pt", 1),
    // Fallback: the scripts' half-point step without text.size (D36), and
    // an image's gap without text.paragraph_spacing.
    ("src/html/design.rs", "0.5pt", 1),
    ("src/html/design.rs", "1em", 1),
    // Spec constant: the furniture's column gutter (lib.typ's), and a track.
    ("src/html/design.rs", "1em", 1),
    ("src/html/design.rs", "1fr", 1),
    // Fallback: A4 for an unset or unknown paper.
    ("src/html/design.rs", "841.89", 1),
    ("src/html/design.rs", "595.28", 1),
    // R12 constant: the exact-pitch split.
    ("src/html/design.rs", "0.8", 1),
    // Fallback: Typst's 1.2 for an unset line height and paragraph spacing.
    ("src/html/design.rs", "1.2", 2),
    // Spec constant (C62): the furniture rule's 0.3em gap.
    ("src/html/design.rs", "0.3", 1),
    // Structure: epsilons.
    ("src/html/design.rs", "0.0005", 1),
    ("src/html/emit.rs", "0.999", 1),
    // Unit conversion: 4/3 px per point.
    ("src/html/emit.rs", "3.0", 1),
    ("src/html/emit.rs", "4.0", 1),
    // Fallback: Typst's own 11 pt for math without a design.
    ("src/html/math.rs", "11.0", 1),
];

const PDF: &[Row] = &[
    // R12 constants: the exact-pitch split (0.8 h above the baseline, 0.2 h
    // below), and Typst's spacing model and cell inset for an unset key:
    // its pitch, leading, paragraph spacing, note gap and size, and 5pt.
    ("assets/typst/writer-doc/design.typ", "0.8pt", 1),
    ("assets/typst/writer-doc/design.typ", "-0.2pt", 1),
    ("assets/typst/writer-doc/design.typ", "0.65", 1),
    ("assets/typst/writer-doc/design.typ", "0.65em", 1),
    ("assets/typst/writer-doc/design.typ", "1.2em", 1),
    ("assets/typst/writer-doc/design.typ", "0.5em", 1),
    ("assets/typst/writer-doc/design.typ", "0.85", 1),
    ("assets/typst/writer-doc/design.typ", "5pt", 2),
    ("assets/typst/writer-doc/lib.typ", "0.8", 1),
    ("assets/typst/writer-doc/lib.typ", "0.2", 1),
    // Fallback: Typst's own looks for a design without layer 0: a table's
    // inset, the note separator's stroke and length, and the contents'
    // indent per level.
    ("assets/typst/writer-doc/design.typ", "5pt", 1),
    ("assets/typst/writer-doc/design.typ", "0.05em", 1),
    ("assets/typst/writer-doc/design.typ", "30%", 1),
    ("assets/typst/writer-doc/design.typ", "1.2em", 1),
    // Unit conversion (D36): the raise's half-point grid, Word's.
    ("assets/typst/writer-doc/design.typ", "0.5pt", 2),
    // Spec constant (§2.2): a border's unset width, HTML's and Word's.
    ("assets/typst/writer-doc/design.typ", "0.75pt", 1),
    // Structure: a furniture line's size without one (the size around it).
    ("assets/typst/writer-doc/lib.typ", "1em", 1),
    // Spec constant: the furniture's column gutter (HTML's), and a track.
    ("assets/typst/writer-doc/lib.typ", "1em", 1),
    ("assets/typst/writer-doc/lib.typ", "1fr", 1),
    // Spec constant (C62): the furniture rule's 0.3em gap.
    ("assets/typst/writer-doc/lib.typ", "0.3em", 2),
    // Fallback: Typst's paragraph spacing for the furniture's gap, and its
    // auto margin for a side a template's `margin` leaves out.
    ("assets/typst/writer-doc/lib.typ", "1.2em", 2),
    ("assets/typst/writer-doc/lib.typ", "2.5cm", 1),
    // Fallback: a footer without a size (resolve.rs sets writer's own).
    ("assets/typst/writer-doc/lib.typ", "0.75em", 1),
    // Structure: the centre's alignment factor.
    ("assets/typst/writer-doc/lib.typ", "0.5", 1),
    // Spec constant (C23): the error output's rule and tint.
    ("assets/typst/writer-doc/lib.typ", "1.5pt", 1),
    ("assets/typst/writer-doc/lib.typ", "7%", 1),
    ("assets/typst/writer-doc/lib.typ", "93%", 1),
    // §0.4's colours that stay: white under a tint without colors.background.
    ("assets/typst/writer-doc/lib.typ", "white", 1),
    ("assets/typst/writer-doc/callout.typ", "white", 1),
    // Spec constant (C15): inline code's corner radius and padding.
    ("assets/typst/writer-doc/lib.typ", "0.2", 1),
    ("assets/typst/writer-doc/lib.typ", "0.3", 1),
    ("assets/typst/writer-doc/lib.typ", "0.1", 2),
    // Fallback: a listing's strut outside writer-doc's line box.
    ("assets/typst/writer-doc/lib.typ", "0.9em", 1),
    // Spec constant (C12): the line-number column's 1.5-digit gap.
    ("assets/typst/writer-doc/lib.typ", "1.5", 2),
    // §0.4's colours that stay: the earlier callout box's lighten(94%)
    // tint, for a design without [design.callout].
    ("assets/typst/writer-doc/callout.typ", "94%", 1),
    // Fallback: the earlier box's inset, border width and radius, for a
    // design built without layer 0's [design.callout].
    ("assets/typst/writer-doc/callout.typ", "0.8em", 1),
    ("assets/typst/writer-doc/callout.typ", "2pt", 2),
    // §0.4's colours that stay: the ejected template's example heading.
    ("assets/typst/writer-doc/template.typ", "rgb(\"#1a3a8a\")", 1),
    // Structure: `writer new`'s sample content (a figure's width and a
    // table's data), not the design's.
    ("assets/scaffold/document.typ", "70%", 1),
    ("assets/scaffold/document.typ", "11.2", 1),
    ("assets/scaffold/document.typ", "20.8", 1),
    ("assets/scaffold/document.typ", "30.1", 1),
    // open (point 21): a notebook panel's subcaption has no key (HTML's
    // .85em, LaTeX's \small, Word's body size); a Subcaption style would
    // settle it.
    ("src/typst/emit.rs", "0.85em", 1),
    // Unit conversion: a px is 0.75 pt.
    ("src/typst/emit.rs", "0.75", 1),
    // Structure: a grid's most slots, and typst-html 0.15.1's own MathML
    // stylesheet, copied as it is.
    ("src/typst/frontend/tables.rs", "65_536", 1),
    ("src/typst/html.rs", "0.5em", 1),
    ("src/typst/html.rs", "0.1em", 1),
];

const WORD: &[Row] = &[
    // Structure: Word's own math indent for a wrapped line.
    ("assets/docx/settings.xml", "m:wrapIndent m:val=1440", 1),
    // Exception 29: Word's default tab stop.
    ("assets/docx/settings.xml", "w:defaultTabStop w:val=720", 1),
    // Fallback: the reference look for a design without layer 0, which
    // repaints each of these.
    ("assets/docx/styles.xml", "w:spacing w:line=264", 1),
    ("assets/docx/styles.xml", "w:sz w:val=22", 1),
    ("assets/docx/styles.xml", "w:szCs w:val=22", 1),
    ("assets/docx/styles.xml", "w:spacing w:before=120", 2),
    ("assets/docx/styles.xml", "w:spacing w:after=120", 1),
    ("assets/docx/styles.xml", "w:spacing w:before=36", 1),
    ("assets/docx/styles.xml", "w:spacing w:after=36", 1),
    ("assets/docx/styles.xml", "w:spacing w:after=55", 1),
    ("assets/docx/styles.xml", "w:left w:space=8", 1),
    ("assets/docx/styles.xml", "w:left w:sz=18", 1),
    ("assets/docx/styles.xml", "w:sz w:val=18", 3),
    ("assets/docx/styles.xml", "w:szCs w:val=18", 1),
    ("assets/docx/styles.xml", "w:ind w:left=360", 1),
    ("assets/docx/styles.xml", "w:sz w:val=20", 2),
    ("assets/docx/styles.xml", "w:szCs w:val=20", 1),
    ("assets/docx/styles.xml", "w:spacing w:after=100", 1),
    ("assets/docx/styles.xml", "w:top w:sz=6", 1),
    // Structure: Normal Table's own cell margins (T114).
    ("assets/docx/styles.xml", "w:left w:w=108", 1),
    ("assets/docx/styles.xml", "w:right w:w=108", 1),
    // Unit conversion: single spacing, 240ths of a line.
    ("assets/docx/styles.xml", "w:spacing w:line=240", 1),
    ("src/docx/design.rs", "w:line=240", 1),
    ("src/docx/lines.rs", "240.0", 1),
    // Structure: a rule's or a break's one-point carrier line and mark, and
    // Word's least exact line (§9.5; exception 32).
    ("assets/docx/styles.xml", "w:spacing w:line=20", 1),
    ("assets/docx/styles.xml", "w:sz w:val=2", 1),
    ("assets/docx/styles.xml", "w:szCs w:val=2", 1),
    ("src/docx/body.rs", "w:sz w:val=2", 1),
    ("src/docx/body.rs", "w:szCs w:val=2", 1),
    ("src/docx/body.rs", "14", 1),
    ("src/docx/columns.rs", "w:spacing w:line=20", 1),
    ("src/docx/columns.rs", "w:sz w:val=2", 1),
    ("src/docx/columns.rs", "w:szCs w:val=2", 1),
    ("src/docx/footnotes.rs", "w:sz w:val=2", 1),
    ("src/docx/footnotes.rs", "w:szCs w:val=2", 1),
    ("src/docx/furniture.rs", "w:sz w:val=2", 1),
    ("src/docx/furniture.rs", "w:szCs w:val=2", 1),
    ("src/docx/furniture.rs", "w:line=14", 1),
    // Exception 19: the task box's Segoe UI Symbol at 4/5 of the text size.
    ("src/docx/body.rs", "0.8", 1),
    // Exception 18: Word's border gap, whole points up to 31, measured from
    // its 1.4 pt offset.
    ("src/docx/code.rs", "1.4", 1),
    ("src/docx/code.rs", "0.25", 2),
    ("src/docx/code.rs", "1.25", 2),
    ("src/docx/code.rs", "31.0", 2),
    ("src/docx/design.rs", "1.4", 1),
    ("src/docx/design.rs", "31.0", 1),
    ("src/docx/furniture.rs", "31.0", 1),
    // Structure: Word's thinnest border, and DejaVu Sans Mono's digit
    // advance (layer 0's mono font).
    ("src/docx/code.rs", "2", 1),
    ("src/docx/code.rs", "1233.0", 1),
    ("src/docx/code.rs", "2048.0", 1),
    // Spec constant (C23): the error output's tint and rule.
    ("src/docx/code.rs", "0.07", 1),
    ("src/docx/code.rs", "1.5", 1),
    // Spec constant (C12): the line-number column's 1.5-digit gap.
    ("src/docx/code.rs", "1.5", 1),
    // Fallback: layer 0's Source Code size, after both lookups miss.
    ("src/docx/code.rs", "9.5", 1),
    // Spec constant (§7.5): page.columns.gap's unset value, Word's own
    // 0.5 in; layer 0 leaves page.columns unset, so it cannot hold a gap.
    ("src/docx/columns.rs", "720", 1),
    // Structure: a one-column section's space, Word's own (no gap shows).
    ("src/docx/design.rs", "w:cols w:space=720", 1),
    // Structure: a sample table's halves in the custom-style showcase.
    ("src/docx/custom_style.rs", "0.5", 2),
    // Unit conversion: the reference styles' sizes are at 11 pt, and
    // Normal's half points in points.
    ("src/docx/design.rs", "11.0", 1),
    ("src/docx/furniture.rs", "11.0", 1),
    // Structure: kerning from 1 pt, Word's "all sizes" (T118).
    ("src/docx/design.rs", "w:kern w:val=2", 1),
    // Spec constant (§2.2): a border's unset width, HTML's and the PDF's.
    ("src/docx/design.rs", "0.75", 1),
    // Exception 35: Typst's 0.05em after a note's number.
    ("src/docx/footnotes.rs", "0.05", 1),
    // Structure: white paper draws no picture (C61).
    ("src/docx/furniture.rs", "Color([255; 3])", 1),
    // Fallback: a furniture slot's size, which resolve.rs always sets.
    ("src/docx/furniture.rs", "0.75", 1),
    // Spec constant (C62): the furniture rule's 0.3em gap.
    ("src/docx/furniture.rs", "0.3", 1),
    // Structure: the centre's alignment factor.
    ("src/docx/furniture.rs", "0.5", 2),
    // Fallback: the extent of an image that fails to render.
    ("src/docx/images.rs", "6.0", 1),
    ("src/docx/images.rs", "4.0", 1),
    // open (point 20): an image's em is a fixed 12 pt, where HTML and the
    // PDF take the text's size; text.size × 12 700 EMU would settle it.
    ("src/docx/images.rs", "152_400.0", 1),
    // Fallback: Word's own 11 pt Normal, and Typst's 11 pt rendition
    // without a design (C116).
    ("src/docx/images.rs", "22.0", 1),
    ("src/docx/images.rs", "11.0", 1),
    // Unit conversion: Normal's half points over 11 pt's 22, and back to
    // points.
    ("src/docx/images.rs", "22.0", 1),
    ("src/docx/images.rs", "11.0", 1),
    // R12 constant: the Calibri fallback, DEFAULT_SINGLE_LINE.
    ("src/docx/lines.rs", "2500.0", 1),
    ("src/docx/lines.rs", "2048.0", 1),
    // Fallback: the built-in section of a design without layer 0 (T116).
    ("src/docx/reference.rs", "w:pgMar w:top=1440", 1),
    ("src/docx/reference.rs", "w:pgMar w:right=1440", 1),
    ("src/docx/reference.rs", "w:pgMar w:bottom=1440", 1),
    ("src/docx/reference.rs", "w:pgMar w:left=1440", 1),
    ("src/docx/reference.rs", "w:pgMar w:header=720", 1),
    ("src/docx/reference.rs", "w:pgMar w:footer=720", 1),
    ("src/docx/reference.rs", "w:cols w:space=720", 1),
    // Fallback: Word's 1-inch margins, for a design without layer 0 (which
    // sets all four) and a reference document's section without them.
    ("src/docx/design.rs", "1440", 4),
    ("src/docx/reference.rs", "1440", 4),
    // Unit conversion: design.md §5.3's paper sizes in twips, A4 for any
    // other name.
    ("src/docx/design.rs", "8391", 1),
    ("src/docx/design.rs", "11906", 2),
    ("src/docx/design.rs", "12240", 2),
    ("src/docx/design.rs", "15840", 1),
    ("src/docx/design.rs", "20160", 1),
    ("src/docx/design.rs", "16838", 1),
    ("src/docx/reference.rs", "8391", 1),
    ("src/docx/reference.rs", "11906", 2),
    ("src/docx/reference.rs", "12240", 2),
    ("src/docx/reference.rs", "15840", 1),
    ("src/docx/reference.rs", "20160", 1),
    ("src/docx/reference.rs", "16838", 1),
    // Unit conversion: fiftieths of a percent.
    ("src/docx/tables.rs", "5000.0", 1),
    // Structure: a numbered equation's table, 10%, 80% and 10% in
    // fiftieths of a percent.
    ("src/docx/math.rs", "500", 2),
    ("src/docx/math.rs", "4000", 1),
    // Structure: Word's border range, `w:sz` 2 to 96 (0.25 to 12 pt).
    ("src/docx/code.rs", "96", 2),
    ("src/docx/design.rs", "96", 2),
    ("src/docx/footnotes.rs", "96", 1),
    ("src/docx/tables.rs", "96", 1),
    // Structure: Normal Table's 108 twips a side, a `custom-style` table's
    // cell margins.
    ("src/docx/tables.rs", "216", 1),
    // Structure: a furniture rule's one-point carrier line, and a furniture
    // image's single spacing.
    ("src/docx/furniture.rs", "20", 1),
    ("src/docx/furniture.rs", "240", 1),
    // Structure: weights, not lengths: `w:b` from 600 (D52), Strong 300
    // heavier up to 900 (C78), and the weight names' numbers.
    ("src/docx/design.rs", "600", 2),
    ("src/docx/furniture.rs", "600", 1),
    ("src/docx/tables.rs", "600", 1),
    ("src/docx/lines.rs", "100", 1),
    ("src/docx/lines.rs", "200", 1),
    ("src/docx/lines.rs", "300", 2),
    ("src/docx/lines.rs", "400", 1),
    ("src/docx/lines.rs", "500", 1),
    ("src/docx/lines.rs", "600", 2),
    ("src/docx/lines.rs", "700", 1),
    ("src/docx/lines.rs", "800", 1),
    ("src/docx/lines.rs", "900", 2),
    // Structure: the font reader's OpenType table offsets.
    ("src/docx/lines.rs", "10", 1),
    ("src/docx/lines.rs", "12", 3),
    ("src/docx/lines.rs", "16", 1),
    ("src/docx/lines.rs", "18", 1),
    ("src/docx/lines.rs", "62", 1),
    ("src/docx/lines.rs", "74", 1),
    ("src/docx/lines.rs", "76", 1),
    // Structure: a hexadecimal radix, and the numbering's ids.
    ("src/docx/bidi.rs", "16", 1),
    ("src/docx/design.rs", "16", 1),
    ("src/docx/numbering.rs", "990", 1),
    ("src/docx/numbering.rs", "991", 1),
    ("src/docx/numbering.rs", "1000", 1),
    ("src/docx/numbering.rs", "1001", 1),
    ("src/docx/numbering.rs", "99411", 1),
];

const LATEX: &[Row] = &[
    // §0.4's colours that stay: the callout's back colour and title (C28).
    ("assets/latex/writer-template.tex", "!5", 1),
    ("assets/latex/writer-template.tex", "white", 2),
    // open (point 23): the template's framed callout bar and gap, code frame
    // and subtitle gap keep LaTeX's look with no numbered exception; an
    // exception beside 21, 38, 42 and 49 would settle it.
    ("assets/latex/writer-template.tex", "3pt", 1),
    ("assets/latex/writer-template.tex", "6pt", 1),
    ("assets/latex/writer-template.tex", "2mm", 1),
    ("assets/latex/writer-template.tex", "0.5em", 1),
    // Structure: the article class's size options, and white paper, which
    // writes no \pagecolor (C61).
    ("src/latex/design.rs", "11.0", 1),
    ("src/latex/design.rs", "12.0", 1),
    ("src/latex/design.rs", "Color([255, 255, 255])", 1),
    // Unit conversion: 96 px per inch.
    ("src/latex/emit/figure.rs", "96.0", 1),
    // Structure: listings' Lua dialect.
    ("src/latex/emit/highlight.rs", "5.3", 1),
    // §0.4's colours that stay: LaTeX's highlighting (exception 16).
    ("src/latex/preamble.rs", "969896", 1),
    ("src/latex/preamble.rs", "183691", 1),
    ("src/latex/preamble.rs", "0086B3", 2),
    ("src/latex/preamble.rs", "A71D5D", 3),
    ("src/latex/preamble.rs", "323232", 2),
    ("src/latex/preamble.rs", "795DA3", 2),
    ("src/latex/preamble.rs", "B52A1D", 1),
    // Exception 21: LaTeX's rule keeps the article class's look.
    ("src/latex/preamble.rs", "0.4pt", 1),
    ("src/latex/preamble.rs", "0.5\\linewidth", 1),
];

const SHARED: &[Row] = &[
    // Structure: the examples in an error message.
    ("src/design/parse.rs", "11pt", 1),
    ("src/design/parse.rs", "22mm", 1),
    ("src/design/parse.rs", "4mm", 1),
    ("src/design/parse.rs", "-9mm", 1),
    ("src/design/resolve.rs", "11pt", 1),
    ("src/design/resolve.rs", "4mm", 1),
    ("src/design/resolve.rs", "-9mm", 1),
    // Unit conversion: points per centimetre.
    ("src/design/parse.rs", "720.0", 1),
    // open (point 24): a user's footer without a size takes 0.75 of
    // text.size, restating the Footer style; take it from the style, or
    // accept it as §9.1's rule.
    ("src/design/resolve.rs", "0.75", 1),
    // §0.4's colours that stay: the furniture rule's black, for a design
    // without colors.accent or text.
    ("src/design/resolve.rs", "Color([0; 3])", 1),
    // Spec constant (§9.1, T116): `rule = true` is 0.5 pt.
    ("src/design/resolve.rs", "0.5", 1),
    // Unit conversion (D19): the half-point grid.
    ("src/design/resolve.rs", "0.5", 1),
    // Fallback: DEFAULT_DPI, a raster's density for a design without
    // [design.image] dpi (layer 0 sets 96).
    ("src/assets/natural_size.rs", "96.0", 1),
    // Unit conversion: an SVG's CSS px is 0.75 pt.
    ("src/assets/natural_size.rs", "0.75", 2),
    // Structure: the most dots per inch a raster's own density may give.
    ("src/assets/natural_size.rs", "2_400.0", 1),
];

#[test]
fn html_names_only_allowed_literals() {
    check("HTML", HTML_FILES, HTML);
}

#[test]
fn the_pdf_names_only_allowed_literals() {
    check("PDF", PDF_FILES, PDF);
}

#[test]
fn word_names_only_allowed_literals() {
    check("WORD", WORD_FILES, WORD);
}

#[test]
fn latex_names_only_allowed_literals() {
    check("LATEX", LATEX_FILES, LATEX);
}

#[test]
fn the_shared_design_names_only_allowed_literals() {
    check("SHARED", SHARED_FILES, SHARED);
}

/// Each set finds a file, so that a moved directory fails rather than
/// passes by scanning nothing.
#[test]
fn every_scanned_set_is_non_empty() {
    let sets = [HTML_FILES, PDF_FILES, WORD_FILES, LATEX_FILES, SHARED_FILES];
    for &(root, suffix, _) in sets.concat().iter() {
        assert!(!files(root, suffix).is_empty(), "{root} {suffix}");
    }
}

/// What the matchers catch and leave, per kind: the literals a mutation of
/// each kind of file adds, and the comments, keys and conversions that are
/// not literals.
#[test]
fn the_matchers_catch_each_kind_of_literal() {
    let cases: &[(&str, Kind, &str, &[&str])] = &[
        (
            "a.css",
            Kind::Css,
            r#"/* 9px red #fff */
.red-box { margin: 3px; color: rgb(1, 2, 3); border-color: #abc; }
p { color: red; line-height: 1.4; margin-top: -.5em; font-weight: 700; }
.x { width: 100%; height: 0pt; color: currentColor; fill: transparent; }
.y { color: Crimson; background: RGB(1, 2, 3); margin: 3PX; fill: orangered; }
"#,
            &[
                "3px", "rgb(1,2,3)", "#abc", "red", "1.4", "-.5em", "Crimson",
                "RGB(1,2,3)", "3PX", "orangered",
            ],
        ),
        (
            "a.html",
            Kind::Template,
            r#"<!-- 9px -->
<div class="red" style="padding: 4px; color: #123456; background: navy">
{# #fff #}<span class="navy">{{ x }}</span></div>
"#,
            &["4px", "#123456", "navy"],
        ),
        (
            "a.typ",
            Kind::Typst,
            r##"// 9pt red
#let box-red = (black: 900)
#set text(size: 3pt, fill: red)
#v(.5em)
#block(width: 50%, inset: 1pt * scale, fill: rgb("#ff0000"))
#let mix = 0.7
#let shade = luma(40)
#let label = "a red word, 2.5"
#let ink = eastern
"##,
            &[
                "3pt", "red", ".5em", "50%", "rgb(\"#ff0000\")", "0.7",
                "luma(40)", "eastern",
            ],
        ),
        (
            "a.tex",
            Kind::Tex,
            r"% 9pt red
\setlength{\parskip}{1.5em}\kern2pt
\definecolor{accent}{HTML}{336699}
\colorbox{accent!20}{\textcolor{blue}{x}} red text
\rule{0.5\linewidth}{0.4pt}\hspace{1\linewidth}
\textcolor{\VAR{c}}{x}\definecolor{a}{HTML}{\VAR{c}}
",
            &[
                "1.5em", "2pt", "{HTML}{336699}", "!20", "blue",
                "0.5\\linewidth", "0.4pt",
            ],
        ),
        (
            "a.xml",
            Kind::Xml,
            r#"<!-- <w:spacing w:after="999"/> -->
<w:pPr><w:spacing w:before="0" w:after="200"/><w:ind w:left="0"/></w:pPr>
<w:rPr><w:color w:val="FF0000"/><w:shd w:color="auto" w:fill="EEEEEE"/></w:rPr>
<w:nsid w:val="1A2B3C4D"/><w:tblW w:w="5000" w:type="pct"/>
"#,
            &[
                "w:spacing w:after=200", "w:color w:val=FF0000",
                "w:shd w:fill=EEEEEE",
            ],
        ),
        (
            "a.rs",
            Kind::Css,
            r#"// "9px"
const GAP: f64 = 0.33;
fn style(x: f64, nested: ((f64, f64), f64)) -> String {
    let rule = format!("margin: {x:.4}rem; padding: 0.4em; color: navy");
    let raw = r"\rule";
    let scaled = x * 12_700.0 + nested.0.1;
    let dim = format!(".dim{opacity:.7}.x{{flex:1.5}}.y{{z:{x:.2}}}");
    rule + raw
}
#[cfg(test)]
mod tests {
    const SIZE: &str = "7px";
}
"#,
            &["0.33", "0.4em", "navy", ".7", "1.5"],
        ),
        (
            "a.rs",
            Kind::Xml,
            r#"const INDENT: u32 = 240;
const EMU: i64 = 12_700;
fn paragraph(out: &mut String, size: Pt, margin: Option<Pt>) {
    out.push_str("<w:ind w:left=\"720\"/>");
    let spacing = [("w:after", "160"), ("w:before", "0")];
    let kern = element("w:kern", &[("w:val", "2")]);
    let width = Pt(2.0);
    out.push_str(concat!("<w:spacing ", "w:line=\"20\"/>"));
    out.push_str(&format!("<w:sz w:val=\"{}\"/>", size.0 * 2.0));
    let top = margin.map(twips).unwrap_or(1440);
    out.push_str(&format!("<w:spacing w:after=\"{}\"/>", 180));
}
"#,
            &[
                "240", "w:ind w:left=720", "w:after=160", "w:kern w:val=2",
                "2.0", "w:spacing w:line=20", "1440", "180",
            ],
        ),
        (
            "a.rs",
            Kind::Tex,
            r#"fn rule(out: &mut String, width: f64) {
    out.push_str("\\vspace{4pt}% 9pt\n\\color{gray}");
    out.push_str(&format!("\\hspace{{{width:.2}pt}}\\color{{{}}}", "red"));
}
"#,
            &["4pt", "gray"],
        ),
        (
            "a.rs",
            Kind::Css,
            r#"impl Style {
    #[cfg(test)]
    fn helper() {}
    fn css() -> &'static str {
        "margin: 3px"
    }
}
"#,
            &["3px"],
        ),
        (
            "a.rs",
            Kind::Plain,
            r##"fn colours<'a>(name: &'a str) -> [&'static str; 2] {
    let ink = Color([10, 20, 30]);
    let quote = '"';
    ["969896", "#1a3a8a"]
}
"##,
            &["Color([10, 20, 30])", "969896", "#1a3a8a"],
        ),
    ];
    for &(path, kind, source, expected) in cases {
        let found = literals(path, source, kind);
        let keys: Vec<_> = found.iter().map(|(_, key)| key.as_str()).collect();
        assert_eq!(keys, expected, "{kind:?} {source:?}");
    }
}

/// Code at column 0 after a file's tests, outside a test module, fails
/// rather than going unscanned.
#[test]
#[should_panic(expected = "code after its tests: pub mod extra {")]
fn code_after_the_tests_fails() {
    let source = "#[cfg(test)]\nmod tests {\n}\npub mod extra {\n}\n";
    literals("a.rs", source, Kind::Plain);
}
