use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{ARCHETYPES_ROUTE, GRAMMARS_ROUTE, OBJECT_TYPES_ROUTE, verify};

const GRAMMAR_ID: &str = "01234567-89ab-cdef-0123-456789abcdef";
const TENANT: &str = "11111111-2222-3333-4444-555555555555";
const MODULE_ID: &str = "activated-module";

fn child_route() -> String {
    format!("{GRAMMARS_ROUTE}/{GRAMMAR_ID}/artifact-type-definitions")
}

fn fixture() -> (Value, BTreeMap<String, Vec<Value>>) {
    let manifest = json!({
        "archetypes": [{"kind": "spec"}],
        "object_types": [],
        "grammars": [{"name": "iso-spec-core"}],
        "artifact_types": [
            {"name": "FR", "grammar_ref": "iso-spec-core"},
            {"name": "TC", "grammar_ref": "iso-spec-core"}
        ]
    });
    let catalogs = BTreeMap::from([
        (
            ARCHETYPES_ROUTE.to_owned(),
            vec![json!({"module_id": MODULE_ID, "kind": "spec"})],
        ),
        (
            OBJECT_TYPES_ROUTE.to_owned(),
            vec![json!({"module_id": "other", "name": "unrelated"})],
        ),
        (
            GRAMMARS_ROUTE.to_owned(),
            vec![json!({
                "module_id": MODULE_ID,
                "name": "iso-spec-core",
                "id": GRAMMAR_ID,
                "tenant_id": TENANT
            })],
        ),
        (
            child_route(),
            ["TC", "FR"]
                .into_iter()
                .map(|name| json!({"name": name, "grammar_id": GRAMMAR_ID, "tenant_id": TENANT}))
                .collect(),
        ),
    ]);
    (manifest, catalogs)
}

fn exercise(manifest: &Value, mut catalogs: BTreeMap<String, Vec<Value>>) -> Result<(), String> {
    let result = verify(manifest, MODULE_ID, |route| {
        catalogs
            .remove(route)
            .ok_or_else(|| format!("unavailable {route}"))
    });
    if result.is_ok() {
        assert!(
            catalogs.is_empty(),
            "every expected catalog must have been read"
        );
    }
    result
}

#[test]
fn reads_exact_module_rows_even_when_the_catalog_contains_other_modules() {
    let (mut manifest, mut catalogs) = fixture();
    assert_eq!(exercise(&manifest, catalogs.clone()), Ok(()));
    manifest["object_types"] = json!([{"name": "declared"}]);
    catalogs
        .get_mut(OBJECT_TYPES_ROUTE)
        .unwrap()
        .push(json!({"module_id": MODULE_ID, "name": "declared"}));
    assert_eq!(exercise(&manifest, catalogs), Ok(()));
}

#[test]
fn rejects_missing_duplicate_or_wrong_scope_artifact_definitions() {
    let (manifest, catalogs) = fixture();
    for mutate in [
        (|rows| {
            Vec::<Value>::pop(rows);
        }) as fn(&mut Vec<Value>),
        |rows| rows.push(rows[0].clone()),
        |rows| rows[0]["tenant_id"] = json!("other-tenant"),
        |rows| rows[0]["grammar_id"] = json!("other-grammar"),
    ] {
        let mut invalid = catalogs.clone();
        mutate(invalid.get_mut(&child_route()).unwrap());
        assert!(
            exercise(&manifest, invalid)
                .unwrap_err()
                .contains("IT-001-SC-04")
        );
    }
    let mut missing = catalogs;
    missing.remove(&child_route());
    assert!(
        exercise(&manifest, missing)
            .unwrap_err()
            .contains("unavailable")
    );
}

#[test]
fn refuses_wrong_module_or_unsafe_grammar_id_before_reading_children() {
    let (manifest, catalogs) = fixture();
    let mut invalid = catalogs.clone();
    invalid.get_mut(ARCHETYPES_ROUTE).unwrap()[0]["module_id"] = json!("other-module");
    assert!(
        exercise(&manifest, invalid)
            .unwrap_err()
            .contains(ARCHETYPES_ROUTE)
    );
    let mut invalid = catalogs;
    invalid.get_mut(GRAMMARS_ROUTE).unwrap()[0]["id"] = json!("../unrelated?scope=other");
    assert!(
        exercise(&manifest, invalid)
            .unwrap_err()
            .contains("invalid grammar id")
    );
}
