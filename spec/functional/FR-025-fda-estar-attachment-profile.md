---
id: FR-025
title: The module ships the FDA eSTAR software attachment profile
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-022"
    type: extends
  - target: "ix://agent-ix/quoin/FR-244"
    type: references
---
# FR-025: The module ships the FDA eSTAR software attachment profile

## Description

The module SHALL ship `submissions/us-fda-estar-software.yaml`, a
`submission-profile-v1` profile that follows the attachment slots of the
Software, Cybersecurity and Interoperability part of FDA's eSTAR premarket
template, version 7.1 (2026-09-21), as shown for a submission to FDA. The
non-IVD and IVD templates of that version have the same slots, so one profile
covers both.

## Behavior

- The profile SHALL hold one section per attachment slot, in the order of the form.
- Each section title SHALL let a reader find the slot by its heading in the form.
- Where a slot's content matches a section of `us-fda-premarket-software`, the section SHALL name the matching clauses and dossier documents.
- Every clause named by `us-fda-premarket-software` SHALL be named by at least one section or be listed in the how-to as having no slot, with the reason.
- A section SHALL name a dossier document only when the document answers the slot and Dossier 0.2.0 generates it.
- Where a document does not fully answer a slot, the section SHALL name what the manufacturer supplies as `clientProvided`.
- The profile SHALL carry clause ids and short slot titles only, and SHALL NOT hold the form's questions.
- The profile SHALL NOT state a documentation level, a cyber-device status, or that any section is satisfied.
- The profile SHALL carry the `contextDecisions` entry of FR-022.
- The how-to `docs/us-fda-estar.md` SHALL state the template version, the slot for each exported document, the attachment file name limit and that no qualified person has checked the map.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-025-AC-1 | Section ids are unique and are the slot list in form order. | Test |
| FR-025-AC-2 | Every named clause is declared by its clause set. | Test |
| FR-025-AC-3 | Every clause of `us-fda-premarket-software` is named here or listed in the how-to as having no slot. | Test |
| FR-025-AC-4 | Every named document is one that Dossier 0.2.0 generates. | Test |
| FR-025-AC-5 | A person fills the eSTAR form once with the exported files and confirms that the form accepts them and the layout suits. | Inspection |

## Dependencies

- **Upstream**: [FR-022](./FR-022-fda-premarket-submission-profile.md), quoin FR-244.
