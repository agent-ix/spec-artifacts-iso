---
id: FR-011
title: "Requirement archetypes carry an optional human-assigned safety integrity level with assigner and rationale"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-iso/StR-001"
    type: "satisfies"
  - target: "ix://agent-ix/spec-artifacts-iso/FR-009"
    type: "extends"
  - target: "ix://agent-ix/quire-rs/FR-090"
    type: "depends_on"
---
# FR-011: Requirement archetypes carry an optional human-assigned safety integrity level with assigner and rationale

## Description

The makers of machines, plants and trains rate a safety function by a **safety integrity level** (SIL), from 1 to 4.
The higher the level, the more steps the maker takes. [FR-009](./FR-009-software-safety-class-field.md) gives a
requirement a software safety class with three values, as makers of health software use it. A maker who works with
four levels had to change the module to state one.

The frontmatter schemas of `StR`, `US`, `FR` and `NFR` **SHALL** each declare three more optional properties:

- `safety_integrity_level`, one of `sil-1`, `sil-2`, `sil-3`, `sil-4`, ordered from the lowest to the highest;
- `safety_integrity_level_assigned_by`, the name of the person who assigned the level;
- `safety_integrity_level_rationale`, that person's reason.

A document that carries one of them **SHALL** carry all three. The level is an axis of its own: the module relates it
to neither the class nor the criticality, and a document may state each of them. The module **SHALL NOT** give a
default, and no tool computes a level. It is the level that a person **asks for**; nothing here says that it was
reached.

The manifest **SHALL** declare the field under `traceability.carried_fields`, so that a class policy
([quoin FR-160](ix://agent-ix/quoin/FR-160)) can name it as its `class_field` and say what each level asks for. The
module says nothing about the steps of a level. They are the maker's decision and data.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-011-AC-1 | The frontmatter schemas for `StR`, `US`, `FR` and `NFR` each declare the three optional properties, with the ordered enumeration `sil-1` to `sil-4`, non-empty texts, no default, and each required when another one is there. | Test |
| FR-011-AC-2 | For each of the four archetypes a document with a level, an assigner and a rationale passes strict validation, also beside a software safety class. | Test |
| FR-011-AC-3 | For each archetype an empty level, `sil-9`, `SIL-1`, a level without an assigner or a rationale, an empty assigner or rationale, and an assigner without a level are refused, and the message names the field. | Test |
| FR-011-AC-4 | No template carries any of the three fields. | Test |
| FR-011-AC-5 | The record schemas and `mappings.yaml` carry the three as optional `safetyIntegrityLevel`, `safetyIntegrityLevelAssignedBy` and `safetyIntegrityLevelRationale`, generated from `semantic/main.tsp`. | Test |
| FR-011-AC-6 | The manifest declares a `carried_fields` entry with `name` and `key` `safety_integrity_level` for `StR`, `US`, `FR` and `NFR`. | Test |

## Dependencies

- **Upstream**: [FR-009](./FR-009-software-safety-class-field.md), [quire-rs FR-090](ix://agent-ix/quire-rs/FR-090)
- **Downstream**: [quoin FR-160](ix://agent-ix/quoin/FR-160), a package consumer's report of what each level asks for
