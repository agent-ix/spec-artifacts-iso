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
instance, that re-activating the same manifest is an idempotent no-op, and that
its contributed records can be read by the activating tenant.

## Target Integration

The system under test is filament-core-service, reached over its HTTP module API.
The integration checks that `GET /api/v1/modules/{name}` reports no prior
activation, then posts this Module's `manifest.yaml` twice to
`/api/v1/modules/activate` and reads the contributed records.

## Preconditions

A clean filament-core-service instance is running and reachable (the kind dev
cluster, or a freshly deployed instance) with no prior activation of this Module,
so the activation and re-activation results can be observed.
Use an isolated test instance. Stage the contents of this checkout's
`spec_artifacts_iso/` directory under
`<FILAMENT_MODULE_SOURCE_BASE>/spec-artifacts-iso/` on the service. The staged
`manifest.yaml` and its referenced files must share this root so the service
can resolve relative schema paths. Supply a bearer token with the
platform-operator role and the test tenant's UUID claim. The origin must
forward the Authorization header and the `/api/v1` paths. Use a service build
with the FR-018 artifact-type-definition list endpoint.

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
4. Read `GET /api/v1/archetypes`, `GET /api/v1/object_types` and
   `GET /api/v1/grammars`. Select the entries with the activated Module id.
   Read `GET /api/v1/grammars/{id}/artifact-type-definitions` for each
   selected grammar.
   - IT-001-SC-04: the lists return 200 OK. The archetype kinds, object type
     names and grammar names match the authored declarations once each.
     For each grammar, its definition names match the authored entries
     referencing that grammar once each. Every definition has the selected
     grammar's id and tenant id.

## Expected Results

Activation returns 200 OK with a Module id and `skipped: false`. Re-posting the
identical manifest returns 200 OK with `skipped: true`, the same Module id, and
the same SHA-256 content hash. The public catalog routes return the declared
contributions for that Module.

## Acceptance Criteria

| ID | Criteria |
|----|----------|
| IT-001-AC-1 | A clean service reports no prior activation, and first activation returns 200 with a Module id |
| IT-001-AC-2 | Re-activation returns a no-op with the same Module id and SHA-256 content hash |
| IT-001-AC-3 | The activating tenant reads the Module's declared archetypes, object types and artifact types through the public catalog routes. |

## Executable Integration Tests

The Rust test in `tests/activation_live.rs` checks FR-001-AC-2, FR-001-AC-3
and FR-001-AC-4.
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
revision. The three criteria remain pending a successful live run.
