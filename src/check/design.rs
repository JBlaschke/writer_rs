//! Findings for design resources shared by output targets.

use crate::config::Target;
use crate::design::{
    CONSTANTS, Design, Furniture, LineHeight, normalise_style_key,
};
use crate::error::Diagnostic;
use crate::html::emit::is_markup_class;

/// Reports missing fonts and furniture images, and an unknown paper name,
/// before backend rendering. A build fails on the first.
pub fn problems(
    prepared: &crate::pipeline::Prepared, _targets: &[Target],
) -> Vec<Diagnostic> {
    let design = &prepared.design;
    let mut findings = Vec::new();
    let mut fonts = std::collections::BTreeSet::new();
    let roles = &design.fonts;
    for font in [&roles.body, &roles.heading, &roles.mono, &roles.math]
        .into_iter()
        .flatten()
    {
        fonts.extend(font.files.iter().cloned());
    }
    for path in design.referenced_files() {
        if path.is_file() {
            continue;
        }
        let (code, kind) = if fonts.contains(&path) {
            ("design-font-file", "font file")
        } else {
            ("design-image-missing", "image")
        };
        findings.push(
            Diagnostic::error(
                code,
                format!("design {kind} not found: {}", path.display()),
            )
            .with_path(path),
        );
    }
    findings.extend(paper_problems(prepared));
    findings
}

/// Refuses a paper name Typst's page cannot take, in every format: the PDF
/// fails on it, and HTML, Word and LaTeX would draw A4 instead
/// (`design-paper-unknown`; D72, C132). The design's paper is checked, and
/// a `[pdf] paper` that the design's own paper overrides.
fn paper_problems(prepared: &crate::pipeline::Prepared) -> Vec<Diagnostic> {
    let design = &prepared.design;
    let config = &prepared.config.pdf.paper;
    let follows =
        crate::design::defaults::follows_pdf_paper(design, &prepared.config);
    let pdf_source = || match crate::pipeline::pdf_paper_origin(prepared) {
        Some(origin) => format!("[pdf] paper ({})", origin.label()),
        None => "[pdf] paper".into(),
    };
    let mut named = Vec::new();
    if let Some(paper) = &design.page.paper
        && !follows
    {
        let origin = design
            .origin(&["page", "paper"])
            .map_or_else(String::new, |origin| {
                format!(" ({})", origin.label())
            });
        named.push((paper.as_str(), format!("[design.page] paper{origin}")));
    }
    if !config.is_empty() {
        named.push((config.as_str(), pdf_source()));
    }
    named
        .into_iter()
        .filter(|(name, _)| !crate::design::known_paper(name))
        .map(|(name, source)| {
            let lower = name.to_lowercase();
            let hint = if crate::design::known_paper(&lower) {
                format!("did you mean \"{lower}\"?")
            } else {
                "use a Typst paper name such as \"a4\" or \"us-letter\"".into()
            };
            Diagnostic::error(
                "design-paper-unknown",
                format!("unknown paper \"{name}\" in {source}; {hint}"),
            )
        })
        .collect()
}

/// Checks PDF font availability and templates that replace the design layout.
pub fn pdf_problems(
    prepared: &crate::pipeline::Prepared,
    world: &crate::typst::world::WriterWorld,
) -> Vec<Diagnostic> {
    use typst::World;
    // Checks follow what the user declared, not layer 0 (R13 §1.4).
    if !prepared.design.user_declared
        || prepared.document.source.kind == crate::ir::SourceKind::Typst
    {
        return Vec::new();
    }
    let mut findings = Vec::new();
    let fonts = [
        &prepared.design.fonts.body, &prepared.design.fonts.heading,
        &prepared.design.fonts.mono, &prepared.design.fonts.math,
    ];
    let mut seen = std::collections::BTreeSet::new();
    for font in fonts.into_iter().flatten() {
        if seen.insert(&font.family)
            && !world.book().contains_family(&font.family.to_lowercase())
        {
            findings.push(Diagnostic::warning(
                "design-font-family",
                format!(
                    "design font family not available for PDF: {}",
                    font.family
                ),
            ));
        }
    }
    let template = &prepared.config.pdf.template;
    if !template.as_os_str().is_empty()
        && let Ok(text) = std::fs::read_to_string(template)
        && !imports_writer_doc(&typst_syntax::parse(&text))
    {
        findings.push(Diagnostic::info(
            "design-shadowed",
            "PDF template does not import @writer/doc; it controls the design layout",
        ).with_path(template));
    }
    findings
}

/// Warns once per font family of the user's design whose line metrics
/// neither writer's bundled table nor any font source holds
/// (`design-font-metrics`, design.md §10): Word's lines then assume
/// Calibri's single line, and the PDF measures the face Typst selects.
pub fn metrics_problems(
    prepared: &crate::pipeline::Prepared,
) -> Vec<Diagnostic> {
    let design = &prepared.design;
    if !design.user_declared {
        return Vec::new();
    }
    let pdf = &prepared.config.pdf;
    let lines = crate::docx::lines::WordLines::load_declared(
        design, &pdf.font_paths, pdf.system_fonts,
    );
    let mut spelled = std::collections::BTreeMap::new();
    let roles = [&design.fonts.body, &design.fonts.heading, &design.fonts.mono];
    let named =
        roles.into_iter().flatten().map(|font| font.family.as_str()).chain(
            design.styles.values().filter_map(|style| match &style.font {
                Some(crate::design::FontRef::Family(family)) => {
                    Some(family.as_str())
                }
                _ => None,
            }),
        );
    for family in named {
        spelled.entry(family.to_lowercase()).or_insert(family);
    }
    lines
        .unresolved()
        .map(|family| {
            let name = spelled.get(family).copied().unwrap_or(family);
            Diagnostic::warning(
                "design-font-metrics",
                format!(
                    "no line metrics for font family {name}: writer's table \
                     and the font sources do not hold it, so Word lines \
                     assume Calibri's single line"
                ),
            )
        })
        .collect()
}

fn imports_writer_doc(node: &typst_syntax::SyntaxNode) -> bool {
    use typst_syntax::ast;
    if let Some(import) = node.cast::<ast::ModuleImport<'_>>()
        && let ast::Expr::Str(source) = import.source()
        && source.get().starts_with("@writer/doc:")
    {
        return true;
    }
    node.children().any(imports_writer_doc)
}
/// Explains which declared design settings a Word reference document wins over.
/// Invalid reference packages are reported by the DOCX target adapter itself.
pub fn docx_shadowed(
    design: &Design, path: &std::path::Path,
) -> Vec<Diagnostic> {
    // What the user declared, not layer 0 (R13 §1.4).
    if !design.user_declared || path.as_os_str().is_empty() {
        return Vec::new();
    }
    let Ok(reference) = crate::docx::reference::Reference::load(path) else {
        return Vec::new();
    };
    // A value layer 0 alone sets overrides nothing the user declared.
    let user = |path: &[&str]| !design.is_builtin(path);
    let mut parts = Vec::new();
    if reference.sect_pr.is_some()
        && design.page != Default::default()
        && user(&["page"])
    {
        parts.push("page setup".to_string());
        if (design.page.header.is_some() && user(&["page", "header"]))
            || (design.page.footer.is_some() && user(&["page", "footer"]))
        {
            parts.push("header/footer".to_string());
        }
    }
    let Ok(tree) = crate::docx::validate::parse_xml(&reference.styles_xml)
    else {
        return Vec::new();
    };
    let tokens = (design.fonts != Default::default() && user(&["fonts"]))
        || (design.text != Default::default() && user(&["text"]))
        || (design.colors.text.is_some() && user(&["colors", "text"]))
        || (design.colors.link.is_some() && user(&["colors", "link"]));
    if tokens && tree.children.iter().any(|node| node.name == "w:docDefaults") {
        parts.push("document defaults".to_string());
    }
    // A reference's own automatic hyphenation wins over the key (C85).
    let hyphenation = reference
        .settings_xml
        .as_deref()
        .and_then(|xml| crate::docx::validate::parse_xml(xml).ok())
        .is_some_and(|settings| {
            settings
                .children
                .iter()
                .any(|node| node.name == "w:autoHyphenation")
        });
    if hyphenation && design.is_user(&["text", "hyphenate"]) {
        parts.push("hyphenation".to_string());
    }
    let mut names = Vec::new();
    for name in design.styles.keys().filter(|name| user(&["styles", name])) {
        if tree
            .children
            .iter()
            .filter(|node| node.name == "w:style")
            .flat_map(|node| &node.children)
            .any(|node| {
                node.name == "w:name"
                    && node.attr("w:val").is_some_and(|reference| {
                        reference.eq_ignore_ascii_case(name)
                    })
            })
        {
            names.push(name.as_str());
        }
    }
    if !names.is_empty() {
        parts.push(format!("styles: {}", names.join(", ")));
    }
    if parts.is_empty() {
        return Vec::new();
    }
    vec![
        Diagnostic::info(
            "design-shadowed",
            format!(
                "Word reference document overrides design {}",
                parts.join("; ")
            ),
        )
        .with_path(path),
    ]
}

/// Reports declared styles which no div in the resolved document selects.
///
/// Names writer's own paragraphs and runs select are exempt: the Word
/// vocabulary's paragraph and character names (`Verbatim Char`,
/// `Subcaption`, D70) and the header furniture's `Header`. So are layer 0's
/// own styles, which the user did not declare (R13 §1.4).
pub fn unused_styles(
    design: &Design, document: &crate::ir::Document,
) -> Vec<Diagnostic> {
    if document.source.kind == crate::ir::SourceKind::Typst {
        return Vec::new();
    }
    let mut selected = std::collections::BTreeSet::new();
    crate::ir::walk_blocks(document, &mut |block| {
        if let crate::ir::Block::Div { attrs, .. } = block
            && let Some(name) = crate::design::style_for(design, attrs)
        {
            selected.insert(name.to_owned());
        }
    });
    design
        .styles
        .keys()
        .filter(|name| {
            !selected.contains(*name)
                && !crate::docx::styles::writer_selects(name)
                && crate::docx::styles::vocabulary_character(name).is_none()
                && !design.is_builtin(&["styles", name])
        })
        .map(|name| {
            Diagnostic::warning(
                "design-style-unused",
                format!("design style {name:?} is not selected by any div"),
            )
        })
        .collect()
}

/// Reports divs that name more than one design style (C81): the first
/// applies and the others do nothing in HTML, the PDF and Word (D49);
/// nesting one div in another combines them. LaTeX applies every class
/// (design.md §0.4 exception 42), so `check` reports these only when a
/// target other than LaTeX is selected. A markup class that does not name
/// the div's own layer-0 style is not counted: HTML styles the div as that
/// markup, which [`reserved_classes`] reports (C154, C159).
pub fn combined_styles(
    design: &Design, document: &crate::ir::Document,
) -> Vec<Diagnostic> {
    let mut findings = Vec::new();
    crate::ir::walk_blocks(document, &mut |block| {
        let crate::ir::Block::Div { attrs, span, .. } = block else {
            return;
        };
        let own = crate::design::style_for(design, attrs);
        let custom = attrs.pairs.get("custom-style").map(|name| (name, false));
        let classes = attrs.classes.iter().map(|class| (class, true));
        let mut names: Vec<&str> = Vec::new();
        for (source, class) in custom.into_iter().chain(classes) {
            if crate::design::is_element_style(source) {
                continue;
            }
            let Some(name) = crate::design::named_style(design, source) else {
                continue;
            };
            let markup = class
                && is_markup_class(source)
                && !selects_builtin(own, source);
            if !markup && !names.contains(&name) {
                names.push(name);
            }
        }
        let [first, rest @ ..] = names.as_slice() else {
            return;
        };
        if rest.is_empty() {
            return;
        }
        let others = rest
            .iter()
            .map(|name| format!("{name:?}"))
            .collect::<Vec<_>>()
            .join(", ");
        let mut finding = Diagnostic::warning(
            "design-style-multiple",
            format!(
                "a div names the design styles {first:?} and {others}: only \
                 {first:?} applies in HTML, the PDF and Word; nest one div \
                 in another to combine them"
            ),
        );
        if let Some(span) = span {
            finding = finding.with_span(span.clone());
        }
        findings.push(finding);
    });
    findings
}

/// Reports divs that name one of writer's element styles
/// ([`crate::design::ELEMENT_STYLES`]) by `custom-style` or a class, which
/// no format gives a div (D72, C133). A class of writer's HTML markup is
/// left to [`reserved_classes`], so that a div gets one warning (C154). It
/// is a warning of `check` alone and never fails a build.
pub fn reserved_styles(document: &crate::ir::Document) -> Vec<Diagnostic> {
    let mut findings = Vec::new();
    crate::ir::walk_blocks(document, &mut |block| {
        let crate::ir::Block::Div { attrs, span, .. } = block else {
            return;
        };
        let classes =
            attrs.classes.iter().filter(|class| !is_markup_class(class));
        let Some(style) = attrs
            .pairs
            .get("custom-style")
            .into_iter()
            .chain(classes)
            .find_map(|name| crate::design::element_style(name))
        else {
            return;
        };
        let mut finding = Diagnostic::warning(
            "design-style-reserved",
            format!(
                "'{style}' is the style writer gives {}; a div cannot take it",
                element(style)
            ),
        );
        if let Some(span) = span {
            finding = finding.with_span(span.clone());
        }
        findings.push(finding);
    });
    findings
}

/// Reports divs with a class writer's HTML gives markup of its own
/// ([`is_markup_class`]; D74, C154), which HTML's theme and design CSS
/// may style the div as, where the PDF and Word do not. A class that
/// names the div's own layer-0 style is a style selection, not markup
/// (C155, C159): `::: title` takes the Title style everywhere. One warning
/// per div, for its first such class; a warning of `check` alone, which
/// never fails a build.
pub fn reserved_classes(
    design: &Design, document: &crate::ir::Document,
) -> Vec<Diagnostic> {
    let mut findings = Vec::new();
    crate::ir::walk_blocks(document, &mut |block| {
        let crate::ir::Block::Div { attrs, span, .. } = block else {
            return;
        };
        let own = crate::design::style_for(design, attrs);
        let Some(class) = attrs.classes.iter().find(|class| {
            is_markup_class(class) && !selects_builtin(own, class)
        }) else {
            return;
        };
        let mut finding = Diagnostic::warning(
            "design-class-reserved",
            format!(
                "'{class}' is a class writer's HTML gives its own markup: \
                 HTML may style this div as that markup, the PDF and Word \
                 do not; rename the class"
            ),
        );
        if let Some(span) = span {
            finding = finding.with_span(span.clone());
        }
        findings.push(finding);
    });
    findings
}

/// Whether the markup class `class` names the div's own style `own` and
/// that style is one of layer 0's (C155, C159): the theme's and the
/// design's rules for such a class are the style's own or scoped to an
/// element. A user's style of a markup class's name still matches HTML's
/// markup rules.
fn selects_builtin(own: Option<&str>, class: &str) -> bool {
    let key = normalise_style_key(class);
    own.is_some_and(|own| normalise_style_key(own) == key)
        && crate::design::named_style(crate::design::defaults::builtin(), class)
            .is_some()
}

/// What writer gives the element style `style` to, in
/// [`reserved_styles`]' message.
fn element(style: &str) -> &'static str {
    match style {
        "Source Code" => "code blocks",
        "Verbatim Char" => "inline code",
        "Cell Prompt" => "a notebook cell's prompts",
        "Equation" => "display equations",
        "Callout" => "callouts",
        "Callout Title" => "callout titles",
        "Footnote Text" => "footnotes",
        "Footnote Reference" => "footnote marks",
        "Bibliography" => "the bibliography's entries",
        "Subcaption" => "a notebook panel's subcaptions",
        _ => "its own elements",
    }
}

/// Each declared header and footer variant with its dotted name: one
/// `page.footer` where both variants are the same, else `page.footer.first`
/// and `page.footer.rest`.
fn furniture(design: &Design) -> Vec<(String, &Furniture, bool)> {
    let mut found = Vec::new();
    let slots = [
        ("header", &design.page.header, true),
        ("footer", &design.page.footer, false),
    ];
    for (name, slot, header) in slots {
        let Some(slot) = slot else {
            continue;
        };
        if slot.first == slot.rest {
            if let Some(both) = &slot.first {
                found.push((format!("page.{name}"), both, header));
            }
            continue;
        }
        let variants = [("first", &slot.first), ("rest", &slot.rest)];
        for (variant, furniture) in variants {
            if let Some(furniture) = furniture {
                let name = format!("page.{name}.{variant}");
                found.push((name, furniture, header));
            }
        }
    }
    found
}

/// Warns once per header or footer variant and document key that names a
/// key the document lacks or leaves empty (`design-furniture-key`, C67):
/// the key would print nothing. Reads the slots before the pipeline fills
/// the keys.
pub fn furniture_keys(prepared: &crate::pipeline::Prepared) -> Vec<Diagnostic> {
    let Ok(design) = prepared.design.view(crate::design::APPLIED) else {
        return Vec::new();
    };
    let meta = &prepared.document.meta;
    let mut findings = Vec::new();
    for (name, furniture, _) in furniture(&design) {
        let mut named = std::collections::BTreeSet::new();
        let lines = furniture.lines.iter().chain(&furniture.right_lines);
        for line in lines {
            for (_, key) in crate::design::document_keys(&line.text) {
                let placeholder = key.placeholder();
                if !named.insert(placeholder.clone()) {
                    continue;
                }
                let state = match key.value(meta) {
                    None => "does not set",
                    Some(value) if value.is_empty() => "leaves empty",
                    Some(_) => continue,
                };
                findings.push(Diagnostic::warning(
                    "design-furniture-key",
                    format!(
                        "design {name} names {placeholder}, which the \
                         document {state}: it prints nothing"
                    ),
                ));
            }
        }
    }
    findings
}

/// Warns once per header or footer variant whose content reaches past its
/// margin from its offset (`design-furniture-overflow`, D41): the image,
/// its gap, the lines at their pitch and the rule. Word then moves the
/// body's edge, and the PDF and HTML draw the furniture over the body
/// (design.md exception 37).
pub fn furniture_overflow(
    config: &crate::config::Config, design: &Design,
) -> Vec<Diagnostic> {
    let sizing = crate::assets::natural_size::Sizing::new(config, design);
    let builtin = &crate::design::defaults::builtin().page.margin;
    let margin = &design.page.margin;
    let (header_offset, footer_offset) = design.page.offsets();
    let mut findings = Vec::new();
    for (name, furniture, header) in furniture(design) {
        let (offset, room) = if header {
            (header_offset, margin.top.or(builtin.top))
        } else {
            (footer_offset, margin.bottom.or(builtin.bottom))
        };
        let Some(room) = room else {
            continue;
        };
        let height = furniture_height(&sizing, design, furniture, header);
        let reach = offset.0 + height - room.0;
        if reach > 0.01 {
            let side = if header { "top" } else { "bottom" };
            findings.push(Diagnostic::warning(
                "design-furniture-overflow",
                format!(
                    "design {name} reaches {reach:.1}pt past the {side} \
                     margin: {height:.1}pt tall at {:.1}pt from the page's \
                     edge, in a {:.1}pt margin; Word moves the body's edge, \
                     and the PDF and HTML draw it over the body",
                    offset.0, room.0
                ),
            ));
        }
    }
    findings
}

/// A header's or footer's height in pt: the left column (image, gap and
/// lines) or the right column's lines, whichever is taller, and the rule
/// with its space (0.3 em of the furniture's size).
fn furniture_height(
    sizing: &crate::assets::natural_size::Sizing, design: &Design,
    furniture: &Furniture, header: bool,
) -> f64 {
    let body = design.text.size.unwrap_or(crate::design::defaults::text_size());
    let size = furniture.size.unwrap_or(body);
    let style = if header { "Header" } else { "Footer" };
    let key = crate::design::normalise_style_key(style);
    let line_height = design
        .styles
        .iter()
        .find(|(name, _)| crate::design::normalise_style_key(name) == key)
        .and_then(|(_, style)| style.line_height)
        .or(design.text.line_height)
        .unwrap_or(LineHeight::Multiple(1.2));
    let pitch = |line: &crate::design::Line| match line_height {
        LineHeight::Multiple(times) => line.size.unwrap_or(size).0 * times,
        LineHeight::Exact(pitch) => pitch.0,
    };
    let mut left: f64 = furniture.lines.iter().map(pitch).sum();
    if let Some(image) = &furniture.image {
        let natural = crate::assets::natural_size::design_image_size(
            &sizing.furniture(header),
            &image.path,
        );
        let height = natural.filter(|natural| natural.width.0 > 0.0).map_or(
            0.0,
            |natural| match image.width {
                Some(width) => width.0 * natural.height.0 / natural.width.0,
                None => natural.height.0,
            },
        );
        let gap = if furniture.lines.is_empty() {
            0.0
        } else {
            image.gap.map_or(0.0, |gap| gap.0)
        };
        left += height + gap;
    }
    let right: f64 = furniture.right_lines.iter().map(pitch).sum();
    let rule = furniture.rule.map_or(0.0, |rule| {
        CONSTANTS.furniture_rule_gap * size.0 + rule.width.0
    });
    left.max(right) + rule
}

/// Warns when a design declares `List Item`'s spaces. Word writes that
/// style's spaces from `[design.lists] tight_spacing` (C3) and HTML and the
/// PDF never read the style, so declared spaces would reach Word alone.
pub fn list_item_spaces(design: &Design) -> Vec<Diagnostic> {
    design
        .styles
        .iter()
        .filter(|(name, style)| {
            crate::design::normalise_style_key(name) == "listitem"
                && (style.space_before.is_some() || style.space_after.is_some())
        })
        .map(|(name, _)| {
            Diagnostic::warning(
                "design-list-item-spaces",
                format!(
                    "design style {name:?} sets spaces only Word applies; \
                     set [design.lists] tight_spacing for every output"
                ),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::design::{APPLIED, Design};
    use crate::ir::{Document, SourceInfo, SourceKind};

    /// Layer 0's design and the document Markdown `text` parses to.
    fn parsed(text: &str) -> (Design, Document) {
        let source = SourceInfo {
            path: "/doc.md".into(),
            kind: SourceKind::Markdown,
            base_dir: "/".into(),
        };
        let config = crate::config::Config::default();
        let parsed = crate::markdown::parse(&source, text, &config).unwrap();
        (Design::default().view(APPLIED).unwrap(), parsed.document)
    }

    /// The quoted name each finding's message starts with.
    fn named(findings: &[crate::error::Diagnostic]) -> Vec<&str> {
        findings
            .iter()
            .map(|finding| finding.message.split('\'').nth(1).unwrap())
            .collect()
    }

    #[test]
    fn a_markup_class_warns_unless_it_names_the_divs_own_style() {
        // C154, C155: a prefix family's class too; one warning per div.
        let (design, document) = parsed(concat!(
            "::: {.center .hl-kw .katex}\nA\n:::\n\n",
            "::: title\nB\n:::\n\n",
            "::: Title {.output-json}\nC\n:::\n\n",
            "::: callout-title\nD\n:::\n",
        ));
        let classes = super::reserved_classes(&design, &document);
        assert_eq!(named(&classes), ["hl-kw", "output-json", "callout-title"]);
        // The element style a markup class spells is left to that warning.
        assert!(super::reserved_styles(&document).is_empty());
        // `small` alone applies to `::: small {.title}` in every format.
        let (design, document) = parsed("::: small {.title}\nE\n:::\n");
        assert!(super::combined_styles(&design, &document).is_empty());
        let (design, document) = parsed("::: small {.Title}\nF\n:::\n");
        assert_eq!(super::combined_styles(&design, &document).len(), 1);
        // A user's style named after a markup class is no layer-0 style:
        // HTML's `.number` rule still reaches the div (C159).
        let (mut design, document) = parsed("::: number\nG\n:::\n");
        design.styles.insert("number".into(), Default::default());
        let classes = super::reserved_classes(&design, &document);
        assert_eq!(named(&classes), ["number"]);
    }

    /// Every element style's warning says what writer gives it to.
    #[test]
    fn every_element_style_names_its_element() {
        for style in crate::design::ELEMENT_STYLES {
            assert_ne!(super::element(style), "its own elements", "{style}");
        }
    }
}
