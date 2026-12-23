---
id: FR-022
title: The module ships the FDA premarket software submission profile
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-015"
    type: extends
  - target: "ix://agent-ix/spec-clauses-us-health/FR-018"
    type: extends
  - target: "ix://agent-ix/quoin/FR-244"
    type: references
---
# FR-022: The module ships the FDA premarket software submission profile

## Description

The module SHALL ship `submissions/us-fda-premarket-software.yaml`, a quoin
`submission-profile-v1` document (quoin FR-244) that lays out the software
documentation of an FDA premarket submission section by section over the
dossier documents quoin generates. It covers every clause of the FDA
device-software guidance set (`us-fda/premarket-device-software@2023-06-14`)
and the FDA premarket cybersecurity guidance set
(`us-fda/premarket-cybersecurity@2026-02-03`). The same submission profile
also includes the section 524B cyber-device clauses and their mapped outputs.

The profile carries clause ids only. Which sections apply is decided by the
repository's source-profile context (`documentation_level`, `cyber_device`)
through quoin's evaluation, never by the profile.

## Behavior

- The profile SHALL name every clause of the two FDA guidance sets and the
  `us-congress/fdca-524b@2026-10-15` set in exactly one section per set.
- The profile SHALL NOT name a clause a referenced set does not declare.
- A clause whose applicability requires `documentation_level` `enhanced` SHALL be the only clause of its section, so that a `basic` submission reports no gap for it.
- Where no quoin document answers a clause, the section SHALL name the item the manufacturer supplies as `clientProvided`, in this module's own words.
- The profile SHALL NOT state a documentation level, a cyber-device status, or that any section is satisfied.
- The npm package SHALL include the `submissions/` directory.
- The profile SHALL map the context dimension `documentation_level` to the `level` field of the `documentation_level_decision` record that the `documentation-level-decision` document renders, as a `contextDecisions` entry (quoin FR-244). The two values are compared exactly.
- The README SHALL name the first tool versions that read the mapping and what an older Quoin does with a profile that carries it.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-022-AC-1 | Every clause id of both sets is named by exactly one section, and every named id is declared by its set. | Test |
| FR-022-AC-2 | `VI.F.enhanced`, `VI.G.enhanced` and `VI.H.enhanced` are each the only clause of their section. | Test |
| FR-022-AC-3 | `package.json` `files` and the npm staging payload list `submissions`. | Test |
| FR-022-AC-4 | `quoin dossier generate --submission us-fda-premarket-software` on a repository whose context sets `documentation_level: basic` shows the three enhanced sections as `does not apply`. | Inspection |
| FR-022-AC-5 | Every clause in the three referenced sets appears exactly once under its own set identity, with output evidence mapped to a dossier document or client-provided item. | Test |
| FR-022-AC-6 | The profile carries one `contextDecisions` entry: dimension `documentation_level`, document `documentation-level-decision`, record type `documentation_level_decision`, field `level`. | Test |
| FR-022-AC-7 | When Quoin 0.46.0 or the package consumer runs the shipped profile and the decision record's `level` differs from the context's `documentation_level`, `dossier generate`, `check` and the `export` report carry a `context_decision_mismatch` gap on `DOS-PKG` naming both values. | Test |
| FR-022-AC-8 | When the two values are equal, the same run reports no context-decision gap. | Test |
| FR-022-AC-9 | The README names the first Quoin and Dossier versions that read the mapping and states what Quoin 0.45.1 does with the profile. | Inspection |
| FR-022-AC-10 | Every section holds exactly the clauses, documents and client-provided items of the reviewed list `tests/fixtures/submission-documents.tsv`; a section that loses or changes a document is refused. | Test |

## Dependencies

- **Upstream**: [FR-015](./FR-015-fda-device-software-guidance-clause-set.md) and [FR-009](./FR-009-fda-premarket-cybersecurity-guidance-clause-set.md) (the two FDA guidance clause sets), [FR-018](./FR-018-m2-output-producer-mapping.md), quoin FR-244 (the `submission-profile-v1` format).
- **Downstream**: quoin FR-245 and FR-246 read the profile.
