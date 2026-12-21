---
id: FR-023
title: The module ships an FDA design-controls trace-matrix profile
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-022"
    type: extends
  - target: "ix://agent-ix/quoin/FR-249"
    type: references
---
# FR-023: The module ships an FDA design-controls trace-matrix profile

## Description

The module SHALL ship `trace-matrices/fda-design-controls.yaml`, a
`trace-matrix-profile-v1` artifact consumed by the Quoin/Dossier trace-matrix
profile selector. It SHALL name the existing requirement, design-element,
criterion, review, and release inputs using FDA design-controls vocabulary.
The profile is data for rendering a trace view; it does not create records,
infer missing relationships, or claim regulatory compliance.

## Behavior

- The artifact SHALL use `trace-matrix-profile-v1` and the file stem as its
  `name`.
- It SHALL define exactly the seven roles `userNeed`, `designInput`,
  `designOutput`, `verification`, `validation`, `designReview`, and
  `designTransfer`.
- The role sources SHALL select stakeholder requirements (`StR`), functional
  and non-functional requirements (`FR`, `NFR`), matrix design elements,
  matrix criteria, review records, and the release snapshot supplied to the
  dossier run.
- The relationship selectors SHALL preserve the authored direction and names
  for `satisfies` / `satisfied_by` and `reviews` / `reviewed_by`. Design
  elements SHALL come from the existing matrix design-element associations,
  not from an inferred Quire relationship.
- Verification SHALL select FR/NFR criteria, and validation SHALL select StR
  criteria. A verification result SHALL NOT be presented as validation.
- Design transfer SHALL show the release snapshot as standalone evidence. The
  profile SHALL NOT assert a design-output-to-release relationship that the
  source records do not declare.
- The npm package SHALL include the `trace-matrices/` directory.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-023-AC-1 | The FDA profile names all seven roles with the module's exact FDA labels and existing source selectors. | Test |
| FR-023-AC-2 | Verification selects FR/NFR criteria and validation selects StR criteria; transfer is an unbound release snapshot. | Test |
| FR-023-AC-3 | `package.json` `files` and the npm staging payload include `trace-matrices/`. | Test |

## Dependencies

- **Upstream**: [FR-022](./FR-022-fda-premarket-submission-profile.md),
  which establishes the module's FDA profile data and packaging conventions;
  Quoin FR-249, which defines the generic trace-matrix profile contract.
- **Downstream**: PLAT-2398 may select this shared mapping from its QMSR report
  profile.
