---
id: FR-012
title: The M4 set describes the HIPAA Security Rule safeguards
type: FR
---
# FR-012: The M4 set describes the HIPAA Security Rule safeguards

## Description

The M4 clause set identifies 45 CFR Part 164 Subpart C using authority
`us-hhs`, ID `45-cfr-164-subpart-c`, and the eCFR snapshot version date
`2026-12-21`. The specification's clause table is normative for clause IDs,
standard/specification type, required/addressable style, role applicability,
and output names. The table includes each standard and each implementation
specification in §§ 164.308, 164.310, 164.312, 164.314(a), and 164.316. It
excludes § 164.314(b), which is specific to group health plans and is not
represented by the set's covered-entity and business-associate roles. Clause
titles and summaries use original concise wording from public eCFR citations.
The maintenance duty of § 164.306(e) is a clause. The other definitions and
general rules in §§ 164.302 to 164.306 and the compliance dates in § 164.318
are not clauses.

`tests/comparison/us-hhs-45-cfr-164-subpart-c-2026-12-21.tsv` records the
comparison of every clause with the eCFR text: its subject, its style, who is
bound, whether it asks for procedures, the words that state its duty, the
result, and what was corrected or remains open.

## Behavior

- The M4 set SHALL use identity `us-hhs/45-cfr-164-subpart-c@2026-12-21` and
  source metadata SHALL cite the official eCFR snapshot linked in
  `spec/spec.md`.
- Every standard and implementation specification in the normative clause
  table SHALL have exactly one clause with force `mandatory` and at least one
  expected output declared in that set's output catalog.
- Each clause title SHALL name the subject of the clause in original words, as
  the recorded comparison states it.
- The set SHALL NOT contain two clauses with the same title.
- Each clause summary SHALL contain the duty words that the recorded comparison
  gives for its ID.
- A clause summary SHALL NOT contain all the duty words of another ID.
- A clause summary SHALL state every element of the duty in its paragraph.
- A clause summary SHALL NOT add a limit that the paragraph does not have.
- The update notes of the set in `README.md` SHALL name every clause that the
  recorded comparison marks `corrected` or `open`.
- Every listed clause SHALL use the style in the normative table. A standard
  with no implementation specification SHALL use style `required`.
- Each clause SHALL encode the table's value in
  `styles.implementation` as `required` or `addressable`; standards without an
  implementation specification SHALL carry `styles.implementation: required`.
- For an `addressable` implementation specification, the pack's
  reference-corpus `direct` fact SHALL represent implementation as written.
  An alternate discharge in the pack's reference corpus SHALL use a
  human-authored `accepted_risk` disposition with non-empty rationale and a
  named person in `approvalRef`; the generated RMM SHALL preserve the decision,
  rationale, and approver in its tailoring columns. Customer-owned clauses are
  governed by [FR-006](./FR-006-customer-owned-obligations.md).
- Quoin's generic disposition contract is defined by
  [FR-046](ix://agent-ix/quoin/FR-046). This pack SHALL NOT require Quoin to
  reject a generic disposition solely because the clause key is classified as
  addressable in this pack's table.
- The set SHALL map access-control and audit-control clauses to outputs about
  the customer's ePHI system, not the development repository: it SHALL NOT use
  the repository-oriented `access-control` or `audit-trail` outputs, SHALL list
  `ephi-access-control` for exactly the clauses in the normative table that
  show it, and SHALL use `audit-logging` for audit controls.
- Every clause whose paragraph asks for procedures SHALL list
  `written-procedure`.
- The clause for § 164.308(a)(6)(ii) SHALL list `security-incident-records`,
  because the paragraph asks for the response to incidents and its
  documentation.
- The set SHALL list `audit-logging` only for the clauses that ask for activity
  records: §§ 164.308(a)(1)(ii)(D), 164.308(a)(5)(ii)(C), and 164.312(b).
- The set SHALL declare unordered `hipaa_role` values `covered_entity` and
  `business_associate`; each § 164.314(a)(2) clause SHALL use the applicability
  shown in the normative table.
- The set SHALL declare `clearinghouse_in_larger_organization` with values `yes`
  and `no`. § 164.308(a)(4)(ii)(A) SHALL bind only when it is `yes`, for either
  role, because the paragraph binds a health care clearinghouse that is part of
  a larger organization.
- The set SHALL declare `business_associate_arrangement` with values `contract`
  and `other_arrangement`. § 164.314(a)(2)(ii) SHALL bind only a covered entity
  whose answer is `other_arrangement`. § 164.314(a)(2)(i), the terms of the
  contract, SHALL bind a business associate, and a covered entity only when its
  answer is `contract`. Another arrangement is not held to those terms: between
  governmental entities it has to accomplish their objectives
  (§ 164.504(e)(3)(i)), and for an associate that acts under a legal mandate the
  covered entity has to attempt the assurances in good faith and document a
  failure (§ 164.504(e)(3)(ii)), and a limited data set disclosed for health
  care operations needs a data use agreement (§ 164.504(e)(3)(iv)).
  § 164.314(a)(2)(ii) covers all three.
  One evaluation describes one arrangement.
- § 164.310(d)(2)(iii) SHALL list `hardware-media-movement-records`, because the
  paragraph asks for a record of movements.
- § 164.306(e) SHALL list `security-measure-review-records`, § 164.308(a)(8)
  SHALL list `security-evaluation-report`, and §§ 164.308(b), 164.308(b)(3) and
  each clause of § 164.314(a) SHALL list `business-associate-contract`, because
  the document that shows the duty is a review record, a report or a contract,
  not a procedure.
- The set SHALL NOT derive, select, or generate an addressable disposition.
  Applicability and output evaluation SHALL NOT count as approval or
  acceptance of risk.
- Clause content SHALL use original concise summaries of the public eCFR
  source. It SHALL NOT reproduce or paraphrase licensed standards.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-012-AC-1 | The M4 set identity and source metadata match `us-hhs/45-cfr-164-subpart-c@2026-12-21` and the official eCFR snapshot; source rights metadata records public US federal regulation and original text. | Test |
| FR-012-AC-2 | The set clause ID list exactly matches every row in the normative HIPAA Security Rule table, including standards `164.308(a)(1)(i)`, `164.308(a)(3)(i)`, `164.308(a)(4)(i)`, `164.308(a)(5)(i)`, `164.308(a)(6)(i)`, and `164.308(a)(7)(i)`; every clause has force `mandatory`, an expected output in its output catalog, and the specified style. | Test |
| FR-012-AC-3 | The set declares exactly `covered_entity` and `business_associate` as `hipaa_role` values; § 164.314(a)(2)(ii) resolves only for covered entities with another arrangement, § 164.314(a)(2)(iii) only for business associates, (a)(2)(i) applies to business associates and to covered entities with a contract, and the other clauses apply to both roles. | Test |
| FR-012-AC-4 | The reference-corpus direct fact discharges an addressable clause as implemented as written; each alternate addressable fact in the corpus uses a human `accepted_risk` disposition, non-empty rationale, and named `approvalRef`. Quoin records this valid fact; this criterion does not require the generic parser to infer a pack-specific style from the clause key. | Test |
| FR-012-AC-5 | For an addressable clause with an `accepted_risk` disposition, the generated RMM preserves the decision and exposes its rationale and approver in tailoring columns; missing disposition remains unresolved, and no evaluation path generates a disposition. | Test |
| FR-012-AC-6 | No clause summary or packaged source reproduces or paraphrases text from a paywalled standard; the set declares `rights.text: original` and a public-law source basis. | Analysis |
| FR-012-AC-7 | No HIPAA clause lists `access-control` or `audit-trail`; § 164.312(b) lists only `audit-logging`; exactly the clauses the normative table marks list `ephi-access-control` (§§ 164.308(a)(3)(ii)(C), (a)(4)(i), (a)(4)(ii)(A)-(C), (a)(5)(ii)(D), 164.312(a)(1), (a)(2)(i)-(iii) and (d)); § 164.310(a)(2)(iii) does not, and § 164.312(a)(2)(iv) lists only `security-controls`. | Test |
| FR-012-AC-8 | The recorded comparison names the version of the set and exactly its clause IDs, in the order of the set. Every clause title equals the subject recorded for its ID, and no subject occurs twice. | Test |
| FR-012-AC-9 | Every clause summary contains the duty words recorded for its ID. No summary contains all the duty words of another ID, so any two exchanged summaries fail. | Test |
| FR-012-AC-10 | The style and the role applicability of every clause equal the style and the bound party recorded for its ID. | Test |
| FR-012-AC-11 | Every clause that the recorded comparison marks as asking for procedures lists `written-procedure`; § 164.308(a)(6)(ii) lists `security-incident-records`; and `audit-logging` is listed for exactly §§ 164.308(a)(1)(ii)(D), 164.308(a)(5)(ii)(C), and 164.312(b). | Test |
| FR-012-AC-12 | The section for this set version under "Check when you update" in `README.md` names the ID of every clause that the recorded comparison marks `corrected` or `open`. | Test |
| FR-012-AC-13 | § 164.308(a)(4)(ii)(A) is binding with `clearinghouse_in_larger_organization=yes`, not_binding with `no`, and unresolved without it, for either role. § 164.314(a)(2)(i) is binding for a business associate and for a covered entity with `business_associate_arrangement=contract`, not_binding for a covered entity with `other_arrangement`, and unresolved for a covered entity that states no arrangement. § 164.314(a)(2)(ii) is binding for a covered entity with `business_associate_arrangement=other_arrangement`, not_binding with `contract` and for a business associate, and unresolved for a covered entity that states no arrangement. | Test |
| FR-012-AC-14 | § 164.310(d)(2)(iii) lists `hardware-media-movement-records`, § 164.306(e) lists `security-measure-review-records`, § 164.308(a)(8) lists `security-evaluation-report`, and §§ 164.308(b), 164.308(b)(3), 164.314(a)(1) and 164.314(a)(2)(i) to (iii) list `business-associate-contract`, each as their only output. | Test |

## Dependencies

- The set extends the clause-set, rights, applicability, and RMM contracts
  specified for [FR-003](./FR-003-part-11-clause-set.md), [FR-002](./FR-002-rights-metadata-is-truthful-and-publishable.md), and [FR-004](./FR-004-applicability.md).
