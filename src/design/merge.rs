//! Per-source paths, deterministic deep merge, and error provenance.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Map, Value};

use super::{
    Design, DesignSpec, Layer, Origin, Source, Sources, normalise_style_key,
};
use crate::assets::registry::normalize_lexically;
use crate::error::{Error, Result};

/// Absolutises each path before this source is merged with another source.
/// Theme paths are confined to the theme, including through symbolic links.
pub fn absolutise_paths(
    table: &mut Map<String, Value>, base_dir: &Path, origin: &Origin,
) -> Result<()> {
    if let Some(fonts) = table.get_mut("fonts").and_then(Value::as_object_mut) {
        for role in ["body", "heading", "mono", "math"] {
            if let Some(files) = fonts
                .get_mut(role)
                .and_then(Value::as_object_mut)
                .and_then(|font| font.get_mut("files"))
                .and_then(Value::as_array_mut)
            {
                for file in files {
                    absolutise(file, base_dir, origin)?;
                }
            }
        }
    }
    if let Some(page) = table.get_mut("page").and_then(Value::as_object_mut) {
        for slot in ["header", "footer", "background"] {
            if let Some(value) = page.get_mut(slot) {
                furniture_paths(value, base_dir, origin)?;
            }
        }
    }
    Ok(())
}

fn furniture_paths(
    value: &mut Value, base: &Path, origin: &Origin,
) -> Result<()> {
    if let Some(map) = value.as_object_mut() {
        if let Some(image) = map.get_mut("image") {
            if let Some(image) = image.as_object_mut() {
                if let Some(source) = image.get_mut("src") {
                    absolutise(source, base, origin)?;
                }
            } else {
                absolutise(image, base, origin)?;
            }
        }
        for key in ["first", "rest"] {
            if let Some(value) = map.get_mut(key) {
                furniture_paths(value, base, origin)?;
            }
        }
    }
    Ok(())
}

fn absolutise(value: &mut Value, base: &Path, origin: &Origin) -> Result<()> {
    let Some(source) = value.as_str() else {
        return Ok(());
    };
    let base = absolute(base)?;
    let path = absolute(&base.join(source))?;
    if let Origin::Theme { file } = origin
        && !path.starts_with(&base)
    {
        return Err(Error::Theme {
            name: file.display().to_string(),
            message: format!(
                "{}: theme-link-outside: design path {source:?} leaves the theme directory",
                file.display()
            ),
        });
    }
    *value = Value::String(path.to_string_lossy().into_owned());
    Ok(())
}

// Resolve existing ancestors as well as existing files: a missing file beneath
// a symlink still must not bypass the theme boundary.
fn absolute(path: &Path) -> Result<PathBuf> {
    use std::path::Component;
    let path = std::path::absolute(path)?;
    let mut resolved = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                resolved.pop();
            }
            Component::CurDir => {}
            component => {
                resolved.push(component.as_os_str());
                if let Ok(canonical) = resolved.canonicalize() {
                    resolved = canonical;
                }
            }
        }
    }
    Ok(normalize_lexically(&resolved))
}

/// The merged raw table, with source-relative paths already made absolute.
/// An explicitly empty furniture slot or page background replaces an
/// inherited one.
pub fn merged_table(layers: &[Layer<'_>]) -> Result<Map<String, Value>> {
    collect(layers).map(|collected| collected.table)
}

/// Deep-merges, validates, and resolves ordered design sources. The result
/// records the origin of each leaf and keeps the layers above layer 0 for
/// [`Design::view`]; `user_declared` is true when one of them has a key.
pub fn merge(layers: &[Layer<'_>]) -> Result<Design> {
    let Collected { mut table, errors, mut leaves } = collect(layers)?;
    heading_follows_body(&mut table, &mut leaves);
    let result = super::resolve::resolve(&table).and_then(|design| {
        // Keep the public serde schema authoritative too. The contextual pass
        // runs first so untagged forms never erase a useful key-path error.
        serde_json::from_value::<DesignSpec>(Value::Object(table))
            .map_err(|error| Error::Config(format!("design: {error}")))?;
        Ok(design)
    });
    let mut design = result.map_err(|error| contextualize(error, &errors))?;
    let users = layers.iter().filter(|layer| layer.origin != Origin::Builtin);
    let sources: Vec<Source> = users
        .map(|layer| Source {
            table: layer.table.clone(),
            base_dir: layer.base_dir.to_path_buf(),
            origin: layer.origin.clone(),
        })
        .collect();
    design.user_declared =
        sources.iter().any(|source| !source.table.is_empty());
    design.origins = leaves;
    design.sources = Sources(Arc::new(sources));
    Ok(design)
}

/// Layer 0's heading font is its body font (R13 §2.1, row 0.1): a source
/// that sets `fonts.body` and leaves `fonts.heading` to layer 0 gets its body
/// font for headings too, with the body font's origin.
fn heading_follows_body(
    table: &mut Map<String, Value>, leaves: &mut BTreeMap<Vec<String>, Origin>,
) {
    let role = |path: &[String], role: &str| {
        path.len() >= 2 && path[0] == "fonts" && path[1] == role
    };
    let body: Vec<_> = leaves
        .iter()
        .filter(|(path, _)| role(path, "body"))
        .map(|(path, origin)| (path.clone(), origin.clone()))
        .collect();
    let builtin = |origin: &Origin| *origin == Origin::Builtin;
    let heading_builtin = leaves
        .iter()
        .filter(|(path, _)| role(path, "heading"))
        .all(|(_, origin)| builtin(origin));
    if !heading_builtin || body.iter().all(|(_, origin)| builtin(origin)) {
        return;
    }
    let Some(fonts) = table.get_mut("fonts").and_then(Value::as_object_mut)
    else {
        return;
    };
    let Some(family) = fonts.get("body").cloned() else {
        return;
    };
    fonts.insert("heading".into(), family);
    leaves.retain(|path, _| !role(path, "heading"));
    for (mut path, origin) in body {
        path[1] = "heading".into();
        leaves.insert(path, origin);
    }
}

type Origins = BTreeMap<String, Origin>;

struct Collected {
    table: Map<String, Value>,
    /// Dotted paths, tables included, for error context.
    errors: Origins,
    /// The origin of each leaf of `table`.
    leaves: BTreeMap<Vec<String>, Origin>,
}

fn collect(layers: &[Layer<'_>]) -> Result<Collected> {
    let spellings = style_spellings(layers);
    let mut table = Map::new();
    let mut errors = Origins::new();
    let mut merged = Vec::new();
    let mut user_slots = BTreeSet::new();
    for layer in layers {
        let mut over = layer.table.clone();
        if layer.origin == Origin::Builtin {
            respell_styles(&mut over, &spellings);
        }
        absolutise_paths(&mut over, layer.base_dir, &layer.origin)?;
        clear_furniture(&mut table, &over, &layer.origin, &mut user_slots);
        remember(
            &Value::Object(over.clone()),
            "design",
            &layer.origin,
            &mut errors,
        );
        crate::theme::deep_merge(&mut table, &over);
        merged.push((over, &layer.origin));
    }
    // A leaf comes from the last layer that holds its path: a later table
    // over an earlier value, or an earlier table under a later value, would
    // have replaced it.
    let leaves = super::defaults::leaves(&table)
        .into_iter()
        .filter_map(|path| {
            let (_, origin) =
                merged.iter().rev().find(|(over, _)| holds(over, &path))?;
            Some((path, (*origin).clone()))
        })
        .collect();
    Ok(Collected { table, errors, leaves })
}

fn holds(map: &Map<String, Value>, path: &[String]) -> bool {
    let Some((first, rest)) = path.split_first() else {
        return true;
    };
    match map.get(first) {
        Some(Value::Object(child)) => holds(child, rest),
        Some(_) => rest.is_empty(),
        None => false,
    }
}

/// How the layers above layer 0 spell each style, by normalised name: the
/// first spelling wins.
fn style_spellings(layers: &[Layer<'_>]) -> BTreeMap<String, String> {
    let mut spellings = BTreeMap::new();
    for layer in layers {
        if layer.origin == Origin::Builtin {
            continue;
        }
        let styles = layer.table.get("styles").and_then(Value::as_object);
        for name in styles.into_iter().flat_map(Map::keys) {
            spellings
                .entry(normalise_style_key(name))
                .or_insert_with(|| name.clone());
        }
    }
    spellings
}

/// Renames layer 0's styles to the user's spelling of the same name, so
/// that the user's keys merge into the built-in style instead of
/// colliding with it.
fn respell_styles(
    table: &mut Map<String, Value>, spellings: &BTreeMap<String, String>,
) {
    let Some(Value::Object(styles)) = table.get_mut("styles") else {
        return;
    };
    let renamed = std::mem::take(styles)
        .into_iter()
        .map(|(name, style)| {
            let spelling = spellings.get(&normalise_style_key(&name));
            (spelling.cloned().unwrap_or(name), style)
        })
        .collect();
    *styles = renamed;
}

/// Removes from `base` what `over`'s furniture replaces: a page background
/// or slot that `over` sets empty, a variant it sets empty, and, for a
/// layer above layer 0, layer 0's slot when `over` gives the slot content
/// (D38): a user's slot replaces the built-in one whole, while a slot an
/// earlier user layer emptied or gave content (`user_slots`) deep-merges as
/// any table does. An earlier user layer that only emptied a variant leaves
/// the rest of the slot layer 0's.
fn clear_furniture(
    base: &mut Map<String, Value>, over: &Map<String, Value>, origin: &Origin,
    user_slots: &mut BTreeSet<&'static str>,
) {
    let Some(over_page) = over.get("page").and_then(Value::as_object) else {
        return;
    };
    let user = *origin != Origin::Builtin;
    // Whether `over` owns the slot: it empties it or gives it content.
    let owns = |slot: &str| {
        over_page
            .get(slot)
            .and_then(Value::as_object)
            .is_some_and(|slot| slot.is_empty() || has_content(slot))
    };
    let Some(base_page) = base.get_mut("page").and_then(Value::as_object_mut)
    else {
        if user {
            user_slots.extend(
                ["header", "footer"].into_iter().filter(|slot| owns(slot)),
            );
        }
        return;
    };
    if over_page
        .get("background")
        .and_then(Value::as_object)
        .is_some_and(Map::is_empty)
    {
        base_page.remove("background");
    }
    for slot in ["header", "footer"] {
        let Some(over_slot) = over_page.get(slot).and_then(Value::as_object)
        else {
            continue;
        };
        // Whether the slot below is still layer 0's, apart from variants an
        // earlier user layer emptied.
        let builtin = user && !user_slots.contains(slot);
        if user && owns(slot) {
            user_slots.insert(slot);
        }
        if over_slot.is_empty() {
            base_page.remove(slot);
        } else if let Some(base_slot) =
            base_page.get_mut(slot).and_then(Value::as_object_mut)
        {
            if builtin && has_content(over_slot) {
                // Layer 0's slot sets no variant, so an empty one left here
                // is an earlier user layer's: it stays, the rest goes.
                base_slot.retain(|key, value| {
                    matches!(key.as_str(), "first" | "rest")
                        && value.as_object().is_some_and(Map::is_empty)
                });
                continue;
            }
            for variant in ["first", "rest"] {
                if over_slot
                    .get(variant)
                    .and_then(Value::as_object)
                    .is_some_and(Map::is_empty)
                {
                    base_slot.remove(variant);
                }
            }
        }
    }
}

/// Whether a furniture slot's table holds more than empty variants: an
/// empty `first` or `rest` only clears that variant of the slot below.
fn has_content(slot: &Map<String, Value>) -> bool {
    slot.iter().any(|(key, value)| {
        let variant = matches!(key.as_str(), "first" | "rest");
        !(variant && value.as_object().is_some_and(Map::is_empty))
    })
}

fn remember(value: &Value, path: &str, origin: &Origin, origins: &mut Origins) {
    origins.insert(path.into(), origin.clone());
    if let Some(map) = value.as_object() {
        for (key, value) in map {
            remember(value, &format!("{path}.{key}"), origin, origins);
        }
    } else {
        let prefix = format!("{path}.");
        origins.retain(|key, _| !key.starts_with(&prefix));
    }
}

fn contextualize(error: Error, origins: &Origins) -> Error {
    let Error::Config(message) = error else {
        return error;
    };
    let path = message.split_once(": ").map_or("design", |(path, _)| path);
    let mut candidate = path.split('[').next().unwrap_or(path);
    let origin = loop {
        if let Some(origin) = origins.get(candidate) {
            break Some(origin);
        }
        let Some((parent, _)) = candidate.rsplit_once('.') else {
            break None;
        };
        candidate = parent;
    };
    if let Some(Origin::Theme { file }) = origin {
        let line = std::fs::read_to_string(file).ok().and_then(|text| {
            let (table, key) = path.rsplit_once('.')?;
            crate::theme::manifest::line_of_key(&text, table, key)
        });
        let location = line.map_or_else(
            || file.display().to_string(),
            |line| format!("{}:{line}", file.display()),
        );
        Error::Theme {
            name: file.display().to_string(),
            message: format!("{location}: {message}"),
        }
    } else {
        Error::Config(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{Color, LineHeight, PathMode, Pt};
    use serde_json::json;

    fn layer(value: Value) -> Layer<'static> {
        Layer {
            table: value.as_object().unwrap().clone(),
            base_dir: Path::new(env!("CARGO_MANIFEST_DIR")),
            origin: Origin::FrontMatter,
        }
    }

    #[test]
    fn merge_lists_defaults_tokens_and_explicit_empty_slots() {
        let parent = layer(json!({
            "fonts": {"body": {"family": "Example", "files": ["a.ttf", "b.ttf"]}},
            "text": {"size": "12pt"}, "colors": {"link": "accent", "accent": "#AbC"},
            "page": {"footer": {"lines": ["parent"], "rule": true}},
            "styles": {
                "Recipient": {"line_height": "12.1pt"},
                "Footer": {"size": "0.75em"}
            }
        }));
        let child = layer(json!({"fonts": {"body": {"files": ["c.ttf"]}}}));
        let design = merge(&[parent.clone(), child]).unwrap();
        assert_eq!(
            design.fonts.body.as_ref().unwrap().files,
            vec![
                std::fs::canonicalize(env!("CARGO_MANIFEST_DIR"))
                    .unwrap()
                    .join("c.ttf")
            ]
        );
        assert_eq!(design.colors.link, Some(Color([170, 187, 204])));
        assert_eq!(
            design.page.footer.as_ref().unwrap().first.as_ref().unwrap().size,
            Some(Pt(9.0))
        );
        assert_eq!(
            design.styles["Recipient"].line_height,
            Some(LineHeight::Exact(Pt(12.1)))
        );
        let empty =
            merge(&[parent, layer(json!({"page": {"footer": {}}}))]).unwrap();
        assert_eq!(empty.page.footer, Some(Default::default()));
        assert!(
            empty.to_json(PathMode::Real)["page"]["footer"]["first"].is_null()
        );
    }

    #[test]
    fn contextual_errors_preserve_keys_and_theme_origins() {
        for (value, expected) in [
            (
                json!({"text":{"sise":"12pt"}}),
                "design.text.sise: unknown key (did you mean size?)",
            ),
            (
                json!({"styles":{"Recipient":{"space_after":6}}}),
                "design.styles.Recipient.space_after: expected a length with a unit such as \"11pt\" or \"22mm\", got 6",
            ),
            (
                json!({"page":{"header":{"first":{"rest":{}}}}}),
                "design.page.header.first.rest: unknown key",
            ),
            (
                json!({"styles":{"Inside Address":{},"inside-address":{}}}),
                "design.styles: \"Inside Address\" and \"inside-address\" are the same style name",
            ),
        ] {
            let error = merge(&[layer(value)]).unwrap_err();
            assert_eq!(error.to_string(), format!("config: {expected}"));
        }
        let layer = Layer {
            origin: Origin::Theme { file: "/tmp/theme.toml".into() },
            ..layer(json!({"text":{"size":"bad"}}))
        };
        assert!(matches!(merge(&[layer]), Err(Error::Theme { .. })));
    }

    #[test]
    fn theme_paths_cannot_escape_lexically_or_through_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let mut table = json!({"page":{"header":{"image":"../outside.png"}}})
            .as_object()
            .unwrap()
            .clone();
        let origin = Origin::Theme { file: dir.path().join("theme.toml") };
        assert!(
            absolutise_paths(&mut table, dir.path(), &origin)
                .unwrap_err()
                .to_string()
                .contains("theme-link-outside")
        );
        let mut table = serde_json::json!({"page":{"header":{
            "image":"missing/../../outside.png"
        }}})
        .as_object()
        .unwrap()
        .clone();
        assert!(absolutise_paths(&mut table, dir.path(), &origin).is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/", dir.path().join("escape")).unwrap();
            let mut table = json!({"fonts":{"body":{"family":"X","files":["escape/missing.ttf"]}}})
                .as_object().unwrap().clone();
            assert!(absolutise_paths(&mut table, dir.path(), &origin).is_err());
        }
    }
}
