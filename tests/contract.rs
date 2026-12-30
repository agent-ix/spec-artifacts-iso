//! The input contract Quire reads from this module (`quire schema`), held
//! against the module's own templates.
//!
//! - Every exported archetype loads with no contract diagnostic, and the
//!   frontmatter fields FR-003, FR-008 and FR-009 declare are what Quire
//!   applies.
//! - Every relationship verb this module declares has a description and one of
//!   the seven categories; the verbs FR-004 makes authorable are offered.
//! - Each template carries every named section its archetype asserts, at the
//!   asserted level, with the asserted table header and a seeded row id, and
//!   no unasserted level-2 heading; every asserted body is substantive.

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{copy_tree, quire, root, scratch};

const CATEGORIES: [&str; 7] = [
    "structural",
    "behavioral",
    "dataflow",
    "dependency",
    "realization",
    "governance",
    "traceability",
];

const TEMPLATE: [(&str, &str); 9] = [
    ("FR", "fr"),
    ("NFR", "nfr"),
    ("StR", "str"),
    ("US", "us"),
    ("IT", "it"),
    ("TC", "tc"),
    ("master-requirements", "spec"),
    ("index", "index"),
    ("Glossary", "glossary"),
];

const PLACEHOLDERS: [&str; 6] = ["todo", "tbd", "{{", "}}", "placeholder", "none specified"];

fn contract(archetype: &str) -> Value {
    let module = root().join("spec_artifacts_iso");
    let test_name = std::thread::current()
        .name()
        .unwrap_or("contract")
        .replace([':', '/', ' '], "-");
    let dir =
        scratch(&format!("schema-contract-{test_name}-{archetype}")).join("spec_artifacts_iso");
    for subdir in ["schemas", "templates"] {
        copy_tree(&module.join(subdir), &dir.join(subdir));
    }
    let manifest = fs::read_to_string(module.join("manifest.yaml")).expect("module manifest");
    // `quire schema` accepts exactly one module root. Remove the cross-module
    // SOUP verb only in this schema-extraction copy; a separate integration
    // test loads both real roots and verifies the provider's edge type.
    let isolated = manifest.replace("  - soup_requirement_for\n", "");
    fs::write(dir.join("manifest.yaml"), isolated).expect("write isolated manifest");
    let output = Command::new(quire())
        .args(["schema", archetype, "--module"])
        .arg(&dir)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let _ = fs::remove_dir_all(dir.parent().expect("scratch parent"));
    assert!(
        output.status.success(),
        "quire schema {archetype}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("quire schema prints JSON")
}

fn template(name: &str) -> String {
    fs::read_to_string(root().join(format!("spec_artifacts_iso/templates/{name}.md")))
        .expect("template")
}

fn body(text: &str) -> &str {
    let rest = text.strip_prefix("---\n").expect("frontmatter");
    let end = rest.find("\n---\n").expect("frontmatter end");
    &rest[end + 5..]
}

fn frontmatter_id(text: &str) -> Option<String> {
    let head = &text[..text.len() - body(text).len()];
    head.lines()
        .find_map(|line| line.strip_prefix("id: ").map(str::to_string))
}

/// `(level, text)` of every ATX heading outside fences and comments.
fn headings(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let (mut fenced, mut comment) = (false, false);
    for line in body(text).lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if line.starts_with("<!--") {
            comment = true;
        }
        if comment {
            comment = !line.contains("-->");
            continue;
        }
        if fenced {
            continue;
        }
        let level = line.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&level) && line[level..].starts_with(' ') {
            out.push((level, line[level..].trim().to_string()));
        }
    }
    out
}

/// The column list of every table header row.
fn table_headers(text: &str) -> Vec<Vec<String>> {
    let lines: Vec<&str> = body(text).lines().collect();
    lines
        .windows(2)
        .filter(|pair| {
            pair[0].trim_start().starts_with('|')
                && pair[1].contains('-')
                && pair[1]
                    .trim()
                    .chars()
                    .all(|c| matches!(c, '|' | '-' | ':' | ' '))
        })
        .map(|pair| {
            pair[0]
                .trim()
                .trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_string())
                .collect()
        })
        .collect()
}

/// The text under `## <heading>` up to the next level-2 heading.
fn section_body(text: &str, heading: &str) -> String {
    body(text)
        .lines()
        .skip_while(|line| *line != format!("## {heading}"))
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn sections(contract: &Value) -> &Vec<Value> {
    contract["sections"].as_array().expect("sections")
}

/// Implements: FR-003-AC-1, FR-006-AC-3 (TC-003, TC-048).
#[test]
fn every_exported_archetype_loads_with_no_contract_diagnostic() {
    for (archetype, _) in TEMPLATE {
        let contract = contract(archetype);
        assert_eq!(contract["archetype"], json!(archetype));
        // The one diagnostic allowed: a heading asserted by pattern (the
        // master-requirements title and container sections) cannot be
        // scaffolded by name. It is advisory and does not affect loading.
        let other: Vec<&Value> = contract["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .iter()
            .filter(|d| {
                !d.as_str()
                    .is_some_and(|d| d.contains("does not address a concrete section heading"))
            })
            .collect();
        assert!(other.is_empty(), "{archetype}: {other:?}");
        assert!(!sections(&contract).is_empty(), "{archetype}: no section");
    }
}

/// Implements: FR-003-AC-2, FR-003-CON-2 (TC-004).
#[test]
fn master_requirements_frontmatter_requires_a_kebab_case_component_type() {
    let schema = &contract("master-requirements")["frontmatter_schema"];
    let required: BTreeSet<&str> = schema["required"]
        .as_array()
        .expect("required")
        .iter()
        .map(|v| v.as_str().expect("name"))
        .collect();
    assert_eq!(
        required,
        BTreeSet::from(["component_type", "name", "org", "type"])
    );
    assert_eq!(
        schema["properties"]["type"],
        json!({ "const": "master-requirements" })
    );
    assert_eq!(
        schema["properties"]["component_type"]["pattern"],
        json!("^[a-z][a-z0-9-]*$")
    );
}

/// Implements: FR-008-AC-1, FR-008-AC-8, FR-009-AC-1, FR-009-AC-8,
/// FR-009-AC-11, FR-009-AC-13, FR-011-AC-1 (TC-066, TC-071, TC-076, TC-077, TC-090).
#[test]
fn criticality_and_safety_class_are_optional_enumerations_with_no_default() {
    for archetype in ["FR", "NFR", "StR", "US"] {
        let schema = &contract(archetype)["frontmatter_schema"];
        let properties = &schema["properties"];
        let required = schema["required"].as_array().expect("required");
        let criticality = &properties["criticality"];
        assert_eq!(criticality["enum"], json!(["low", "medium", "high"]));
        let class = &properties["software_safety_class"];
        assert_eq!(class["enum"], json!(["class-1", "class-2", "class-3"]));
        let level = &properties["safety_integrity_level"];
        assert_eq!(level["enum"], json!(["sil-1", "sil-2", "sil-3", "sil-4"]));
        for key in [
            "criticality",
            "software_safety_class",
            "software_safety_class_assigned_by",
            "software_safety_class_rationale",
            "safety_integrity_level",
            "safety_integrity_level_assigned_by",
            "safety_integrity_level_rationale",
        ] {
            assert!(!required.contains(&json!(key)), "{archetype}: {key}");
            assert!(
                properties[key].get("default").is_none(),
                "{archetype}: {key} has a default"
            );
            let declared = properties[key].to_string();
            let other = if key == "criticality" {
                "software"
            } else {
                "criticality"
            };
            assert!(
                !declared.contains(other),
                "{archetype}: {key} names {other}"
            );
        }
        assert_eq!(
            schema["dependentRequired"],
            json!({
                "software_safety_class": [
                    "software_safety_class_assigned_by",
                    "software_safety_class_rationale"
                ],
                "software_safety_class_assigned_by": ["software_safety_class"],
                "software_safety_class_rationale": ["software_safety_class"],
                "safety_integrity_level": [
                    "safety_integrity_level_assigned_by",
                    "safety_integrity_level_rationale"
                ],
                "safety_integrity_level_assigned_by": ["safety_integrity_level"],
                "safety_integrity_level_rationale": ["safety_integrity_level"],
            }),
            "{archetype}"
        );
    }
}

/// Implements: FR-010-AC-1, FR-010-AC-5.
#[trace("FR-010-AC-1", "FR-010-AC-5")]
#[test]
fn fr_external_source_frontmatter_is_optional_closed_and_complete() {
    let schema = &contract("FR")["frontmatter_schema"];
    let required = schema["required"].as_array().expect("required");
    assert!(!required.contains(&json!("external_source")));

    let source = &schema["properties"]["external_source"];
    assert_eq!(source["type"], json!("object"));
    assert_eq!(source["additionalProperties"], json!(false));
    assert!(
        source.get("default").is_none(),
        "external_source has a default"
    );
    assert_eq!(
        source["required"],
        json!([
            "sourceNamespace",
            "itemId",
            "revision",
            "pulledAt",
            "digest"
        ])
    );
    for key in ["sourceNamespace", "itemId", "revision"] {
        assert_eq!(source["properties"][key]["minLength"], json!(1), "{key}");
    }
    for key in ["lastChanged", "pulledAt"] {
        assert!(
            source["properties"][key]["pattern"]
                .as_str()
                .is_some_and(|pattern| {
                    pattern.contains("-02-29")
                        && pattern.contains("T(?:[01][0-9]|2[0-3])")
                        && pattern.contains("[0-5][0-9]")
                }),
            "{key} is not constrained to a calendar-valid RFC 3339 timestamp"
        );
    }
    assert_eq!(source["properties"]["digest"]["type"], json!("string"));
    assert_eq!(
        source["properties"]["digest"]["pattern"],
        json!("^sha256:[0-9a-f]{64}$")
    );
    assert!(source["properties"]["lastChanged"].get("default").is_none());
}

/// Implements: FR-010-AC-2, FR-010-AC-3.
#[trace("FR-010-AC-2", "FR-010-AC-3")]
#[test]
fn fr_external_source_has_a_separate_semantic_property_and_mapping() {
    let record: Value = serde_json::from_str(include_str!("../spec_artifacts_iso/schemas/FR.json"))
        .expect("FR schema JSON");
    let source = &record["properties"]["externalSource"];
    assert_eq!(
        source["$ref"],
        json!("https://schemas.agent-ix.org/agent-ix/spec-artifacts-iso/ExternalSource.json")
    );
    assert!(
        !record["required"]
            .as_array()
            .expect("required")
            .contains(&json!("externalSource"))
    );
    assert!(record["properties"].get("provenance").is_some());
    assert!(source.get("default").is_none());
    assert!(
        record["required"]
            .as_array()
            .expect("required")
            .contains(&json!("provenance"))
    );

    let external_source: Value = serde_json::from_str(include_str!(
        "../spec_artifacts_iso/schemas/ExternalSource.json"
    ))
    .expect("ExternalSource schema JSON");
    assert_eq!(
        external_source["required"],
        json!([
            "sourceNamespace",
            "itemId",
            "revision",
            "pulledAt",
            "digest"
        ])
    );
    assert_eq!(
        external_source["unevaluatedProperties"],
        json!({ "not": {} })
    );
    for key in ["sourceNamespace", "itemId", "revision"] {
        assert_eq!(
            external_source["properties"][key]["$ref"],
            json!("https://schemas.agent-ix.org/agent-ix/spec-artifacts-iso/NonEmptyText.json"),
            "{key}"
        );
    }
    assert!(external_source["properties"].get("lastChanged").is_some());
    let timestamp: Value = serde_json::from_str(include_str!(
        "../spec_artifacts_iso/schemas/Rfc3339Timestamp.json"
    ))
    .expect("RFC 3339 schema JSON");
    assert!(timestamp["pattern"].as_str().is_some());
    assert_eq!(
        external_source["properties"]["pulledAt"]["$ref"],
        timestamp["$id"]
    );
    assert_eq!(
        external_source["properties"]["digest"]["$ref"],
        json!("https://schemas.agent-ix.org/agent-ix/spec-artifacts-iso/Sha256Digest.json")
    );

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
        mappings["models"]["FR"]["properties"]["provenance"]["kind"],
        json!("provenance")
    );
}

/// Implements: FR-004-AC-1, FR-004-AC-7, FR-004-AC-8 (TC-017, TC-070, TC-079).
#[test]
fn every_declared_verb_has_a_description_and_a_known_category() {
    let mut offered = std::collections::BTreeMap::new();
    for (archetype, _) in TEMPLATE {
        let contract = contract(archetype);
        let verbs: BTreeSet<String> = contract["relationships"]
            .as_array()
            .expect("relationships")
            .iter()
            .map(|relation| {
                let verb = relation["verb"].as_str().expect("verb").to_string();
                if relation.get("category").is_none() {
                    // `satisfies` is the declared inverse of `satisfied_by`;
                    // `soup_requirement_for` is declared by its owner,
                    // spec-objects-security. Neither is an entry here.
                    assert!(
                        ["satisfies", "soup_requirement_for"].contains(&verb.as_str()),
                        "{verb}: no category"
                    );
                } else {
                    let description = relation["description"].as_str().unwrap_or("");
                    assert!(!description.trim().is_empty(), "{verb}: no description");
                    let category = relation["category"].as_str().unwrap_or("");
                    assert!(CATEGORIES.contains(&category), "{verb}: {category:?}");
                }
                verb
            })
            .collect();
        offered.insert(archetype, verbs);
    }
    let offers = |archetype: &str, verb: &str| offered[archetype].contains(verb);
    assert!(offers("FR", "satisfies"));
    assert!(offers("NFR", "mitigates"));
    for archetype in ["NFR", "IT", "TC"] {
        assert!(offers(archetype, "verifies_implementation"), "{archetype}");
        assert!(offers(archetype, "verifies_effectiveness"), "{archetype}");
        assert!(!offers(archetype, "blocks"), "{archetype}");
    }
    let manifest: Value = yaml_serde::from_str(include_str!("../spec_artifacts_iso/manifest.yaml"))
        .expect("module manifest YAML");
    assert!(
        manifest["depends_on"]
            .as_array()
            .is_none_or(|dependencies| dependencies
                .iter()
                .all(|dependency| dependency["name"] != json!("spec-objects-security"))),
        "the security provider already depends on ISO; the reverse edge would cycle"
    );
    assert!(manifest["edge_types"].get("soup_requirement_for").is_none());
    assert!(manifest["edge_types"].get("has_soup_requirement").is_none());
    let artifact_types = manifest["artifact_types"]
        .as_array()
        .expect("artifact types");
    for archetype in ["FR", "NFR"] {
        let artifact = artifact_types
            .iter()
            .find(|artifact| artifact["name"] == json!(archetype))
            .expect("FR/NFR artifact");
        let links = artifact["allowed_links"].as_array().expect("allowed links");
        assert!(
            links.contains(&json!("soup_requirement_for")),
            "{archetype}"
        );
    }
}

/// Implements: FR-002-AC-4, FR-002-AC-6, FR-002-AC-7, FR-002-AC-8,
/// FR-003-AC-8 (TC-007, TC-008, TC-009, TC-010, TC-011).
#[test]
fn each_template_matches_its_asserted_sections() {
    let mut failures = Vec::new();
    for (archetype, name) in TEMPLATE {
        let contract = contract(archetype);
        let text = template(name);
        let found = headings(&text);
        let tables = table_headers(&text);
        let mut fail = |message: String| failures.push(format!("{archetype}: {message}"));
        let mut asserted = BTreeSet::new();
        let mut bodies = BTreeSet::new();
        let mut unnamed = false;
        for section in sections(&contract) {
            let kind = section["kind"].as_str().expect("kind");
            let Some(heading) = section["heading"].as_str() else {
                unnamed |= kind == "heading";
                continue;
            };
            let level = section["level"].as_u64().unwrap_or(2) as usize;
            if kind == "section_body" && !bodies.insert((level, heading.to_string())) {
                fail(format!(
                    "heading {heading:?} asserted twice at level {level}"
                ));
            }
            asserted.insert((level, heading.to_string()));
            if !found.contains(&(level, heading.to_string())) {
                fail(format!("no level-{level} heading {heading:?}"));
            }
            if let Some(columns) = section["columns"].as_array() {
                let columns: Vec<String> = columns
                    .iter()
                    .map(|c| c.as_str().expect("column").to_string())
                    .collect();
                if !tables.contains(&columns) {
                    fail(format!("no table headed {columns:?}"));
                }
            }
            if let Some(pattern) = section["id_pattern"].as_str() {
                let id = frontmatter_id(&text).expect("an id to interpolate");
                let kind = pattern
                    .trim_start_matches("^{id}-")
                    .trim_end_matches("-\\d+$");
                if !text.contains(&format!("| {id}-{kind}-1 |")) {
                    fail(format!("no seeded {id}-{kind}-1 row for {pattern}"));
                }
            }
            if kind == "section_body" && level == 2 && section["required"] == json!(true) {
                let content = section_body(&text, heading).to_lowercase();
                if content.is_empty() {
                    fail(format!("{heading:?} is empty"));
                }
                for token in PLACEHOLDERS {
                    if content.contains(token) {
                        fail(format!("{heading:?} carries {token:?}"));
                    }
                }
            }
        }
        if !unnamed {
            for (level, heading) in found.iter().filter(|(level, _)| *level == 2) {
                if !asserted.contains(&(*level, heading.clone())) {
                    fail(format!("template heading {heading:?} is not asserted"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements: FR-011-AC-5, FR-011-AC-6 (TC-093).
#[test]
fn the_integrity_level_reaches_the_records_and_is_carried_like_the_class() {
    let module = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec_artifacts_iso");
    let read = |file: &str| std::fs::read_to_string(module.join(file)).expect("module file");
    for archetype in ["FR", "NFR", "StR", "US"] {
        let schema: Value =
            serde_json::from_str(&read(&format!("schemas/{archetype}.json"))).expect("schema");
        for name in [
            "safetyIntegrityLevel",
            "safetyIntegrityLevelAssignedBy",
            "safetyIntegrityLevelRationale",
        ] {
            assert!(
                schema["properties"].get(name).is_some(),
                "{archetype}: {name}"
            );
            assert!(
                !schema["required"].to_string().contains(name),
                "{archetype}: {name}"
            );
        }
    }
    let mappings = read("mappings.yaml");
    for key in ["", "_assigned_by", "_rationale"] {
        let source = format!("source: {{key: safety_integrity_level{key}}}");
        assert_eq!(mappings.matches(&source).count(), 4, "{source}");
    }
    let manifest: Value = yaml_serde::from_str(&read("manifest.yaml")).expect("manifest");
    let carried = manifest["traceability"]["carried_fields"]
        .as_array()
        .expect("carried_fields");
    for name in ["software_safety_class", "safety_integrity_level"] {
        let entry = json!({"name": name, "key": name, "from": ["StR", "US", "FR", "NFR"]});
        assert!(carried.contains(&entry), "{name}");
    }
}
