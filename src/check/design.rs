//! Findings for design resources shared by output targets.

use crate::config::Target;
use crate::design::Design;
use crate::error::Diagnostic;

/// Reports missing fonts and furniture images before backend rendering.
pub fn problems(design: &Design, _targets: &[Target]) -> Vec<Diagnostic> {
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
    findings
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
/// Names writer's own paragraphs select are exempt: the Word vocabulary's
/// paragraph names and the header furniture's `Header`. So are layer 0's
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
