---
title: Fill the eSTAR software attachment slots
type: how-to
description: Export each generated document and attach it to its slot in FDA's eSTAR form.
---
# Fill the eSTAR software attachment slots

Export each generated document to its own file and attach it to its slot in the
Software, Cybersecurity and Interoperability part of FDA's eSTAR form.

The map is for eSTAR version 7.1, dated 2026-09-21. The
[non-IVD](https://www.fda.gov/media/192777/download) and
[IVD](https://www.fda.gov/media/192778/download) templates of that version have
the same slots. Check the map again when FDA publishes a new template.

No qualified person has checked this map. FDA has not reviewed it. It has not
been tried in a real submission.

## Steps

Run the commands in your project repository with:

- The package consumer, version 0.2.0 or later, and this module installed. Set
  `PACKAGE_CONSUMER` to the path of that program.
- Quire CLI 0.58.0.
- Pandoc, Typst and `engineering-assurance` on `PATH`, for export.
- `mmdr`, which renders the diagram in the `architecture` document.

1. Evaluate which clauses apply, from your source profile. The second command
   writes the clause binding that the `soup` document reads. Set `cyber_device`
   to your own value.

   ```sh
   mkdir -p build estar
   "$PACKAGE_CONSUMER" profile evaluate > build/applicability.json
   quire clauses evaluate --json \
     --module "${IX_HOME:-$HOME/.ix}/filament/modules/spec_clauses_us_health" \
     --authority us-congress --set fdca-524b --version 2026-10-15 \
     --context cyber_device=yes > build/soup-binding.json
   ```

2. Generate the package. Use your document version and evaluation time.

   ```sh
   options=(--applicability build/applicability.json --version 1.0.0
     --soup-binding build/soup-binding.json --as-of 2026-12-22T00:00:00Z)
   "$PACKAGE_CONSUMER" generate --submission us-fda-estar-software "${options[@]}"
   ```

3. Read the gap list in `dossier/DOS-PKG.md`.
4. Commit the generated documents. Export reads committed files.

   ```sh
   git add dossier
   git commit -m "Generated documents"
   ```

5. Export each document to its own file, with the options you generated with.
   Repeat for each `--doc` value in the tables.

   ```sh
   "$PACKAGE_CONSUMER" export --doc srs "${options[@]}" --to pdf --output estar/SRS.pdf
   ```

6. Attach each file to its slot, and add the items you supply.

The `release-record` document also needs two files. Pass a committed file from
the package consumer's `release snapshot` as `--snapshot`, and the result of
`engineering-assurance release-verify` as `--release-verify`. Add both to
`options` in step 2. Without them it holds no release, evidence or version
history.

A command exits 1 when a document has gaps, and still writes the file.
The package consumer's `export --submission` writes one file that holds every
document. Use it to read the package, and attach the single-document files to eSTAR.

## Result

You have one file for each exported document in `estar/`, attached to its slot.
The package summary, `dossier/DOS-PKG.md`, lists each slot, its documents and
what is still missing.

## Software slots

The software slots appear here in the order of the form.

| Slot | Export with `--doc` | You add |
| --- | --- | --- |
| Documentation Level Evaluation | `documentation-level-decision` | Nothing |
| Software/Firmware Description | `software-description`, `device-description` | Version, platform, language, features, realization, off-the-shelf software |
| Risk Management File | `risk-management-plan`, `risk-management` | Risk management report |
| Software Requirements Specifications | `srs`, `trace-matrix` | Nothing |
| System and Software Architecture Design | `architecture` | Data flow and outside interactions |
| Software Design Specifications (enhanced only) | `software-design-specification` | Technical design details |
| Life Cycle Process Description | None | Practices summary, or declaration of conformity |
| Software Testing | `verification-report` | Test summary, protocols and reports |
| Version / Revision Level History | `release-record` | Table of all tested versions |
| Unresolved Software Anomalies | `anomalies` | Description, root cause, discovery, evaluation |

Package consumer 0.2.0 has no document for the life cycle slot, so you supply it.

## Cybersecurity and interoperability slots

The remaining slots follow in the order of the form.

| Slot | Export with `--doc` | You add |
| --- | --- | --- |
| Risk Management, Report | None | Security risk management report |
| Threat Model | `threat-model` | Rationale for the method |
| Cybersecurity Risk Assessment | None | Your risk assessment |
| SBOM | None | CycloneDX or SPDX file |
| Level of Support and End-of-Support Date | `soup` | Justification for missing dates |
| Vulnerability Assessment of Components | None | Assessment and controls |
| Uncontrolled Risk, current | None | Statement |
| Uncontrolled Risk, remediated | None | Statement |
| Assessment of Unresolved Anomalies | `anomalies` | Cybersecurity impact assessment |
| Cybersecurity Metrics | None | Metrics, or a justification |
| Cybersecurity Controls | `security-controls` | Controls arranged by category |
| Architecture Views | None | The four security views |
| Cybersecurity Testing | `verification-report` | Security and penetration test reports |
| Cybersecurity Management Plan | `vulnerability-management-plan` | Plan elements the document lacks |
| Interoperability, one per electronic interface | None | Risk assessment and test evidence |

Package consumer 0.2.0 has no document for the risk assessment slot, so you supply it.

The form shows the two Uncontrolled Risk slots only for a change to an
authorized device that leaves its cybersecurity unaffected. For such a change it
shows only the SBOM group, those two slots and the Management Plan.

It shows the Interoperability slot for an interface that is active, is not only
for service and does more than move or display data.

Some slots appear only for Health Canada or IMDRF submissions, such as
Traceability Analysis. They have no section here.

## What you type into the form

These questions take text or a page number. The profile has no section for them.

- Documentation level, chosen from a list.
- Whether a modification leaves cybersecurity unaffected.
- Threat modeling method, and whether the threat model holds the views.
- Pages of the risk method and acceptance criteria.
- Whether the risk assessment uses exploitability.
- Supported operating systems and versions.
- Pages for each security control category.
- Attachments and pages of the cybersecurity labeling.
- Pages of the management plan elements and patch timelines.
- Each electronic interface: name, description and yes or no answers.
- Attachments and pages of the interoperability labeling.

## File names and repeated documents

eSTAR checks each attachment name:

- At most 124 characters.
- Plain ASCII characters.
- A different name for every attachment.
- No compressed, executable or macro-enabled files.

`anomalies` and `verification-report` each answer two slots. Attach the file to
the software slot. In the cybersecurity slot, attach a one-page document that
refers to it, together with your part.

## Clauses without a slot

Two clauses of `us-fda-premarket-software` have no slot.

| Clause | Set | Reason |
| --- | --- | --- |
| 524B(a) | `us-congress/fdca-524b` | A general duty over all of subsection (b). |
| 524B(b)(4) | `us-congress/fdca-524b` | No slot; it depends on future FDA regulation. |

The requirements mapping matrix (`rmm`) in `us-fda-premarket-software` has no
slot in this part of the form either.

## Gaps that stay in the package

Some gaps in the package summary remain after you have supplied everything:

- 524B(a), for every cyber device. Check it against the cybersecurity slots
  together.
- 524B(b)(4), when your context says the additional regulation is issued.
- Cybersecurity Metrics, Cybersecurity Controls and Interoperability, which have
  no clause and always show as applying.
- The two Uncontrolled Risk slots for a new device. The package does not read
  your answers in the form, so ignore slots the form does not show.
- Items you supply, which stay unconfirmed. The package consumer reads a
  confirmation only from the profile.
