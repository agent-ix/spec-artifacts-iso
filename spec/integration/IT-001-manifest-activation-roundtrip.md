---
id: IT-001
title: "Manifest activation roundtrip against filament-core"
type: IT
relationships:
  - target: "ix://agent-ix/spec-artifacts-iso/FR-001"
    type: "verifies"
---
# IT-001: Manifest activation roundtrip

## Objective

Verify that this Module's manifest activates against a clean filament-core-service
instance, and that re-activating the same manifest is an idempotent no-op.

## Target Integration

The system under test is filament-core-service, reached over its HTTP module API.
The integration checks that `GET /api/v1/modules/{name}` reports no prior
activation, then posts this Module's `manifest.yaml` twice to
`/api/v1/modules/activate`.

## Preconditions

A clean filament-core-service instance is running and reachable (the kind dev
cluster, or a freshly deployed instance) with no prior activation of this Module,
so the activation and re-activation results can be observed.
Use an isolated test instance. Stage the contents of this checkout's
`spec_artifacts_iso/` directory under
`<FILAMENT_MODULE_SOURCE_BASE>/spec-artifacts-iso/` on the service. The staged
`manifest.yaml` and its referenced files must share this root so the service
can resolve relative schema paths. Supply an operator token for that instance.

## Inputs

The parsed contents of this Module's `spec_artifacts_iso/manifest.yaml`, sent
as JSON to the activation endpoint. The same manifest is posted a second time
to exercise the idempotency path.

## Test Procedure

Each step performs one discrete action and has its own success criterion.

1. Deploy filament-core-service to a clean cluster (or use the kind dev cluster).
   GET `/api/v1/modules/spec-artifacts-iso`.
   - IT-001-SC-01: the service returns 404 because the Module is not activated.
2. POST `spec_artifacts_iso/manifest.yaml` to `/api/v1/modules/activate`.
   - IT-001-SC-02: the endpoint returns 200 OK, a Module id, and `skipped: false`.
3. Re-POST the same manifest to `/api/v1/modules/activate`.
   - IT-001-SC-03: the endpoint returns 200 OK with `skipped: true`, the same
     Module id, and the same SHA-256 content hash.

## Expected Results

Activation returns 200 OK with a Module id and `skipped: false`. Re-posting the
identical manifest returns 200 OK with `skipped: true`, the same Module id, and
the same SHA-256 content hash.

## Acceptance Criteria

| ID | Criteria |
|----|----------|
| IT-001-AC-1 | A clean service reports no prior activation, and first activation returns 200 with a Module id |
| IT-001-AC-2 | Re-activation returns a no-op with the same Module id and SHA-256 content hash |

## Executable Integration Tests

The Rust test in `tests/activation_live.rs` checks FR-001-AC-2 and FR-001-AC-3.
Set `FILAMENT_CORE_BASE_URL` to the service origin and supply
`FILAMENT_CORE_PLATFORM_OPERATOR_TOKEN` through the test process environment.
HTTP is allowed for numeric loopback addresses. Use HTTPS for other hosts.
The test fails when either setting is missing.

```sh
ix-build run --ticket PLAT-1977 --class point -- \
  cargo test --locked -j 4 --test activation_live -- \
  clean_service_activation_is_idempotent --exact --ignored --test-threads=4
```

The live test requires explicit selection. It changes the test service by
activating the module. Retain the test result, service revision and ISO source
revision. Both criteria remain pending a successful live run. FR-001-AC-4
requires a public read path for contributed artifact-type definitions.
