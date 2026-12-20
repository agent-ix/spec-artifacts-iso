---
id: NFR-002
title: "Import digest overhead"
type: NFR
quality_attribute: performance_efficiency
relationships:
  - target: "ix://agent-ix/example/FR-001"
    type: "constrains"
---
# NFR-002: Import digest overhead

## Statement

The system SHALL add no more than 5 ms at p95 to an import for computing and
comparing the SHA-256 digest of a 10 MiB artifact.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Digest overhead p95 | 2 ms | 5 ms | Load Benchmark |

## Verification

A benchmark imports 10 MiB artifacts with and without digest verification and
compares the p95 latencies.
