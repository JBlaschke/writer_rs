//! Right-to-left runs for Word.
//!
//! Word orders a right-to-left document's words only by each run's `w:rtl`:
//! without it Arabic words come out in Latin order, and with rPrDefault's
//! `w:rtl` inline code and the furniture's mixed lines turn (T118's Word
//! record). So each run of a paragraph with right-to-left letters is split
//! where its resolved direction changes, and the right-to-left pieces get
//! `w:rtl`. The neutrals (spaces, punctuation, digits after Arabic) take the
//! direction of the letters on both sides when those agree, and the
//! paragraph's otherwise; digits after Latin letters are Latin; inline code
//! (Verbatim Char) is Latin whole, as the PDF and HTML isolate it.

use std::sync::LazyLock;

use regex::Regex;

use super::xml::RPR;
use super::{StyleKind, StyleTable};

static PARAGRAPH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<w:p[ >].*?</w:p>").expect("valid"));

/// A plain text run: run properties of empty elements, then one `w:t`.
static RUN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"<w:r>(<w:rPr>(?:<[^<>]*/>)*</w:rPr>)?"#,
        r#"<w:t( xml:space="preserve")?>([^<]*)</w:t></w:r>"#,
    ))
    .expect("valid")
});

static PARAGRAPH_STYLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<w:pStyle w:val="([^"]*)"/>"#).expect("valid")
});

static ELEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<([A-Za-z0-9]+:[A-Za-z]+)").expect("valid"));

/// The styles the directions depend on.
pub(crate) struct Directions {
    /// The `w:rStyle` of inline code, Latin whole.
    code: Option<String>,
    /// Paragraph styles set left to right (`w:bidi` 0): code blocks.
    left_to_right: Vec<String>,
}

impl Directions {
    pub(crate) fn new(styles: &StyleTable) -> Directions {
        let code = styles
            .id_for("Verbatim Char", StyleKind::Character)
            .map(str::to_owned);
        let left_to_right = ["Source Code", "Cell Output"]
            .into_iter()
            .filter_map(|name| styles.id_for(name, StyleKind::Paragraph))
            .map(str::to_owned)
            .collect();
        Directions { code, left_to_right }
    }

    /// `xml` with `w:rtl` on the right-to-left pieces of its runs.
    pub(crate) fn mark(&self, xml: &str) -> String {
        PARAGRAPH
            .replace_all(xml, |found: &regex::Captures<'_>| {
                self.paragraph(&found[0])
            })
            .into_owned()
    }

    fn paragraph(&self, xml: &str) -> String {
        let runs: Vec<_> = RUN.captures_iter(xml).collect();
        let units: Vec<Vec<(char, &str)>> = runs
            .iter()
            .map(|run| units(run.get(3).unwrap().as_str()))
            .collect();
        if !units.iter().flatten().any(|(c, _)| strong(*c) == Some(Side::R)) {
            return xml.to_owned();
        }
        let code = self.code.as_ref().map(|id| {
            format!("<w:rStyle w:val=\"{}\"/>", super::xml::escape(id))
        });
        let mut kinds = Vec::new();
        for (run, text) in runs.iter().zip(&units) {
            let rpr = run.get(1).map_or("", |rpr| rpr.as_str());
            let latin = code.as_ref().is_some_and(|code| rpr.contains(code));
            kinds.extend(text.iter().map(|&(c, _)| (c, latin)));
        }
        let paragraph_style = PARAGRAPH_STYLE
            .captures(xml)
            .map(|found| found.get(1).unwrap().as_str());
        let base = if paragraph_style
            .is_some_and(|id| self.left_to_right.iter().any(|ltr| ltr == id))
        {
            Side::L
        } else {
            Side::R
        };
        let flags = resolved(&kinds, base);
        let mut out = String::new();
        let mut at = 0;
        let mut cursor = 0;
        for (run, text) in runs.iter().zip(&units) {
            let whole = run.get(0).unwrap();
            let rpr = run.get(1).map_or("", |rpr| rpr.as_str());
            let mine = &flags[cursor..cursor + text.len()];
            cursor += text.len();
            out.push_str(&xml[at..whole.start()]);
            at = whole.end();
            if mine.iter().all(|flag| !flag) {
                out.push_str(whole.as_str());
                continue;
            }
            let mut start = 0;
            while start < text.len() {
                let flag = mine[start];
                let end = (start..text.len())
                    .find(|&i| mine[i] != flag)
                    .unwrap_or(text.len());
                let piece: String =
                    text[start..end].iter().map(|(_, raw)| *raw).collect();
                let props = if flag { with_rtl(rpr) } else { rpr.to_owned() };
                out.push_str(&format!(
                    "<w:r>{props}<w:t xml:space=\"preserve\">{piece}</w:t></w:r>"
                ));
                start = end;
            }
        }
        out.push_str(&xml[at..]);
        out
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    L,
    R,
}

/// A strong direction, or none for a neutral, digit or mark.
fn strong(c: char) -> Option<Side> {
    let code = u32::from(c);
    if (0x0590..=0x08FF).contains(&code)
        || (0xFB1D..=0xFDFF).contains(&code)
        || (0xFE70..=0xFEFF).contains(&code)
    {
        Some(Side::R)
    } else if c.is_alphabetic() {
        Some(Side::L)
    } else {
        None
    }
}

/// The characters of escaped `w:t` text, each with its escaped form.
fn units(text: &str) -> Vec<(char, &str)> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let entity = (c == '&')
            .then(|| rest.find(';').map(|end| (&rest[..=end], end)))
            .flatten()
            .and_then(|(raw, end)| entity(&rest[1..end]).map(|c| (c, raw)));
        let (c, raw) = entity.unwrap_or((c, &rest[..c.len_utf8()]));
        found.push((c, raw));
        rest = &rest[raw.len()..];
    }
    found
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let code = name.strip_prefix('#')?;
            let value = match code.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => code.parse().ok()?,
            };
            char::from_u32(value)
        }
    }
}

/// For each character, whether it resolves right to left in a paragraph of
/// direction `base`; a character marked `true` beside it is Latin.
fn resolved(text: &[(char, bool)], base: Side) -> Vec<bool> {
    let mut last = base;
    let kinds: Vec<Option<Side>> = text
        .iter()
        .map(|&(c, latin)| {
            let side = if latin {
                Some(Side::L)
            } else {
                strong(c).or_else(|| {
                    (c.is_numeric() && last == Side::L).then_some(Side::L)
                })
            };
            if let Some(side) = side {
                last = side;
            }
            side
        })
        .collect();
    let mut out = vec![false; kinds.len()];
    let mut i = 0;
    while i < kinds.len() {
        if let Some(side) = kinds[i] {
            out[i] = side == Side::R;
            i += 1;
            continue;
        }
        let end = (i..kinds.len())
            .find(|&j| kinds[j].is_some())
            .unwrap_or(kinds.len());
        let before = if i == 0 { base } else { kinds[i - 1].unwrap() };
        let after = kinds.get(end).copied().flatten().unwrap_or(base);
        let side = if before == after { before } else { base };
        out[i..end].fill(side == Side::R);
        i = end;
    }
    out
}

/// Run properties with `w:rtl` in its schema place.
fn with_rtl(rpr: &str) -> String {
    if rpr.is_empty() {
        return "<w:rPr><w:rtl/></w:rPr>".into();
    }
    if rpr.contains("<w:rtl") {
        return rpr.to_owned();
    }
    let rank = |name: &str| RPR.iter().position(|known| *known == name);
    let own = rank("w:rtl");
    let at = ELEMENT
        .captures_iter(rpr)
        .skip(1)
        .find(|found| rank(&found[1]) > own)
        .map_or(rpr.len() - "</w:rPr>".len(), |found| {
            found.get(0).unwrap().start()
        });
    format!("{}<w:rtl/>{}", &rpr[..at], &rpr[at..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn directions() -> Directions {
        Directions {
            code: Some("VerbatimChar".into()),
            left_to_right: vec!["SourceCode".into()],
        }
    }

    fn run(text: &str) -> String {
        format!("<w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r>")
    }

    fn rtl(text: &str) -> String {
        format!(
            "<w:r><w:rPr><w:rtl/></w:rPr><w:t xml:space=\"preserve\">{text}</w:t></w:r>"
        )
    }

    #[test]
    fn latin_paragraphs_stay() {
        let xml = format!("<w:p>{}</w:p><w:p/>", run("HTML/PDF 2026."));
        assert_eq!(directions().mark(&xml), xml);
    }

    #[test]
    fn neutrals_take_their_sides() {
        let xml = format!("<w:p>{}</w:p>", run("نص HTML/PDF/Word و 12."));
        assert_eq!(
            directions().mark(&xml),
            format!(
                "<w:p>{}{}{}</w:p>",
                rtl("نص "),
                run("HTML/PDF/Word"),
                rtl(" و 12."),
            )
        );
    }

    #[test]
    fn digits_after_latin_are_latin() {
        let xml = format!("<w:p>{}</w:p>", run("نص Word 2026 نص"));
        assert_eq!(
            directions().mark(&xml),
            format!(
                "<w:p>{}{}{}</w:p>",
                rtl("نص "),
                run("Word 2026"),
                rtl(" نص"),
            )
        );
    }

    #[test]
    fn inline_code_is_latin_whole() {
        let code = concat!(
            "<w:r><w:rPr><w:rStyle w:val=\"VerbatimChar\"/></w:rPr>",
            "<w:t xml:space=\"preserve\">f(x);</w:t></w:r>",
        );
        let xml = format!("<w:p>{}{code}{}</w:p>", run("نص "), run(" نص."));
        assert_eq!(
            directions().mark(&xml),
            format!("<w:p>{}{code}{}</w:p>", rtl("نص "), rtl(" نص.")),
        );
    }

    #[test]
    fn properties_and_entities_keep_their_places() {
        let xml = concat!(
            "<w:p><w:pPr><w:pStyle w:val=\"BodyText\"/></w:pPr>",
            "<w:r><w:rPr><w:b/><w:sz w:val=\"22\"/><w:lang w:val=\"ar\"/>",
            "</w:rPr><w:t>نص &amp; A&amp;B</w:t></w:r>",
            "<w:r><w:tab/></w:r></w:p>",
        );
        assert_eq!(
            directions().mark(xml),
            concat!(
                "<w:p><w:pPr><w:pStyle w:val=\"BodyText\"/></w:pPr>",
                "<w:r><w:rPr><w:b/><w:sz w:val=\"22\"/><w:rtl/>",
                "<w:lang w:val=\"ar\"/></w:rPr>",
                "<w:t xml:space=\"preserve\">نص &amp; </w:t></w:r>",
                "<w:r><w:rPr><w:b/><w:sz w:val=\"22\"/>",
                "<w:lang w:val=\"ar\"/></w:rPr>",
                "<w:t xml:space=\"preserve\">A&amp;B</w:t></w:r>",
                "<w:r><w:tab/></w:r></w:p>",
            )
        );
    }

    #[test]
    fn code_blocks_resolve_left_to_right() {
        let xml = concat!(
            "<w:p><w:pPr><w:pStyle w:val=\"SourceCode\"/></w:pPr>",
            "<w:r><w:t xml:space=\"preserve\">x = 1 # نص نص</w:t></w:r></w:p>",
        );
        assert_eq!(
            directions().mark(xml),
            format!(
                "<w:p><w:pPr><w:pStyle w:val=\"SourceCode\"/></w:pPr>{}{}</w:p>",
                run("x = 1 # "),
                rtl("نص نص"),
            )
        );
    }

    #[test]
    fn rtl_goes_before_later_properties() {
        assert_eq!(
            with_rtl("<w:rPr><w14:ligatures w14:val=\"standard\"/></w:rPr>"),
            "<w:rPr><w:rtl/><w14:ligatures w14:val=\"standard\"/></w:rPr>"
        );
        assert_eq!(
            with_rtl("<w:rPr><w:b/></w:rPr>"),
            "<w:rPr><w:b/><w:rtl/></w:rPr>"
        );
    }
}
