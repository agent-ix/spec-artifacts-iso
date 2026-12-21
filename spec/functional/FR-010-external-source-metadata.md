---
id: FR-010
title: "Functional requirements preserve optional external source identity and snapshot metadata"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-iso/FR-005"
    type: extends
  - target: "ix://agent-ix/spec-artifacts-iso/FR-007"
    type: extends
---
# FR-010: Functional requirements preserve optional external source identity and snapshot metadata

Tracked by Linear PLAT-2435.

## Description

An imported functional requirement can retain the identity and revision of its
source item while its Markdown remains the local record authority. This module
declares the optional `external_source` frontmatter object on `FR`; it does not
declare a new requirement archetype. The Quoin ReqIF importer supports FR
records in its first release. This contract does not add importer support for
NFR or StR records.

## Behavior

An FR MAY omit the `external_source` object. If an FR includes
`external_source`, then the object SHALL contain:

- `sourceNamespace`: a non-empty source namespace that distinguishes the ALM
  instance and project, or a configured namespace for a direct ReqIF source;
- `itemId`: the source-native item identifier, or the configured ReqIF
  SpecObject identifier when no native identifier is supplied;
- `revision`: a non-empty opaque source revision token, or the canonical digest
  of the mapped item when the source supplies no revision;
- `pulledAt`: a calendar-valid timestamp in the profile below;
- `digest`: a `sha256:<64 lowercase hexadecimal digits>` digest of the
  canonical mapped source item.

`lastChanged` MAY carry the source item's calendar-valid timestamp in the same
profile when the source supplies one. It is not a substitute for `revision`.
The importer reports an unversioned source when `revision` is the canonical
digest fallback; it does not infer revision ordering from a timestamp.

The timestamp profile accepts RFC 3339 calendar dates and explicit time zones,
with seconds from `00` through `59`. It excludes leap-second values (`:60`);
leap-second timestamps are not accepted by the schema.

The source digest describes the mapped source item. It SHALL remain distinct
from `provenance.digest`, which describes the bytes of the local Markdown
document.

The semantic model SHALL declare `externalSource` optional.
The semantic model SHALL assign no default to `externalSource`.
The FR mapping SHALL leave `externalSource` absent when the source document
omits `external_source`.
The FR frontmatter schema SHALL reject unknown fields inside `external_source`.
The FR frontmatter schema SHALL reject each missing required field.
The FR frontmatter schema SHALL reject timestamps outside the profile above.

The `FR` semantic model SHALL declare `externalSource` as optional. The FR
frontmatter schema SHALL declare the `external_source` object as optional and
closed. The FR entry in `mappings.yaml` SHALL source `externalSource` from
`external_source` using a lossy `frontmatter` mapping. The `FR` mapping SHALL
keep the local `provenance` mapping separate. This requirement specifies the
declarative mappings; Quire 0.57's semantic CLI output does not materialize the
mapped record.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-010-AC-1 | The FR frontmatter schema declares optional, non-defaulted `external_source`; when present, its schema is closed and requires non-empty `sourceNamespace`, `itemId`, revision, a calendar-valid timestamp in the declared no-leap-second RFC 3339 profile, and a SHA-256 digest, with optional `lastChanged` in that profile. | Test |
| FR-010-AC-2 | TypeSpec declares `FR.externalSource?` with the matching closed semantic object, and generated `FR.json` projects the fields with the same required/optional distinction and digest constraint. | Test |
| FR-010-AC-3 | The FR entry in `mappings.yaml` maps `externalSource` from `external_source` using the `frontmatter` kind and `lossless: false`; its local `provenance` mapping remains unchanged. | Test |
| FR-010-AC-4 | The mapping declares `externalSource` from `external_source` separately from `provenance`; its `provenance.digest` source remains `sha256-of-bytes-as-read`. This criterion applies to the declarative mapping, not runtime projection. | Test |
| FR-010-AC-5 | The schema rejects a missing required field, an invalid digest, an invalid timestamp, an impossible calendar date, a leap-second value, or an undeclared field inside a present `external_source`. | Test |

## Dependencies

- **Upstream**: [FR-005](./FR-005-semantic-data-schemas.md), [FR-007](./FR-007-markdown-mappings.md)
- **Downstream**: PLAT-2435 Quoin ReqIF importer and `external_source` upsert contract
