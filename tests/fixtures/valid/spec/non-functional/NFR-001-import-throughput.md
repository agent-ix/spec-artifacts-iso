---
id: NFR-001
title: "Import throughput under sustained load"
type: NFR
criticality: medium
software_safety_class: class-2
software_safety_class_assigned_by: Ada Example
software_safety_class_rationale: A stalled import delays a safety-relevant release.
safety_integrity_level: sil-2
safety_integrity_level_assigned_by: Ada Example
safety_integrity_level_rationale: The hazard analysis of the example asks for it.
quality_attribute: performance_efficiency
relationships:
  - target: "ix://agent-ix/example/FR-001"
    type: "constrains"
  - target: "ix://agent-ix/spec-objects-safety/HAZ-001"
    type: "mitigates"
  - target: "ix://agent-ix/spec-objects-safety/CTRL-001"
    type: "verifies_implementation"
  - target: "ix://agent-ix/spec-objects-safety/CTRL-001"
    type: "verifies_effectiveness"
---
# NFR-001: Import throughput under sustained load

## Statement

The system SHALL sustain at least 500 artifact imports per second at p95 latency
under or equal to 200 ms during a 10-minute sustained-load window.

## Scope

- Applies to: the artifact import ingestion path.
- Operational context: steady-state production load with warm caches.

## Rationale

Ingestion is on the critical path for downstream indexing; sustained throughput
bounds the end-to-end freshness SLA committed to consumers.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Import throughput | 600 imports/s | 500 imports/s | Load Benchmark |
| Import p95 latency | 120 ms | 200 ms | Load Benchmark |

## Verification

A repeatable load benchmark drives the ingestion path for 10 minutes and asserts
the measured throughput and p95 latency stay within threshold.

## Acceptance Criteria


| ID | Criteria | Verification |
|----|----------|--------------|
| NFR-001-AC-1 | Every benchmark evidence artifact is stored under the packet directory that owns the measurement it supports. | Inspection |

## Dependencies

- **Upstream**: [FR-001](../functional/FR-001-verify-checksums.md) checksum verification on import
- **Downstream**: capacity-planning runbook
