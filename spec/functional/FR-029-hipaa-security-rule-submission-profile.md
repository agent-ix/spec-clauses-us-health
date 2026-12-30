---
id: FR-029
title: The module ships the HIPAA Security Rule submission profile
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-012"
    type: extends
  - target: "ix://agent-ix/spec-clauses-us-health/FR-005"
    type: extends
  - target: "ix://agent-ix/quoin/FR-244"
    type: references
---
# FR-029: The module ships the HIPAA Security Rule submission profile

## Description

The module SHALL ship `submissions/us-hhs-hipaa-security-rule.yaml`, a
`submission-profile-v1` profile that lays out the documentation of the HIPAA
Security Rule. The rule asks a covered entity and a business associate to keep
policies, procedures and records. It names no form for them, so the profile
follows the standards of 45 CFR Part 164 Subpart C.

## Behavior

- The profile SHALL name every clause of `us-hhs/45-cfr-164-subpart-c@2026-12-21`
  in exactly one section and SHALL NOT name an undeclared clause.
- The clauses of one section SHALL share one applicability rule, so that a
  section applies as a whole or not at all.
- The documents of a section SHALL follow from the expected outputs of its
  clauses:

| Expected output | Generated document |
|---|---|
| `security-controls` | `security-controls` |
| `audit-logging` | `security-controls` |
| `health-data-flows` | `security-controls` |
| `ephi-access-control` | `security-controls` |
| `security-risk-records` | `cybersecurity-risk-assessment` |
| `security-incident-records` | `incidents` |

- The client-provided items of a section SHALL be exactly the outputs of its
  clauses that accept `customer-artifact` ([FR-005](./FR-005-pack-wide-output-catalog.md)).
- The last section SHALL name the requirements mapping matrix and no clause. It
  shows the state of each clause and the recorded decision for an addressable
  specification that is not carried out as written.
- The profile SHALL NOT assign applicability, ship a confirmation of an item, or
  state that a clause is satisfied.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-029-AC-1 | Every clause of the HIPAA set appears in exactly one section, and no undeclared clause appears. A copy that loses, repeats or invents a clause is refused. | Test |
| FR-029-AC-2 | The documents and the items of each section are those that its clauses' expected outputs give. A copy that loses a document or an item is refused. | Test |
| FR-029-AC-3 | The clauses of each section have the same applicability rule. | Test |
| FR-029-AC-4 | The profile holds no confirmation, no decision and no applicability, and its description says that it does not decide compliance. | Test |
| FR-029-AC-5 | The package consumer writes the package. For a covered entity with a contract, the sections for a clearinghouse, another arrangement and subcontractors do not apply and the others do. | Test |

## Dependencies

- **Upstream**: [FR-012](./FR-012-hipaa-security-rule-clause-set.md), [FR-005](./FR-005-pack-wide-output-catalog.md), and Quoin FR-244.
