---
id: FR-024
title: The module ships the QMSR design and release submission profile
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-014"
    type: extends
  - target: "ix://agent-ix/spec-clauses-us-health/FR-018"
    type: extends
  - target: "ix://agent-ix/quoin/FR-244"
    type: references
---
# FR-024: The module ships the QMSR design and release submission profile

## Description

The module SHALL ship `submissions/us-fda-qmsr-design-release.yaml`, a Quoin
`submission-profile-v1` profile for QMSR quality-system, design, and release
evidence. It maps every clause in `us-fda/21-cfr-820@2026-11-12` to generated
package documents where available and otherwise to client-provided evidence.

## Behavior

- The profile SHALL name every clause of the 21 CFR 820 set exactly once and
  SHALL NOT name undeclared clauses.
- Each section SHALL name a generated package document or a client-provided
  item matching the expected outputs in the master specification.
- The profile SHALL NOT assign applicability or state that a clause is
  satisfied; applicability comes from the repository's source-profile context.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-024-AC-1 | Every declared 21 CFR 820 clause appears exactly once in the profile, and no undeclared clause appears. | Test |
| FR-024-AC-2 | Each clause section maps an expected output to a generated package document or an explicitly client-provided item. | Test |
| FR-024-AC-3 | The profile does not set applicability or assert satisfaction. | Test |

## Dependencies

- **Upstream**: [FR-014](./FR-014-part-820-quality-management-system-clause-set.md), [FR-018](./FR-018-m2-output-producer-mapping.md), and Quoin FR-244.
