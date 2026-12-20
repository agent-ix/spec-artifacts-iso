---
id: TC-001
title: "Reject artifact with mismatched digest"
type: TC
relationships:
  - target: "ix://agent-ix/example/FR-001"
    type: "verifies"
  - target: "ix://agent-ix/spec-objects-safety/CTRL-001"
    type: "verifies_implementation"
  - target: "ix://agent-ix/spec-objects-safety/CTRL-001"
    type: "verifies_effectiveness"
  - target: "ix://agent-ix/example/StR-001"
    type: "blocks"
---
# TC-001: Reject artifact with mismatched digest

## Description

Verify that importing an artifact whose declared digest differs from the digest
computed over its bytes is rejected and leaves the artifact store unchanged.

## Test Procedure

With the import service running and the store empty, submit an artifact whose
declared SHA-256 digest does not match its bytes to the import endpoint, then
query the store for the submitted artifact's identifier.

## Expected Results

The request is rejected with a digest-mismatch error reporting both the declared
and computed digests, and the store contains no artifact for the submitted
identifier.
