//! What Quire extracts from the corpus: the FR `## Invariants` clauses
//! (`quire extract --semantic`) and the acceptance-table cells (`quire
//! extract`).
//!
//! - A fenced clause under a `### <clauseId>` heading yields one `ClauseRef`
//!   naming the fence lines, and its text is carried beside the record, byte
//!   for byte and unparsed.
//! - A prose `## Invariants` yields no clause and no diagnostic.
//! - Each clause defect refuses the extraction with its named code.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{
    copy_tree, extract_semantic, fixtures, members, module_args, provider_module_args, quire, root,
    scratch, validate,
};

const FR: &str = "spec/functional/FR-001-verify-checksums.md";

fn valid() -> std::path::PathBuf {
    fixtures().join("valid")
}

/// The fence body under `### <clause>`: its opening and closing lines (1-based)
/// and the text between them.
fn fence(text: &str) -> (usize, usize, String) {
    let lines: Vec<&str> = text.split('\n').collect();
    let open = lines.iter().position(|l| *l == "```ocl").expect("```ocl");
    let close = open
        + 1
        + lines[open + 1..]
            .iter()
            .position(|l| *l == "```")
            .expect("```");
    (open + 1, close + 1, lines[open + 1..close].join("\n"))
}

/// The corpus with `document` in place of FR-001.
fn with_fr(name: &str, document: &str) -> std::path::PathBuf {
    let dir = scratch(name);
    copy_tree(&valid(), &dir);
    fs::write(dir.join(FR), document).expect("write FR-001");
    dir
}

/// Implements: FR-004-AC-9 (TC-080).
#[trace("FR-004-AC-9")]
#[test]
fn soup_requirement_verbs_load_from_the_security_provider() {
    let dir = scratch("soup-provider");
    copy_tree(&valid(), &dir);
    for (relative, existing_verb) in [
        ("spec/functional/FR-001-verify-checksums.md", "satisfies"),
        (
            "spec/non-functional/NFR-001-import-throughput.md",
            "constrains",
        ),
    ] {
        let path = dir.join(relative);
        let original = fs::read_to_string(&path).expect("valid FR/NFR fixture");
        let marker = format!("    type: \"{existing_verb}\"\n");
        let changed = original.replacen(
            &marker,
            &format!(
                "{marker}  - target: \"ix://agent-ix/spec-objects-security/FR-100\"\n    type: \"soup_requirement_for\"\n"
            ),
            1,
        );
        assert_ne!(
            changed, original,
            "{relative} lacked its relationship marker"
        );
        fs::write(path, changed).expect("add SOUP relationship to fixture");
    }
    for relative in [
        "spec/functional/FR-001-verify-checksums.md",
        "spec/non-functional/NFR-001-import-throughput.md",
    ] {
        let mut command = Command::new(quire());
        command
            .args(["extract"])
            .arg(dir.join(relative))
            .arg("--semantic")
            .args(provider_module_args());
        for (repo, member_dir) in members() {
            command
                .arg("--repo")
                .arg(format!("{repo}={}", dir.join(member_dir).display()));
        }
        let output = command.output().expect("run Quire SOUP extraction");
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        if !output.status.success() {
            assert!(
                diagnostics.contains("UnknownRole"),
                "SOUP extraction failed for a reason other than the known architecture provider role gap: {diagnostics}"
            );
            assert!(
                !diagnostics.contains("UnknownEdgeType")
                    && !diagnostics.contains("soup_requirement_for"),
                "the SOUP edge itself was rejected: {diagnostics}"
            );
        }
        assert!(
            !diagnostics.contains("soup_requirement_for"),
            "the SOUP edge was not provided or allowed: {diagnostics}"
        );
        let parsed: Value = serde_json::from_slice(&output.stdout).expect("Quire JSON output");
        assert!(
            parsed["edges"].as_array().is_some_and(|edges| edges
                .iter()
                .any(|edge| edge["type"] == json!("soup_requirement_for"))),
            "Quire did not extract the declared SOUP relationship: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
    // The provider's architecture dependency references roles absent from its
    // package. Its UnknownRole errors are an upstream blocker; the test still
    // requires the extracted edge and rejects diagnostics about that edge.
    let _ = fs::remove_dir_all(dir);
}

/// Implements: FR-010-AC-4, FR-010-AC-5.
#[trace("FR-010-AC-5")]
#[test]
fn external_source_frontmatter_is_optional_and_schema_checked() {
    let original = fs::read_to_string(valid().join(FR)).expect("FR-001");
    let imported = original.replacen(
        "type: FR\n",
        concat!(
            "type: FR\n",
            "external_source:\n",
            "  sourceNamespace: https://jama.example.test/project/7\n",
            "  itemId: ITEM-42\n",
            "  revision: \"17\"\n",
            "  lastChanged: \"2026-12-21T10:15:00Z\"\n",
            "  pulledAt: \"2026-12-21T10:20:00Z\"\n",
            "  digest: sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n"
        ),
        1,
    );
    assert_ne!(imported, original, "the FR type marker must be present");
    let imported_dir = with_fr("external-source-valid", &imported);
    let imported_validation = validate(&imported_dir);
    assert!(
        imported_validation.success,
        "valid source metadata was refused: {:?}",
        imported_validation.lines
    );
    let _ = fs::remove_dir_all(imported_dir);

    for (name, invalid, expected_field) in [
        (
            "external-source-unknown",
            imported.replace("itemId: ITEM-42\n", "itemId: ITEM-42\n  unknown: value\n"),
            "unknown",
        ),
        (
            "external-source-missing-revision",
            imported.replace("  revision: \"17\"\n", ""),
            "revision",
        ),
        (
            "external-source-invalid-digest",
            imported.replace(
                "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "sha256:BAD",
            ),
            "digest",
        ),
        (
            "external-source-invalid-timestamp",
            imported.replace("2026-12-21T10:20:00Z", "yesterday"),
            "pulledAt",
        ),
        (
            "external-source-impossible-date",
            imported.replace("2026-12-21T10:20:00Z", "2026-02-30T10:20:00Z"),
            "pulledAt",
        ),
        (
            "external-source-invalid-leap-day",
            imported.replace("2026-12-21T10:20:00Z", "2025-02-29T10:20:00Z"),
            "pulledAt",
        ),
        (
            "external-source-leap-second",
            imported.replace("2026-12-21T10:20:00Z", "2026-12-31T23:59:60Z"),
            "pulledAt",
        ),
    ] {
        let invalid_dir = with_fr(name, &invalid);
        let invalid_validation = validate(&invalid_dir);
        assert!(!invalid_validation.success, "{name} was accepted");
        let diagnostic = invalid_validation.lines.join("\n");
        assert!(
            diagnostic.contains(expected_field),
            "{name} diagnostic does not name {expected_field}: {diagnostic}"
        );
        let _ = fs::remove_dir_all(invalid_dir);
    }

    let leap_year = imported.replace("2026-12-21T10:20:00Z", "2024-02-29T10:20:00+00:00");
    let leap_year_dir = with_fr("external-source-leap-year", &leap_year);
    let leap_year_validation = validate(&leap_year_dir);
    assert!(
        leap_year_validation.success,
        "valid leap-day source metadata was refused: {:?}",
        leap_year_validation.lines
    );
    let _ = fs::remove_dir_all(leap_year_dir);
}

/// Implements: FR-010-AC-4 (TC-089).
#[trace("FR-010-AC-4")]
#[test]
fn external_source_mapping_is_distinct_from_local_provenance_mapping() {
    let mappings: Value = yaml_serde::from_str(include_str!("../spec_artifacts_iso/mappings.yaml"))
        .expect("mapping YAML");
    assert_eq!(
        mappings["models"]["FR"]["properties"]["externalSource"],
        json!({
            "kind": "frontmatter",
            "source": { "key": "external_source" },
            "lossless": false
        })
    );
    assert_eq!(
        mappings["models"]["FR"]["properties"]["provenance"]["source"]["digest"],
        json!("sha256-of-bytes-as-read")
    );
}

/// `quire extract --semantic` must refuse `FR` in `corpus`; its stderr.
fn refused(corpus: &Path) -> String {
    let mut command = Command::new(quire());
    command
        .args(["--diagnostics-format", "json", "extract"])
        .arg(corpus.join(FR))
        .arg("--semantic")
        .args(module_args());
    for (repo, dir) in members() {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", corpus.join(dir).display()));
    }
    let output = command.output().expect("run quire extract");
    assert!(!output.status.success(), "the extraction was not refused");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Implements: FR-007-AC-4, FR-007-CON-2 (TC-051).
#[test]
fn a_fenced_clause_maps_to_a_clause_ref_with_its_text_beside_it() {
    let text = fs::read_to_string(valid().join(FR)).expect("FR-001");
    let (open, close, body) = fence(&text);
    let semantic = extract_semantic(&valid(), FR);
    assert_eq!(semantic["package"], json!("agent-ix/spec-artifacts-iso"));
    assert_eq!(
        semantic["clauses"],
        json!([{
            "language": "ocl",
            "clauseId": "digest_matches_declared",
            "sourceSpan": {
                "sourceIdentity": "ix://agent-ix/example/spec",
                "path": FR,
                "startLine": open,
                "startColumn": 1,
                "endLine": close,
                "endColumn": 4,
            },
        }])
    );
    assert_eq!(
        semantic["clauseText"],
        json!({ "digest_matches_declared": body })
    );
    assert_eq!(
        semantic["availability"]["clauses"]["state"],
        json!("available")
    );
    let codes: Vec<&Value> = semantic["diagnostics"]
        .as_array()
        .expect("diagnostics")
        .iter()
        .map(|d| &d["code"])
        .collect();
    assert_eq!(codes, [&json!("semantic.clause-language-unchecked")]);
}

/// Implements: FR-007-CON-2 (TC-051).
#[test]
fn clause_text_is_carried_as_opaque_bytes() {
    let original =
        fs::read_to_string(fixtures().join("clauses/one-clause.md")).expect("one-clause.md");
    let gibberish = original.replacen("context Artifact", "§ not ocl at all (((", 1);
    assert_ne!(gibberish, original);
    let baseline = extract_semantic(&with_fr("clause-baseline", &original), FR);
    let dir = with_fr("clause-gibberish", &gibberish);
    let mutated = extract_semantic(&dir, FR);
    assert_eq!(mutated["clauses"], baseline["clauses"]);
    let carried = mutated["clauseText"]["digest_matches_declared"]
        .as_str()
        .expect("clause text");
    assert!(carried.contains("§ not ocl at all ((("), "{carried}");
    let _ = fs::remove_dir_all(dir);
}

/// Implements: FR-007-AC-4 (TC-051).
#[test]
fn prose_or_absent_invariants_yield_no_clause() {
    let prose = extract_semantic(&valid(), "spec/functional/FR-004-prose-invariants.md");
    let absent_text = fs::read_to_string(fixtures().join("clauses/no-invariants-section.md"))
        .expect("no-invariants-section.md");
    let dir = with_fr("no-invariants", &absent_text);
    let absent = extract_semantic(&dir, FR);
    for semantic in [prose, absent] {
        assert!(
            semantic["clauses"].as_array().is_none_or(Vec::is_empty),
            "{semantic}"
        );
        assert_eq!(semantic["diagnostics"], json!([]), "{semantic}");
    }
    let _ = fs::remove_dir_all(dir);
}

/// Implements: FR-007-AC-4 (TC-051).
#[test]
fn each_clause_defect_refuses_the_extraction_with_its_code() {
    let mut failures = Vec::new();
    for (fixture, code) in [
        (
            "not-an-identifier-heading",
            "semantic.clause-id-not-identifier",
        ),
        ("fence-tagged-tla", "semantic.clause-language-invalid"),
        ("two-fences-one-heading", "semantic.clause-multiple-bodies"),
        ("orphan-fence", "semantic.clause-without-id"),
        (
            "clause-heading-without-fence",
            "semantic.clause-missing-body",
        ),
        ("repeated-clause-id", "semantic.duplicate-clause-id"),
    ] {
        let source = if fixture == "repeated-clause-id" {
            fixtures()
                .join("invalid/fr-invariants-repeated-clause-id")
                .join(FR)
        } else {
            fixtures().join(format!("clauses/{fixture}.md"))
        };
        let text = fs::read_to_string(&source).expect("clause fixture");
        let dir = with_fr(fixture, &text);
        let stderr = refused(&dir);
        if !stderr.contains(&format!("\"kind\":\"{code}\"")) {
            failures.push(format!("{fixture}: expected {code}\n{stderr}"));
        }
        let _ = fs::remove_dir_all(dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// An escaped pipe stays inside its acceptance cell.
#[test]
fn an_escaped_pipe_stays_inside_its_cell() {
    let output = Command::new(quire())
        .arg("extract")
        .arg(valid().join("spec/functional/FR-003-escaped-pipe.md"))
        .arg("--module")
        .arg(root().join("spec_artifacts_iso"))
        .output()
        .expect("run quire extract");
    assert!(output.status.success());
    let parsed: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    let row = parsed["extraction"]["records"][0]["acceptance_criteria_table"]
        .as_str()
        .expect("acceptance row");
    let cells: Vec<&str> = row.split('\t').collect();
    assert_eq!(
        cells,
        [
            "FR-003-AC-1",
            "Given a digest of `a | b`, the artifact is persisted",
            "Test (TC-001)"
        ]
    );
}
