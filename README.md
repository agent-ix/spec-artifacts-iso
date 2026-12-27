# spec-artifacts-iso

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

> Filament Module: ISO-style spec artifacts (FR, NFR, StR, US, IT, TC) — unified-shape archetypes (frontmatter schema + body_extraction asserts) validated by quire-rs; per-archetype authoring templates are the source of truth (no render templates); iso-spec-core grammar

An Agent-IX Filament module loaded by [`quire-cli`](https://github.com/agent-ix/quire-cli) and [`quoin`](https://github.com/agent-ix/quoin). The module path is `spec_artifacts_iso`: a `manifest.yaml`, per-kind authoring `templates/`, and frontmatter `schemas/`. It contributes doc-backed `archetypes` and `artifact_types` (ISO-style requirement artifacts) — no embedded `object_types`.

## Installing quire-cli

`@agent-ix` packages are published to public npm. Install the CLI globally:

```bash
npm install -g @agent-ix/quire-cli
```

See https://github.com/agent-ix/quire-cli#install for details.

## Install this module via npm

This module is also published as a config-only npm package: `@agent-ix/spec-artifacts-iso`.
The package root **is** the Filament module (`manifest.yaml` + schemas/templates),
so it works directly as a `--module` target or via quoin's `package:` source.

```bash
npm install @agent-ix/spec-artifacts-iso
```

```bash
# quoin — resolve the module from npm by name
quoin plugin install package:@agent-ix/spec-artifacts-iso

# or point any tool at the installed package root
quire validate spec/**/*.md --module node_modules/@agent-ix/spec-artifacts-iso
```

## Artifact types provided

The `Spec` archetype (kind `spec`) is a doc-backed container that holds ISO-style requirement artifacts (its composition expects `StR`, `FR`, `NFR`, `US`, `IT`, `TC`). The artifact types below live inside it.

| Kind | ID pattern | Description |
|:-----|:-----------|:------------|
| `FR` | `FR-{next:03d}` | Functional Requirement (ISO/IEC/IEEE 29148): required `## Description` (normative shall/must language) + `## Acceptance Criteria` (`ID \| Criteria \| Verification` table, `{id}-AC-N`) + `## Dependencies`; optional `## Inputs`/`## Outputs`/`## Behavior` and a `## Constraints` table (`{id}-CON-N`). `FR`, `NFR`, `StR` and `US` also accept an optional `criticality` frontmatter field (`low`, `medium` or `high`; never defaulted; see below). |
| `NFR` | `NFR-{next:03d}` | Non-Functional Requirement / quality constraint (ISO/IEC/IEEE 29148, attribute from ISO 25010): required `## Statement` + `## Measurement and Evaluation` (`Metric \| Target \| Threshold \| Method` table) + `## Verification`; `quality_attribute` is a frontmatter enum. |
| `StR` | `StR-{next:03d}` | Stakeholder Requirement (ISO/IEC/IEEE 29148 stakeholder triad): required `## Stakeholder Need` + `## Rationale` + `## Validation Criteria`; stakeholders, context, constraints, and traceability are optional. |
| `US` | `US-{next:03d}` | User Story (ISO/IEC/IEEE 29148): a single required `## Story` matching the "As a … / I want … / So that …" shape; all other sections are contextual and informative. |
| `IT` | `IT-{next:03d}` | Integration Test case (ISO/IEC/IEEE 29119): required six-section set — `## Objective`, `## Target Integration`, `## Preconditions`, `## Inputs`, `## Test Procedure`, `## Expected Results`. |
| `TC` | `TC-{next:03d}` | Test Case (ISO/IEC/IEEE 29119 essentials): required `## Description` + `## Test Procedure` + `## Expected Results`. |
| `master-requirements` | _(bundle root)_ | Master Requirements Specification: H1 fixed to "Master Requirements Specification"; required `## Purpose`, `## Scope`, `## System Overview`, `## Requirements Architecture`, `## References`; the repo-level `depends_on:` dependency manifest. |
| `index` | _(`index.md`)_ | OKF bundle directory index: required `## Contents` listing the artifacts in the directory via content-local relative links (not knowledge-graph edges). |

## How this module is used

### With quoin (recommended)

```bash
quoin plugin install path:../spec-artifacts-iso   # bundled root module; shown for completeness
quoin catalog list                                # list available artifact kinds
quoin catalog show FR                             # inspect the FR template + schema
quoin write . --types FR,NFR                      # scaffold new artifacts
quoin review                                      # validate + review the spec
```

See https://github.com/agent-ix/quoin.

### With quire-cli directly

```bash
quire schema FR --module ./spec_artifacts_iso                    # show the FR authoring template/schema
quire validate spec/**/*.md --module ./spec_artifacts_iso        # validate Markdown artifacts
quire extract spec/functional/FR-001.md --module ./spec_artifacts_iso --archetype FR
```

See https://github.com/agent-ix/quire-cli#usage-instructions.

## Authoring conventions

- **FR body**: required = `## Description` + `## Acceptance Criteria` (table).
  `## Inputs` / `## Outputs` / `## Behavior` / `## Constraints` /
  `## Dependencies` are optional, all at **level 2** — there is no
  `## Specification` umbrella. Object FRs carry their kind's anchor sections
  instead of I/O.
- **`object:` frontmatter** is the canonical object-kind field (never
  `object_type:`). It is optional for vanilla behavioral FRs and required for
  object FRs — kind anchors and extraction hang off it.
- **NFR body**: required = `## Statement` + `## Measurement and Evaluation`
  (`Metric|Target|Threshold|Method` table) + `## Verification`;
  `quality_attribute` is a frontmatter enum (ISO 25010), not a section.
- **`criticality:` frontmatter** is an optional enum (`low`, `medium`, `high`) on
  `StR`, `US`, `FR` and `NFR`. A person assigns it; the module supplies no
  default, so an omitted field means no criticality has been assigned. It rates
  how much a requirement's failure matters and is a separate axis from any
  software safety class.
- **AC Verification cells** (FR/NFR) are owned by spec-artifacts-process:
  its lint rule allows the ISO 29148 methods — `Inspection`, `Analysis`,
  `Demonstration`, `Test` — plus every method id in its catalog. Tests bind
  to acceptance criteria by criterion id, not a cell annotation.
- **Relationships**: author the explicit `relationships:` array (typed verbs,
  incl. `specifies` for object FR → behavioral FR). Bare-ID sugar fields
  (`depends_on:` etc.) are read-side ingestion tolerance only — except in
  `spec.md` (master-requirements), where `depends_on:` is the repo-level
  dependency manifest.

## Contract assets

- `spec_artifacts_iso/semantic/main.tsp` is the only definition of the semantic
  data models, one per exported artifact type. It builds on
  `@agent-ix/semantic-core` and is its own npm project (`package.json`,
  committed `package-lock.json`, `tspconfig.yaml`, `scripts/generate.mjs`).
- `spec_artifacts_iso/schemas/<Model>.json` are the JSON Schemas the official
  `@typespec/json-schema` emitter writes from it (`make schemas`). Never edit
  them by hand; `make schemas-check` fails when they drift from the source. The
  `*-frontmatter.schema.json` files beside them are written by hand.
- `spec_artifacts_iso/manifest.yaml` is written by hand: the archetypes and
  their extraction locators, the edge and role vocabulary, the `semantic`
  block and the `data_schema` references.
- `spec_artifacts_iso/templates/` holds one authoring template per archetype.
- `spec_artifacts_iso/mappings.yaml` (with `mappings.schema.json`) declares how
  a document fills each record field, and `examples/<type>.record.json` holds
  one golden record per template. Both are published data; nothing in this
  repository builds a record from Markdown.

The npm package carries exactly these, plus `semantic/main.tsp`; no test or
build tooling ships.

## Development

The tooling is the official TypeSpec compiler for the models and Rust for the
tests. There is no Python.

```bash
make install        # npm ci in spec_artifacts_iso/semantic: TypeSpec compiler, emitter, semantic-core
make schemas        # emit spec_artifacts_iso/schemas/ from semantic/main.tsp
make schemas-check  # fail when the committed schemas differ from the source
make modules        # npm ci in tools/: the pinned Quire CLI
make test           # cargo test: strict Quire validation of tests/fixtures
make lint           # schemas-check, cargo fmt --check, clippy
make verify-offline # schemas-check and test with networking disabled (NFR-001)
make pack           # npm pack --dry-run
```

`cargo test` runs five suites. `corpus` validates the ISO spec tree in
`tests/fixtures/valid/` (one repository, `agent-ix/example`, named in
`tests/fixtures/repos.txt`) with `quire validate --okf --strict` and expects no
findings; each case in `invalid/<case>/` replaces one of those files and must
raise every diagnostic its `expected-diagnostic.txt` names. `templates`
validates and extracts each shipped template on its own. `contract` holds the
input contract Quire reads (`quire schema`) against the templates.
`manifest` checks how Quire treats edited copies of the manifest, and
`records` checks the `## Invariants` clauses `quire extract --semantic` reads.
The Cargo package is test-only: it is never published and is not in the npm
package. This module allows `soup_requirement_for` on `FR` and `NFR` while
`spec-objects-security` remains the sole owner of the edge declaration. The
security module already depends on ISO, so ISO does not declare a reverse
module dependency; consumers that use the SOUP verb load the security provider
as a separate root. `tools/` installs pinned provider roots for the focused
cross-module integration test.

To add a rule, add the document to `valid/` if it needs one, then one
`invalid/<case>/` holding only the changed file and the diagnostic it must
raise. CI (`.github/workflows/ci.yml`) runs the same targets and is
dispatched manually. `make bench` times `quire extract` over the FR template
with `hyperfine`.
