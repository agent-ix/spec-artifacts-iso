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

An FR SHALL accept omission of the `external_source` object. Where an FR has an
`external_source` object, the object SHALL contain:

- `sourceNamespace`: a non-empty source namespace that distinguishes the ALM
  instance and project, or a configured namespace for a direct ReqIF source;
- `itemId`: the source-native item identifier, or the configured ReqIF
  SpecObject identifier when no native identifier is supplied;
- `revision`: a non-empty opaque source revision token, or the canonical digest
  of the mapped item when the source supplies no revision;
- `pulledAt`: a calendar-valid timestamp in RFC 3339 form with an explicit timezone;
- `digest`: a `sha256:<64 lowercase hexadecimal digits>` digest of the
  canonical mapped source item.

`lastChanged` MAY carry the source item's calendar-valid RFC 3339 update timestamp when the
source supplies one. It is not a substitute for `revision`. The importer
reports an unversioned source when `revision` is the canonical digest fallback;
it does not infer revision ordering from a timestamp.

The source digest describes the mapped source item. It SHALL remain distinct
from `provenance.digest`, which describes the bytes of the local Markdown
document. An FR that has no `external_source` remains valid and its record SHALL
omit `externalSource`. The object is optional and SHALL NOT receive a default.
When present, it SHALL reject unknown fields and missing required fields, and SHALL reject timestamps that do not
represent a valid calendar date and time.

The frontmatter schemas, the `FR` semantic model, and the `FR` entry in
`mappings.yaml` SHALL agree: the `external_source` frontmatter object maps to
the optional `externalSource` record property. The mapping SHALL declare it as
lossy frontmatter, separately from the local `provenance` mapping.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-010-AC-1 | The FR frontmatter schema declares optional, non-defaulted `external_source`; when present, its schema is closed and requires non-empty `sourceNamespace`, `itemId`, revision, calendar-valid RFC 3339 `pulledAt`, and a SHA-256 digest, with optional calendar-valid RFC 3339 `lastChanged`. | Test |
| FR-010-AC-2 | TypeSpec declares `FR.externalSource?` with the matching closed semantic object, and generated `FR.json` projects the fields with the same required/optional distinction and digest constraint. | Test |
| FR-010-AC-3 | The FR entry in `mappings.yaml` maps `externalSource` from `external_source` using the `frontmatter` kind and `lossless: false`; its local `provenance` mapping remains unchanged. | Test |
| FR-010-AC-4 | The mapping leaves an absent `external_source` optional, and the external snapshot digest is carried under `externalSource.digest` separately from the local document digest under `provenance.digest`. Neither digest overwrites or aliases the other. | Test |
| FR-010-AC-5 | A present object missing a required field, with an invalid digest, an invalid timestamp, an impossible calendar date, or an undeclared field fails FR frontmatter validation. | Test |

## Dependencies

- **Upstream**: [FR-005](./FR-005-semantic-data-schemas.md), [FR-007](./FR-007-markdown-mappings.md)
- **Downstream**: PLAT-2435 Quoin ReqIF importer and `external_source` upsert contract
