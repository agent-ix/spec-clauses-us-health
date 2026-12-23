---
title: Fill the eSTAR software attachment slots
type: how-to
description: Export each dossier document and attach it to its slot in FDA's eSTAR form.
---
# Fill the eSTAR software attachment slots

Export each dossier document to its own file and attach it to its slot in the
Software, Cybersecurity and Interoperability part of FDA's eSTAR form.

The map is for eSTAR version 7.1, dated 2026-09-21. The
[non-IVD](https://www.fda.gov/media/192777/download) and
[IVD](https://www.fda.gov/media/192778/download) templates of that version have
the same slots. Check the map again when FDA publishes a new template.

No qualified person has checked this map. FDA has not reviewed it. It has not
been tried in a real submission.

## Steps

Run the commands in your project repository, with Dossier 0.2.0 or later, this
module installed and the Quire CLI release that your Dossier release names.

1. Generate the package and read the gap list in `DOS-PKG.md`.

   ```sh
   dossier generate --submission us-fda-estar-software
   ```

2. Commit the generated documents. Export reads committed files.
3. Export each document to its own file. Repeat for each `--doc` value in the
   tables.

   ```sh
   dossier generate --doc srs
   dossier export --doc srs --to pdf --output estar/DOS-SRS.pdf
   ```

4. Attach each file to its slot, and add the items you supply.

`dossier export --submission` writes one file that holds every document. Use it
to read the package, and attach the single-document files to eSTAR.

## Software slots

| Slot | Export with `--doc` | You add |
| --- | --- | --- |
| Documentation Level Evaluation | `documentation-level-decision` | Nothing |
| Software/Firmware Description | `software-description`, `device-description` | Nothing |
| Risk Management File | `risk-management-plan`, `risk-management` | Risk management report |
| Software Requirements Specifications | `srs` | Nothing |
| System and Software Architecture Design | `architecture` | Nothing |
| Software Design Specifications (enhanced only) | `software-design-specification` | Nothing |
| Traceability Analysis | `trace-matrix` | Nothing |
| Life Cycle Process Description | None | Practices summary, or declaration of conformity |
| Software Testing | `verification-report` | Test summary, protocols and reports |
| Version / Revision Level History | `release-record` | Table of all tested versions |
| Unresolved Software Anomalies | `anomalies` | Nothing |

Releases of Dossier after 0.2.0 add a lifecycle practices document. This map
still lists the life cycle slot as yours to supply.

## Cybersecurity and interoperability slots

| Slot | Export with `--doc` | You add |
| --- | --- | --- |
| Risk Management, Report | None | Security risk management report |
| Threat Model | `threat-model` | Nothing |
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
| Cybersecurity Management Plan | `vulnerability-management-plan` | Nothing |
| Interoperability, one per electronic interface | None | Risk assessment and test evidence |

Releases of Dossier after 0.2.0 add a cybersecurity risk assessment document.
This map still lists that slot as yours to supply.

The form shows the two Uncontrolled Risk slots only for a change to an
authorized device that leaves its cybersecurity unaffected. For such a change it
shows only the SBOM group, those two slots and the Management Plan.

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

| Clause | Set | Reason |
| --- | --- | --- |
| 524B(a) | `us-congress/fdca-524b` | The cybersecurity slots together answer it. |
| 524B(b)(4) | `us-congress/fdca-524b` | No slot; it depends on future FDA regulation. |

The requirements mapping matrix (`rmm`) in `us-fda-premarket-software` has no
slot in this part of the form either.
