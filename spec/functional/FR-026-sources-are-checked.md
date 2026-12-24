---
id: FR-026
title: The clause sets are checked against the text of their sources
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-003"
    type: extends
  - target: "ix://agent-ix/spec-clauses-us-health/FR-012"
    type: extends
  - target: "ix://agent-ix/spec-clauses-us-health/FR-014"
    type: extends
---
# FR-026: The clause sets are checked against the text of their sources

## Description

A clause points a customer to a paragraph of a regulation. When the summary
belongs to another paragraph, or a specification that is "Required" is shown as
"Addressable", the customer records evidence for the wrong duty. The repository
therefore stores the text of 21 CFR Parts 11 and 820 and of 45 CFR Part 164
Subpart C as the eCFR publishes it, and compares the three sets with it.

## Behavior

- `tests/fixtures/ecfr/` SHALL hold the unchanged eCFR files, with the address
  and the dates of each.
- The set of 21 CFR Part 11 SHALL have one clause for each paragraph of
  §§ 11.10 to 11.300 one level below the section, and one for each of § 11.30
  and § 11.70. §§ 11.50(a), 11.50(b) and 11.70 SHALL each have a second clause,
  suffixed `-handwritten`, for handwritten signatures executed to electronic
  records: 28 clauses in all.
- The set of 21 CFR Part 820 SHALL have one clause for each paragraph of
  §§ 820.10, 820.35 and 820.45 one level below the section, and for each
  paragraph of § 820.10(b). It SHALL NOT have one for § 820.10(e), on
  enforcement, or for § 820.35(d), which permits a marking.
- The HIPAA set SHALL have one clause for each standard and each implementation
  specification of §§ 164.308, 164.310, 164.312, 164.314(a) and 164.316, and
  one clause, `164.308(b)`, for § 164.308(b)(1) and (2), and one for the
  maintenance duty of § 164.306(e).
- The `implementation` style of a HIPAA clause SHALL be the word in the heading
  of the paragraph or of the nearest paragraph above it. A paragraph without
  either word is a standard and SHALL be `required`.
- `tests/fixtures/source-text/` SHALL hold, for each clause, a quote of its
  paragraph and the words that a summary of that paragraph must have. A person
  other than the author SHALL compare each quote with its summary.
- `tests/fixtures/sources.tsv` SHALL hold the reviewed title, identifier,
  address and versions of the source of every set.
- No two clauses of one set SHALL carry the same text, in any of the six sets.
  A text that two clauses share states the duty of at most one of them.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-026-AC-1 | The clause IDs of the three regulation sets equal the paragraphs that the stored text gives by the rules above. | Test |
| FR-026-AC-2 | The `implementation` style of every HIPAA clause equals the word in the stored text; changing the style of any one clause is refused. | Test |
| FR-026-AC-3 | The quote beside every clause stands in the paragraph of that clause and in no other paragraph that has a clause. | Test |
| FR-026-AC-4 | Every summary has the words of its own paragraph. Exchanging the summaries of any two clauses of a set is refused. | Test |
| FR-026-AC-5 | The version, source title, identifier and address of each of the six sets equal the reviewed list, and this specification names the same version; a change to any one of them is refused. | Test |
| FR-026-AC-6 | No two clauses of any of the six sets carry the same text; giving one clause the text of another clause of its set is refused. | Test |

## Dependencies

- The eCFR text is a work of the United States Government. The addresses and
  dates are in `tests/fixtures/ecfr/README.md`.
