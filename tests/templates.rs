//! The shipped templates are valid documents of this module on their own.
//!
//! - Each `templates/<name>.md` passes single-document `quire validate
//!   --strict` against this module and nothing else, and `quire extract`
//!   yields a record from it. The valid corpus holds the same documents under
//!   their ISO paths, less the authoring comment, with the links they need.
//! - The master-requirements template validates for every component type: one
//!   generic shape serves them all.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use support::{quire, root, scratch};

fn module() -> PathBuf {
    root().join("spec_artifacts_iso")
}

fn templates() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(module().join("templates"))
        .expect("templates/")
        .map(|entry| entry.expect("entry").path())
        .collect();
    paths.sort();
    paths
}

fn run(args: &[&str], document: &Path) -> Output {
    Command::new(quire())
        .args(args)
        .arg("--module")
        .arg(module())
        .arg(document)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()))
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// Implements: FR-002-AC-5, FR-003-AC-3, FR-006-AC-3 (TC-012, TC-048).
#[test]
fn every_template_validates_alone_under_strict() {
    let mut failures = Vec::new();
    for path in templates() {
        let output = run(&["validate", "--strict"], &path);
        if !output.status.success() {
            failures.push(format!("{}:\n{}", path.display(), text(&output)));
        }
    }
    assert_eq!(templates().len(), 9, "one template per exported archetype");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements: IT-002-AC-3 (TC-016).
#[test]
fn every_template_extracts_a_record() {
    for path in templates() {
        let output = run(&["extract"], &path);
        assert!(output.status.success(), "{}", text(&output));
        let parsed: serde_json::Value =
            serde_json::from_slice(&output.stdout).expect("quire extract prints JSON");
        let records = parsed["extraction"]["records"]
            .as_array()
            .unwrap_or_else(|| panic!("{}: no records", path.display()));
        assert!(
            records
                .iter()
                .any(|record| record.as_object().is_some_and(|fields| !fields.is_empty())),
            "{}: extract yielded no field",
            path.display()
        );
    }
}

/// Implements: FR-003-CON-1 (TC-085).
#[test]
fn the_master_template_validates_for_each_component_type() {
    let template = fs::read_to_string(module().join("templates/spec.md")).expect("spec.md");
    let dir = scratch("component-types");
    for component in ["library", "service", "react-application"] {
        let line = template
            .lines()
            .find(|line| line.starts_with("component_type:"))
            .expect("component_type line");
        let document = dir.join(format!("{component}.md"));
        fs::write(
            &document,
            template.replacen(line, &format!("component_type: {component}"), 1),
        )
        .expect("write variant");
        let output = run(&["validate", "--strict"], &document);
        assert!(output.status.success(), "{component}: {}", text(&output));
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Implements: FR-009-AC-12, FR-011-AC-4 (TC-077, TC-092).
#[test]
fn no_template_assigns_a_software_safety_class() {
    for path in templates() {
        let text = fs::read_to_string(&path).expect("template");
        assert!(
            !text.contains("software_safety_class"),
            "{} assigns a software safety class",
            path.display()
        );
        assert!(
            !text.contains("safety_integrity_level"),
            "{} assigns a safety integrity level",
            path.display()
        );
    }
}
