---
id: FR-028
title: The module ships the FDA eSTAR software attachment profile
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-022"
    type: extends
  - target: "ix://agent-ix/quoin/FR-244"
    type: references
---
# FR-028: The module ships the FDA eSTAR software attachment profile

## Description

The module SHALL ship `submissions/us-fda-estar-software.yaml`, a
`submission-profile-v1` profile that follows the attachment slots of the
Software, Cybersecurity and Interoperability part of FDA's eSTAR premarket
template, version 7.1 (2026-09-21), as shown for a submission to FDA. The
non-IVD and IVD templates of that version have the same slots, so one profile
covers both.

## Behavior

- The profile SHALL hold one section per attachment slot shown to an FDA submission, in the order of the form.
- A slot that the form shows only to Health Canada or IMDRF SHALL have no section.
- Each section title SHALL let a reader find the slot by its heading in the form.
- Where a slot's content matches a section of `us-fda-premarket-software`, the section SHALL name the matching clauses and generated documents.
- Every clause named by `us-fda-premarket-software` SHALL be named by at least one section or be listed in the how-to as having no slot, with the reason.
- A section SHALL name a generated document only when the document answers the slot and package consumer 0.2.0 generates it.
- Where a document does not fully answer a slot, or does not print a fact that the form asks for, the section SHALL name what the manufacturer supplies as `clientProvided`.
- The profile SHALL carry clause ids and short slot titles only, and SHALL NOT hold the form's questions.
- The profile SHALL NOT state a documentation level, a cyber-device status, or that any section is satisfied.
- The profile SHALL carry the `contextDecisions` entry of FR-022.
- The how-to `docs/us-fda-estar.md` SHALL state the template version, the slot for each exported document, the attachment file name limit and that no qualified person has checked the map.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-028-AC-1 | Section ids, titles, documents and client items equal the expected slot list, in form order. | Test |
| FR-028-AC-2 | Every clause list names the authority, id and version of a shipped clause set, and only clauses that set declares. | Test |
| FR-028-AC-3 | Every clause of `us-fda-premarket-software` is named here or listed in the how-to as having no slot. | Test |
| FR-028-AC-4 | Every named document is one that package consumer 0.2.0 generates. | Test |
| FR-028-AC-5 | A person fills the eSTAR form once with the exported files and confirms that the form accepts them, that each document answers its slot and that the layout suits. | Inspection |
| FR-028-AC-6 | The profile carries the `contextDecisions` entry of FR-022-AC-6. | Test |

## Dependencies

- **Upstream**: [FR-022](./FR-022-fda-premarket-submission-profile.md), quoin FR-244.
