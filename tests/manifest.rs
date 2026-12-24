//! What Quire does with an edited copy of this module's manifest.
//!
//! - A copy whose `edge_types` entry loses its `category` is refused naming
//!   the field, so a broken vocabulary entry cannot load partially; the
//!   unedited copy is the control.
//! - A copy without the `semantic` block and the `data_schema` references (the
//!   legacy form) still validates every template: the additions are additive.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use support::{copy_tree, quire, root, scratch};

fn module() -> PathBuf {
    root().join("spec_artifacts_iso")
}

fn manifest() -> String {
    fs::read_to_string(module().join("manifest.yaml")).expect("manifest.yaml")
}

/// A copy of the module payload Quire loads, carrying `manifest`.
fn module_copy(name: &str, manifest: &str) -> PathBuf {
    let dir = scratch(name).join("spec_artifacts_iso");
    for sub in ["schemas", "templates"] {
        copy_tree(&module().join(sub), &dir.join(sub));
    }
    fs::write(dir.join("manifest.yaml"), manifest).expect("write manifest");
    dir
}

fn validate(module: &Path, document: &Path) -> Output {
    Command::new(quire())
        .args(["validate", "--strict", "--module"])
        .arg(module)
        .arg(document)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()))
}

fn templates() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(module().join("templates"))
        .expect("templates/")
        .map(|entry| entry.expect("entry").path())
        .collect();
    paths.sort();
    paths
}

/// Implements: FR-004-AC-5 (TC-021).
#[test]
fn an_edge_type_without_a_category_is_refused() {
    let fr = module().join("templates/fr.md");
    let control = module_copy("control", &manifest());
    assert!(
        validate(&control, &fr).status.success(),
        "the control does not load"
    );

    let entry = manifest()
        .lines()
        .find(|line| line.starts_with("  specifies: {"))
        .expect("the specifies entry")
        .to_string();
    assert!(entry.contains(" category: traceability,"));
    let broken = module_copy(
        "no-category",
        &manifest().replacen(&entry, &entry.replace(" category: traceability,", ""), 1),
    );
    let output = validate(&broken, &fr);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "a broken edge type loaded");
    assert!(
        stderr.contains("edge_types.specifies: missing field `category`"),
        "{stderr}"
    );
}

/// Implements: FR-006-AC-7, FR-006-CON-1 (TC-046).
#[test]
fn the_legacy_manifest_without_semantic_additions_validates_every_template() {
    let current = manifest();
    let start = current.find("\nsemantic:\n").expect("the semantic block") + 1;
    assert!(
        current[start..]
            .lines()
            .skip(1)
            .all(|line| line.is_empty() || line.starts_with(' ')),
        "the semantic block is not the manifest's last key"
    );
    let mut legacy = String::new();
    let mut lines = current[..start].lines().peekable();
    let mut removed = 0;
    while let Some(line) = lines.next() {
        if line == "  data_schema:" {
            let schema = lines.next().expect("schema line");
            assert!(schema.starts_with("    schema: schemas/"), "{schema}");
            removed += 1;
            continue;
        }
        legacy.push_str(line);
        legacy.push('\n');
    }
    assert_eq!(removed, 9, "one data_schema reference per exported type");
    let copy = module_copy("legacy", &legacy);
    for path in templates() {
        let output = validate(&copy, &path);
        assert!(
            output.status.success(),
            "{}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
