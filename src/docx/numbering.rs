//! DOCX list numbering definitions (docx-output.md §3).
//! Owner: T04. Stub created by T00.

use std::sync::LazyLock;

use crate::design::{Lists, Pt, defaults};
use crate::error::{Error, Result};

use super::design::twips;
use super::validate::parse_xml;
use super::xml::{NS_W, XML_HEAD, escape};

/// Nine-level bullet and decimal definitions with per-list instances.
///
/// Reference definitions below pandoc's reserved ranges are retained. Writer's
/// instances start at 1001 and follow the order in which lists are emitted.
/// Writer's own levels follow the design's list geometry (R13 §3.4 M11).
#[derive(Debug, Clone)]
pub struct Numbering {
    root: String,
    pictures: Vec<String>,
    abstracts: Vec<String>,
    kept_nums: Vec<String>,
    cleanup: Vec<String>,
    other: Vec<String>,
    nums: Vec<String>,
    next_id: u32,
    geometry: ListGeometry,
}

/// `[design.lists]` in twips, which writer's numbering levels and the
/// emitter's own list paragraphs share (R13 §3.4 M11): the text of level
/// `k` (from 0) at `indent · (k + 1)`, the marker right-aligned `gap`
/// before it, and the bullets by level, repeating. A key the design leaves
/// unset is layer 0's.
#[derive(Debug, Clone, PartialEq)]
pub struct ListGeometry {
    /// The indent of each level.
    pub indent: u32,
    /// The space between a marker's right edge and the text.
    pub gap: u32,
    /// The bullets by level, repeating; never empty.
    pub bullets: Vec<String>,
}

impl ListGeometry {
    /// The geometry of `lists`, with layer 0's values where it sets none.
    pub fn of(lists: &Lists) -> Self {
        let builtin = &defaults::builtin().lists;
        let length = |own: Option<Pt>, base: Option<Pt>| {
            twips(own.or(base).expect("layer 0 sets the list geometry"))
        };
        let bullets = [&lists.bullets, &builtin.bullets]
            .into_iter()
            .flatten()
            .find(|bullets| !bullets.is_empty())
            .cloned()
            .expect("layer 0 sets the bullets");
        Self {
            indent: length(lists.indent, builtin.indent),
            gap: length(lists.marker_gap, builtin.marker_gap),
            bullets,
        }
    }

    /// The text's left indent at `level`, from 0.
    pub fn left(&self, level: u8) -> u32 {
        self.indent * (u32::from(level) + 1)
    }

    /// The bullet at `level`, from 0.
    pub fn bullet(&self, level: u8) -> &str {
        &self.bullets[usize::from(level) % self.bullets.len()]
    }

    /// Level `level` of the bullet (`ordered` false) or decimal definition:
    /// the marker right-aligned `gap` before the text, in the paragraph's
    /// font (no run properties), then a tab to the text, or nothing when
    /// the gap is 0.
    fn level(&self, level: u8, ordered: bool) -> String {
        let left = self.left(level);
        let gap = self.gap;
        let (start, format, text) = if ordered {
            ("<w:start w:val=\"1\"/>", "decimal", format!("%{}.", level + 1))
        } else {
            ("", "bullet", escape(self.bullet(level)))
        };
        let suffix = if gap == 0 {
            "<w:suff w:val=\"nothing\"/>"
        } else {
            ""
        };
        let tab = format!("<w:tab w:val=\"num\" w:pos=\"{left}\"/>");
        let ind = format!("<w:ind w:left=\"{left}\" w:hanging=\"{gap}\"/>");
        format!(
            "<w:lvl w:ilvl=\"{level}\">{start}<w:numFmt w:val=\"{format}\"/>\
             {suffix}<w:lvlText w:val=\"{text}\"/><w:lvlJc w:val=\"right\"/>\
             <w:pPr><w:tabs>{tab}</w:tabs>{ind}</w:pPr></w:lvl>"
        )
    }
}

struct Builtin {
    root: String,
    /// The two definitions without their levels: bullets (991), then
    /// decimals (99411).
    shells: Vec<String>,
}

static BUILTIN: LazyLock<Builtin> = LazyLock::new(|| {
    // This embedded, checked-in XML is validated by builtin_levels below.
    let source = crate::vendor::get_str("docx/numbering.xml")
        .expect("built-in numbering asset is present and UTF-8");
    let tree = parse_xml(&source).expect("built-in numbering is valid XML");
    Builtin {
        root: source[tree.range.start..tree.open_end].into(),
        shells: tree
            .children
            .iter()
            .filter(|child| child.name == "w:abstractNum")
            .map(|child| source[child.range.clone()].into())
            .collect(),
    }
});

impl Numbering {
    /// Starts with writer's bullet and decimal definitions, laid out by
    /// `lists`, and no list instances.
    pub fn builtin(lists: &Lists) -> Self {
        Self {
            root: BUILTIN.root.clone(),
            pictures: Vec::new(),
            abstracts: Vec::new(),
            kept_nums: Vec::new(),
            cleanup: Vec::new(),
            other: Vec::new(),
            nums: Vec::new(),
            next_id: 1001,
            geometry: ListGeometry::of(lists),
        }
    }

    /// Retains a reference part outside the reserved abstract/instance ranges.
    ///
    /// Abstract definitions with ids ≥990 and instances with ids ≥1000 are
    /// replaced by writer's definitions, laid out by `lists`. A missing part
    /// uses the built-in root.
    pub fn from_reference(
        numbering_xml: Option<&str>, lists: &Lists,
    ) -> Result<Self> {
        let Some(source) = numbering_xml else {
            return Ok(Self::builtin(lists));
        };
        let tree = parse_xml(source).map_err(|error| {
            Error::Other(format!("invalid numbering.xml: {error}"))
        })?;
        if tree.name != "w:numbering" || tree.attr("xmlns:w") != Some(NS_W) {
            return Err(Error::Other(
                "numbering.xml must have a WordprocessingML w:numbering root"
                    .into(),
            ));
        }
        let mut table = Self::builtin(lists);
        table.root = source[tree.range.start..tree.open_end].into();
        if table.root.ends_with("/>") {
            table.root.truncate(table.root.len() - 2);
            table.root.push('>');
        }
        for child in &tree.children {
            let raw = source[child.range.clone()].to_owned();
            match child.name.as_str() {
                "w:numPicBullet" => table.pictures.push(raw),
                "w:abstractNum" => {
                    if numeric_id(child.attr("w:abstractNumId"))? < 990 {
                        table.abstracts.push(raw);
                    }
                }
                "w:num" => {
                    if numeric_id(child.attr("w:numId"))? < 1000 {
                        table.kept_nums.push(raw);
                    }
                }
                "w:numIdMacAtCleanup" => table.cleanup.push(raw),
                _ => table.other.push(raw),
            }
        }
        Ok(table)
    }

    /// The list geometry writer's levels follow.
    pub fn geometry(&self) -> &ListGeometry {
        &self.geometry
    }

    /// Adds a bullet-list instance and returns its `w:numId`.
    pub fn bullet(&mut self) -> u32 {
        self.instance(991, None)
    }

    /// Adds a decimal-list instance, overriding the start on all nine levels.
    pub fn ordered(&mut self, start: u64) -> u32 {
        self.instance(99411, Some(start))
    }

    fn instance(&mut self, abstract_id: u32, start: Option<u64>) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let mut body = format!(
            "<w:num w:numId=\"{id}\"><w:abstractNumId w:val=\"{abstract_id}\"/>"
        );
        if let Some(start) = start {
            for level in 0..9 {
                body.push_str(&format!(
                    "<w:lvlOverride w:ilvl=\"{level}\"><w:startOverride w:val=\"{start}\"/></w:lvlOverride>"
                ));
            }
        }
        body.push_str("</w:num>");
        self.nums.push(body);
        id
    }

    /// Writer's two definitions with their nine levels each.
    fn builtin_abstracts(&self) -> Vec<String> {
        BUILTIN
            .shells
            .iter()
            .enumerate()
            .map(|(index, shell)| {
                let open = shell
                    .strip_suffix("</w:abstractNum>")
                    .expect("a built-in definition with a closing tag");
                let levels: String = (0..9)
                    .map(|level| self.geometry.level(level, index == 1))
                    .collect();
                format!("{open}{levels}</w:abstractNum>")
            })
            .collect()
    }

    /// Serializes pictures, abstracts, instances and cleanup in OOXML order.
    pub fn to_xml(&self) -> String {
        let mut result = format!("{XML_HEAD}{}", self.root);
        for group in [
            &self.pictures,
            &self.abstracts,
            &self.builtin_abstracts(),
            &self.kept_nums,
            &self.nums,
            &self.cleanup,
            &self.other,
        ] {
            for child in group {
                result.push_str(child);
            }
        }
        result.push_str("</w:numbering>");
        result
    }
}

fn numeric_id(value: Option<&str>) -> Result<u64> {
    value.and_then(|value| value.parse().ok()).ok_or_else(|| {
        Error::Other(
            "numbering.xml has a missing or invalid numbering id".into(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn child<'a>(
        node: &'a super::super::validate::XmlNode, name: &str,
    ) -> &'a super::super::validate::XmlNode {
        node.children.iter().find(|child| child.name == name).unwrap()
    }

    fn layer_zero() -> &'static Lists {
        &defaults::builtin().lists
    }

    #[test]
    fn builtin_shells() {
        let source = crate::vendor::get_str("docx/numbering.xml").unwrap();
        let tree = parse_xml(&source).unwrap();
        assert_eq!(tree.children.len(), 2);
        for (index, shell) in tree.children.iter().enumerate() {
            assert_eq!(shell.name, "w:abstractNum");
            assert_eq!(
                shell.attr("w:abstractNumId"),
                Some(if index == 0 { "991" } else { "99411" })
            );
            assert_eq!(
                child(shell, "w:multiLevelType").attr("w:val"),
                Some("multilevel")
            );
            assert!(shell.children.iter().all(|node| node.name != "w:lvl"));
        }
    }

    /// R13 §3.4 M11 at layer 0: the text 2.75em (605 twips) per level,
    /// the marker right-aligned 0.75em (165) before it, D24's bullets
    /// cycling, and no run properties, so the marker is in the paragraph's
    /// font (C2).
    #[test]
    fn builtin_levels() {
        let output = Numbering::builtin(layer_zero()).to_xml();
        let tree = parse_xml(&output).unwrap();
        assert_eq!(tree.children.len(), 2);
        for (index, definition) in tree.children.iter().enumerate() {
            let levels: Vec<_> = definition
                .children
                .iter()
                .filter(|node| node.name == "w:lvl")
                .collect();
            assert_eq!(levels.len(), 9);
            for (level, node) in levels.iter().enumerate() {
                assert_eq!(
                    node.attr("w:ilvl"),
                    Some(level.to_string().as_str())
                );
                let left = (605 * (level + 1)).to_string();
                let props = child(node, "w:pPr");
                let ind = child(props, "w:ind");
                assert_eq!(ind.attr("w:left"), Some(left.as_str()));
                assert_eq!(ind.attr("w:hanging"), Some("165"));
                let tab = child(child(props, "w:tabs"), "w:tab");
                assert_eq!(tab.attr("w:val"), Some("num"));
                assert_eq!(tab.attr("w:pos"), Some(left.as_str()));
                assert_eq!(child(node, "w:lvlJc").attr("w:val"), Some("right"));
                assert!(node.children.iter().all(|n| n.name != "w:rPr"));
                assert!(node.children.iter().all(|n| n.name != "w:suff"));
                let text = child(node, "w:lvlText").attr("w:val").unwrap();
                if index == 0 {
                    assert_eq!(
                        child(node, "w:numFmt").attr("w:val"),
                        Some("bullet")
                    );
                    assert_eq!(text, ["•", "◦", "‣"][level % 3]);
                } else {
                    assert_eq!(child(node, "w:start").attr("w:val"), Some("1"));
                    assert_eq!(
                        child(node, "w:numFmt").attr("w:val"),
                        Some("decimal")
                    );
                    assert_eq!(text, format!("%{}.", level + 1));
                }
            }
        }
    }

    /// A design's `[design.lists]` lays the levels out; a gap of 0 leaves
    /// no tab after the marker, and the bullets repeat by their own count.
    #[test]
    fn levels_follow_the_design() {
        let lists = Lists {
            indent: Some(Pt(20.0)),
            marker_gap: Some(Pt(0.0)),
            bullets: Some(vec!["–".into(), "<&>".into()]),
            ..Lists::default()
        };
        let output = Numbering::builtin(&lists).to_xml();
        assert!(output.contains(concat!(
            "<w:lvl w:ilvl=\"2\"><w:numFmt w:val=\"bullet\"/>",
            "<w:suff w:val=\"nothing\"/><w:lvlText w:val=\"–\"/>",
            "<w:lvlJc w:val=\"right\"/><w:pPr><w:tabs>",
            "<w:tab w:val=\"num\" w:pos=\"1200\"/></w:tabs>",
            "<w:ind w:left=\"1200\" w:hanging=\"0\"/></w:pPr></w:lvl>"
        )));
        assert!(output.contains("<w:lvlText w:val=\"&lt;&amp;&gt;\"/>"));
        let empty = Lists { bullets: Some(Vec::new()), ..Lists::default() };
        assert_eq!(
            Numbering::builtin(&empty).geometry().bullets,
            ["•", "◦", "‣"]
        );
    }

    #[test]
    fn num_ids_from_1001() {
        let mut table = Numbering::builtin(layer_zero());
        assert_eq!(table.bullet(), 1001);
        assert_eq!(table.ordered(1), 1002);
        assert_eq!(table.bullet(), 1003);
    }

    #[test]
    fn ordered_overrides_nine_levels() {
        let mut table = Numbering::builtin(layer_zero());
        table.ordered(7);
        let tree = parse_xml(&table.to_xml()).unwrap();
        let num = child(&tree, "w:num");
        assert_eq!(child(num, "w:abstractNumId").attr("w:val"), Some("99411"));
        assert_eq!(num.children.len(), 10);
        for (level, override_) in num.children[1..].iter().enumerate() {
            assert_eq!(override_.name, "w:lvlOverride");
            assert_eq!(
                override_.attr("w:ilvl"),
                Some(level.to_string().as_str())
            );
            assert_eq!(
                child(override_, "w:startOverride").attr("w:val"),
                Some("7")
            );
        }
    }

    #[test]
    fn reference_filter_and_order() {
        let reference = format!(
            concat!(
                "<w:numbering xmlns:w=\"{}\" xmlns:x=\"urn:kept\">",
                "<w:numIdMacAtCleanup w:val=\"9\"/>",
                "<w:num w:numId=\"1000\"><w:abstractNumId w:val=\"991\"/></w:num>",
                "<w:num w:numId=\"5\"><w:abstractNumId w:val=\"5\"/></w:num>",
                "<w:abstractNum w:abstractNumId=\"991\"/>",
                "<w:abstractNum w:abstractNumId=\"990\"/>",
                "<w:abstractNum w:abstractNumId=\"5\"/>",
                "<w:numPicBullet w:numPicBulletId=\"2\"/>",
                "</w:numbering>",
            ),
            NS_W
        );
        let mut table =
            Numbering::from_reference(Some(&reference), layer_zero()).unwrap();
        table.bullet();
        let output = table.to_xml();
        let tree = parse_xml(&output).unwrap();
        assert_eq!(tree.attr("xmlns:x"), Some("urn:kept"));
        assert_eq!(
            tree.children
                .iter()
                .map(|node| node.name.as_str())
                .collect::<Vec<_>>(),
            [
                "w:numPicBullet", "w:abstractNum", "w:abstractNum",
                "w:abstractNum", "w:num", "w:num", "w:numIdMacAtCleanup"
            ]
        );
        assert_eq!(output.matches("w:abstractNumId=\"991\"").count(), 1);
        assert!(!output.contains("w:abstractNumId=\"990\""));
        assert!(!output.contains("w:numId=\"1000\""));
        assert!(output.contains("<w:abstractNum w:abstractNumId=\"5\"/>"));
        assert!(output.contains(
            "<w:num w:numId=\"5\"><w:abstractNumId w:val=\"5\"/></w:num>"
        ));
    }

    #[test]
    fn no_lists_no_num() {
        let output = Numbering::builtin(layer_zero()).to_xml();
        let tree = parse_xml(&output).unwrap();
        assert_eq!(tree.children.len(), 2);
        assert!(tree.children.iter().all(|node| node.name == "w:abstractNum"));
        assert_eq!(
            Numbering::from_reference(None, layer_zero()).unwrap().to_xml(),
            output
        );
    }

    #[test]
    fn malformed_reference_is_an_error() {
        for reference in [
            "<w:numbering>",
            "<x/>",
            &format!("<w:numbering xmlns:w=\"{NS_W}\"><w:num/></w:numbering>"),
        ] {
            assert!(
                Numbering::from_reference(Some(reference), layer_zero())
                    .is_err()
            );
        }
        assert!(
            parse_xml(
                &Numbering::from_reference(
                    Some(&format!("<w:numbering xmlns:w=\"{NS_W}\"/>")),
                    layer_zero()
                )
                .unwrap()
                .to_xml()
            )
            .is_ok()
        );
    }
}
