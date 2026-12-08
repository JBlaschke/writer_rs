//! The document keys of the furniture's text (D38): `{title}`,
//! `{subtitle}`, `{author}`, `{date}` and `{meta.KEY}`, filled from the
//! document's metadata once per document, before a backend splits `{page}`
//! and `{pages}` ([`segments`](super::segments)). The values are plain
//! text; each backend escapes them as it escapes any furniture text. Any
//! other `{...}` stays literal.

use std::ops::Range;

use serde_json::Value;

use super::{Design, Furniture};
use crate::ir::DocMeta;

/// A document key that a furniture line names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKey<'a> {
    /// `{title}`.
    Title,
    /// `{subtitle}`.
    Subtitle,
    /// `{author}`: every author's name in source order.
    Author,
    /// `{date}`, as written.
    Date,
    /// `{meta.KEY}`: any front-matter key, by its top-level name: the
    /// fields the frontend keeps apart (`title`, `subtitle`, `date`,
    /// `description`, `lang`, `keywords`, `author`, `abstract`) and every
    /// other key (`DocMeta.vars`).
    Meta(&'a str),
}

impl DocumentKey<'_> {
    /// The key as written in a line, with its braces.
    pub fn placeholder(&self) -> String {
        match self {
            Self::Title => "{title}".into(),
            Self::Subtitle => "{subtitle}".into(),
            Self::Author => "{author}".into(),
            Self::Date => "{date}".into(),
            Self::Meta(key) => format!("{{meta.{key}}}"),
        }
    }

    /// The key's text from `meta`'s fields or its `vars`; `None` when the
    /// document lacks the key. Several authors' names, keywords, or an
    /// array's items, are joined with ", ". A `{meta.KEY}` that is not a
    /// string, number, boolean or an array of those (the abstract's blocks,
    /// a table) is empty.
    pub fn value(&self, meta: &DocMeta) -> Option<String> {
        match self {
            Self::Title => meta.title.clone(),
            Self::Subtitle => meta.subtitle.clone(),
            Self::Date => meta.date.clone(),
            Self::Author => (!meta.authors.is_empty()).then(|| {
                let names: Vec<_> = meta
                    .authors
                    .iter()
                    .map(|author| author.name.as_str())
                    .filter(|name| !name.is_empty())
                    .collect();
                names.join(", ")
            }),
            Self::Meta(key) => match *key {
                "title" => Self::Title.value(meta),
                "subtitle" => Self::Subtitle.value(meta),
                "date" => Self::Date.value(meta),
                "author" | "authors" => Self::Author.value(meta),
                "description" => meta.description.clone(),
                "lang" => meta.lang.clone(),
                "keywords" => (!meta.keywords.is_empty())
                    .then(|| meta.keywords.join(", ")),
                "abstract" => meta.abstract_.as_ref().map(|_| String::new()),
                _ => meta.vars.get(*key).map(meta_text),
            },
        }
    }
}

fn meta_text(value: &Value) -> String {
    fn scalar(value: &Value) -> Option<String> {
        match value {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(flag) => Some(flag.to_string()),
            _ => None,
        }
    }
    match value {
        Value::Array(items) => items
            .iter()
            .map(scalar)
            .collect::<Option<Vec<_>>>()
            .map(|items| items.join(", "))
            .unwrap_or_default(),
        _ => scalar(value).unwrap_or_default(),
    }
}

/// Each document key that `text` names, with its byte range, braces
/// included, in order.
pub fn document_keys(text: &str) -> Vec<(Range<usize>, DocumentKey<'_>)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find('{').map(|at| from + at) {
        from = start + 1;
        let Some(length) = text[from..].find('}') else {
            break;
        };
        let name = &text[from..from + length];
        let key = match name {
            "title" => DocumentKey::Title,
            "subtitle" => DocumentKey::Subtitle,
            "author" => DocumentKey::Author,
            "date" => DocumentKey::Date,
            _ => match name.strip_prefix("meta.") {
                Some(key) if is_key(key) => DocumentKey::Meta(key),
                _ => continue,
            },
        };
        let end = from + length + 1;
        found.push((start..end, key));
        from = end;
    }
    found
}

/// A front-matter key's name: neither empty nor holding a brace or a space.
fn is_key(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(|c: char| c == '{' || c == '}' || c.is_whitespace())
}

/// `text` with each document key replaced by its text from `meta`, a key
/// the document lacks by nothing.
pub fn fill(text: &str, meta: &DocMeta) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut last = 0;
    for (range, key) in document_keys(text) {
        filled.push_str(&text[last..range.start]);
        filled.push_str(&key.value(meta).unwrap_or_default());
        last = range.end;
    }
    filled.push_str(&text[last..]);
    filled
}

impl Design {
    /// Fills the document keys of every header and footer line, both
    /// columns and both variants, from `meta` (D38). The pipeline calls it
    /// once per document, so that every backend and the Typst package's
    /// design input see the same text.
    pub fn fill_document_keys(&mut self, meta: &DocMeta) {
        let slots = [&mut self.page.header, &mut self.page.footer];
        for slot in slots.into_iter().flatten() {
            let variants = [&mut slot.first, &mut slot.rest];
            for furniture in variants.into_iter().flatten() {
                fill_furniture(furniture, meta);
            }
        }
    }
}

fn fill_furniture(furniture: &mut Furniture, meta: &DocMeta) {
    let lines = furniture.lines.iter_mut();
    for line in lines.chain(furniture.right_lines.iter_mut()) {
        if !document_keys(&line.text).is_empty() {
            line.text = fill(&line.text, meta);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ir::Author;

    fn meta() -> DocMeta {
        let author =
            |name: &str| Author { name: name.into(), ..Default::default() };
        let vars = json!({
            "client": "EIT", "number": 42, "ratio": 2.5, "draft": true,
            "tags": ["a", 1, false], "mixed": ["a", {"b": 1}],
            "table": {"a": 1}, "none": null
        });
        DocMeta {
            title: Some("A Title".into()),
            date: Some("29 November 2026".into()),
            authors: vec![author("Ada"), author(""), author("Grace")],
            vars: vars.as_object().unwrap().clone(),
            ..Default::default()
        }
    }

    #[test]
    fn fills_each_document_key() {
        let meta = meta();
        assert_eq!(
            fill("{title} by {author}, {date}", &meta),
            "A Title by Ada, Grace, 29 November 2026"
        );
        assert_eq!(fill("[{subtitle}]", &meta), "[]");
        assert_eq!(fill("{meta.client} {meta.number}", &meta), "EIT 42");
        assert_eq!(fill("{meta.ratio} {meta.draft}", &meta), "2.5 true");
        assert_eq!(fill("{meta.tags}", &meta), "a, 1, false");
        for empty in ["mixed", "table", "none", "missing"] {
            assert_eq!(fill(&format!("<{{meta.{empty}}}>"), &meta), "<>");
        }
    }

    /// The keys the frontend keeps out of `vars` read their own fields.
    #[test]
    fn meta_reads_the_frontends_own_fields() {
        let meta = DocMeta {
            keywords: vec!["alpha".into(), "beta".into()],
            description: Some("A description".into()),
            lang: Some("en-GB".into()),
            ..meta()
        };
        assert_eq!(
            fill("{meta.keywords}|{meta.description}|{meta.lang}", &meta),
            "alpha, beta|A description|en-GB"
        );
        for (key, direct) in
            [("title", "{title}"), ("date", "{date}"), ("author", "{author}")]
        {
            assert_eq!(
                fill(&format!("{{meta.{key}}}"), &meta),
                fill(direct, &meta)
            );
        }
        assert_eq!(DocumentKey::Meta("subtitle").value(&meta), None);
        assert_eq!(DocumentKey::Meta("abstract").value(&meta), None);
        let meta = DocMeta { abstract_: Some(Vec::new()), ..meta };
        assert_eq!(
            DocumentKey::Meta("abstract").value(&meta),
            Some(String::new())
        );
    }

    #[test]
    fn other_braces_stay_literal() {
        let meta = meta();
        for text in [
            "{page} of {pages}", "{other}", "{meta.}", "{meta.a b}", "{Title}",
            "{title", "title}", "{}",
        ] {
            assert_eq!(fill(text, &meta), text);
        }
        assert_eq!(fill("{{title}}", &meta), "{A Title}");
        assert_eq!(fill("{page}: {title}", &meta), "{page}: A Title");
    }

    #[test]
    fn names_the_keys_in_order() {
        let keys: Vec<_> = document_keys("{date} {x} {meta.client} {title}")
            .into_iter()
            .map(|(range, key)| (range, key.placeholder()))
            .collect();
        assert_eq!(
            keys,
            [
                (0..6, "{date}".to_owned()),
                (11..24, "{meta.client}".to_owned()),
                (25..32, "{title}".to_owned()),
            ]
        );
    }

    #[test]
    fn a_document_without_authors_lacks_the_key() {
        let meta = DocMeta::default();
        assert_eq!(DocumentKey::Author.value(&meta), None);
        assert_eq!(DocumentKey::Title.value(&meta), None);
        assert_eq!(DocumentKey::Meta("x").value(&meta), None);
        assert_eq!(fill("{author}{title}", &meta), "");
    }
}
