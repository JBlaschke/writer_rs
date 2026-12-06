//! DOCX styles and style resolution (docx-output.md §2).
//! Owner: T04. Stub created by T00.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::LazyLock;

use crate::design::{Design, defaults};
use crate::error::{Diagnostics, Error, Result};

use super::lines::{FaceQuery, WordLines};
use super::validate::{XmlNode, parse_xml};
use super::xml::{NS_W, PPR, Props, RPR, STYLE, XML_HEAD, escape};

/// WordprocessingML style category, used together with the style's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StyleKind {
    /// A paragraph style (`w:pStyle`).
    Paragraph,
    /// A character style (`w:rStyle`).
    Character,
    /// A table style (`w:tblStyle`).
    Table,
}

impl StyleKind {
    fn xml_name(self) -> &'static str {
        match self {
            Self::Paragraph => "paragraph",
            Self::Character => "character",
            Self::Table => "table",
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            Self::Paragraph => "Paragraph",
            Self::Character => "Char",
            Self::Table => "Table",
        }
    }

    fn base(self) -> &'static str {
        match self {
            Self::Paragraph => "Body Text",
            Self::Character => "Body Text Char",
            Self::Table => "Table",
        }
    }

    fn parse(value: Option<&str>) -> Option<Self> {
        match value? {
            "paragraph" => Some(Self::Paragraph),
            "character" => Some(Self::Character),
            "table" => Some(Self::Table),
            _ => None,
        }
    }
}

/// The 103 built-in names and kinds from `docx-output.md` §2.3.
pub const VOCABULARY: &[(&str, StyleKind)] = &[
    ("Normal", StyleKind::Paragraph),
    ("Body Text", StyleKind::Paragraph),
    ("First Paragraph", StyleKind::Paragraph),
    ("Compact", StyleKind::Paragraph),
    ("List Item", StyleKind::Paragraph),
    ("Title", StyleKind::Paragraph),
    ("Subtitle", StyleKind::Paragraph),
    ("Author", StyleKind::Paragraph),
    ("Date", StyleKind::Paragraph),
    ("Abstract Title", StyleKind::Paragraph),
    ("Abstract", StyleKind::Paragraph),
    ("Bibliography", StyleKind::Paragraph),
    ("heading 1", StyleKind::Paragraph),
    ("heading 2", StyleKind::Paragraph),
    ("heading 3", StyleKind::Paragraph),
    ("heading 4", StyleKind::Paragraph),
    ("heading 5", StyleKind::Paragraph),
    ("heading 6", StyleKind::Paragraph),
    ("Title Char", StyleKind::Character),
    ("Subtitle Char", StyleKind::Character),
    ("Heading 1 Char", StyleKind::Character),
    ("Heading 2 Char", StyleKind::Character),
    ("Heading 3 Char", StyleKind::Character),
    ("Heading 4 Char", StyleKind::Character),
    ("Heading 5 Char", StyleKind::Character),
    ("Heading 6 Char", StyleKind::Character),
    ("Block Text", StyleKind::Paragraph),
    ("Footnote Text", StyleKind::Paragraph),
    ("Footnote Block Text", StyleKind::Paragraph),
    ("Definition Term", StyleKind::Paragraph),
    ("Definition", StyleKind::Paragraph),
    ("Caption", StyleKind::Paragraph),
    ("Table Caption", StyleKind::Paragraph),
    ("Image Caption", StyleKind::Paragraph),
    ("Figure", StyleKind::Paragraph),
    ("Captioned Figure", StyleKind::Paragraph),
    ("TOC Heading", StyleKind::Paragraph),
    ("toc 1", StyleKind::Paragraph),
    ("toc 2", StyleKind::Paragraph),
    ("toc 3", StyleKind::Paragraph),
    ("toc 4", StyleKind::Paragraph),
    ("toc 5", StyleKind::Paragraph),
    ("toc 6", StyleKind::Paragraph),
    ("Source Code", StyleKind::Paragraph),
    ("footer", StyleKind::Paragraph),
    ("Default Paragraph Font", StyleKind::Character),
    ("Body Text Char", StyleKind::Character),
    ("Verbatim Char", StyleKind::Character),
    ("Section Number", StyleKind::Character),
    ("Footnote Reference", StyleKind::Character),
    ("Subcaption", StyleKind::Character),
    ("Hyperlink", StyleKind::Character),
    ("Normal Table", StyleKind::Table),
    ("Table", StyleKind::Table),
    ("KeywordTok", StyleKind::Character),
    ("DataTypeTok", StyleKind::Character),
    ("DecValTok", StyleKind::Character),
    ("BaseNTok", StyleKind::Character),
    ("FloatTok", StyleKind::Character),
    ("ConstantTok", StyleKind::Character),
    ("CharTok", StyleKind::Character),
    ("SpecialCharTok", StyleKind::Character),
    ("StringTok", StyleKind::Character),
    ("VerbatimStringTok", StyleKind::Character),
    ("SpecialStringTok", StyleKind::Character),
    ("ImportTok", StyleKind::Character),
    ("CommentTok", StyleKind::Character),
    ("DocumentationTok", StyleKind::Character),
    ("AnnotationTok", StyleKind::Character),
    ("CommentVarTok", StyleKind::Character),
    ("OtherTok", StyleKind::Character),
    ("FunctionTok", StyleKind::Character),
    ("VariableTok", StyleKind::Character),
    ("ControlFlowTok", StyleKind::Character),
    ("OperatorTok", StyleKind::Character),
    ("BuiltInTok", StyleKind::Character),
    ("ExtensionTok", StyleKind::Character),
    ("PreprocessorTok", StyleKind::Character),
    ("AttributeTok", StyleKind::Character),
    ("RegionMarkerTok", StyleKind::Character),
    ("InformationTok", StyleKind::Character),
    ("WarningTok", StyleKind::Character),
    ("AlertTok", StyleKind::Character),
    ("ErrorTok", StyleKind::Character),
    ("NormalTok", StyleKind::Character),
    ("Callout", StyleKind::Paragraph),
    ("Callout Note", StyleKind::Paragraph),
    ("Callout Tip", StyleKind::Paragraph),
    ("Callout Important", StyleKind::Paragraph),
    ("Callout Warning", StyleKind::Paragraph),
    ("Callout Caution", StyleKind::Paragraph),
    ("Callout Title", StyleKind::Character),
    ("Equation", StyleKind::Paragraph),
    ("Horizontal Rule", StyleKind::Paragraph),
    ("Cell Prompt", StyleKind::Paragraph),
    ("Cell Output", StyleKind::Paragraph),
    ("Code Line Number", StyleKind::Character),
    ("Heading 1 Unlisted", StyleKind::Paragraph),
    ("Heading 2 Unlisted", StyleKind::Paragraph),
    ("Heading 3 Unlisted", StyleKind::Paragraph),
    ("Heading 4 Unlisted", StyleKind::Paragraph),
    ("Heading 5 Unlisted", StyleKind::Paragraph),
    ("Heading 6 Unlisted", StyleKind::Paragraph),
];

/// The §2.3 paragraph name whose normalised key equals `name`'s, if any.
///
/// A design style of such a name restyles writer's own definition instead
/// of adding one, and writer's emitters select it by name.
pub fn vocabulary_paragraph(name: &str) -> Option<&'static str> {
    let key = crate::design::normalise_style_key(name);
    VOCABULARY
        .iter()
        .find(|(candidate, kind)| {
            *kind == StyleKind::Paragraph
                && crate::design::normalise_style_key(candidate) == key
        })
        .map(|(candidate, _)| *candidate)
}

/// The §2.3 character name whose normalised key equals `name`'s, if any.
///
/// A design style of such a name (Verbatim Char, Callout Title) restyles
/// writer's own character definition, whose run properties it holds.
pub(crate) fn vocabulary_character(name: &str) -> Option<&'static str> {
    let key = crate::design::normalise_style_key(name);
    VOCABULARY
        .iter()
        .find(|(candidate, kind)| {
            *kind == StyleKind::Character
                && crate::design::normalise_style_key(candidate) == key
        })
        .map(|(candidate, _)| *candidate)
}

/// The paragraph style of the page furniture's header lines.
///
/// §2.3 has no header entry, so the name gets a custom definition unless the
/// design or a reference defines it. The footer lines use §2.3's `footer`.
pub const HEADER: &str = "Header";

/// The built-in id of Source Code, which stays left to right in a
/// right-to-left document (D61).
const CODE: &str = "SourceCode";

/// Whether writer's own paragraphs select a design style of this name.
///
/// §2.3 paragraph names qualify by normalised key, as the design installs
/// them; [`HEADER`] qualifies case-insensitively, as a custom name resolves.
pub fn writer_selects(name: &str) -> bool {
    vocabulary_paragraph(name).is_some() || name.eq_ignore_ascii_case(HEADER)
}

#[derive(Debug, Clone)]
struct Definition {
    id: String,
    name: String,
    kind: Option<StyleKind>,
    default: bool,
    references: Vec<(String, String)>,
    raw: String,
}

impl Definition {
    fn parse(source: &str, node: &XmlNode) -> Result<Self> {
        let id = node.attr("w:styleId").ok_or_else(|| {
            Error::Other("styles.xml has a style without w:styleId".into())
        })?;
        let name = child(node, "w:name")
            .and_then(|node| node.attr("w:val"))
            .unwrap_or(id);
        let references = node
            .children
            .iter()
            .filter(|child| {
                matches!(child.name.as_str(), "w:basedOn" | "w:next" | "w:link")
            })
            .filter_map(|child| {
                child
                    .attr("w:val")
                    .map(|value| (child.name.clone(), value.into()))
            })
            .collect();
        Ok(Self {
            id: id.into(),
            name: name.into(),
            kind: StyleKind::parse(node.attr("w:type")),
            default: matches!(
                node.attr("w:default"),
                Some("1" | "true" | "on")
            ),
            references,
            raw: source[node.range.clone()].into(),
        })
    }
}

struct Builtin {
    source: String,
    definitions: Vec<Definition>,
    by_name: BTreeMap<(StyleKind, String), usize>,
    by_id: BTreeMap<String, usize>,
}

static BUILTIN: LazyLock<Builtin> = LazyLock::new(|| {
    // The embedded definitions and their closure are checked by the tests
    // below.
    let source = crate::vendor::get_str("docx/styles.xml")
        .expect("built-in styles asset is present and UTF-8");
    let root = style_root(&source).expect("built-in styles are valid XML");
    let definitions: Vec<_> = root
        .children
        .iter()
        .filter(|child| child.name == "w:style")
        .map(|child| {
            Definition::parse(&source, child).expect("built-in style has an id")
        })
        .collect();
    let by_name = definitions
        .iter()
        .enumerate()
        .filter_map(|(index, def)| {
            def.kind.map(|kind| ((kind, def.name.to_lowercase()), index))
        })
        .collect();
    let by_id = definitions
        .iter()
        .enumerate()
        .map(|(index, def)| (def.id.clone(), index))
        .collect();
    Builtin { source, definitions, by_name, by_id }
});

/// Case-insensitive, name-based style lookup with reference formatting intact.
///
/// Built-in definitions are appended only as needed, including their linked,
/// next and base styles. Ids are reserved before following those references so
/// a paragraph and its character counterpart can link to each other.
#[derive(Debug, Clone)]
pub struct StyleTable {
    design: Design,
    lines: WordLines,
    source: String,
    append_at: usize,
    appended: Vec<String>,
    names: BTreeMap<(StyleKind, String), String>,
    ids: BTreeSet<String>,
    defaults: BTreeSet<StyleKind>,
    diagnostics: Diagnostics,
    /// Design styles whose definition writer wrote with a frame.
    framed: BTreeSet<String>,
    /// Design div styles writer wrote with a space key, by style id, with
    /// the space before and after (twips) the paragraphs of one div keep
    /// between themselves (design.md §8.5).
    blocks: BTreeMap<String, (u32, u32)>,
    /// The design styles of blocks with a keep key, by style id: whether
    /// each keeps its block with the next and whether it keeps it together
    /// (T117, C70). A div's, a block quote's or a callout's keeps belong to
    /// the block, which `Emitter::styled_blocks` and `Emitter::callout` write
    /// on each of its paragraphs, so the definition carries none.
    keeps: BTreeMap<String, (bool, bool)>,
    /// Layer 0's own div styles (`center`, `small`, ...) not written yet:
    /// a document writes one when a div selects it ([`Self::div_style`]),
    /// as it writes [`HEADER`] only with a header slot (T117).
    deferred: BTreeSet<String>,
    /// The design styles written in a face writer looked up for their
    /// weight, by style id (C77, [`Self::face_query`]).
    faces: BTreeMap<String, FaceQuery>,
    /// The document's language runs right to left ([`Self::set_lang`]):
    /// writer's Source Code, appended now or later, stays left to right.
    rtl: bool,
}

impl StyleTable {
    /// Starts with `docDefaults` and one default style of each kind, from
    /// layer 0 (D72, C131).
    pub fn builtin() -> Self {
        Self::generated(defaults::builtin())
    }

    /// Starts with design defaults, appending vocabulary styles as needed.
    /// The design is declared: layer 0, or a design merged over it.
    ///
    /// Line height multiples assume [`DEFAULT_SINGLE_LINE`] for every font;
    /// [`Self::generated_with_lines`] takes the fonts' own.
    ///
    /// [`DEFAULT_SINGLE_LINE`]: super::lines::DEFAULT_SINGLE_LINE
    pub fn generated(design: &Design) -> Self {
        Self::generated_with_lines(design, WordLines::default())
    }

    /// [`Self::generated`] with Word's single line of the design's fonts.
    pub fn generated_with_lines(design: &Design, lines: WordLines) -> Self {
        // Both the source and its selected definitions are repository assets.
        let tree = style_root(&BUILTIN.source)
            .expect("checked built-in styles have a styles root");
        let mut source = format!(
            "{XML_HEAD}{}",
            &BUILTIN.source[tree.range.start..tree.open_end]
        );
        for node in &tree.children {
            if node.name == "w:docDefaults"
                || (node.name == "w:style"
                    && matches!(
                        node.attr("w:default"),
                        Some("1" | "true" | "on")
                    ))
            {
                source.push_str(&BUILTIN.source[node.range.clone()]);
            }
        }
        source.push_str("</w:styles>");
        let source = super::design::apply_tokens(&source, design, &lines);
        let mut table =
            Self::read(&source).expect("selected built-in styles are valid");
        table.design = design.clone();
        table.lines = lines;
        table.install_design_styles(&BTreeSet::new());
        table
    }

    /// Keeps the reference's root and children, supplying missing known ids.
    ///
    /// A matching reference name wins entirely, including localized ids and
    /// formatting. Definitions needed by its `basedOn`, `next` and `link`
    /// references are appended when the target is one of writer's known ids.
    pub fn from_reference(styles_xml: &str) -> Result<Self> {
        Self::from_reference_with_design(styles_xml, defaults::builtin())
    }

    /// Keeps reference formatting and applies tokens only to missing styles.
    pub fn from_reference_with_design(
        styles_xml: &str, design: &Design,
    ) -> Result<Self> {
        Self::from_reference_with_lines(
            styles_xml,
            design,
            WordLines::default(),
        )
    }

    /// [`Self::from_reference_with_design`] with Word's single line of the
    /// design's fonts.
    pub fn from_reference_with_lines(
        styles_xml: &str, design: &Design, lines: WordLines,
    ) -> Result<Self> {
        let mut table = Self::read(styles_xml)?;
        table.lines = lines;
        let reference_names = table.names.keys().cloned().collect();
        table.design = design.clone();
        let tree = style_root(styles_xml)?;
        let references: Vec<_> = tree
            .children
            .iter()
            .filter(|node| node.name == "w:style")
            .map(|node| Definition::parse(styles_xml, node))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flat_map(|def| def.references)
            .map(|(_, id)| id)
            .collect();
        for id in references {
            if !table.ids.contains(&id)
                && let Some(&index) = BUILTIN.by_id.get(&id)
            {
                let definition = &BUILTIN.definitions[index];
                let kind = definition.kind.expect("built-in style has a kind");
                if table.id_for(&definition.name, kind).is_some() {
                    // A localized name may already have another id. The raw
                    // reference still names this id, so retain both
                    // definitions.
                    table.append_builtin(index, &definition.name, false);
                } else {
                    table.ensure(&definition.name, kind);
                }
            }
        }
        table.install_design_styles(&reference_names);
        Ok(table)
    }

    /// Word's single line of the design's fonts.
    pub(crate) fn lines(&self) -> &WordLines {
        &self.lines
    }

    /// Returns a preserved or appended style definition by its reserved id.
    pub(crate) fn definition_xml(&self, id: &str) -> Option<String> {
        for raw in &self.appended {
            let wrapper = format!("<root xmlns:w=\"{NS_W}\">{raw}</root>");
            let root = parse_xml(&wrapper).ok()?;
            let tree = root.children.first()?;
            if tree.attr("w:styleId") == Some(id) {
                return Some(raw.clone());
            }
        }
        let tree = style_root(&self.source).ok()?;
        let node = tree.children.iter().find(|node| {
            node.name == "w:style" && node.attr("w:styleId") == Some(id)
        })?;
        Some(self.source[node.range.clone()].into())
    }

    /// Gives the character style that `paragraph` links to (`w:link`, as
    /// `Title` links `Title Char`) the paragraph style's run properties, as
    /// Word keeps a linked pair: text set in the character style looks like
    /// the paragraph style's. A character style the reference document
    /// defines keeps its own.
    fn link_run_properties(
        &mut self, paragraph: &str,
        reference_names: &BTreeSet<(StyleKind, String)>,
    ) {
        let parse = |xml: &str| {
            let wrapper = format!("<root xmlns:w=\"{NS_W}\">{xml}</root>");
            let root = parse_xml(&wrapper).ok()?;
            let offset = wrapper.find(xml)?;
            Some((root.children.into_iter().next()?, offset))
        };
        let Some((tree, offset)) = parse(paragraph) else {
            return;
        };
        let Some(id) =
            child(&tree, "w:link").and_then(|link| link.attr("w:val"))
        else {
            return;
        };
        let props = child(&tree, "w:rPr").map_or("", |props| {
            &paragraph[props.range.start - offset..props.range.end - offset]
        });
        let Some(linked) = self.definition_xml(id) else {
            return;
        };
        let Some((node, offset)) = parse(&linked) else {
            return;
        };
        let name = child(&node, "w:name").and_then(|name| name.attr("w:val"));
        if name.is_some_and(|name| {
            reference_names
                .contains(&(StyleKind::Character, name.to_lowercase()))
        }) {
            return;
        }
        // A character style's run properties are its last child.
        let Some(close) = linked.rfind("</w:style>") else {
            return;
        };
        let end =
            child(&node, "w:rPr").map_or(close, |own| own.range.start - offset);
        let xml = format!("{}{props}</w:style>", &linked[..end]);
        let id = id.to_owned();
        self.replace_definition(&id, xml);
    }

    /// Replaces one existing definition without changing its id/name lookup.
    pub(crate) fn replace_definition(&mut self, id: &str, xml: String) {
        for raw in &mut self.appended {
            let wrapper = format!("<root xmlns:w=\"{NS_W}\">{raw}</root>");
            let root = parse_xml(&wrapper).expect("stored style is valid");
            let tree = root.children.first().expect("one style definition");
            if tree.attr("w:styleId") == Some(id) {
                *raw = xml;
                return;
            }
        }
        let tree = style_root(&self.source).expect("stored styles are valid");
        let node = tree
            .children
            .iter()
            .find(|node| {
                node.name == "w:style" && node.attr("w:styleId") == Some(id)
            })
            .expect("style id was reserved before replacement");
        self.source.replace_range(node.range.clone(), &xml);
        self.append_at = self
            .source
            .rfind("</w:styles>")
            .expect("definition replacement preserves the root");
    }

    /// Registers the design's styles, then formats each over its definition.
    ///
    /// A name the reference defines keeps the reference's definition. A
    /// vocabulary name restyles writer's built-in definition in place, a
    /// §2.3 character name (Verbatim Char, Callout Title) its character
    /// definition; any other name gets a custom definition based on Body
    /// Text. Layer 0's [`HEADER`], a custom name, is left out of a document
    /// without a header slot, which has no use for it (T116), and its other
    /// custom names, the div classes, until a div selects one (T117).
    fn install_design_styles(
        &mut self, reference_names: &BTreeSet<(StyleKind, String)>,
    ) {
        let styles = self.design.styles.clone();
        let mut selected = Vec::new();
        for name in styles.keys() {
            if name.eq_ignore_ascii_case(HEADER)
                && self.design.page.header.is_none()
                && self.design.is_builtin(&["styles", name])
            {
                continue;
            }
            let character = vocabulary_character(name);
            let kind = match character {
                Some(_) => StyleKind::Character,
                None => StyleKind::Paragraph,
            };
            let key = crate::design::normalise_style_key(name);
            if let Some((_, reference)) =
                reference_names.iter().find(|(own, reference)| {
                    *own == kind
                        && crate::design::normalise_style_key(reference) == key
                })
            {
                let id = self.names[&(kind, reference.clone())].clone();
                self.names.insert((kind, name.to_lowercase()), id);
                continue;
            }
            if character.is_none()
                && vocabulary_paragraph(name).is_none()
                && !name.eq_ignore_ascii_case(HEADER)
                && self.design.is_builtin(&["styles", name])
            {
                self.deferred.insert(name.clone());
                continue;
            }
            let id = if let Some(vocabulary) = character {
                self.ensure(vocabulary, StyleKind::Character)
            } else if let Some(vocabulary) = vocabulary_paragraph(name) {
                self.ensure(vocabulary, StyleKind::Paragraph)
            } else {
                self.custom(name, StyleKind::Paragraph, None)
            };
            self.names.insert((kind, name.to_lowercase()), id.clone());
            selected.push((name, id));
        }
        for (name, id) in selected {
            self.format_design_style(name, &id, reference_names);
        }
    }

    /// Writes the design style `name`'s keys over its definition `id`.
    fn format_design_style(
        &mut self, name: &str, id: &str,
        reference_names: &BTreeSet<(StyleKind, String)>,
    ) {
        let mut style = self.design.styles[name].clone();
        // A block quote is a div of Block Text (C9), so its space keys are
        // its outer margins too. A character style has no spaces.
        let div = vocabulary_character(name).is_none()
            && (!writer_selects(name)
                || vocabulary_paragraph(name) == Some("Block Text"));
        if div && (style.space_before.is_some() || style.space_after.is_some())
        {
            // Until the design's keys replace it, the definition has its
            // base's spacing: Body Text's, for a custom name.
            let inner = self.spacing_of(id);
            self.blocks.insert(id.to_owned(), inner);
        }
        // C70: a div's, a quote's or a callout's keeps are its block's, not
        // each paragraph's (design.md rows 5.8, 5.9).
        let block = div || vocabulary_paragraph(name) == Some("Callout");
        if block && (style.keep_with_next || style.keep_together) {
            let keeps = (style.keep_with_next, style.keep_together);
            self.keeps.insert(id.to_owned(), keeps);
            style.keep_with_next = false;
            style.keep_together = false;
        }
        let xml = super::design::style_xml(name, &style, &self.design, self);
        let query = super::design::style_face(&style, &self.design, self, id);
        if let Some((query, _)) = query {
            self.faces.insert(id.to_owned(), query);
        }
        self.link_run_properties(&xml, reference_names);
        self.replace_definition(id, xml);
        if style.frame.is_some() {
            self.framed.insert(name.to_owned());
        }
    }

    /// The paragraph style of a div that selects `name`, a design style's
    /// name or a `custom-style`: layer 0's div classes are written now,
    /// on their first use (T117).
    pub(crate) fn div_style(&mut self, name: &str) -> String {
        let Some(name) = self.deferred.take(name) else {
            return self.custom(name, StyleKind::Paragraph, None);
        };
        let id = self.custom(&name, StyleKind::Paragraph, None);
        self.format_design_style(&name, &id, &BTreeSet::new());
        id
    }

    /// Whether writer wrote the design style `name` with its frame, which a
    /// reference definition of the same name prevents (design.md §8.6).
    pub(crate) fn framed(&self, name: &str) -> bool {
        self.framed.contains(name)
    }

    /// For a design div style writer wrote with a space key, the space
    /// before and after (twips) the paragraphs of one div keep between
    /// themselves; `None` for every other style id (design.md §8.5).
    pub(crate) fn block_spacing(&self, id: &str) -> Option<(u32, u32)> {
        self.blocks.get(id).copied()
    }

    /// For the style of a design div, a block quote or a callout with a
    /// keep key, whether it keeps its block with the next and whether it
    /// keeps it together (C70); `None` for every other style id.
    pub(crate) fn block_keeps(&self, id: &str) -> Option<(bool, bool)> {
        self.keeps.get(id).copied()
    }

    /// The side `side` (`w:left`, `w:top`, ...) of the paragraph border a
    /// paragraph of style `id` gets from its style, as written: that of the
    /// nearest `w:pBdr` along the `basedOn` chain, else none.
    pub(crate) fn border_side(&self, id: &str, side: &str) -> Option<String> {
        self.in_chain(id, |tree, source| {
            let border =
                child(tree, "w:pPr").and_then(|node| child(node, "w:pBdr"))?;
            Some(
                child(border, side)
                    .map(|node| source[node.range.clone()].into()),
            )
        })
        .flatten()
    }

    /// Whether a paragraph of style `id` gets a border from its style.
    pub(crate) fn bordered(&self, id: &str) -> bool {
        self.in_chain(id, |tree, _| {
            child(tree, "w:pPr").and_then(|node| child(node, "w:pBdr"))?;
            Some(())
        })
        .is_some()
    }

    /// The first value `find` gives for a style along style `id`'s
    /// `basedOn` chain, from the parsed `w:style` and the source its ranges
    /// index.
    fn in_chain<T>(
        &self, id: &str, mut find: impl FnMut(&XmlNode, &str) -> Option<T>,
    ) -> Option<T> {
        let mut seen = BTreeSet::new();
        let mut next = Some(id.to_owned());
        while let Some(id) = next.take() {
            let raw = self.definition_xml(&id)?;
            let wrapper = format!("<root xmlns:w=\"{NS_W}\">{raw}</root>");
            let root = parse_xml(&wrapper).ok()?;
            let tree = root.children.first()?;
            if let Some(found) = find(tree, &wrapper) {
                return Some(found);
            }
            next = child(tree, "w:basedOn")
                .and_then(|node| node.attr("w:val"))
                .map(str::to_owned)
                .filter(|base| seen.insert(base.clone()));
        }
        None
    }

    /// The left indent (twips) a paragraph of style `id` gets from its
    /// style: the nearest `w:ind` left (or start) along the `basedOn`
    /// chain, else 0.
    pub(crate) fn indent_of(&self, id: &str) -> i64 {
        self.indent_side(id, ["w:left", "w:start"])
    }

    /// The right indent (twips) a paragraph of style `id` gets from its
    /// style: the nearest `w:ind` right (or end) along the `basedOn` chain,
    /// else 0.
    pub(crate) fn right_indent_of(&self, id: &str) -> i64 {
        self.indent_side(id, ["w:right", "w:end"])
    }

    /// The nearest `w:ind` value of `names` (one side, in either spelling)
    /// along style `id`'s `basedOn` chain, else 0.
    fn indent_side(&self, id: &str, names: [&str; 2]) -> i64 {
        let mut seen = BTreeSet::new();
        let mut next = Some(id.to_owned());
        while let Some(id) = next.take() {
            let Some(raw) = self.definition_xml(&id) else {
                break;
            };
            let wrapper = format!("<root xmlns:w=\"{NS_W}\">{raw}</root>");
            let Ok(root) = parse_xml(&wrapper) else {
                break;
            };
            let tree = root.children.first();
            let left = tree
                .and_then(|node| child(node, "w:pPr"))
                .and_then(|node| child(node, "w:ind"))
                .and_then(|node| node.attr(names[0]).or(node.attr(names[1])))
                .and_then(|value| value.parse().ok());
            if let Some(left) = left {
                return left;
            }
            next = tree
                .and_then(|tree| child(tree, "w:basedOn"))
                .and_then(|node| node.attr("w:val"))
                .map(str::to_owned)
                .filter(|base| seen.insert(base.clone()));
        }
        0
    }

    /// The space before and after (twips) a paragraph of style `id` gets
    /// from its style: the nearest `w:spacing` value along the `basedOn`
    /// chain, else the document defaults', else none.
    pub(crate) fn spacing_of(&self, id: &str) -> (u32, u32) {
        let [before, after] = self.spacing_attrs(id, ["w:before", "w:after"]);
        let twips = |value: Option<String>| {
            value.and_then(|value| value.parse().ok()).unwrap_or(0)
        };
        (twips(before), twips(after))
    }

    /// The font size (half-points) a paragraph of style `id` gets from its
    /// style: the nearest `w:sz` along the `basedOn` chain, else the
    /// document defaults', else none.
    pub(crate) fn size_of(&self, id: &str) -> Option<u32> {
        let size = |node: &XmlNode| {
            child(node, "w:rPr")
                .and_then(|node| child(node, "w:sz"))
                .and_then(|node| node.attr("w:val"))
                .and_then(|value| value.parse().ok())
        };
        self.in_chain(id, |tree, _| size(tree)).or_else(|| {
            let tree = style_root(&self.source).ok()?;
            let defaults = child(&tree, "w:docDefaults")?;
            size(child(defaults, "w:rPrDefault")?)
        })
    }

    /// The alignment (`w:jc`) and size (`w:sz`, half-points) the styles of
    /// style `id`'s `basedOn` chain set, each the nearest, short of the
    /// first of `bases`: the text styles whose look an aligned or sized
    /// div's replaces (C69).
    pub(crate) fn own_look(
        &self, id: &str, bases: &[String],
    ) -> (Option<String>, Option<u32>) {
        let mut look = (None, None);
        self.in_chain(id, |tree, _| {
            if tree
                .attr("w:styleId")
                .is_some_and(|id| bases.iter().any(|base| base == id))
            {
                return Some(());
            }
            if look.0.is_none() {
                look.0 = child(tree, "w:pPr")
                    .and_then(|node| child(node, "w:jc"))
                    .and_then(|node| node.attr("w:val"))
                    .map(str::to_owned);
            }
            if look.1.is_none() {
                look.1 = child(tree, "w:rPr")
                    .and_then(|node| child(node, "w:sz"))
                    .and_then(|node| node.attr("w:val"))
                    .and_then(|value| value.parse().ok());
            }
            None
        });
        look
    }

    /// The family (`w:rFonts` `w:ascii`) a run in style `id` gets from its
    /// style: the nearest along the `basedOn` chain, else the document
    /// defaults', else none.
    pub(crate) fn family_of(&self, id: &str) -> Option<String> {
        let family = |node: &XmlNode| {
            child(node, "w:rPr")
                .and_then(|node| child(node, "w:rFonts"))
                .and_then(|node| node.attr("w:ascii"))
                .map(str::to_owned)
        };
        self.in_chain(id, |tree, _| family(tree)).or_else(|| {
            let tree = style_root(&self.source).ok()?;
            let defaults = child(&tree, "w:docDefaults")?;
            family(child(defaults, "w:rPrDefault")?)
        })
    }

    /// Whether a run in style `id` is italic by its style: the nearest
    /// `w:i` along the `basedOn` chain, else not.
    pub(crate) fn italic_of(&self, id: &str) -> bool {
        self.in_chain(id, |tree, _| {
            let italic = child(tree, "w:rPr").and_then(|n| child(n, "w:i"))?;
            let off = ["0", "false", "off"];
            Some(italic.attr("w:val").is_none_or(|val| !off.contains(&val)))
        })
        .unwrap_or(false)
    }

    /// The weight, slant and family whose face writer looked up for the
    /// design style `id`, or the nearest along its `basedOn` chain that has
    /// one (C77): what a run in that style is set in, which Strong inside
    /// it looks up 300 heavier (C78). `None` where no face was found.
    pub(crate) fn face_query(&self, id: &str) -> Option<FaceQuery> {
        self.in_chain(id, |tree, _| {
            tree.attr("w:styleId").and_then(|id| self.faces.get(id)).cloned()
        })
    }

    /// Whether the character style `id` or one along its `basedOn` chain
    /// sets a size, which a run in it keeps.
    pub(crate) fn sets_size(&self, id: &str) -> bool {
        self.in_chain(id, |tree, _| {
            child(tree, "w:rPr")
                .and_then(|node| child(node, "w:sz"))
                .map(|_| ())
        })
        .is_some()
    }

    /// The exact line pitch (twips) a paragraph of style `id` gets from its
    /// style, or none at another line rule.
    pub(crate) fn exact_line_of(&self, id: &str) -> Option<u32> {
        let [line, rule] = self.spacing_attrs(id, ["w:line", "w:lineRule"]);
        if rule.as_deref() != Some("exact") {
            return None;
        }
        line?.parse().ok()
    }

    /// The `w:spacing` attributes `names` of a paragraph of style `id`
    /// from its style: each the nearest along the `basedOn` chain, else the
    /// document defaults', else none.
    fn spacing_attrs<const N: usize>(
        &self, id: &str, names: [&str; N],
    ) -> [Option<String>; N] {
        let mut values: [Option<String>; N] = std::array::from_fn(|_| None);
        let mut read = |node: Option<&XmlNode>| {
            let spacing = node
                .and_then(|node| child(node, "w:pPr"))
                .and_then(|node| child(node, "w:spacing"));
            for (value, name) in values.iter_mut().zip(names) {
                if value.is_none() {
                    *value = spacing
                        .and_then(|node| node.attr(name))
                        .map(Into::into);
                }
            }
        };
        let mut seen = BTreeSet::new();
        let mut next = Some(id.to_owned());
        while let Some(id) = next.take() {
            let Some(raw) = self.definition_xml(&id) else {
                break;
            };
            let wrapper = format!("<root xmlns:w=\"{NS_W}\">{raw}</root>");
            let Ok(root) = parse_xml(&wrapper) else {
                break;
            };
            let tree = root.children.first();
            read(tree);
            next = tree
                .and_then(|tree| child(tree, "w:basedOn"))
                .and_then(|node| node.attr("w:val"))
                .map(str::to_owned)
                .filter(|base| seen.insert(base.clone()));
        }
        if let Ok(tree) = style_root(&self.source) {
            read(
                child(&tree, "w:docDefaults")
                    .and_then(|node| child(node, "w:pPrDefault")),
            );
        }
        values
    }

    fn read(xml: &str) -> Result<Self> {
        let tree = style_root(xml)?;
        let root = &xml[tree.range.clone()];
        let mut source = format!("{XML_HEAD}{root}");
        if root.ends_with("/>") {
            source.truncate(source.len() - 2);
            source.push_str("></w:styles>");
        }
        let mut table = Self {
            design: Design::default(),
            lines: WordLines::default(),
            append_at: source
                .rfind("</w:styles>")
                .expect("a normalized styles root has a closing tag"),
            source,
            appended: Vec::new(),
            names: BTreeMap::new(),
            ids: BTreeSet::new(),
            defaults: BTreeSet::new(),
            diagnostics: Diagnostics::new(),
            framed: BTreeSet::new(),
            blocks: BTreeMap::new(),
            keeps: BTreeMap::new(),
            deferred: BTreeSet::new(),
            faces: BTreeMap::new(),
            rtl: false,
        };
        for node in tree.children.iter().filter(|node| node.name == "w:style") {
            let def = Definition::parse(xml, node)?;
            if !table.ids.insert(def.id.clone()) {
                return Err(Error::Other(format!(
                    "styles.xml has duplicate style id {:?}",
                    def.id
                )));
            }
            if let Some(kind) = def.kind {
                table
                    .names
                    .entry((kind, def.name.to_lowercase()))
                    .or_insert(def.id);
                if def.default {
                    table.defaults.insert(kind);
                }
            }
        }
        Ok(table)
    }

    /// Looks up a name and kind without adding definitions.
    pub fn id_for(&self, name: &str, kind: StyleKind) -> Option<&str> {
        self.names.get(&(kind, name.to_lowercase())).map(String::as_str)
    }

    /// Adds the named built-in style and its dependency closure when absent.
    ///
    /// Unknown names use [`Self::custom`] and its default base style.
    pub fn ensure(&mut self, name: &str, kind: StyleKind) -> String {
        if let Some(id) = self.id_for(name, kind) {
            return id.into();
        }
        let key = (kind, name.to_lowercase());
        let Some(&index) = BUILTIN.by_name.get(&key) else {
            return self.custom(name, kind, None);
        };
        let effective =
            self.effective_name(&BUILTIN.definitions[index].name, kind);
        if let Some(id) = self.id_for(&effective, kind) {
            let id = id.to_owned();
            self.names.insert(key, id.clone());
            return id;
        }
        let id = self.append_builtin(index, &effective, true);
        self.names.insert(key, id.clone());
        id
    }

    fn append_builtin(
        &mut self, index: usize, name: &str, register_name: bool,
    ) -> String {
        let def = &BUILTIN.definitions[index];
        let kind = def.kind.expect("built-in style has a kind");
        let id = self.unique_id(&def.id);
        self.ids.insert(id.clone());
        if register_name {
            self.names.insert((kind, def.name.to_lowercase()), id.clone());
            self.names.insert((kind, name.to_lowercase()), id.clone());
        }
        let keep_default = def.default && self.defaults.insert(kind);
        let mut raw = def.raw.replacen(
            &format!("w:styleId=\"{}\"", escape(&def.id)),
            &format!("w:styleId=\"{}\"", escape(&id)),
            1,
        );
        raw = raw.replacen(
            &format!("<w:name w:val=\"{}\"/>", escape(&def.name)),
            &format!("<w:name w:val=\"{}\"/>", escape(name)),
            1,
        );
        if !keep_default {
            raw = raw.replacen(" w:default=\"1\"", "", 1);
        }
        for (tag, old_id) in &def.references {
            if let Some(&target) = BUILTIN.by_id.get(old_id) {
                let target = &BUILTIN.definitions[target];
                let target_kind =
                    target.kind.expect("built-in style has a kind");
                let new_id = self.ensure(&target.name, target_kind);
                raw = raw.replacen(
                    &format!("<{tag} w:val=\"{}\"/>", escape(old_id)),
                    &format!("<{tag} w:val=\"{}\"/>", escape(&new_id)),
                    1,
                );
            }
        }
        let mut raw =
            super::design::apply_tokens(&raw, &self.design, &self.lines);
        if self.rtl && def.id == CODE {
            raw = super::design::left_to_right(&raw);
        }
        self.appended.push(raw);
        id
    }

    /// Adds a user style, using a named base or the category's default base.
    ///
    /// The id contains only ASCII letters and digits and is uniquified within
    /// the part. A name already defined for another kind gets a kind suffix
    /// and a `docx-style-kind-mismatch` warning.
    pub fn custom(
        &mut self, name: &str, kind: StyleKind, based_on: Option<&str>,
    ) -> String {
        if let Some(id) = self.id_for(name, kind) {
            return id.into();
        }
        if BUILTIN.by_name.contains_key(&(kind, name.to_lowercase())) {
            return self.ensure(name, kind);
        }
        let effective = self.effective_name(name, kind);
        if let Some(id) = self.id_for(&effective, kind) {
            let id = id.to_owned();
            self.names.insert((kind, name.to_lowercase()), id.clone());
            return id;
        }
        let stem: String =
            effective.chars().filter(char::is_ascii_alphanumeric).collect();
        let id = self.unique_id(if stem.is_empty() { "Style" } else { &stem });
        self.ids.insert(id.clone());
        self.names.insert((kind, name.to_lowercase()), id.clone());
        self.names.insert((kind, effective.to_lowercase()), id.clone());
        let base = self.ensure(based_on.unwrap_or(kind.base()), kind);
        let mut props = Props::new("w:style", STYLE).with_attrs(&format!(
            "w:type=\"{}\" w:customStyle=\"1\" w:styleId=\"{}\"",
            kind.xml_name(),
            escape(&id),
        ));
        props.set(
            "w:name",
            format!("<w:name w:val=\"{}\"/>", escape(&effective)),
        );
        props.set(
            "w:basedOn",
            format!("<w:basedOn w:val=\"{}\"/>", escape(&base)),
        );
        if kind == StyleKind::Paragraph && name.eq_ignore_ascii_case(HEADER) {
            // Header lines sit one line apart, as the footer's do, rather
            // than taking Body Text's paragraph spacing.
            props.set(
                "w:pPr",
                "<w:pPr><w:spacing w:before=\"0\" w:after=\"0\"/></w:pPr>",
            );
        }
        self.appended.push(props.to_xml());
        id
    }

    fn effective_name(&mut self, name: &str, kind: StyleKind) -> String {
        let lower = name.to_lowercase();
        if self
            .names
            .keys()
            .any(|(other, existing)| *other != kind && *existing == lower)
        {
            let effective = format!("{name} {}", kind.suffix());
            self.diagnostics.warn(
                "docx-style-kind-mismatch",
                format!(
                    "DOCX style {name:?} has another kind; using {effective:?} for a {} style",
                    kind.xml_name(),
                ),
            );
            effective
        } else {
            name.into()
        }
    }

    fn unique_id(&self, stem: &str) -> String {
        if !self.ids.contains(stem) {
            return stem.into();
        }
        for suffix in 1_u64.. {
            let id = format!("{stem}{suffix}");
            if !self.ids.contains(&id) {
                return id;
            }
        }
        unreachable!("a finite style table cannot occupy all suffixes")
    }

    /// Edits the default run language, adding missing parents if needed.
    ///
    /// A right-to-left language (D61) also names the complex scripts'
    /// language (`w:bidi`), turns the default paragraph with `<w:bidi/>`,
    /// unless the source has a `w:bidi` there already, and keeps writer's
    /// Source Code left to right. It adds no `w:rtl`, which would turn
    /// every run's neutrals, not only the paragraph (T118).
    pub fn set_lang(&mut self, lang: &str) {
        self.rtl = crate::resolve::LangTag::parse(lang)
            .is_some_and(|tag| tag.is_rtl());
        self.default_lang(lang, "w:val");
        if self.rtl {
            self.default_lang(lang, "w:bidi");
            self.default_bidi();
            let code = self
                .id_for("Source Code", StyleKind::Paragraph)
                .map(str::to_owned);
            for raw in &mut self.appended {
                if code.is_some()
                    && code.as_deref() == appended_id(raw).as_deref()
                {
                    *raw = super::design::left_to_right(raw);
                }
            }
        }
        self.append_at = self
            .source
            .rfind("</w:styles>")
            .expect("language insertion preserves the styles root");
    }

    /// Sets the default run language's `attribute`, adding `w:lang` and its
    /// missing parents if needed.
    fn default_lang(&mut self, lang: &str, attribute: &str) {
        // Constructors validate this XML; each edit below inserts escaped XML.
        let tree =
            style_root(&self.source).expect("style source remains valid");
        let value = format!("<w:lang {attribute}=\"{}\"/>", escape(lang));
        if let Some(defaults) = child(&tree, "w:docDefaults") {
            if let Some(run_default) = child(defaults, "w:rPrDefault") {
                if let Some(props) = child(run_default, "w:rPr") {
                    if let Some(language) = child(props, "w:lang") {
                        set_attribute(
                            &mut self.source, language, attribute, lang,
                        );
                    } else {
                        let before = before_rank(props, RPR, "w:lang");
                        insert_child(&mut self.source, props, &value, before);
                    }
                } else {
                    insert_child(
                        &mut self.source,
                        run_default,
                        &format!("<w:rPr>{value}</w:rPr>"),
                        None,
                    );
                }
            } else {
                let value = format!(
                    "<w:rPrDefault><w:rPr>{value}</w:rPr></w:rPrDefault>"
                );
                let before =
                    defaults.children.first().map(|node| node.range.start);
                insert_child(&mut self.source, defaults, &value, before);
            }
        } else {
            let value = format!(
                "<w:docDefaults><w:rPrDefault><w:rPr>{value}</w:rPr></w:rPrDefault></w:docDefaults>"
            );
            let before = tree.children.first().map(|node| node.range.start);
            insert_child(&mut self.source, &tree, &value, before);
        }
    }

    /// Adds `<w:bidi/>` to the default paragraph properties, with any
    /// missing parent, unless they have a `w:bidi` already.
    fn default_bidi(&mut self) {
        let tree =
            style_root(&self.source).expect("style source remains valid");
        // `default_lang` has added the document defaults if they were
        // missing.
        let Some(defaults) = child(&tree, "w:docDefaults") else {
            return;
        };
        let bidi = "<w:bidi/>";
        match child(defaults, "w:pPrDefault") {
            Some(paragraph) => match child(paragraph, "w:pPr") {
                Some(props) if child(props, "w:bidi").is_some() => {}
                Some(props) => {
                    let before = before_rank(props, PPR, "w:bidi");
                    insert_child(&mut self.source, props, bidi, before);
                }
                None => {
                    let value = format!("<w:pPr>{bidi}</w:pPr>");
                    insert_child(&mut self.source, paragraph, &value, None);
                }
            },
            None => {
                let value = format!(
                    "<w:pPrDefault><w:pPr>{bidi}</w:pPr></w:pPrDefault>"
                );
                insert_child(&mut self.source, defaults, &value, None);
            }
        }
    }

    /// Serializes preserved reference XML followed by appended definitions.
    ///
    /// In a right-to-left document the appended paragraph styles' left and
    /// right borders swap, since Word draws `w:pBdr`'s sides where they say
    /// (T118's Word record); a reference's own styles keep theirs.
    pub fn to_xml(&self) -> String {
        let mut xml = self.source[..self.append_at].to_owned();
        for style in &self.appended {
            if self.rtl {
                xml.push_str(&mirrored_borders(style));
            } else {
                xml.push_str(style);
            }
        }
        xml.push_str(&self.source[self.append_at..]);
        xml
    }

    pub(crate) fn take_diagnostics(&mut self) -> Diagnostics {
        std::mem::take(&mut self.diagnostics)
    }
}

fn style_root(source: &str) -> Result<XmlNode> {
    let tree = parse_xml(source).map_err(|error| {
        Error::Other(format!("invalid styles.xml: {error}"))
    })?;
    if tree.name != "w:styles" || tree.attr("xmlns:w") != Some(NS_W) {
        return Err(Error::Other(
            "styles.xml must have a WordprocessingML w:styles root".into(),
        ));
    }
    Ok(tree)
}

fn child<'a>(node: &'a XmlNode, name: &str) -> Option<&'a XmlNode> {
    node.children.iter().find(|node| node.name == name)
}

/// The source offset of `props`' first child that comes after `name` in
/// the schema `order`, where a new `name` child goes; `None` appends it.
fn before_rank(props: &XmlNode, order: &[&str], name: &str) -> Option<usize> {
    let rank = |name: &str| order.iter().position(|own| *own == name);
    let own = rank(name).expect("the child is in its schema order");
    props
        .children
        .iter()
        .find(|node| rank(&node.name).is_some_and(|index| index > own))
        .map(|node| node.range.start)
}

/// The schema order of `w:pBdr`'s sides.
const PBDR: &[&str] =
    &["w:top", "w:left", "w:bottom", "w:right", "w:between", "w:bar"];

/// A style definition whose paragraph border has its left and right sides
/// swapped, in schema order, unless the style stays left to right
/// (`<w:bidi w:val="0"/>`, Source Code) or draws neither side.
///
/// Word reads `w:ind`'s left and right as the start and the end of a
/// right-to-left paragraph, but draws `w:pBdr`'s sides where they say: a
/// quote's or a callout's bar on the left would stand at the end of the
/// line (T118's Word record). A style's borders mirror with its text, as
/// in the PDF and HTML (D62).
fn mirrored_borders(raw: &str) -> String {
    let prefix = format!("<root xmlns:w=\"{NS_W}\">");
    let wrapper = format!("{prefix}{raw}</root>");
    let Ok(root) = parse_xml(&wrapper) else {
        return raw.to_owned();
    };
    let Some(props) =
        root.children.first().and_then(|style| child(style, "w:pPr"))
    else {
        return raw.to_owned();
    };
    let left_to_right = child(props, "w:bidi")
        .and_then(|bidi| bidi.attr("w:val"))
        .is_some_and(|value| matches!(value, "0" | "false" | "off"));
    let border = child(props, "w:pBdr").filter(|border| {
        border
            .children
            .iter()
            .any(|side| side.name == "w:left" || side.name == "w:right")
    });
    let Some(border) = border.filter(|_| !left_to_right) else {
        return raw.to_owned();
    };
    let mut sides = border
        .children
        .iter()
        .map(|side| mirrored_side(&wrapper[side.range.clone()]))
        .collect::<Vec<_>>();
    sides.sort_by_key(|side| {
        PBDR.iter()
            .position(|name| side.starts_with(&format!("<{name}")))
            .unwrap_or(PBDR.len())
    });
    let offset = prefix.len();
    format!(
        "{}{}{}",
        &raw[..border.open_end - offset],
        sides.concat(),
        &raw[border.close_start - offset..],
    )
}

/// A `w:pBdr` side's element with its left and right swapped; any other
/// side as it is.
pub(crate) fn mirrored_side(side: &str) -> String {
    let swap = |from: &str, to: &str| {
        let tail = &side[1 + from.len()..];
        let tail = tail.replacen(&format!("</{from}>"), &format!("</{to}>"), 1);
        format!("<{to}{tail}")
    };
    for (from, to) in [("w:left", "w:right"), ("w:right", "w:left")] {
        let open = format!("<{from}");
        if side.starts_with(&open)
            && side[open.len()..].starts_with([' ', '/', '>'])
        {
            return swap(from, to);
        }
    }
    side.to_owned()
}

/// The `w:styleId` of an appended style definition.
fn appended_id(raw: &str) -> Option<String> {
    let wrapper = format!("<root xmlns:w=\"{NS_W}\">{raw}</root>");
    let root = parse_xml(&wrapper).ok()?;
    root.children.first()?.attr("w:styleId").map(str::to_owned)
}

fn insert_child(
    source: &mut String, parent: &XmlNode, xml: &str, before: Option<usize>,
) {
    let opening = &source[parent.range.start..parent.open_end];
    if let Some(opening) = opening.strip_suffix("/>") {
        let replacement = format!("{opening}>{xml}</{}>", parent.name);
        source.replace_range(parent.range.clone(), &replacement);
    } else {
        source.insert_str(before.unwrap_or(parent.close_start), xml);
    }
}

fn set_attribute(source: &mut String, node: &XmlNode, name: &str, value: &str) {
    let opening = &source[node.range.start..node.open_end];
    let value = escape(value).replace('\'', "&apos;");
    if let Some(range) = attribute_value(opening, name) {
        source.replace_range(
            node.range.start + range.start..node.range.start + range.end,
            &value,
        );
    } else {
        let end = node.open_end - if opening.ends_with("/>") { 2 } else { 1 };
        source.insert_str(end, &format!(" {name}=\"{value}\""));
    }
}

// Lexical offsets let set_lang change one value while retaining the reference's
// quoting, whitespace, other language attributes and child bytes exactly.
fn attribute_value(opening: &str, name: &str) -> Option<Range<usize>> {
    let bytes = opening.as_bytes();
    let mut cursor = 1;
    while cursor < bytes.len() && !bytes[cursor].is_ascii_whitespace() {
        cursor += 1;
    }
    while cursor < bytes.len() {
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        let start = cursor;
        while cursor < bytes.len()
            && !bytes[cursor].is_ascii_whitespace()
            && !matches!(bytes[cursor], b'=' | b'/' | b'>')
        {
            cursor += 1;
        }
        if start == cursor {
            return None;
        }
        let key = &opening[start..cursor];
        while cursor < bytes.len()
            && (bytes[cursor].is_ascii_whitespace() || bytes[cursor] == b'=')
        {
            cursor += 1;
        }
        let quote = *bytes.get(cursor)?;
        cursor += 1;
        let start = cursor;
        while cursor < bytes.len() && bytes[cursor] != quote {
            cursor += 1;
        }
        if key == name {
            return Some(start..cursor);
        }
        cursor += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference_xml(children: &str) -> String {
        format!("<w:styles xmlns:w=\"{NS_W}\">{children}</w:styles>")
    }

    /// Layer 0 without its styles: a table's mechanics, apart from the
    /// definitions layer 0's styles add.
    fn unstyled() -> Design {
        let mut design = defaults::builtin().clone();
        design.styles.clear();
        design
    }

    /// The reference read with [`unstyled`].
    fn unstyled_reference(styles_xml: &str) -> StyleTable {
        StyleTable::from_reference_with_design(styles_xml, &unstyled()).unwrap()
    }

    fn definitions(source: &str) -> Vec<Definition> {
        let root = style_root(source).unwrap();
        root.children
            .iter()
            .filter(|node| node.name == "w:style")
            .map(|node| Definition::parse(source, node).unwrap())
            .collect()
    }

    #[test]
    fn builtin_asset_matches_vocabulary() {
        let source = crate::vendor::get_str("docx/styles.xml").unwrap();
        let definitions = definitions(&source);
        assert_eq!(definitions.len(), 103);
        assert_eq!(VOCABULARY.len(), 103);
        let actual: Vec<_> = definitions
            .iter()
            .map(|def| (def.name.as_str(), def.kind.unwrap()))
            .collect();
        assert_eq!(actual, VOCABULARY);
        assert_eq!(definitions.iter().filter(|def| def.default).count(), 3);
        for (row, definition) in EXPECTED.lines().zip(&definitions) {
            let fields: Vec<_> = row.split('|').collect();
            assert_eq!(fields.len(), 8, "{row}");
            assert_eq!(definition.name, fields[0]);
            assert_eq!(definition.id, fields[1]);
            assert_eq!(definition.kind.unwrap().xml_name(), fields[2]);
            let raw = reference_xml(&definition.raw);
            let root = parse_xml(&raw).unwrap();
            let style = &root.children[0];
            for (tag, expected) in [
                ("w:basedOn", fields[3]),
                ("w:next", fields[4]),
                ("w:link", fields[5]),
            ] {
                let actual =
                    child(style, tag).and_then(|node| node.attr("w:val"));
                assert_eq!(
                    actual,
                    (!expected.is_empty()).then_some(expected),
                    "{} {tag}",
                    definition.name
                );
            }
            assert_eq!(
                style.attr("w:customStyle") == Some("1"),
                fields[6] == "1",
                "{} customStyle",
                definition.name
            );
            assert_eq!(
                definition.default,
                fields[7] == "1",
                "{} default",
                definition.name
            );
        }
        assert_eq!(EXPECTED.lines().count(), definitions.len());
    }

    #[test]
    fn builtin_has_no_theme_attributes_or_look() {
        let source = crate::vendor::get_str("docx/styles.xml").unwrap();
        let tree = parse_xml(&source).unwrap();
        let mut pending = vec![&tree];
        while let Some(node) = pending.pop() {
            assert!(
                node.attrs
                    .keys()
                    .all(|key| !key.to_lowercase().contains("theme")),
                "theme attribute in {}",
                node.name
            );
            pending.extend(&node.children);
        }
        let defaults = child(&tree, "w:docDefaults").unwrap();
        let props =
            child(child(defaults, "w:rPrDefault").unwrap(), "w:rPr").unwrap();
        assert_eq!(child(props, "w:lang").unwrap().attr("w:val"), Some("en"));
        // The asset holds no look: Word draws every style from layer 0 (D72,
        // C131). No face, and no size but a rule's one-point carrier mark.
        assert!(!source.contains("<w:rFonts"));
        assert_eq!(source.matches("<w:sz ").count(), 1);
        assert!(source.contains("<w:sz w:val=\"2\"/>"));
        // No weight and no indent; Figure's and Equation's centring, which
        // no layer-0 key sets; and spaces only in `pPrDefault`, Definition
        // Term's zero before, Equation's single line and the rule's line.
        assert!(!source.contains("<w:b/>"));
        assert!(!source.contains("<w:ind "));
        assert_eq!(source.matches("<w:jc ").count(), 2);
        assert_eq!(source.matches("<w:spacing ").count(), 4);
        // Nor a value layer 0's style of the same name sets (D70: no value
        // written twice; D72, C131): the design writes each, so a user's
        // `keep_with_next = false` or `weight = "normal"` holds in Word too.
        let styles = &defaults::builtin().styles;
        let mut compared = 0;
        for node in tree.children.iter().filter(|n| n.name == "w:style") {
            let name = child(node, "w:name").and_then(|n| n.attr("w:val"));
            let Some((_, style)) = styles.iter().find(|(key, _)| {
                name.is_some_and(|name| key.eq_ignore_ascii_case(name))
            }) else {
                continue;
            };
            compared += 1;
            let ppr = child(node, "w:pPr");
            let rpr = child(node, "w:rPr");
            let has = |props: Option<&XmlNode>, tag: &str| {
                props.and_then(|props| child(props, tag)).is_some()
            };
            let spacing = ppr.and_then(|ppr| child(ppr, "w:spacing"));
            let spaces = |key: &str| spacing.and_then(|s| s.attr(key));
            let twice = [
                (style.keep_with_next, has(ppr, "w:keepNext")),
                (style.keep_with_next, has(ppr, "w:keepLines")),
                (style.keep_together, has(ppr, "w:keepLines")),
                (style.weight.is_some(), has(rpr, "w:b")),
                (style.italic.is_some(), has(rpr, "w:i")),
                (style.color.is_some(), has(rpr, "w:color")),
                (style.align.is_some(), has(ppr, "w:jc")),
                (style.indent.is_some(), has(ppr, "w:ind")),
                (style.space_before.is_some(), spaces("w:before").is_some()),
                (style.space_after.is_some(), spaces("w:after").is_some()),
                (style.line_height.is_some(), spaces("w:line").is_some()),
            ];
            for (index, (set, written)) in twice.into_iter().enumerate() {
                assert!(!(set && written), "{name:?}: value {index} twice");
            }
        }
        assert!(compared > 20, "{compared} styles compared");
    }

    #[test]
    fn token_formatting_and_heading_pairs() {
        let definitions = &BUILTIN.definitions;
        // The asset's token styles hold no look: the theme's is written
        // into them (C18), and the code's font and size are its
        // paragraph's.
        let tokens: Vec<_> = definitions
            .iter()
            .filter(|def| def.name.ends_with("Tok"))
            .collect();
        assert_eq!(tokens.len(), 31);
        for def in &tokens {
            let root = style_root(&reference_xml(&def.raw)).unwrap();
            let style = &root.children[0];
            assert!(child(style, "w:rPr").is_none(), "{}", def.name);
            assert_eq!(
                child(style, "w:basedOn").and_then(|n| n.attr("w:val")),
                Some("DefaultParagraphFont"),
                "{}",
                def.name
            );
        }
        let mut table = StyleTable::builtin();
        for name in ["KeywordTok", "CommentTok", "NormalTok"] {
            table.ensure(name, StyleKind::Character);
        }
        let xml = table.to_xml();
        let tree = parse_xml(&xml).unwrap();
        let props = |id: &str| {
            let style = tree
                .children
                .iter()
                .find(|n| n.attr("w:styleId") == Some(id))
                .unwrap_or_else(|| panic!("missing style {id}"));
            child(style, "w:rPr")
                .map_or(String::new(), |props| xml[props.range.clone()].into())
        };
        assert_eq!(
            props("KeywordTok"),
            "<w:rPr><w:b/><w:bCs/><w:color w:val=\"A71D5D\"/></w:rPr>"
        );
        assert_eq!(
            props("CommentTok"),
            "<w:rPr><w:i/><w:iCs/><w:color w:val=\"969896\"/></w:rPr>"
        );
        assert_eq!(props("NormalTok"), "");
        // The headings and the title have no run properties of their own
        // (T109): the design's styles give them, and the generated table
        // copies a paragraph style's to its linked character style.
        let ids = [
            "Title", "Subtitle", "Heading1", "Heading2", "Heading3",
            "Heading4", "Heading5", "Heading6",
        ];
        for id in ids {
            for id in [id.to_owned(), format!("{id}Char")] {
                let xml = reference_xml(&definitions[BUILTIN.by_id[&id]].raw);
                let root = style_root(&xml).unwrap();
                assert!(child(&root.children[0], "w:rPr").is_none(), "{id}");
            }
        }
        let mut design = unstyled();
        for name in ["Title", "Subtitle", "Heading 1", "Heading 6"] {
            design.styles.insert(
                name.into(),
                crate::design::Style {
                    weight: Some(crate::design::Weight(700)),
                    ..Default::default()
                },
            );
        }
        let xml = StyleTable::generated(&design).to_xml();
        let tree = parse_xml(&xml).unwrap();
        let run = |id: &str| {
            let style = tree
                .children
                .iter()
                .find(|n| n.attr("w:styleId") == Some(id))
                .unwrap_or_else(|| panic!("missing style {id}"));
            child(style, "w:rPr")
                .map(|props| xml[props.range.clone()].to_owned())
        };
        for id in ["Title", "Subtitle", "Heading1", "Heading6"] {
            assert!(run(id).is_some(), "{id}");
            assert_eq!(run(id), run(&format!("{id}Char")), "{id}");
        }
    }

    #[test]
    fn ensure_appends_the_closure() {
        let mut table = StyleTable::generated(&unstyled());
        assert_eq!(definitions(&table.to_xml()).len(), 3);
        assert!(
            table.id_for("First Paragraph", StyleKind::Paragraph).is_none()
        );
        assert_eq!(
            table.ensure("First Paragraph", StyleKind::Paragraph),
            "FirstParagraph"
        );
        for (name, kind, id) in [
            ("Body Text", StyleKind::Paragraph, "BodyText"),
            ("Body Text Char", StyleKind::Character, "BodyTextChar"),
        ] {
            assert_eq!(table.id_for(name, kind), Some(id));
        }
        let xml = table.to_xml();
        assert_eq!(definitions(&xml).len(), 6);
        assert!(xml.contains("<w:link w:val=\"BodyTextChar\"/>"));
        assert!(xml.contains("<w:link w:val=\"BodyText\"/>"));
        table.ensure("First Paragraph", StyleKind::Paragraph);
        assert_eq!(table.to_xml(), xml);
    }

    #[test]
    fn custom_ids() {
        let mut table = StyleTable::builtin();
        assert_eq!(
            table.custom("Callout Danger", StyleKind::Paragraph, None),
            "CalloutDanger"
        );
        assert_eq!(table.custom("", StyleKind::Character, None), "Style");
        assert_eq!(
            table.custom("CalloutDanger", StyleKind::Paragraph, None),
            "CalloutDanger1"
        );
        assert_eq!(table.custom("Tabular", StyleKind::Table, None), "Tabular");
        let definitions = definitions(&table.to_xml());
        for (name, base) in [
            ("Callout Danger", "BodyText"),
            ("", "BodyTextChar"),
            ("Tabular", "Table"),
        ] {
            let def = definitions.iter().find(|def| def.name == name).unwrap();
            assert!(
                def.references.contains(&("w:basedOn".into(), base.into()))
            );
        }
        let id = table.custom(
            "Explicit Base",
            StyleKind::Paragraph,
            Some("Caption"),
        );
        assert!(table.to_xml().contains(&format!(
            "w:styleId=\"{id}\"><w:name w:val=\"Explicit Base\"/><w:basedOn w:val=\"Caption\"/>"
        )));
    }

    #[test]
    fn names_are_case_insensitive() {
        let mut table = StyleTable::builtin();
        let id = table.ensure("BODY text", StyleKind::Paragraph);
        assert_eq!(
            table.id_for("Body Text", StyleKind::Paragraph),
            Some(id.as_str())
        );
        assert_eq!(table.ensure("body TEXT", StyleKind::Paragraph), id);
        assert!(table.to_xml().contains("<w:name w:val=\"Body Text\"/>"));
        let custom = table.custom("Überschrift", StyleKind::Paragraph, None);
        assert_eq!(
            table.custom("ÜBERSCHRIFT", StyleKind::Paragraph, None),
            custom
        );
    }

    #[test]
    fn kind_mismatch_renames_and_warns() {
        let reference = reference_xml(concat!(
            "<w:style w:type=\"character\" w:styleId=\"Existing\">",
            "<w:name w:val=\"Body Text\"/></w:style>",
        ));
        let mut table = StyleTable::from_reference(&reference).unwrap();
        let id = table.ensure("Body Text", StyleKind::Paragraph);
        assert_ne!(id, "Existing");
        let output = table.to_xml();
        assert!(output.contains("<w:name w:val=\"Body Text Paragraph\"/>"));
        assert!(output.contains("w:styleId=\"Existing\""));
        assert_eq!(table.ensure("Body Text", StyleKind::Paragraph), id);
        let diagnostics = table.take_diagnostics();
        assert_eq!(diagnostics.len(), 1);
        let warning = diagnostics.iter().next().unwrap();
        assert_eq!(warning.code, "docx-style-kind-mismatch");
        assert!(warning.message.contains("Body Text Paragraph"));
        assert!(table.take_diagnostics().is_empty());
        for (kind, suffix) in
            [(StyleKind::Character, "Char"), (StyleKind::Table, "Table")]
        {
            let mut table = StyleTable::builtin();
            let id = table.custom("Normal", kind, None);
            assert!(
                table
                    .to_xml()
                    .contains(&format!("<w:name w:val=\"Normal {suffix}\"/>"))
            );
            assert_eq!(table.id_for("Normal", kind), Some(id.as_str()));
            assert_eq!(table.take_diagnostics().len(), 1);
        }
    }

    #[test]
    fn kind_mismatch_reuses_existing_suffix_once() {
        let mut table = StyleTable::builtin();
        let before = table.to_xml();
        let id = table.custom("Normal", StyleKind::Table, None);
        assert_eq!(id, "TableNormal");
        assert_eq!(table.to_xml(), before);
        assert_eq!(
            table.id_for("Normal", StyleKind::Table),
            Some("TableNormal")
        );
        assert_eq!(table.custom("normal", StyleKind::Table, None), id);
        assert_eq!(table.take_diagnostics().len(), 1);
        assert!(table.take_diagnostics().is_empty());

        let reference = reference_xml(concat!(
            "<w:style w:type=\"character\" w:styleId=\"Existing\">",
            "<w:name w:val=\"Body Text\"/></w:style>",
            "<w:style w:type=\"paragraph\" w:styleId=\"ExistingSuffix\">",
            "<w:name w:val=\"Body Text Paragraph\"/></w:style>",
        ));
        let mut table = StyleTable::from_reference(&reference).unwrap();
        let before = table.to_xml();
        assert_eq!(
            table.ensure("Body Text", StyleKind::Paragraph),
            "ExistingSuffix"
        );
        assert_eq!(
            table.id_for("Body Text", StyleKind::Paragraph),
            Some("ExistingSuffix")
        );
        assert_eq!(
            table.ensure("body text", StyleKind::Paragraph),
            "ExistingSuffix"
        );
        assert_eq!(table.to_xml(), before);
        assert_eq!(table.take_diagnostics().len(), 1);
    }

    #[test]
    fn reference_style_wins() {
        let style = concat!(
            "<w:style w:type=\"paragraph\" w:styleId=\"LocalHeading\">",
            "<w:name w:val=\"heading 1\"/><w:rPr>",
            "<w:color w:val=\"FF0000\"/></w:rPr></w:style>",
        );
        let reference = reference_xml(style);
        let mut table = unstyled_reference(&reference);
        assert_eq!(
            table.ensure("Heading 1", StyleKind::Paragraph),
            "LocalHeading"
        );
        assert_eq!(table.to_xml(), format!("{XML_HEAD}{reference}"));
        assert!(table.to_xml().contains(style));
    }

    #[test]
    fn missing_based_on_is_appended() {
        let reference = reference_xml(concat!(
            "<w:style w:type=\"table\" w:styleId=\"Table\">",
            "<w:name w:val=\"Table\"/><w:basedOn w:val=\"TableNormal\"/>",
            "</w:style>",
        ));
        let table = unstyled_reference(&reference);
        assert_eq!(
            table.id_for("Normal Table", StyleKind::Table),
            Some("TableNormal")
        );
        assert_eq!(definitions(&table.to_xml()).len(), 2);
        assert!(table.to_xml().contains("w:styleId=\"TableNormal\""));
    }

    #[test]
    fn no_second_default() {
        let reference = reference_xml(concat!(
            "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"P\">",
            "<w:name w:val=\"Reference P\"/></w:style>",
            "<w:style w:type=\"character\" w:default=\"1\" w:styleId=\"C\">",
            "<w:name w:val=\"Reference C\"/></w:style>",
            "<w:style w:type=\"table\" w:default=\"1\" w:styleId=\"T\">",
            "<w:name w:val=\"Reference T\"/></w:style>",
        ));
        let mut table = StyleTable::from_reference(&reference).unwrap();
        for &(name, kind) in VOCABULARY {
            table.ensure(name, kind);
        }
        let definitions = definitions(&table.to_xml());
        assert_eq!(definitions.iter().filter(|def| def.default).count(), 3);
        for kind in
            [StyleKind::Paragraph, StyleKind::Character, StyleKind::Table]
        {
            assert_eq!(
                definitions
                    .iter()
                    .filter(|def| def.kind == Some(kind) && def.default)
                    .count(),
                1
            );
        }
    }

    #[test]
    fn localized_ids_are_rewritten() {
        let reference = reference_xml(concat!(
            "<w:style w:type=\"paragraph\" w:styleId=\"berschrift1\">",
            "<w:name w:val=\"heading 1\"/></w:style>",
        ));
        let mut table = StyleTable::from_reference(&reference).unwrap();
        table.ensure("Heading 1 Char", StyleKind::Character);
        let definitions = definitions(&table.to_xml());
        let char_style = definitions
            .iter()
            .find(|def| def.name == "Heading 1 Char")
            .unwrap();
        assert!(
            char_style
                .references
                .contains(&("w:link".into(), "berschrift1".into()))
        );
        assert!(definitions.iter().all(|def| def.id != "Heading1"));
    }

    #[test]
    fn set_lang_edits_or_inserts() {
        let unrelated = concat!(
            "<w:style w:type=\"paragraph\" w:styleId=\"Kept\">",
            "<w:name w:val=\"Kept\"/><w:rPr><w:lang w:val=\"fr\"/>",
            "</w:rPr></w:style>",
        );
        let defaults = concat!(
            "<w:docDefaults><w:rPrDefault><w:rPr>",
            "<w:lang w:val='en' w:eastAsia='ja'/>",
            "</w:rPr></w:rPrDefault></w:docDefaults>",
        );
        let reference = reference_xml(&format!("{defaults}{unrelated}"));
        let mut table = unstyled_reference(&reference);
        table.set_lang("de-CH");
        assert_eq!(
            table.to_xml(),
            format!(
                "{XML_HEAD}{}",
                reference.replace("w:val='en'", "w:val='de-CH'")
            )
        );
        for parents in [
            "",
            "<w:docDefaults/>",
            "<w:docDefaults><w:rPrDefault/></w:docDefaults>",
            "<w:docDefaults><w:rPrDefault><w:rPr/></w:rPrDefault></w:docDefaults>",
            "<w:docDefaults><w:pPrDefault><w:pPr/></w:pPrDefault></w:docDefaults>",
            concat!(
                "<w:docDefaults><w:rPrDefault><w:rPr>",
                "<w:eastAsianLayout w:combine=\"1\"/>",
                "</w:rPr></w:rPrDefault></w:docDefaults>",
            ),
        ] {
            let mut table = unstyled_reference(&reference_xml(parents));
            table.set_lang("pt-BR");
            let xml = table.to_xml();
            let tree = parse_xml(&xml).unwrap();
            let defaults = child(&tree, "w:docDefaults").unwrap();
            let run_default = child(defaults, "w:rPrDefault").unwrap();
            let props = child(run_default, "w:rPr").unwrap();
            assert_eq!(
                child(props, "w:lang").unwrap().attr("w:val"),
                Some("pt-BR")
            );
            assert_eq!(defaults.children[0].name, "w:rPrDefault");
            assert_eq!(props.children[0].name, "w:lang");
            table.set_lang("en");
            assert_eq!(table.to_xml().matches("<w:lang ").count(), 1);
        }
    }

    #[test]
    fn builtin_id_collisions_are_uniquified() {
        let reference = reference_xml(concat!(
            "<w:style w:type=\"paragraph\" w:styleId=\"Heading1\">",
            "<w:name w:val=\"Other\"/></w:style>",
        ));
        let mut table = StyleTable::from_reference(&reference).unwrap();
        assert_eq!(
            table.ensure("heading 1", StyleKind::Paragraph),
            "Heading11"
        );
        let definitions = definitions(&table.to_xml());
        let linked = definitions
            .iter()
            .find(|def| def.name == "Heading 1 Char")
            .unwrap();
        assert!(
            linked.references.contains(&("w:link".into(), "Heading11".into()))
        );
    }

    #[test]
    fn language_values_and_custom_names_are_escaped() {
        let reference = reference_xml(concat!(
            "<w:docDefaults><w:rPrDefault><w:rPr>",
            "<w:lang w:val='en'/></w:rPr></w:rPrDefault></w:docDefaults>",
        ));
        let mut table = StyleTable::from_reference(&reference).unwrap();
        table.set_lang("a'\"<&>");
        table.custom("A \"quote\" & <angle>", StyleKind::Paragraph, None);
        let xml = table.to_xml();
        assert!(parse_xml(&xml).is_ok());
        assert!(xml.contains("w:val='a&apos;&quot;&lt;&amp;&gt;'"));
    }

    #[test]
    fn all_styles_have_resolvable_dependencies() {
        let mut table = StyleTable::builtin();
        for &(name, kind) in VOCABULARY {
            table.ensure(name, kind);
        }
        let definitions = definitions(&table.to_xml());
        assert_eq!(definitions.len(), 103);
        let ids: BTreeSet<_> =
            definitions.iter().map(|def| def.id.as_str()).collect();
        assert_eq!(ids.len(), 103);
        for def in &definitions {
            for (_, target) in &def.references {
                assert!(
                    ids.contains(target.as_str()),
                    "{} -> {target}",
                    def.name
                );
            }
        }
    }

    // name | id | type | basedOn | next | link | custom | default
    const EXPECTED: &str = "\
Normal|Normal|paragraph||||0|1
Body Text|BodyText|paragraph|Normal||BodyTextChar|0|0
First Paragraph|FirstParagraph|paragraph|BodyText|BodyText||1|0
Compact|Compact|paragraph|BodyText|||1|0
List Item|ListItem|paragraph|BodyText|||1|0
Title|Title|paragraph|Normal|BodyText|TitleChar|0|0
Subtitle|Subtitle|paragraph|Normal|BodyText|SubtitleChar|0|0
Author|Author|paragraph|Normal|BodyText||1|0
Date|Date|paragraph|Normal|BodyText||0|0
Abstract Title|AbstractTitle|paragraph|Abstract|Abstract||1|0
Abstract|Abstract|paragraph|Normal|BodyText||1|0
Bibliography|Bibliography|paragraph|Normal|Bibliography||0|0
heading 1|Heading1|paragraph|Normal|BodyText|Heading1Char|0|0
heading 2|Heading2|paragraph|Normal|BodyText|Heading2Char|0|0
heading 3|Heading3|paragraph|Normal|BodyText|Heading3Char|0|0
heading 4|Heading4|paragraph|Normal|BodyText|Heading4Char|0|0
heading 5|Heading5|paragraph|Normal|BodyText|Heading5Char|0|0
heading 6|Heading6|paragraph|Normal|BodyText|Heading6Char|0|0
Title Char|TitleChar|character|DefaultParagraphFont||Title|0|0
Subtitle Char|SubtitleChar|character|DefaultParagraphFont||Subtitle|0|0
Heading 1 Char|Heading1Char|character|DefaultParagraphFont||Heading1|0|0
Heading 2 Char|Heading2Char|character|DefaultParagraphFont||Heading2|0|0
Heading 3 Char|Heading3Char|character|DefaultParagraphFont||Heading3|0|0
Heading 4 Char|Heading4Char|character|DefaultParagraphFont||Heading4|0|0
Heading 5 Char|Heading5Char|character|DefaultParagraphFont||Heading5|0|0
Heading 6 Char|Heading6Char|character|DefaultParagraphFont||Heading6|0|0
Block Text|BlockText|paragraph|BodyText|BodyText||0|0
Footnote Text|FootnoteText|paragraph|Normal|FootnoteText||0|0
Footnote Block Text|FootnoteBlockText|paragraph|FootnoteText|FootnoteText||0|0
Definition Term|DefinitionTerm|paragraph|Normal|Definition||1|0
Definition|Definition|paragraph|Normal|||1|0
Caption|Caption|paragraph|Normal|||0|0
Table Caption|TableCaption|paragraph|Caption|||1|0
Image Caption|ImageCaption|paragraph|Caption|||1|0
Figure|Figure|paragraph|Normal|||1|0
Captioned Figure|CaptionedFigure|paragraph|Figure|||1|0
TOC Heading|TOCHeading|paragraph|Heading1|BodyText||0|0
toc 1|TOC1|paragraph|Normal|BodyText||0|0
toc 2|TOC2|paragraph|Normal|BodyText||0|0
toc 3|TOC3|paragraph|Normal|BodyText||0|0
toc 4|TOC4|paragraph|Normal|BodyText||0|0
toc 5|TOC5|paragraph|Normal|BodyText||0|0
toc 6|TOC6|paragraph|Normal|BodyText||0|0
Source Code|SourceCode|paragraph|Normal|||1|0
footer|Footer|paragraph|Normal|||0|0
Default Paragraph Font|DefaultParagraphFont|character||||0|1
Body Text Char|BodyTextChar|character|DefaultParagraphFont||BodyText|0|0
Verbatim Char|VerbatimChar|character|DefaultParagraphFont|||1|0
Section Number|SectionNumber|character|BodyTextChar|||1|0
Footnote Reference|FootnoteReference|character|BodyTextChar|||0|0
Subcaption|Subcaption|character|DefaultParagraphFont|||1|0
Hyperlink|Hyperlink|character|BodyTextChar|||0|0
Normal Table|TableNormal|table||||0|1
Table|Table|table|TableNormal|||0|0
KeywordTok|KeywordTok|character|DefaultParagraphFont|||1|0
DataTypeTok|DataTypeTok|character|DefaultParagraphFont|||1|0
DecValTok|DecValTok|character|DefaultParagraphFont|||1|0
BaseNTok|BaseNTok|character|DefaultParagraphFont|||1|0
FloatTok|FloatTok|character|DefaultParagraphFont|||1|0
ConstantTok|ConstantTok|character|DefaultParagraphFont|||1|0
CharTok|CharTok|character|DefaultParagraphFont|||1|0
SpecialCharTok|SpecialCharTok|character|DefaultParagraphFont|||1|0
StringTok|StringTok|character|DefaultParagraphFont|||1|0
VerbatimStringTok|VerbatimStringTok|character|DefaultParagraphFont|||1|0
SpecialStringTok|SpecialStringTok|character|DefaultParagraphFont|||1|0
ImportTok|ImportTok|character|DefaultParagraphFont|||1|0
CommentTok|CommentTok|character|DefaultParagraphFont|||1|0
DocumentationTok|DocumentationTok|character|DefaultParagraphFont|||1|0
AnnotationTok|AnnotationTok|character|DefaultParagraphFont|||1|0
CommentVarTok|CommentVarTok|character|DefaultParagraphFont|||1|0
OtherTok|OtherTok|character|DefaultParagraphFont|||1|0
FunctionTok|FunctionTok|character|DefaultParagraphFont|||1|0
VariableTok|VariableTok|character|DefaultParagraphFont|||1|0
ControlFlowTok|ControlFlowTok|character|DefaultParagraphFont|||1|0
OperatorTok|OperatorTok|character|DefaultParagraphFont|||1|0
BuiltInTok|BuiltInTok|character|DefaultParagraphFont|||1|0
ExtensionTok|ExtensionTok|character|DefaultParagraphFont|||1|0
PreprocessorTok|PreprocessorTok|character|DefaultParagraphFont|||1|0
AttributeTok|AttributeTok|character|DefaultParagraphFont|||1|0
RegionMarkerTok|RegionMarkerTok|character|DefaultParagraphFont|||1|0
InformationTok|InformationTok|character|DefaultParagraphFont|||1|0
WarningTok|WarningTok|character|DefaultParagraphFont|||1|0
AlertTok|AlertTok|character|DefaultParagraphFont|||1|0
ErrorTok|ErrorTok|character|DefaultParagraphFont|||1|0
NormalTok|NormalTok|character|DefaultParagraphFont|||1|0
Callout|Callout|paragraph|BodyText|||1|0
Callout Note|CalloutNote|paragraph|Callout|||1|0
Callout Tip|CalloutTip|paragraph|Callout|||1|0
Callout Important|CalloutImportant|paragraph|Callout|||1|0
Callout Warning|CalloutWarning|paragraph|Callout|||1|0
Callout Caution|CalloutCaution|paragraph|Callout|||1|0
Callout Title|CalloutTitle|character|DefaultParagraphFont|||1|0
Equation|Equation|paragraph|Normal|||1|0
Horizontal Rule|HorizontalRule|paragraph|Normal|||1|0
Cell Prompt|CellPrompt|paragraph|Normal|||1|0
Cell Output|CellOutput|paragraph|SourceCode|||1|0
Code Line Number|CodeLineNumber|character|DefaultParagraphFont|||1|0
Heading 1 Unlisted|Heading1Unlisted|paragraph|Heading1|BodyText||1|0
Heading 2 Unlisted|Heading2Unlisted|paragraph|Heading2|BodyText||1|0
Heading 3 Unlisted|Heading3Unlisted|paragraph|Heading3|BodyText||1|0
Heading 4 Unlisted|Heading4Unlisted|paragraph|Heading4|BodyText||1|0
Heading 5 Unlisted|Heading5Unlisted|paragraph|Heading5|BodyText||1|0
Heading 6 Unlisted|Heading6Unlisted|paragraph|Heading6|BodyText||1|0
";
}

#[cfg(test)]
mod design_tests {
    use super::*;

    fn reference_xml(children: &str) -> String {
        format!("<w:styles xmlns:w=\"{NS_W}\">{children}</w:styles>")
    }

    #[test]
    fn vocabulary_names_restyle_writer_definitions_in_place() {
        use crate::design::{Color, Style};
        let mut design = Design { declared: true, ..Design::default() };
        design.styles.insert(
            "Heading 1 Unlisted".into(),
            Style { color: Some(Color([169, 109, 75])), ..Style::default() },
        );
        design.styles.insert("Recipient".into(), Style::default());
        let xml = StyleTable::generated(&design).to_xml();
        assert_eq!(xml.matches("w:styleId=\"Heading1Unlisted\"").count(), 1);
        let unlisted = xml
            .split_once("<w:name w:val=\"Heading 1 Unlisted\"/>")
            .unwrap()
            .1
            .split_once("</w:style>")
            .unwrap()
            .0;
        assert!(unlisted.contains("<w:basedOn w:val=\"Heading1\"/>"));
        assert!(unlisted.contains("<w:next w:val=\"BodyText\"/>"));
        assert!(
            unlisted.contains("<w:pPr><w:outlineLvl w:val=\"9\"/></w:pPr>")
        );
        assert!(
            unlisted.contains("<w:rPr><w:color w:val=\"A96D4B\"/></w:rPr>")
        );
        assert!(xml.contains("w:styleId=\"Heading1\""));
        assert!(xml.contains("w:customStyle=\"1\" w:styleId=\"Recipient\""));
        assert_eq!(vocabulary_paragraph("Heading-1"), Some("heading 1"));
        assert_eq!(vocabulary_paragraph("TOC Heading"), Some("TOC Heading"));
        assert_eq!(vocabulary_paragraph("Hyperlink"), None);
        assert_eq!(vocabulary_paragraph("Recipient"), None);
        assert!(writer_selects("toc 2"));
        assert!(writer_selects("header"));
        assert!(!writer_selects("Recipient"));
    }

    #[test]
    fn spacing_follows_the_base_chain_to_the_document_defaults() {
        let reference = reference_xml(concat!(
            "<w:docDefaults><w:pPrDefault><w:pPr>",
            "<w:spacing w:after=\"160\" w:line=\"259\"/>",
            "</w:pPr></w:pPrDefault></w:docDefaults>",
            "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\">",
            "<w:name w:val=\"Normal\"/></w:style>",
            "<w:style w:type=\"paragraph\" w:styleId=\"Base\">",
            "<w:name w:val=\"Base\"/><w:basedOn w:val=\"Normal\"/>",
            "<w:pPr><w:spacing w:before=\"80\"/></w:pPr></w:style>",
            "<w:style w:type=\"paragraph\" w:styleId=\"Leaf\">",
            "<w:name w:val=\"Leaf\"/><w:basedOn w:val=\"Base\"/>",
            "<w:pPr><w:spacing w:after=\"40\"/></w:pPr></w:style>",
            "<w:style w:type=\"paragraph\" w:styleId=\"Loop\">",
            "<w:name w:val=\"Loop\"/><w:basedOn w:val=\"Loop\"/></w:style>",
        ));
        let table = StyleTable::from_reference(&reference).unwrap();
        // Each side from the nearest definition that sets it.
        assert_eq!(table.spacing_of("Leaf"), (80, 40));
        assert_eq!(table.spacing_of("Base"), (80, 160));
        assert_eq!(table.spacing_of("Normal"), (0, 160));
        assert_eq!(table.spacing_of("Loop"), (0, 160));
        assert_eq!(table.spacing_of("Missing"), (0, 160));
    }

    #[test]
    fn div_styles_with_a_space_key_report_the_spacing_inside_a_div() {
        use crate::design::{Pt, Style};
        let mut design = Design { declared: true, ..Design::default() };
        let spaced = Style { space_before: Some(Pt(17.0)), ..Style::default() };
        for name in ["Closing", "Header", "Heading 1", "footer", "Kept"] {
            design.styles.insert(name.into(), spaced.clone());
        }
        design.styles.insert(
            "Plain".into(),
            Style { keep_together: true, ..Style::default() },
        );
        let spacing = |table: &StyleTable, name: &str| {
            let id = table.id_for(name, StyleKind::Paragraph).unwrap();
            table.block_spacing(id)
        };
        // Body Text's spacing: none without `text.paragraph_spacing`, as
        // the asset holds no look (D72).
        let table = StyleTable::generated(&design);
        assert_eq!(spacing(&table, "Closing"), Some((0, 0)));
        // Writer selects these per block, and Plain sets no space key.
        for name in ["Header", "Heading 1", "footer", "Plain"] {
            assert_eq!(spacing(&table, name), None, "{name}");
        }
        // `text.paragraph_spacing` is Body Text's space after, with none
        // before.
        design.text.paragraph_spacing = Some(Pt(10.0));
        let table = StyleTable::generated(&design);
        assert_eq!(spacing(&table, "Closing"), Some((0, 200)));
        // A reference's definition of the name wins, so writer leaves its
        // paragraphs alone; its Body Text spaces the design's other divs.
        let reference = reference_xml(concat!(
            "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\">",
            "<w:name w:val=\"Normal\"/></w:style>",
            "<w:style w:type=\"paragraph\" w:styleId=\"BodyText\">",
            "<w:name w:val=\"Body Text\"/><w:basedOn w:val=\"Normal\"/>",
            "<w:pPr><w:spacing w:before=\"20\" w:after=\"80\"/></w:pPr></w:style>",
            "<w:style w:type=\"paragraph\" w:styleId=\"Kept\">",
            "<w:name w:val=\"Kept\"/><w:basedOn w:val=\"Normal\"/></w:style>",
        ));
        let table = StyleTable::from_reference_with_design(&reference, &design)
            .unwrap();
        assert_eq!(spacing(&table, "Kept"), None);
        assert_eq!(spacing(&table, "Closing"), Some((20, 80)));
    }
}
