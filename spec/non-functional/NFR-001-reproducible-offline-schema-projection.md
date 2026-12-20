---
id: NFR-001
title: "Schema projection is reproducible and offline"
type: NFR
quality_attribute: maintainability
relationships:
  - target: "ix://agent-ix/spec-artifacts-iso/FR-005"
    type: "constrains"
  - target: "ix://agent-ix/spec-artifacts-iso/FR-006"
    type: "constrains"
---
# NFR-001: Schema projection is reproducible and offline

## Statement

The module SHALL reproduce its emitted schema bundle byte-for-byte from the
committed TypeSpec source and lockfile on any machine that satisfies the
toolchain and npm-configuration preconditions of Scope.

The emitted bundle SHALL validate and resolve with no network read.

## Scope

- Applies to: `make schemas`, `make schemas-check`, and every `$ref` resolution performed by this module's tests.
- Operational context: a clean clone with `npm ci` in the TypeSpec package,
  the Quire CLI installed by `make modules`, and the Cargo dependencies
  fetched (`cargo fetch --locked`); the only network access is the package install
  itself.
- npm-configuration precondition: `@agent-ix/semantic-core` 0.4.5 and the
  Quire CLI resolve from the public npm registry (amended 2026-12-20: was
  semantic-core 0.3.3 from GitHub Packages, which needed an authenticated scope
  route; agent-ix/filament-core-data#11 published it publicly). The repository
  carries no `.npmrc` (FR-005-CON-3).
- Engine floor: the suite runs against the Quire CLI pinned in
  `tools/package.json` (amended 2026-12-20: was the `quire` wheel from
  `internal-pypi`). The broader engine work that would validate a full
  artifact-type record against `data_schema` end to end is in no published
  Quire, so no engine reproduces that broader record validation offline
  today; see agent-ix/quire-rs#393 and agent-ix/quire-rs#388.

## Rationale

Offline resolution is the
FR-073-CON-1 boundary quoin and quire both enforce.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Byte differences between two consecutive `make schemas` runs on one tree | 0 files | 0 files | Run `make schemas` twice and `git status --porcelain spec_artifacts_iso/schemas` |
| Network reads during `make schemas-check` and `make test` | 0 | 0 | Run with the network namespace disabled after `make install modules` and `cargo fetch --locked`; both exit 0 |
| Wall time of `make schemas-check` | 10 s | 30 s | `time make schemas-check` on the reference machine |

## Verification

`make schemas-check` regenerates the bundle into a scratch directory and
compares every file to the committed one (metric 1; `make lint` runs it).
`scripts/verify_offline.sh` (`make verify-offline`) first proves that a network
namespace can be created, then runs `make schemas-check` and `make test` in
separate network-disabled processes. The verifier fails closed if isolation is
unavailable or either command fails. The manual CI workflow runs it when
dispatched with `offline` set; a passing run on an isolated runner is needed
to discharge metric 2. Metric 3 has had no timed test since the Python suite
was removed on 2026-12-20; it is measured by hand with `time make schemas-check`.

## Dependencies

- **Upstream**: [FR-005](../functional/FR-005-semantic-data-schemas.md), [FR-006](../functional/FR-006-semantic-manifest-block.md)
- **Downstream**: the release gauntlet of this module
