//! Opt-in HTTP activation check for an isolated, clean Filament Core service.
#![forbid(unsafe_code)]

use std::{env, net::IpAddr, time::Duration};

use ix_trace_rs::trace;
use serde_json::Value;
use ureq::http::{HeaderValue, StatusCode, Uri};

mod activation_readback;

const MODULE: &str = "spec-artifacts-iso";
const MODULE_ROUTE: &str = "/api/v1/modules/spec-artifacts-iso";
const ACTIVATE_ROUTE: &str = "/api/v1/modules/activate";
const MANIFEST: &str = include_str!("../spec_artifacts_iso/manifest.yaml");
const BASE_URL_ENV: &str = "FILAMENT_CORE_BASE_URL";
const TOKEN_ENV: &str = "FILAMENT_CORE_PLATFORM_OPERATOR_TOKEN";

#[trace("FR-001-AC-2", "FR-001-AC-3", "FR-001-AC-4")]
#[test]
#[ignore = "requires a clean isolated Filament Core service and its operator token"]
fn clean_service_activation_is_idempotent() -> Result<(), String> {
    let base = required_env(BASE_URL_ENV)?;
    let token = required_env(TOKEN_ENV)?;
    let origin = service_origin(&base)?;
    let mut authorization = HeaderValue::try_from(format!("Bearer {token}"))
        .map_err(|_| format!("{TOKEN_ENV} is not a valid HTTP header value"))?;
    authorization.set_sensitive(true);

    let agent = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .new_agent();

    let mut request = |path: &str, manifest: Option<&Value>| {
        let url = format!("{origin}{path}");
        let response = match manifest {
            Some(manifest) => agent
                .post(&url)
                .header("authorization", authorization.clone())
                .send_json(manifest),
            None => agent
                .get(&url)
                .header("authorization", authorization.clone())
                .call(),
        }
        .map_err(|_| format!("Request to {path} failed"))?;
        let status = response.status();
        let body = if status == StatusCode::OK {
            Some(
                response
                    .into_body()
                    .with_config()
                    .limit(8 * 1024 * 1024)
                    .read_json()
                    .map_err(|_| format!("Response from {path} did not contain readable JSON"))?,
            )
        } else {
            None
        };
        Ok::<_, String>((status, body))
    };
    let manifest = module_manifest()?;
    let module_id = roundtrip(&manifest, &mut request)?;
    activation_readback::verify(&manifest, &module_id, |path| {
        let (status, body) = request(path, None)?;
        if status != StatusCode::OK {
            return Err(format!(
                "IT-001-SC-04 requires HTTP 200 from {path}, received {status}"
            ));
        }
        match body {
            Some(Value::Array(rows)) => Ok(rows),
            _ => Err(format!("IT-001-SC-04 requires an array from {path}")),
        }
    })
}

fn required_env(name: &str) -> Result<String, String> {
    env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("IT-001 requires {name} for the clean test instance"))
}

fn service_origin(input: &str) -> Result<&str, &'static str> {
    let invalid = "FILAMENT_CORE_BASE_URL must be an HTTP or HTTPS service origin";
    if input.contains('#') {
        return Err(invalid);
    }
    let uri: Uri = input.parse().map_err(|_| invalid)?;
    let authority = uri.authority().ok_or(invalid)?;
    if uri.path() != "/" || uri.query().is_some() || authority.as_str().contains('@') {
        return Err(invalid);
    }
    let http = uri.scheme_str() == Some("http");
    if !http && uri.scheme_str() != Some("https") {
        return Err(invalid);
    }
    if http
        && !authority
            .host()
            .trim_matches(['[', ']'])
            .parse::<IpAddr>()
            .is_ok_and(|addr| addr.is_loopback())
    {
        return Err("Plaintext activation requires a numeric loopback address");
    }
    Ok(input.trim_end_matches('/'))
}

fn module_manifest() -> Result<Value, String> {
    yaml_serde::from_str(MANIFEST).map_err(|_| "Cannot parse the ISO manifest".to_owned())
}

fn roundtrip(
    manifest: &Value,
    mut request: impl FnMut(&str, Option<&Value>) -> Result<(StatusCode, Option<Value>), String>,
) -> Result<String, String> {
    let (status, _) = request(MODULE_ROUTE, None)?;
    if status != StatusCode::NOT_FOUND {
        return Err(format!(
            "IT-001-SC-01 requires clean-state HTTP 404, received {status}"
        ));
    }
    let (status, body) = request(ACTIVATE_ROUTE, Some(manifest))?;
    let (id, hash) = activation_result(status, body.as_ref(), false, "IT-001-SC-02")?;
    let (status, repeat) = request(ACTIVATE_ROUTE, Some(manifest))?;
    let (repeat_id, repeat_hash) =
        activation_result(status, repeat.as_ref(), true, "IT-001-SC-03")?;
    if (id, hash) != (repeat_id, repeat_hash) {
        return Err("IT-001-SC-03 requires the same Module ID and content hash".to_owned());
    }
    Ok(id.to_owned())
}

fn activation_result<'a>(
    status: StatusCode,
    body: Option<&'a Value>,
    skipped: bool,
    scenario: &str,
) -> Result<(&'a str, &'a str), String> {
    if status != StatusCode::OK {
        return Err(format!("{scenario} requires HTTP 200, received {status}"));
    }
    let body = body.ok_or_else(|| format!("{scenario} requires an activation response"))?;
    if body["skipped"].as_bool() != Some(skipped) {
        return Err(format!("{scenario} requires skipped: {skipped}"));
    }
    let module = &body["module"];
    if module["name"].as_str() != Some(MODULE) {
        return Err(format!("{scenario} requires Module {MODULE}"));
    }
    let id = module["id"]
        .as_str()
        .filter(|id| !id.trim().is_empty())
        .ok_or_else(|| format!("{scenario} requires a Module ID"))?;
    let hash = module["manifest"]["_content_hash"]
        .as_str()
        .filter(|hash| {
            hash.len() == 64
                && hash
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
        .ok_or_else(|| format!("{scenario} requires a SHA-256 content hash"))?;
    Ok((id, hash))
}

#[test]
fn service_origin_requires_tls_or_numeric_loopback() {
    for origin in [
        "http://127.0.0.1:8000",
        "http://[::1]:8000",
        "https://test-service.example/",
    ] {
        assert_eq!(service_origin(origin), Ok(origin.trim_end_matches('/')));
    }
    for origin in [
        "http://test-service.example",
        "http://localhost",
        "ftp://127.0.0.1",
        "https://test-service.example/api",
        "https://test-service.example/?q=1",
        "https://test-service.example#fragment",
        "http://127.0.0.1:8000/#",
        "https://user@test-service.example",
    ] {
        assert!(service_origin(origin).is_err(), "{origin}");
    }
}

#[test]
fn clean_state_refusal_prevents_any_activation() {
    let manifest = module_manifest().unwrap();
    for status in [
        StatusCode::OK,
        StatusCode::TEMPORARY_REDIRECT,
        StatusCode::FORBIDDEN,
    ] {
        let mut calls = 0;
        let error = roundtrip(&manifest, |path, body| {
            assert_eq!(path, MODULE_ROUTE);
            assert!(body.is_none());
            calls += 1;
            Ok((status, None))
        })
        .unwrap_err();
        assert!(error.contains("IT-001-SC-01"));
        assert_eq!(calls, 1);
    }
}

#[test]
fn roundtrip_checks_activation_response_and_exact_repeat() {
    let manifest = module_manifest().unwrap();
    let activated = serde_json::json!({
        "module": {
            "id": "module-id",
            "name": MODULE,
            "manifest": {"_content_hash": "a".repeat(64)},
        },
        "skipped": false,
    });
    let mut skipped = activated.clone();
    skipped["skipped"] = Value::Bool(true);
    let run = |first: (StatusCode, Value), repeat: Value| {
        let mut responses = [
            (StatusCode::NOT_FOUND, None),
            (first.0, Some(first.1)),
            (StatusCode::OK, Some(repeat)),
        ]
        .into_iter();
        let mut posted = Vec::new();
        let result = roundtrip(&manifest, |path, body| {
            if let Some(body) = body {
                assert_eq!(path, ACTIVATE_ROUTE);
                assert_eq!(body["name"], MODULE);
                posted.push(body.clone());
            } else {
                assert_eq!(path, MODULE_ROUTE);
            }
            Ok(responses.next().expect("one response per request"))
        });
        if posted.len() == 2 {
            assert_eq!(posted[0], posted[1]);
        }
        (result, posted.len())
    };

    assert_eq!(
        run((StatusCode::OK, activated.clone()), skipped.clone()),
        (Ok("module-id".to_owned()), 2)
    );
    let (result, calls) = run((StatusCode::CREATED, activated.clone()), skipped.clone());
    assert!(result.unwrap_err().contains("IT-001-SC-02"));
    assert_eq!(calls, 1);
    for (field, replacement) in [
        ("/module/id", Value::String("another-id".into())),
        ("/module/name", Value::String("another-module".into())),
        ("/module/manifest/_content_hash", Value::Null),
        (
            "/module/manifest/_content_hash",
            Value::String("b".repeat(64)),
        ),
        ("/skipped", Value::Bool(false)),
    ] {
        let mut invalid = skipped.clone();
        *invalid.pointer_mut(field).unwrap() = replacement;
        let (result, calls) = run((StatusCode::OK, activated.clone()), invalid);
        assert!(result.unwrap_err().contains("IT-001-SC-03"), "{field}");
        assert_eq!(calls, 2);
    }
}
