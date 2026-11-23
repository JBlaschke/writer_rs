//! The package's `writer-defaults.json` is the design writer passes for a
//! document without `[design]` (R13 §4.1, T108): a template that calls
//! `writer-doc` without writer's input gets the same layout as writer's own
//! build.
//!
//! `WRITER_UPDATE_DEFAULTS=1 cargo test --test design_defaults_json` writes
//! the file from the built-in design.

use std::path::Path;

use serde_json::Value;
use writer::assets::registry::AssetRegistry;
use writer::config::Config;
use writer::design::{APPLIED, Design, PathMode};
use writer::typst::world::design_input;

#[test]
fn writer_defaults_json_is_the_built_in_design() {
    let design = Design::default().view(APPLIED).unwrap();
    assert!(design.declared && !design.user_declared);
    let registry = AssetRegistry::new();
    let expected =
        design_input(&Config::default(), &design, PathMode::Virtual(&registry));
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/typst/writer-doc/writer-defaults.json");
    if std::env::var_os("WRITER_UPDATE_DEFAULTS").is_some() {
        let text = serde_json::to_string_pretty(&expected).unwrap() + "\n";
        std::fs::write(&path, text).unwrap();
    }
    let actual: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        actual, expected,
        "writer-defaults.json is stale: rerun with WRITER_UPDATE_DEFAULTS=1"
    );
}
