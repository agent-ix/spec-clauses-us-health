---
id: FR-023
title: The module ships an FDA design-controls trace-matrix profile
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-us-health/FR-022"
    type: extends
  - target: "ix://agent-ix/quoin/FR-253"
    type: references
---
# FR-023: The module ships an FDA design-controls trace-matrix profile

## Description

The module SHALL ship `trace-matrices/fda-design-controls.yaml`, a
`trace-matrix-profile-v1` artifact consumed by the trace-matrix profile
selector of Quoin and the package consumer. It SHALL name the existing requirement, design-element,
criterion, review, and release inputs using FDA design-controls vocabulary.
The profile is data for rendering a trace view; it does not create records,
infer missing relationships, or claim regulatory compliance.

## Behavior

- The artifact SHALL use `trace-matrix-profile-v1` and the file stem as its
  `name`.
- It SHALL define exactly the seven roles `userNeed`, `designInput`,
  `designOutput`, `verification`, `validation`, `designReview`, and
  `designTransfer`.
- The role labels SHALL use these exact FDA design-controls terms:

  | Role | Exact label |
  |---|---|
  | `userNeed` | `User need` |
  | `designInput` | `Design input` |
  | `designOutput` | `Design output` |
  | `verification` | `Verification` |
  | `validation` | `Validation` |
  | `designReview` | `Design review` |
  | `designTransfer` | `Design transfer` |

- The role sources SHALL select stakeholder requirements (`StR`), functional
  and non-functional requirements (`FR`, `NFR`), matrix design elements,
  matrix criteria, review records, and the release snapshot supplied to the
  package consumer run.
- The relationship selectors SHALL preserve the authored direction and names
  for `satisfies` / `satisfied_by` and `reviews` / `reviewed_by`. Design
  elements SHALL come from the existing matrix design-element associations,
  not from an inferred Quire relationship.
- The `verification` role SHALL select FR/NFR matrix criteria and their
  trace-tagged binders.
- The `validation` role SHALL select StR criteria and their trace-tagged
  binders.
- The rendered validation role SHALL NOT present verification results as
  validation results.
- Design transfer SHALL show the release snapshot as standalone evidence. The
  profile SHALL NOT assert a design-output-to-release relationship that the
  source records do not declare.
- The npm package SHALL include the `trace-matrices/` directory.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-023-AC-1 | The FDA profile names all seven roles with the module's exact FDA labels and existing source selectors. | Test |
| FR-023-AC-2 | Verification selects exactly FR/NFR matrix criteria and their existing trace-tagged binders. | Test |
| FR-023-AC-3 | Validation selects exactly StR criteria and their own binders; verification evidence is not presented as validation. | Test |
| FR-023-AC-4 | Design transfer shows the supplied release snapshot as standalone evidence and explicitly leaves the design-output-to-release relationship unbound. | Test |
| FR-023-AC-5 | `package.json` `files` and the npm staging payload include `trace-matrices/`, and cleanup restores a pre-existing `trace-matrices/` after an interrupted package stage without discarding it when its backup is missing. | Test |
| FR-023-AC-6 | After installation, `fda-design-controls` is found by its name and renders through the package consumer's `generate` command, using the exact labels above. | Test |

## Dependencies

- **Upstream**: [FR-022](./FR-022-fda-premarket-submission-profile.md),
  which establishes the module's FDA profile data and packaging conventions;
  Quoin FR-253, which defines the generic trace-matrix profile contract and
  installed-profile selector.
- **Downstream**: PLAT-2398 may select this shared mapping from its QMSR report
  profile.
