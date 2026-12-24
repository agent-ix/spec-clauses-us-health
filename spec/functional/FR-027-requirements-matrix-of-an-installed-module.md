---
id: FR-027
title: The requirements matrix shows only what the evidence supports
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-006"
    type: extends
  - target: "ix://agent-ix/spec-clauses-us-health/FR-019"
    type: extends
---
# FR-027: The requirements matrix shows only what the evidence supports

## Description

A customer installs this module, records evidence and prints the requirements
matrix. The package consumer, the program that reads the profiles and prints
the matrix, decides what it shows; the clause sets decide which evidence a
clause accepts. The two are tested together.

## Behavior

- The tests SHALL install the module with `quoin module install`, record
  evidence with Quoin, evaluate the sets with Quire and print the matrix with
  the package consumer.
- `make test-package` SHALL run them. It SHALL name the variable that is not
  set and SHALL print the version of each program. `make test` SHALL NOT need
  the programs.
- The person who releases the module SHALL run `make test-package` before the
  tag, with the current versions of the three programs.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-027-AC-1 | For each of the six sets, with evidence for one clause, the matrix has one row for every clause of the set and no other row: the clause with evidence names it and is `attested` when the evidence is a customer document, whose content nobody has judged, or `compliant` when it is a recorded run with a good result, every other binding clause is `undischarged`, every clause that does not bind is `not_applicable`, and every unresolved clause is `undetermined`. | Test |
| FR-027-AC-2 | An addressable clause without a decision is `undischarged`. With an `accepted_risk` decision it is `tailored`, and the row shows the rationale and the reference of the approval. | Test |
| FR-027-AC-3 | A fact that names evidence that is not in the store is refused, with the clause and the reference in the message. When a stored record is removed, its clause is `undischarged` again. | Test |
| FR-027-AC-4 | A clause that asks for two outputs stays `undischarged` with one document. | Test |
| FR-027-AC-5 | A document alone does not cover a clause that asks only for a written procedure; a `delegated` decision does, and the row shows its rationale and the reference of the approval. | Test |
| FR-027-AC-6 | The matrix of the installed module lists the six sets in byte order, each with the number of rows of its clause set, and two runs print the same bytes. | Test |

## Dependencies

- **Upstream**: [FR-006](./FR-006-customer-owned-obligations.md),
  [FR-019](./FR-019-m2-corpus-discharge.md),
  [FR-020](./FR-020-m3-cybersecurity-corpus-discharge.md) and
  [FR-021](./FR-021-m4-corpus-discharge.md).
