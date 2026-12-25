---
id: FR-005
title: Reused output names preserve one US pack definition
type: FR
---
# FR-005: Reused output names preserve one US pack definition

## Description

The output catalog in `spec/spec.md` is the local convention for every US set
in this repository, including the M2 Part 820 and premarket device-software
sets. Because the engine stores an output catalog per set, each US set declares
its used subset with the catalog's exact kind and description. The same names
are offered to the EU pack for reuse, but cross-repository consistency is
outside this requirement's enforceable scope.

## Behavior

- The M1 set SHALL use only names in the US catalog.
- A pack test SHALL compare each output's kind and description across all US
  sets in this repository and fail on any conflict.
- The module SHALL NOT add a pack-level catalog field to the engine schema.
- The module SHALL list `producers` in each set's catalog entry for the outputs
  the "US Output Producers" table in [the master specification](../spec.md)
  names, with the kinds that table gives. Quoin resolves an
  `evidenceRefs` entry against this list (quoin FR-211). This module uses only
  the retained family kinds `run`, `scan`, `mock-inspection`,
  `analysis-report`, `scenario` and `customer-artifact`, and
  `repository-record:<type>`, which is not a retained kind: it is a typed record
  of the repository, cited at its commit. The module names no experiment or
  operational `subject.kind`.
- Every expected output of a clause needs its own evidence, so each catalog
  entry SHALL either list `producers` or end its description with a sentence
  that starts with `No accepted evidence:` and states the reason.
- An output SHALL list `customer-artifact` only where the text of this pack
  already says that the customer supplies or owns the document and no command
  makes it. The effect on a clause's discharge SHALL NOT be a reason for the
  decision.
- Typed records in the evaluated repository, the output of a command, and
  evidence of electronic signatures or approvals SHALL NOT list `customer-artifact`. A pointer
  to a document would bypass the check that proves them. No command checks a
  handwritten signature, so its evidence is a customer document.
- `customer-artifact` shows that a named person supplied a described document
  and said where it is kept. It does not show that the content is adequate or
  unchanged.
- A `procedure` output MAY list `customer-artifact`. The entry matters only for
  a clause that also expects a record or a document; a clause whose outputs are
  all procedures stays under [FR-006](./FR-006-customer-owned-obligations.md).
- An output whose text accepts typed records, or a document a command renders
  from them, or customer-supplied evidence, as `ephi-access-control` and
  `security-risk-assessment` do, SHALL list `customer-artifact` for the
  customer-supplied form only; its typed records close no clause, because the
  catalog lists no record type for it.
- An output whose proof is a typed record of the repository SHALL list
  `repository-record:<type>` for each record type that the "US Output Producers"
  table gives. A record of one type does not stand for another.
- An output SHALL list `customer-artifact` exactly when the Customer Documents
  table names it. A change to that table is a decision that a reviewer checks
  against the quoted text.

### Customer Documents

"Pack text" quotes the words that name who supplies the output. "Where" says
where they stand: `catalog` is the description in the US Health-Law Output
Catalog; `README, You supply` is that column of the tables in `README.md`.

| Output | Pack text | Where |
|---|---|---|
| `handwritten-signature-records` | Customer-provided evidence of how each handwritten signature executed to an electronic record shows its details and is linked to its record | catalog |
| `security-measure-review-records` | Customer-provided records of each review of the security measures | catalog |
| `security-evaluation-report` | Customer-provided report of the periodic technical and nontechnical evaluation | catalog |
| `hardware-media-movement-records` | Customer-provided records of the movements of hardware and electronic media | catalog |
| `business-associate-contract` | Customer-provided business associate contract or other arrangement | catalog |
| `access-control` | Access-control settings | README, You supply |
| `additional-cybersecurity-requirement-records` | Customer-provided evidence of compliance with cybersecurity requirements FDA establishes by regulation under 524B(b)(4) | catalog |
| `advisory-notice-records` | Customer-provided records of advisory notices and related actions | catalog |
| `complaint-records` | Customer-provided complaint intake, evaluation, investigation, and response records | catalog |
| `configuration-management-plan` | the maintenance plan is always a customer-provided document | catalog |
| `device-identification-record` | Customer-provided device identity and UDI assignment records | catalog |
| `documentation-level-decision` | Customer-provided statement of the chosen documentation level (basic or enhanced) and the reasons for the choice | catalog |
| `ephi-access-control` | customer-supplied evidence | catalog |
| `fda-certification-record` | Evidence that the certification was submitted to FDA | README, You supply |
| `labeling-inspection-records` | Customer-provided labeling and packaging inspection records | catalog |
| `quality-management-system-documentation` | Customer-provided documentation of the manufacturer's quality management system | catalog |
| `regulatory-report-records` | Customer-provided records of reports to regulatory authorities | catalog |
| `security-incident-records` | Customer-provided records of security incidents: what happened, the response, the harm reduced, and the outcome | catalog |
| `security-risk-assessment` | or it is a customer-provided document | catalog |
| `service-records` | Customer-provided device servicing records | catalog |
| `software-description` | Customer-provided software function, input, output, and platform description | catalog |
| `software-design` | Customer-provided software design specification | catalog |
| `system-validation` | System validation evidence | README, You supply |
| `traceability-records` | Customer-provided traceability procedures and device or batch records | catalog |
| `training-record` | Customer-owned training record | catalog |
| `vulnerability-management-plan` | Customer-provided postmarket vulnerability monitoring, patching, and coordinated vulnerability disclosure plan | catalog |
| `written-procedure` | Customer-owned written procedure | catalog |

### Record Types Not Accepted

A producer entry names a record type and no condition on the record. The module
that declares each type below ships an authoring skeleton or example that is
already a valid record. Without an edit it would close a clause.

| Record type | Module that declares it |
|---|---|
| `vulnerability_management_plan` | `spec-objects-security` |

- No output SHALL list `repository-record:<type>` for a type of this table, and the
  description of an output that such a record could show SHALL say that the record
  is not accepted yet.
- A type leaves this table when the unedited skeleton and example of its module
  fail validation of the type, a filled record passes it when the file is
  validated alone, and this module requires that version of the declaring module.

The table does not hold every type with this defect. The unedited skeletons of
these accepted types are also valid records:
`FR`, `NFR`, `StR`, `ADR`, `part`, `port`, `connection`, `allocation`,
`hazard`, `failure_mode`, `threat`, `risk`, `control` and `audit_event`.
Outputs still list them. Until the program that reads a record refuses an
unedited skeleton, a person must check each cited record of these types.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-005-AC-1 | A catalog test finds exactly the names listed in `spec/spec.md`, with the stated kind and description; it confirms that the first ten entries are the M1 catalog entries. | Test |
| FR-005-AC-2 | A test over every US set in this repository fails when two declarations of one output name differ in kind or description. | Test |
| FR-005-AC-3 | A fixture US set that reuses a catalog name with its declared kind and description passes the catalog test. | Test |
| FR-005-AC-4 | The module schema defines no pack-level output catalog field. | Test |
| FR-005-AC-5 | Every kind in the US Output Producers table and in the `producers` of every set is one of `run`, `scan`, `mock-inspection`, `analysis-report`, `scenario`, `customer-artifact`, or `repository-record:<type>` with `<type>` one of `FR`, `NFR`, `StR`, `part`, `port`, `connection`, `allocation`, `ADR`, `hazard`, `failure_mode`, `threat`, `risk`, `control`, `audit_event`; a misspelled kind or type fails even when the table and the sets agree on it. | Test |
| FR-005-AC-6 | Each set's catalog entry for an output in the "US Output Producers" table carries the `producers` that table lists. | Test |
| FR-005-AC-7 | Every expected output of every clause, and every catalog entry in `spec/spec.md` whether or not a set uses it, lists at least one producer or states a reason after `No accepted evidence:`; no entry does both. | Test |
| FR-005-AC-8 | The outputs that list `customer-artifact` in the sets or in `spec/spec.md` are exactly those of the Customer Documents table, and each quoted text stands where the row says; a copy of the data that adds the kind to any other output fails. | Test |
| FR-005-AC-9 | For each type of the Record Types Not Accepted table, no output of any clause set lists the type, so neither its skeleton nor a filled record is evidence, while the customer document still is; the check reports a copy in which an output lists it. | Test |

## Dependencies

- Defines the catalog for later US sets, including M2; the EU pack may adopt the same names in its own specification.
