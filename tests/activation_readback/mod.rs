//! Catalog assertions for the activation integration test.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

const ARCHETYPES_ROUTE: &str = "/api/v1/archetypes";
const OBJECT_TYPES_ROUTE: &str = "/api/v1/object_types";
const GRAMMARS_ROUTE: &str = "/api/v1/grammars";

pub(super) fn verify(
    manifest: &Value,
    module_id: &str,
    mut get: impl FnMut(&str) -> Result<Vec<Value>, String>,
) -> Result<(), String> {
    for (route, collection, identity) in [
        (ARCHETYPES_ROUTE, "archetypes", "kind"),
        (OBJECT_TYPES_ROUTE, "object_types", "name"),
    ] {
        let entries = module_rows(get(route)?, route, module_id)?;
        let declared = declaration_list(manifest, collection)?;
        compare_names(&entries, declared, identity, route)?;
    }

    let grammars = module_rows(get(GRAMMARS_ROUTE)?, GRAMMARS_ROUTE, module_id)?;
    compare_names(
        &grammars,
        declaration_list(manifest, "grammars")?,
        "name",
        GRAMMARS_ROUTE,
    )?;

    let mut expected = BTreeMap::new();
    for grammar in &grammars {
        expected.insert(name(grammar, "name", GRAMMARS_ROUTE)?, Vec::new());
    }
    for artifact in declaration_list(manifest, "artifact_types")? {
        let grammar_name = name(artifact, "grammar_ref", "manifest artifact_types")?;
        expected
            .get_mut(grammar_name)
            .ok_or_else(|| {
                "IT-001-SC-04 artifact type references an undeclared grammar".to_owned()
            })?
            .push(artifact);
    }

    let mut grammar_ids = BTreeSet::new();
    for grammar in &grammars {
        let grammar_name = name(grammar, "name", GRAMMARS_ROUTE)?;
        let id = uuid_field(grammar, "id")?;
        let tenant = uuid_field(grammar, "tenant_id")?;
        if !grammar_ids.insert(id) {
            return Err("IT-001-SC-04 the grammar list repeated an id".to_owned());
        }
        let route = format!("{GRAMMARS_ROUTE}/{id}/artifact-type-definitions");
        let definitions = get(&route)?;
        if definitions.iter().any(|definition| {
            definition["grammar_id"].as_str() != Some(id)
                || definition["tenant_id"].as_str() != Some(tenant)
        }) {
            return Err(format!(
                "IT-001-SC-04 grammar or tenant mismatch in {route}"
            ));
        }
        compare_names(
            &definitions,
            expected[grammar_name].iter().copied(),
            "name",
            &route,
        )?;
    }
    Ok(())
}

fn module_rows(rows: Vec<Value>, route: &str, module_id: &str) -> Result<Vec<Value>, String> {
    let mut selected = Vec::new();
    for row in rows {
        match row.get("module_id") {
            Some(Value::String(owner)) if owner == module_id => selected.push(row),
            Some(Value::String(_) | Value::Null) => {}
            _ => {
                return Err(format!(
                    "IT-001-SC-04 missing or invalid module_id in {route}"
                ));
            }
        }
    }
    Ok(selected)
}

fn declaration_list<'a>(manifest: &'a Value, collection: &str) -> Result<&'a [Value], String> {
    match manifest.get(collection) {
        Some(Value::Array(rows)) => Ok(rows),
        None => Ok(&[]),
        _ => Err(format!(
            "IT-001-SC-04 manifest {collection} is not an array"
        )),
    }
}

fn name<'a>(row: &'a Value, key: &str, location: &str) -> Result<&'a str, String> {
    row[key]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("IT-001-SC-04 missing {key} in {location}"))
}

fn compare_names<'a>(
    observed: &[Value],
    expected: impl IntoIterator<Item = &'a Value>,
    key: &str,
    route: &str,
) -> Result<(), String> {
    let mut actual = observed
        .iter()
        .map(|entry| name(entry, key, route))
        .collect::<Result<Vec<_>, _>>()?;
    let mut declared = expected
        .into_iter()
        .map(|entry| name(entry, key, "manifest declaration"))
        .collect::<Result<Vec<_>, _>>()?;
    actual.sort_unstable();
    declared.sort_unstable();
    if actual != declared {
        return Err(format!("IT-001-SC-04 declarations differ from {route}"));
    }
    Ok(())
}

fn uuid_field<'a>(row: &'a Value, field: &str) -> Result<&'a str, String> {
    let value = name(row, field, GRAMMARS_ROUTE)?;
    if value.len() != 36
        || !value.bytes().enumerate().all(|(index, byte)| match index {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        })
    {
        return Err(format!("IT-001-SC-04 invalid grammar {field}"));
    }
    Ok(value)
}

#[cfg(test)]
mod tests;
