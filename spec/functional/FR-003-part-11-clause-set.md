---
id: FR-003
title: The M1 set contains mandatory clauses for the listed CFR paragraphs
type: FR
---
# FR-003: The M1 set contains mandatory clauses for the listed CFR paragraphs

## Description

The Part 11 set uses authority `us-fda`, ID `21-cfr-11`, and version
`2026-12-21`, matching the eCFR Title 21 “up to date as of” date read for this
specification. Its source metadata names and cites 21 CFR Part 11. A later
snapshot is a new version; `quire clauses diff` compares versions.

## Behavior

- The set SHALL contain exactly the 28 clause IDs in the Part 11 clause table
  in `spec/spec.md`; sections 11.1–11.3 are excluded. §§ 11.50(a), 11.50(b),
  and 11.70 each have a second clause, suffixed `-handwritten`, for handwritten
  signatures executed to electronic records.
- Every clause SHALL have force `mandatory` and at least one expected output
  from the shared catalog.
- Clause summaries and titles SHALL be original wording.
- `tests/comparison/us-fda-21-cfr-11-2026-12-21.tsv` SHALL record, for every
  clause, the comparison with the eCFR text: the force, the condition under
  which the paragraph binds, the result, and what was corrected.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-003-AC-1 | The set identity is exactly `us-fda/21-cfr-11@2026-12-21`, with the stated Part 11 source title, identifier, and official eCFR URL. | Test |
| FR-003-AC-2 | The clause ID list equals the 28 IDs in the normative clause table; no 11.1–11.3 entries appear. | Test |
| FR-003-AC-3 | Every listed clause is mandatory and names at least one catalog output; clause-set validation succeeds. | Test |
| FR-003-AC-4 | A clause naming an output absent from its output catalog fails validation and identifies the clause. | Test |
| FR-003-AC-5 | Clause `11.100(c)` names `fda-certification-record`, whose catalog kind is `record`. | Test |
| FR-003-AC-6 | The recorded comparison names the version of the set and exactly its clause IDs, in the order of the set, each with the force of the clause. | Test |

## Dependencies

- Uses `quire-rs` FR-073 and FR-083.
