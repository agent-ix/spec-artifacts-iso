---
id: FR-001
title: "Verify checksums on artifact import"
type: FR
criticality: high
software_safety_class: class-1
software_safety_class_assigned_by: Ada Example
software_safety_class_rationale: A missed digest mismatch lets a tampered artifact reach the operator.
safety_integrity_level: sil-1
safety_integrity_level_assigned_by: Ada Example
safety_integrity_level_rationale: The hazard analysis of the example asks for it.
relationships:
  - target: "ix://agent-ix/example/US-001"
    type: "satisfies"
---
# FR-001: Verify checksums on artifact import

## Description

The system SHALL verify the SHA-256 checksum of every imported artifact before
persisting it, rejecting any artifact whose computed digest does not match the
declared digest.

## Inputs

- Imported artifact bytes
- Declared SHA-256 digest from the import manifest

## Outputs

- Accepted artifact persisted to the store
- Rejection error carrying the declared/computed digest pair

## Behavior

- The system SHALL compute the SHA-256 digest of the artifact bytes on import.
- The system SHALL reject the artifact when the computed digest differs from the
  declared digest.
- The system SHALL persist the artifact only after a successful digest match.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-001-CON-1 | Digest computation SHALL use SHA-256 only | Security | Integration Test |

## Invariants

Each invariant is one `### <clauseId>` subsection holding exactly one ```ocl
fence. `clauseId` is an Identifier — letters, digits and underscores, never a
leading digit — unique within the document.

### digest_matches_declared

```ocl
context Artifact
inv digest_matches_declared:
  self.persisted implies self.computedDigest = self.declaredDigest
```

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-001-AC-1 | Given a matching digest, the artifact is persisted | Test |
| FR-001-AC-2 | Given a mismatched digest, the import is rejected | Inspection |

## Dependencies

- **Upstream**: [US-001](../usecase/US-001-artifact-import.md) artifact import
- **Downstream**: [IT-001](../integration/IT-001-checksum-rejection.md) checksum rejection coverage
