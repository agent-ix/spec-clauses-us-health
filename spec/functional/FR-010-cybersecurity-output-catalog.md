---
id: FR-010
title: Cybersecurity sets reuse declared US output definitions
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-005"
    type: extends
---
# FR-010: Cybersecurity sets reuse declared US output definitions

## Description

The section 524B and FDA guidance sets SHALL use the cybersecurity output
definitions in the US pack catalog so a clause output has one meaning across
sets.

## Behavior

- The US catalog SHALL contain the cybersecurity output rows in
  [the master specification](../spec.md), each naming a producer command that
  exists in the installed toolchain, naming the module whose records the output
  comes from, or identifying the output as customer-provided with no toolchain
  producer.
- The two new sets SHALL declare the kind and description from the shared
  catalog for every output they use.
- The SBOM SHALL use a dedicated `sbom` output so lifecycle fields are explicit
  and do not change the meaning of the existing general-purpose `soup-list`.
- Each SBOM component SHALL include its support status and end-of-support date.
- The `sbom` output SHALL name `quoin evidence record --adapter sbom` and
  the package consumer's `soup report` for the component lifecycle fields. The customer runs the
  SBOM generator.
- The `threat-model` output SHALL name the `spec-objects-security` threat model
  records it is generated from; the `cybersecurity-test-results` output SHALL
  name the `sarif`, `osv-scanner`, `cargo-deny`, and `junit` evidence adapters.
- The `soup-list` output SHALL name the package consumer's `soup report`. The
  `security-risk-records` output SHALL name the `spec-objects-security` module
  whose threat, risk, and control records the customer authors.
- The postmarket vulnerability-management plan and the evidence for
  requirements FDA establishes by regulation under `524B(b)(4)` SHALL be
  customer-provided documents; the toolchain has no producer for them.
- The `security-risk-assessment` output SHALL name the package consumer's `generate --doc
  cybersecurity-risk-assessment`, which renders it from the customer's
  `spec-objects-security` risk and control records, and SHALL accept a
  customer-provided document in its place. The generated document has no risk
  scoring methods, acceptance criteria or method for transferring security
  risks into the safety risk assessment, and the row SHALL say that the
  customer supplies these. The package consumer's command comes from the
  first package consumer release after 0.2.0, not from the installed toolchain.
- The catalog check SHALL compare names, kinds, and descriptions across every
  US set and fail on a conflicting declaration.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-010-AC-1 | Every cybersecurity output referenced by the 524B or FDA guidance tables has a row in the master catalog with its declared kind and description. | Test |
| FR-010-AC-2 | Every cybersecurity set output matches the catalog's kind and description; a conflict fails and names the output and set. | Test |
| FR-010-AC-3 | Every cybersecurity catalog row is in exactly one class: it names a producer command that exists in its installed CLI, it names the module whose records the customer authors, or it is a customer-provided document; except `security-risk-assessment`, whose row names the package consumer's command that renders it from the first package consumer release after 0.2.0, the module records it renders from, and the customer-provided document accepted in its place. No row names an owner ticket. | Test |
| FR-010-AC-4 | The guidance clauses V.A.4 and VII.C.3 use the dedicated `sbom` output, with support status and end-of-support date for every component; they do not use `soup-list` for the SBOM. | Test |

## Dependencies

- Extends [FR-005](./FR-005-pack-wide-output-catalog.md) local output catalog rules.
- Producer capabilities are named in the catalog; the requirements mapping
  work remains in the producer tickets.
