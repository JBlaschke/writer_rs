//! Keep the user guide aligned with the installed writer command tree.
//!
//! Normal tests are read-only. WRITER_UPDATE_GUIDE=1 updates generated help
//! and default-config fences; rerun without it to validate the whole guide.
//! Notebook execution, package installation, TeX and walkthrough commands are
//! separate explicit checks, never inferred by executing every shell fence.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use clap::CommandFactory;
use comrak::nodes::NodeValue;
use comrak::{Anchorizer, Arena, Options, parse_document};
use regex::Regex;
use serde_json::Value;
use writer::cli::Cli;
use writer::config::Config;
use writer::design::{COLUMN_GAP, PathMode, defaults};

const CONFIG_MARKER: &str = "<!-- generated: writer dump --default-config -->";
const GUIDE_PAGES: &[&str] = &[
    "README.md", "getting-started.md", "authoring.md", "notebooks.md",
    "typst.md", "outputs.md", "customization.md", "configuration.md",
    "built-in-design.md", "cli.md", "troubleshooting.md",
];
const EXAMPLES: &[&str] =
    &["basic", "notebook", "mixed", "typst", "latex-template", "letter"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn guide(name: &str) -> PathBuf {
    root().join("docs/guide").join(name)
}

fn read(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn updating() -> bool {
    std::env::var_os("WRITER_UPDATE_GUIDE").is_some_and(|v| v == "1")
}

fn writer_stdout(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_writer"))
        .args(args)
        .current_dir(root())
        .env("COLUMNS", "100")
        .env("NO_COLOR", "1")
        .env_remove("CLICOLOR_FORCE")
        .env_remove("RUST_LOG")
        .stdin(Stdio::null())
        .output()
        .expect("run writer");
    assert!(
        output.status.success(),
        "writer {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8 command output")
}

// Editors can strip trailing spaces and blank lines from help fences.
fn normalize(text: &str) -> String {
    let mut lines: Vec<_> = text.lines().map(str::trim_end).collect();
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

struct Fence {
    info: String,
    start: usize,
    end: usize,
    content: String,
}

fn fence_open(line: &str) -> Option<(char, usize, &str)> {
    let c = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let len = line.chars().take_while(|&x| x == c).count();
    (len >= 3).then(|| (c, len, &line[len..]))
}

fn fences(text: &str) -> Vec<Fence> {
    let lines: Vec<_> = text.lines().collect();
    let mut found = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if let Some((c, len, info)) = fence_open(lines[index]) {
            let start = index + 1;
            let end = (start..lines.len())
                .find(|&next| {
                    let line = lines[next].trim_end();
                    line.chars().count() >= len
                        && line.chars().all(|next| next == c)
                })
                .unwrap_or_else(|| {
                    panic!("unclosed guide fence at line {}", index + 1)
                });
            found.push(Fence {
                info: info.trim().to_string(),
                start,
                end,
                content: lines[start..end].join("\n"),
            });
            index = end + 1;
        } else {
            index += 1;
        }
    }
    found
}

fn replace_lines(
    text: &str, start: usize, end: usize, content: &str,
) -> String {
    let lines: Vec<_> = text.lines().collect();
    let mut output = lines[..start].to_vec();
    output.extend(content.lines());
    output.extend(&lines[end..]);
    output.join("\n") + "\n"
}

fn command_paths(
    command: &clap::Command, prefix: Vec<String>, out: &mut Vec<Vec<String>>,
) {
    out.push(prefix.clone());
    for child in command.get_subcommands() {
        if child.get_name() == "help" {
            continue;
        }
        let mut next = prefix.clone();
        next.push(child.get_name().to_string());
        command_paths(child, next, out);
    }
}

fn help_words(fence: &Fence) -> Option<Vec<String>> {
    if fence.info != "text" {
        return None;
    }
    let first = fence.content.lines().next()?;
    let words = first.strip_prefix("$ writer")?.strip_suffix("--help")?;
    Some(words.split_whitespace().map(str::to_string).collect())
}

fn help_command(words: &[String]) -> String {
    let mut parts = vec!["writer".to_string()];
    parts.extend_from_slice(words);
    parts.push("--help".into());
    parts.join(" ")
}

fn config_fence(text: &str) -> Fence {
    let marker = text
        .lines()
        .position(|line| line.trim() == CONFIG_MARKER)
        .expect("configuration guide has its generated marker");
    fences(text)
        .into_iter()
        .find(|fence| fence.start == marker + 2 && fence.info == "toml")
        .expect("TOML fence directly follows the generated marker")
}

#[test]
fn generated_reference_blocks_match_the_binary() {
    let path = guide("cli.md");
    let text = read(&path);
    let blocks: Vec<_> = fences(&text)
        .into_iter()
        .filter_map(|fence| help_words(&fence).map(|words| (words, fence)))
        .collect();
    let mut expected = Vec::new();
    command_paths(&Cli::command(), Vec::new(), &mut expected);
    let expected: BTreeSet<_> = expected.into_iter().collect();
    let actual: BTreeSet<_> =
        blocks.iter().map(|(words, _)| words.clone()).collect();
    assert_eq!(actual, expected, "every command needs exactly one help fence");
    assert_eq!(blocks.len(), actual.len(), "duplicate help fence");

    let mut updated = text.clone();
    for (words, fence) in blocks.iter().rev() {
        let mut args: Vec<_> = words.iter().map(String::as_str).collect();
        args.push("--help");
        let help = normalize(&writer_stdout(&args));
        if updating() {
            let content = format!("$ {}\n{help}", help_command(words));
            updated = replace_lines(&updated, fence.start, fence.end, &content);
        } else {
            let shown =
                fence.content.lines().skip(1).collect::<Vec<_>>().join("\n");
            assert_eq!(
                normalize(&shown),
                help,
                "stale `{}` fence; regenerate with WRITER_UPDATE_GUIDE=1",
                help_command(words)
            );
        }
    }
    if updating() {
        fs::write(path, updated).expect("update generated CLI help");
    }

    let path = guide("configuration.md");
    let text = read(&path);
    let fence = config_fence(&text);
    let printed = writer_stdout(&["dump", "--default-config"]);
    if updating() {
        fs::write(
            path,
            replace_lines(&text, fence.start, fence.end, &normalize(&printed)),
        )
        .expect("update generated default config");
    } else {
        assert_eq!(normalize(&fence.content), normalize(&printed));
    }
}

type Key = (String, String);

fn config_keys() -> BTreeMap<Key, Option<toml::Value>> {
    let json = serde_json::to_value(Config::default()).expect("config JSON");
    let mut keys = BTreeMap::new();
    for (table, values) in json.as_object().expect("config object") {
        for (key, value) in values.as_object().expect("config table") {
            let value = if value.is_null() {
                None
            } else {
                Some(toml::Value::try_from(value).expect("config TOML value"))
            };
            keys.insert((table.clone(), key.clone()), value);
        }
    }
    keys
}

fn documented_defaults(text: &str) -> BTreeMap<Key, String> {
    let heading = Regex::new(r"^#+ .*`\[([a-z]+)\]`").unwrap();
    let row = Regex::new(r"^\| `([A-Za-z_]+)` \| (.+?) \|").unwrap();
    let mut table = None;
    let mut rows = BTreeMap::new();
    let mut fence = None;
    for line in text.lines() {
        if let Some((c, len)) = fence {
            let line = line.trim_end();
            if line.chars().count() >= len && line.chars().all(|x| x == c) {
                fence = None;
            }
            continue;
        }
        if let Some((c, len, _)) = fence_open(line) {
            fence = Some((c, len));
            continue;
        }
        if let Some(captures) = heading.captures(line) {
            table = Some(captures[1].to_string());
        } else if line.starts_with('#') {
            table = None;
        } else if let (Some(table), Some(captures)) =
            (&table, row.captures(line))
        {
            let key = (table.clone(), captures[1].to_string());
            assert!(
                rows.insert(key.clone(), captures[2].trim().to_string())
                    .is_none(),
                "configuration key {key:?} is documented twice"
            );
        }
    }
    rows
}

fn default_cell(cell: &str) -> Option<toml::Value> {
    if cell == "unset" {
        return None;
    }
    let literal = cell
        .strip_prefix('`')
        .and_then(|cell| cell.strip_suffix('`'))
        .expect("default cell is a backtick-delimited TOML value");
    let mut table: toml::Table = format!("value = {literal}")
        .parse()
        .expect("default cell is valid TOML");
    table.remove("value")
}

#[test]
fn configuration_tables_cover_every_key_and_actual_default() {
    if updating() {
        return;
    }
    let documented = documented_defaults(&read(&guide("configuration.md")));
    let expected = config_keys();
    assert_eq!(
        documented.keys().collect::<BTreeSet<_>>(),
        expected.keys().collect::<BTreeSet<_>>()
    );
    for (key, value) in expected {
        assert_eq!(default_cell(&documented[&key]), value, "{key:?}");
    }
}

#[test]
fn printed_default_config_is_complete_and_changes_no_defaults() {
    if updating() {
        return;
    }
    let printed = writer_stdout(&["dump", "--default-config"]);
    assert_eq!(Config::from_toml_str(&printed).unwrap(), Config::default());
    let parsed: toml::Table = printed.parse().expect("default output is TOML");
    let mut actual = BTreeMap::new();
    for (table, values) in parsed {
        for (key, value) in values.as_table().expect("top-level config table") {
            actual.insert((table.clone(), key.clone()), Some(value.clone()));
        }
    }
    // Writer prints active defaults, unlike the donor's commented settings.
    assert_eq!(actual, config_keys());
}

fn documents() -> Vec<PathBuf> {
    let mut documents = vec![root().join("README.md")];
    for name in GUIDE_PAGES {
        assert!(guide(name).is_file(), "required guide page {name}");
    }
    for name in EXAMPLES {
        assert!(
            root().join("examples").join(name).join("README.md").is_file(),
            "required example README {name}"
        );
    }
    let mut pages: Vec<_> = fs::read_dir(guide(""))
        .expect("guide directory")
        .map(|entry| entry.expect("guide entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    pages.sort();
    documents.extend(pages);
    let mut examples: Vec<_> = fs::read_dir(root().join("examples"))
        .expect("example directory")
        .map(|entry| entry.expect("example entry").path().join("README.md"))
        .filter(|path| path.is_file())
        .collect();
    examples.sort();
    documents.extend(examples);
    documents
}

fn link_targets(text: &str) -> Vec<String> {
    let arena = Arena::new();
    let node = parse_document(&arena, text, &Options::default());
    node.descendants()
        .filter_map(|node| match &node.data.borrow().value {
            NodeValue::Link(link) | NodeValue::Image(link) => {
                Some(link.url.clone())
            }
            _ => None,
        })
        .collect()
}

fn anchors(text: &str) -> BTreeSet<String> {
    let arena = Arena::new();
    let node = parse_document(&arena, text, &Options::default());
    let mut anchorizer = Anchorizer::new();
    let mut anchors = BTreeSet::new();
    for heading in node.descendants() {
        if !matches!(&heading.data.borrow().value, NodeValue::Heading(_)) {
            continue;
        }
        let mut title = String::new();
        for child in heading.descendants() {
            match &child.data.borrow().value {
                NodeValue::Text(text) => title.push_str(text),
                NodeValue::Code(code) => title.push_str(&code.literal),
                NodeValue::SoftBreak | NodeValue::LineBreak => title.push(' '),
                _ => {}
            }
        }
        anchors.insert(anchorizer.anchorize(&title));
    }
    anchors
}

fn external(target: &str) -> bool {
    if target.starts_with("//") {
        return true;
    }
    target.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    })
}

fn percent_decode(text: &str) -> Result<String, String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let digits = bytes
                .get(index + 1..index + 3)
                .and_then(|digits| std::str::from_utf8(digits).ok())
                .and_then(|digits| u8::from_str_radix(digits, 16).ok())
                .ok_or_else(|| format!("invalid percent escape: {text}"))?;
            decoded.push(digits);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).map_err(|error| error.to_string())
}

fn link_problem(document: &Path, target: &str) -> Option<String> {
    if external(target) {
        return None;
    }
    let (path, fragment) = target
        .split_once('#')
        .map_or((target, None), |(path, fragment)| (path, Some(fragment)));
    let path = path.split_once('?').map_or(path, |(path, _)| path);
    let path = match percent_decode(path) {
        Ok(path) => path,
        Err(error) => return Some(error),
    };
    if Path::new(&path).is_absolute() {
        return Some("local documentation link must be relative".into());
    }
    let file = if path.is_empty() {
        document.to_path_buf()
    } else {
        document.parent().expect("document parent").join(path)
    };
    if !file.exists() {
        return Some("no such local file".into());
    }
    if file.extension().is_some_and(|ext| ext == "md")
        && let Some(fragment) = fragment.filter(|fragment| !fragment.is_empty())
    {
        match percent_decode(fragment) {
            Ok(fragment) if anchors(&read(&file)).contains(&fragment) => {}
            Ok(_) => return Some("no heading with this anchor".into()),
            Err(error) => return Some(error),
        }
    }
    None
}

#[test]
fn user_document_links_images_and_anchors_resolve() {
    if updating() {
        return;
    }
    let mut broken = Vec::new();
    let mut local = 0;
    for document in documents() {
        for target in link_targets(&read(&document)) {
            if !external(&target) {
                local += 1;
            }
            if let Some(problem) = link_problem(&document, &target) {
                broken.push(format!(
                    "{}: {target}: {problem}",
                    document.display()
                ));
            }
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
    assert!(local > 0, "guide must link to local documentation and examples");
}

#[test]
fn user_documents_have_no_internal_milestone_identifiers() {
    if updating() {
        return;
    }
    // Task, decision and finding ids and the spec's exception numbers; an
    // HTML comment does not render, so it may name what a passage covers.
    let comment = Regex::new(r"(?s)<!--.*?-->").unwrap();
    let identifiers = [
        r"\bT(?:[0-9]{2}|[0-9][A-Z])\b", r"\bT[0-9]{3}\b",
        r"\b[CD][0-9]{1,3}\b", r"(?i)\bexception [0-9]",
    ]
    .map(|pattern| Regex::new(pattern).unwrap());
    let mut found = Vec::new();
    for document in documents() {
        let text = read(&document);
        let text = comment.replace_all(&text, "");
        for identifier in &identifiers {
            if let Some(id) = identifier.find(&text) {
                found.push(format!(
                    "{}: {:?} matches {}",
                    document.display(),
                    id.as_str(),
                    identifier.as_str()
                ));
            }
        }
    }
    assert!(found.is_empty(), "internal identifiers:\n{}", found.join("\n"));
}

#[test]
fn markdown_scan_handles_code_reference_images_and_duplicate_anchors() {
    let text = "# A & *B*\n\n# A & B\n\n\
        [go][ref] ![image](picture%20one.png) `<x>[fake](missing)`\n\n\
        [ref]: page.md#one\n\n```text\n[ignored](also-missing)\n```\n";
    assert_eq!(link_targets(text), ["page.md#one", "picture%20one.png"]);
    assert_eq!(anchors(text), BTreeSet::from(["a--b".into(), "a--b-1".into()]));
    assert_eq!(percent_decode("picture%20one.png").unwrap(), "picture one.png");
    assert!(percent_decode("bad%xx").is_err());
}

#[test]
fn anchors_preserve_combining_marks_and_avoid_literal_suffix_collisions() {
    let text = "# a\n\n# a\n\n# a-1\n\n# a\n\n# Cafe\u{301}\n";
    assert_eq!(
        anchors(text),
        BTreeSet::from([
            "a".into(),
            "a-1".into(),
            "a-1-1".into(),
            "a-2".into(),
            "cafe\u{301}".into(),
        ])
    );
}

#[test]
fn link_validation_rejects_missing_file_and_fragment() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("page.md");
    fs::write(&path, "# First\n\n# First\n").unwrap();
    assert!(link_problem(&path, "#first-1").is_none());
    assert!(link_problem(&path, "missing.md").is_some());
    assert!(link_problem(&path, "page.md#absent").is_some());
    assert!(link_problem(&path, "https://example.com/not-fetched").is_none());
    assert!(link_problem(&path, "mailto:author@example.com").is_none());
}

#[test]
fn config_default_cells_compare_values_without_layout_assumptions() {
    let text = "## `[build]`\n\n\
        | Key | Default | Purpose |\n|---|---|---|\n\
        | `targets` | `[ \"html\", \"pdf\" ]` | Output choices |\n";
    let rows = documented_defaults(text);
    let key = ("build".to_string(), "targets".to_string());
    assert_eq!(
        default_cell(&rows[&key]),
        Some(toml::Value::Array(vec!["html".into(), "pdf".into()]))
    );
    assert_eq!(default_cell("unset"), None);
}

/// configuration.md's `[design]` reference, up to the next section.
fn design_section(text: &str) -> &str {
    let heading = text.split_once("## `[design]`").unwrap().1;
    heading.split_once("## Strictness").unwrap().0
}

/// The key of each row of the `[design]` reference.
fn design_keys(section: &str) -> BTreeSet<String> {
    let key_row = Regex::new(r"(?m)^\| `([^`]+)` \|").unwrap();
    key_row.captures_iter(section).map(|row| row[1].to_owned()).collect()
}

/// A table row's cells, trimmed, without the outer pipes.
fn cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = line.strip_suffix('|').unwrap_or(line);
    line.split('|').map(str::trim).collect()
}

/// A pipe table outside fences: its header and each row with its line
/// number.
struct PipeTable<'t> {
    header: Vec<&'t str>,
    rows: Vec<(usize, Vec<&'t str>)>,
}

fn pipe_tables(text: &str) -> Vec<PipeTable<'_>> {
    let lines: Vec<_> = text.lines().collect();
    let mut tables = Vec::new();
    let mut fence = None;
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        index += 1;
        if let Some((c, len)) = fence {
            let line = line.trim_end();
            if line.chars().count() >= len && line.chars().all(|x| x == c) {
                fence = None;
            }
            continue;
        }
        if let Some((c, len, _)) = fence_open(line) {
            fence = Some((c, len));
            continue;
        }
        let delimiter = lines.get(index).is_some_and(|l| l.starts_with("|---"));
        if !line.starts_with('|') || !delimiter {
            continue;
        }
        let mut table = PipeTable { header: cells(line), rows: Vec::new() };
        index += 1;
        while index < lines.len() && lines[index].starts_with('|') {
            table.rows.push((index + 1, cells(lines[index])));
            index += 1;
        }
        tables.push(table);
    }
    tables
}

/// The value at a key path, if there is one.
fn node<'v>(value: &'v Value, path: &[&str]) -> Option<&'v Value> {
    path.iter().try_fold(value, |value, key| value.get(*key))
}

/// Whether a value in the guide says what layer 0 holds: numbers by value,
/// and one value for a table whose values all equal it, such as a margin.
fn same(guide: &Value, layer: &Value) -> bool {
    match (guide, layer) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::String(_), Value::Object(sides)) => {
            !sides.is_empty() && sides.values().all(|side| same(guide, side))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w)))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(v, w)| same(v, w))
        }
        _ => guide == layer,
    }
}

/// The TOML value a cell starts with, in backticks, and the rest of the
/// cell. A lenient cell may hold a bare word, such as `bold`.
fn cell_literal(cell: &str, lenient: bool) -> Result<(Value, &str), String> {
    let (literal, rest) = cell
        .strip_prefix('`')
        .and_then(|cell| cell.split_once('`'))
        .ok_or_else(|| format!("{cell:?} does not start with a value"))?;
    match format!("value = {literal}").parse::<toml::Table>() {
        Ok(mut table) => {
            let value = table.remove("value").unwrap();
            Ok((serde_json::to_value(value).unwrap(), rest))
        }
        Err(_) if lenient => Ok((Value::String(literal.to_owned()), rest)),
        Err(error) => Err(format!("{literal:?} is not a TOML value: {error}")),
    }
}

/// What is wrong with the text after a value: nothing, or a size such as
/// " (12.65 pt)" that rounds the resolved value, or each of its sides.
fn points_problem(resolved: Option<&Value>, rest: &str) -> Option<String> {
    if rest.is_empty() {
        return None;
    }
    let points = Regex::new(r"^ \((\d+(?:\.(\d+))?) pt\)$").unwrap();
    let Some(captures) = points.captures(rest) else {
        return Some(format!("unexpected {rest:?} after the value"));
    };
    let shown: f64 = captures[1].parse().unwrap();
    let decimals = captures.get(2).map_or(0, |digits| digits.len());
    let tolerance = 0.5 * 10f64.powi(-(decimals as i32)) + 1e-9;
    let numbers: Vec<_> = match resolved {
        Some(Value::Number(number)) => vec![number.as_f64()],
        Some(Value::Object(sides)) if !sides.is_empty() => {
            sides.values().map(Value::as_f64).collect()
        }
        _ => vec![None],
    };
    let off = |number: &Option<f64>| {
        number.is_none_or(|number| (number - shown).abs() > tolerance)
    };
    numbers.iter().any(off).then(|| {
        let resolved = resolved.map_or("nothing".into(), Value::to_string);
        format!("({shown} pt) does not round the resolved {resolved}")
    })
}

#[test]
fn design_reference_covers_the_serialized_schema_shapes() {
    use writer::design::{
        BackgroundImageDetailsSpec, BackgroundSpec, BorderSpec, CalloutsSpec,
        CaptionsSpec, CodeSpec, ColorsSpec, ColumnsDetailsSpec, DesignSpec,
        FontDetailsSpec, FontSpec, FontsSpec, FootnotesSpec, FrameSpec,
        FurnitureSpec, ImageDetailsSpec, ImagesSpec, IndentSpec,
        LineDetailsSpec, LinksSpec, ListsSpec, MarginSidesSpec, MarginSpec,
        RuleDetailsSpec, SeparatorSpec, StyleSpec, TableRulesSpec, TablesSpec,
        TextSpec, TitleBlockSpec,
    };
    fn keys(
        value: &serde_json::Value, prefix: &str, into: &mut BTreeSet<String>,
    ) {
        if let Some(map) = value.as_object() {
            for (name, child) in map {
                let key = if prefix.is_empty() {
                    name.clone()
                } else {
                    format!("{prefix}.{name}")
                };
                if child.is_object() {
                    keys(child, &key, into);
                } else {
                    into.insert(key);
                }
            }
        }
    }
    let mut expected = BTreeSet::new();
    let shapes = [
        ("", serde_json::to_value(DesignSpec::default()).unwrap()),
        (
            "fonts.<role>",
            serde_json::to_value(FontDetailsSpec::default()).unwrap(),
        ),
        (
            "page.margin",
            serde_json::to_value(MarginSidesSpec::default()).unwrap(),
        ),
        (
            "page.background",
            serde_json::to_value(BackgroundSpec::default()).unwrap(),
        ),
        (
            "page.background.image",
            serde_json::to_value(BackgroundImageDetailsSpec::default())
                .unwrap(),
        ),
        (
            "page.columns",
            serde_json::to_value(ColumnsDetailsSpec::default()).unwrap(),
        ),
        (
            "page.<slot>",
            serde_json::to_value(FurnitureSpec::default()).unwrap(),
        ),
        (
            "page.<slot>.image",
            serde_json::to_value(ImageDetailsSpec::default()).unwrap(),
        ),
        (
            "page.<slot>.lines[]",
            serde_json::to_value(LineDetailsSpec::default()).unwrap(),
        ),
        (
            "page.<slot>.rule",
            serde_json::to_value(RuleDetailsSpec::default()).unwrap(),
        ),
        (
            "styles.<Name>.frame",
            serde_json::to_value(FrameSpec::default()).unwrap(),
        ),
    ];
    for (prefix, shape) in shapes {
        keys(&shape, prefix, &mut expected);
    }
    // Keys added for the built-in design serialize only when set
    // (src/design/mod.rs, `spec!`), so each is set here. The guide documents
    // all of them: the style keys, `[design.title_block]`, `[design.caption]`,
    // `[design.image]`, the palette's colours, `[design.links]`,
    // `[design.lists]`, `fonts.math`, `[design.code]`, `[design.callout]`,
    // `[design.table]`, `[design.footnotes]` and the added keys of
    // `[design.text]`. A style key is one row whatever its value's shape, and
    // so are a padding and the six callout colours; a table's two rule widths
    // are a row each, and so are the footnote separator's three keys.
    let style = StyleSpec {
        case: Some(String::new()),
        letter_spacing: Some(String::new()),
        indent: Some(IndentSpec::Both(String::new())),
        border: Some(BorderSpec::default()),
        fill: Some(String::new()),
        padding: Some(MarginSpec::All(String::new())),
        ..StyleSpec::default()
    };
    let style = serde_json::to_value(style).unwrap();
    for name in style.as_object().unwrap().keys() {
        expected.insert(format!("styles.<Name>.{name}"));
    }
    let title_block = serde_json::to_value(TitleBlockSpec::default()).unwrap();
    keys(&title_block, "title_block", &mut expected);
    let caption = serde_json::to_value(CaptionsSpec::default()).unwrap();
    keys(&caption, "caption", &mut expected);
    let image = serde_json::to_value(ImagesSpec::default()).unwrap();
    keys(&image, "image", &mut expected);
    let colors = ColorsSpec {
        border: Some(String::new()),
        code_bg: Some(String::new()),
        highlight: Some(String::new()),
        error: Some(String::new()),
        ..ColorsSpec::default()
    };
    keys(&serde_json::to_value(colors).unwrap(), "colors", &mut expected);
    expected.insert("colors.callout.<kind>".to_owned());
    let links = serde_json::to_value(LinksSpec::default()).unwrap();
    keys(&links, "links", &mut expected);
    let lists = serde_json::to_value(ListsSpec::default()).unwrap();
    keys(&lists, "lists", &mut expected);
    let fonts = FontsSpec {
        math: Some(FontSpec::Family(String::new())),
        ..FontsSpec::default()
    };
    keys(&serde_json::to_value(fonts).unwrap(), "fonts", &mut expected);
    let code = serde_json::to_value(CodeSpec::default()).unwrap();
    keys(&code, "code", &mut expected);
    let callout = serde_json::to_value(CalloutsSpec::default()).unwrap();
    keys(&callout, "callout", &mut expected);
    let table = TablesSpec {
        rules: Some(TableRulesSpec::default()),
        ..TablesSpec::default()
    };
    keys(&serde_json::to_value(table).unwrap(), "table", &mut expected);
    let footnotes = FootnotesSpec {
        separator: Some(SeparatorSpec::default()),
        ..FootnotesSpec::default()
    };
    let footnotes = serde_json::to_value(footnotes).unwrap();
    keys(&footnotes, "footnotes", &mut expected);
    let added_text = TextSpec {
        measure: Some(String::new()),
        screen_scale: Some(1.0),
        hyphenate: Some(false),
        widows: Some(2),
        orphans: Some(2),
        kerning: Some(true),
        ligatures: Some(true),
        script_size: Some(String::new()),
        superscript_raise: Some(String::new()),
        subscript_lower: Some(String::new()),
        ..TextSpec::default()
    };
    let added_text = serde_json::to_value(added_text).unwrap();
    keys(&added_text, "text", &mut expected);
    let text = read(&guide("configuration.md"));
    assert_eq!(design_keys(design_section(&text)), expected);
}

#[test]
fn built_in_design_page_matches_layer_zero() {
    if updating() {
        return;
    }
    let layer = Value::Object(defaults::table().clone());
    let resolved = defaults::builtin().to_json(PathMode::Real);
    let documented =
        design_keys(design_section(&read(&guide("configuration.md"))));
    let key_cell = Regex::new(r"^`([a-z_.]+)`$").unwrap();
    let name_cell = Regex::new(r"^`([A-Za-z0-9 ]+)`$").unwrap();
    // A note says what a value does; the value itself is in its own cell.
    let value_in_note =
        Regex::new(r"\d(?:\.\d+)? ?(?:pt|em|mm|cm|in)\b|#[0-9a-fA-F]{3,6}\b")
            .unwrap();
    let mut problems = Vec::new();
    // Each value cell: its line, its key path and the cell.
    let mut shown = Vec::new();
    let text = read(&guide("built-in-design.md"));
    for table in pipe_tables(&text) {
        if table.header == ["Key", "Built-in value", "Notes"] {
            for (line, row) in table.rows {
                let Some(key) = key_cell.captures(row[0]) else {
                    problems.push(format!("line {line}: key {:?}", row[0]));
                    continue;
                };
                let key = key.get(1).unwrap().as_str();
                let path: Vec<_> = key.split('.').collect();
                if node(&layer, &path).is_none() && !documented.contains(key) {
                    problems.push(format!("line {line}: no key `{key}`"));
                }
                if value_in_note.is_match(row[2]) {
                    problems
                        .push(format!("line {line}: a value in {:?}", row[2]));
                }
                shown.push((line, path, row[1]));
            }
        } else if table.header[0] == "Style" {
            let columns: Vec<_> = table.header[1..]
                .iter()
                .map(|key| key.trim_matches('`'))
                .collect();
            for (line, row) in table.rows {
                let Some(name) = name_cell.captures(row[0]) else {
                    problems.push(format!("line {line}: style {:?}", row[0]));
                    continue;
                };
                let name = name.get(1).unwrap().as_str();
                if node(&layer, &["styles", name]).is_none() {
                    problems.push(format!("line {line}: no style `{name}`"));
                    continue;
                }
                if row.len() != table.header.len() {
                    problems.push(format!("line {line}: {} cells", row.len()));
                }
                for (key, cell) in columns.iter().zip(&row[1..]) {
                    let first = key.split('.').next().unwrap();
                    if !documented.contains(&format!("styles.<Name>.{first}")) {
                        problems.push(format!("line {line}: no key `{key}`"));
                    }
                    let mut path = vec!["styles", name];
                    path.extend(key.split('.'));
                    shown.push((line, path, cell));
                }
            }
        } else {
            problems.push(format!("a table headed {:?}", table.header));
        }
    }
    let leaves = defaults::leaves(defaults::table());
    let mut covered = vec![0; leaves.len()];
    for (line, path, cell) in shown {
        let at = format!("line {line}: `{}`", path.join("."));
        let built_in = node(&layer, &path);
        if cell == "unset" || cell == "–" {
            if let Some(value) = built_in {
                problems.push(format!("{at} is {value}, not unset"));
            }
            continue;
        }
        let Some(built_in) = built_in else {
            problems.push(format!("{at} is unset in the built-in design"));
            continue;
        };
        match cell_literal(cell, false) {
            Ok((value, rest)) => {
                if !same(&value, built_in) {
                    problems.push(format!("{at} is {built_in}, not {value}"));
                }
                if let Some(problem) =
                    points_problem(node(&resolved, &path), rest)
                {
                    problems.push(format!("{at}: {problem}"));
                }
            }
            Err(problem) => problems.push(format!("{at}: {problem}")),
        }
        for (leaf, count) in leaves.iter().zip(&mut covered) {
            if leaf.len() >= path.len()
                && leaf.iter().zip(&path).all(|(a, b)| a == b)
            {
                *count += 1;
            }
        }
    }
    for (leaf, count) in leaves.iter().zip(&covered) {
        if *count != 1 {
            let leaf = leaf.join(".");
            problems.push(format!("`{leaf}` is shown {count} times, not once"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn configuration_design_defaults_match_layer_zero() {
    if updating() {
        return;
    }
    let layer = Value::Object(defaults::table().clone());
    let text = read(&guide("configuration.md"));
    let section = design_section(&text);
    let mut problems = Vec::new();
    let mut checked = 0;
    for table in pipe_tables(section) {
        if !table.header.get(2).is_some_and(|h| h.starts_with("Default")) {
            continue;
        }
        for (_, row) in &table.rows {
            let Some(key) = row[0].strip_prefix('`') else {
                continue;
            };
            let key = key.trim_end_matches('`');
            if key == "colors.callout.<kind>" {
                let problem = callout_colours_problem(section, row[2], &layer);
                checked += 1;
                problems.extend(problem);
                continue;
            }
            let path: Vec<_> = key.split('.').collect();
            let Some(built_in) = node(&layer, &path) else {
                continue;
            };
            checked += 1;
            match cell_literal(row[2], true) {
                Ok((value, _)) if same(&value, built_in) => {}
                Ok((value, _)) => problems.push(format!(
                    "`{key}` is {built_in} in the built-in design, not {value}"
                )),
                Err(problem) => problems.push(format!("`{key}`: {problem}")),
            }
        }
    }
    assert!(checked > 50, "only {checked} built-in keys found");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The columns' unset gap the reference gives is writer's one value,
/// `COLUMN_GAP`, a spec constant no layer-0 key holds (D70).
#[test]
fn the_column_gap_in_the_reference_is_writers() {
    let text = read(&guide("configuration.md"));
    let row = text
        .lines()
        .find(|line| line.starts_with("| `page.columns.gap` |"))
        .expect("a page.columns.gap row");
    let gap = COLUMN_GAP.0;
    let expected = format!("{} in ({gap} pt)", gap / 72.0);
    assert!(row.contains(&expected), "{row}: expected {expected}");
}

/// What is wrong with the `colors.callout.<kind>` row's colours: they must
/// be layer 0's, one for each kind, in the order of the section's `<kind>`
/// line.
fn callout_colours_problem(
    section: &str, cell: &str, layer: &Value,
) -> Option<String> {
    let line = section
        .lines()
        .find(|line| line.starts_with("`<kind>` means"))
        .expect("the [design] reference says what `<kind>` means");
    let word = Regex::new(r"`([a-z]+)`").unwrap();
    let kinds: Vec<_> =
        word.captures_iter(line).map(|kind| kind[1].to_owned()).collect();
    let hex = Regex::new(r"`(#[0-9a-fA-F]{6})`").unwrap();
    let shown: Vec<_> =
        hex.captures_iter(cell).map(|hex| hex[1].to_owned()).collect();
    let callout = node(layer, &["colors", "callout"])
        .and_then(Value::as_object)
        .expect("the built-in design sets colors.callout");
    let built_in: Vec<_> = kinds
        .iter()
        .map(|kind| callout.get(kind).and_then(Value::as_str).unwrap_or(""))
        .collect();
    let names: BTreeSet<_> = callout.keys().collect();
    let listed: BTreeSet<_> = kinds.iter().collect();
    (shown != built_in || names != listed).then(|| {
        format!(
            "`colors.callout.<kind>` shows {shown:?} for {kinds:?}; the \
             built-in design has {callout:?}"
        )
    })
}

#[test]
fn built_in_design_page_lists_every_exception() {
    if updating() {
        return;
    }
    let spec = read(&root().join("docs/spec/design.md"));
    let list = spec
        .split_once("**Exceptions to the single source.**")
        .and_then(|(_, rest)| rest.split_once("**Colour literals that stay"))
        .expect("design.md lists the exceptions to the single source")
        .0;
    let item = Regex::new(r"(?m)^(\d+)\. \*\*").unwrap();
    let starts: Vec<(usize, u32)> = item
        .captures_iter(list)
        .map(|item| (item.get(0).unwrap().start(), item[1].parse().unwrap()))
        .collect();
    let numbers: Vec<_> = starts.iter().map(|(_, number)| *number).collect();
    let expected: Vec<_> = (1..=numbers.len() as u32).collect();
    assert_eq!(numbers, expected, "the exceptions are numbered 1 to n");
    let retired_item =
        Regex::new(r"^\d+\. \*\*[^*]+\*\*(?: \([^)]*\))?\.? Retired by")
            .unwrap();
    let mut active = BTreeSet::new();
    let mut retired = BTreeSet::new();
    for (index, (start, number)) in starts.iter().enumerate() {
        let end = starts.get(index + 1).map_or(list.len(), |next| next.0);
        let words = list[*start..end].split_whitespace();
        let item = words.collect::<Vec<_>>().join(" ");
        if retired_item.is_match(&item) {
            retired.insert(*number);
        } else {
            active.insert(*number);
        }
    }
    let page = read(&guide("built-in-design.md"));
    let comment =
        Regex::new(r"<!-- (exceptions|retired): ([0-9 ]+) -->").unwrap();
    let mut listed = BTreeSet::new();
    let mut retired_on_page = BTreeSet::new();
    for found in comment.captures_iter(&page) {
        let into = match &found[1] {
            "exceptions" => &mut listed,
            _ => &mut retired_on_page,
        };
        for number in found[2].split_whitespace() {
            let number: u32 = number.parse().unwrap();
            assert!(into.insert(number), "exception {number} is listed twice");
        }
    }
    let missing: Vec<_> = active.difference(&listed).collect();
    let unknown: Vec<_> = listed.difference(&active).collect();
    assert!(
        missing.is_empty() && unknown.is_empty(),
        "built-in-design.md misses active exceptions {missing:?} and lists \
         {unknown:?}, which design.md does not have as active"
    );
    assert_eq!(retired_on_page, retired, "the page names the retired ones");
}

#[test]
fn letter_example_builds_html_pdf_and_word() {
    let output = tempfile::tempdir().unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_writer"))
        .args([
            "build", "examples/letter/letter.md", "--to", "html,pdf,docx", "-o",
        ])
        .arg(output.path())
        .current_dir(root())
        .env("SOURCE_DATE_EPOCH", "0")
        .env_remove("RUST_LOG")
        .stdin(Stdio::null())
        .output()
        .expect("build the shared-design letter example");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for extension in ["html", "pdf", "docx"] {
        let path = output.path().join(format!("letter.{extension}"));
        assert!(path.metadata().unwrap().len() > 0, "{}", path.display());
    }
}
