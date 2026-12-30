# US Health-Law Compliance Pack

A clause-set module for [Quoin](https://github.com/agent-ix/quoin) and Quire
that helps a team building medical-device or health software record, clause by
clause, the evidence it holds against US health-law obligations, and render
the result as a requirements mapping matrix (RMM).

The pack is for you if you build a device, software as a medical device, or
software that handles electronic protected health information, and you want a
repeatable, reviewable record of what evidence backs each obligation.

The pack records evidence. It does not decide whether you comply. See
[What the tool does not do](#what-the-tool-does-not-do).

## What is in the pack

Six clause sets. Every clause is a short summary in our own words with a
citation to the public source; no text from paywalled standards is included.
All six sources are US federal law or US Government guidance.

| Clause set | Source |
| --- | --- |
| `us-fda/21-cfr-11` | 21 CFR Part 11, electronic records and electronic signatures |
| `us-fda/21-cfr-820` | 21 CFR Part 820, Quality Management System Regulation |
| `us-congress/fdca-524b` | FD&C Act section 524B, cybersecurity of devices |
| `us-fda/premarket-cybersecurity` | FDA guidance: cybersecurity in medical devices, premarket submissions and QMS considerations |
| `us-fda/premarket-device-software` | FDA guidance: content of premarket submissions for device software functions |
| `us-hhs/45-cfr-164-subpart-c` | HIPAA Security Rule (45 CFR Part 164 Subpart C) |

## Verification status

The entries below identify the source edition and date and the verification
status for each shipped clause set and profile.

| Clause set or profile | Source edition and date | Checked by | Date |
| --- | --- | --- | --- |
| Clause set `us-fda/21-cfr-11` | 21 CFR Part 11, eCFR snapshot dated 2026-12-21 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Clause set `us-fda/21-cfr-820` | 21 CFR Part 820 (QMSR), eCFR snapshot dated 2026-12-22 | not independently verified; authored and reviewed by AI agents | 2026-12-23 |
| Clause set `us-congress/fdca-524b` | FD&C Act § 524B, 21 U.S.C. § 360n-2, source snapshot dated 2026-10-15 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Clause set `us-fda/premarket-cybersecurity` | FDA, *Cybersecurity in Medical Devices: Quality Management System Considerations and Content of Premarket Submissions*, issued 2026-02-03 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Clause set `us-fda/premarket-device-software` | FDA, *Content of Premarket Submissions for Device Software Functions*, issued 2023-06-14 | not independently verified; authored and reviewed by AI agents | 2026-12-23 |
| Clause set `us-hhs/45-cfr-164-subpart-c` | 45 CFR Part 164 Subpart C, eCFR snapshot dated 2026-12-21 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Profile `fda-design-controls` | 21 CFR Part 820 (QMSR), eCFR snapshot dated 2026-11-12 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Profile `us-fda-premarket-software` | FDA device-software guidance issued 2023-06-14; FDA medical-device cybersecurity guidance issued 2026-02-03; FD&C Act § 524B (21 U.S.C. § 360n-2), source snapshot dated 2026-10-15 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Profile `us-fda-qmsr-design-release` | 21 CFR Part 820 (QMSR), eCFR snapshot dated 2026-12-22 | not independently verified; authored and reviewed by AI agents | 2026-12-23 |
| Profile `us-hhs-hipaa-security-rule` | 45 CFR Part 164 Subpart C, eCFR snapshot dated 2026-12-21 | not independently verified; authored and reviewed by AI agents | 2026-12-30 |

Each clause carries an identifier, a force (mandatory or recommended), an
applicability rule over context you declare, and the named outputs that would
back it. The HIPAA Security Rule set also records the relationships to NIST SP
800-53 that NIST publishes with SP 800-66 Rev. 2. The pack maps no other clause
to another law or framework.

## Before you install or update

This version of the pack needs a program that applies this rule when it
evaluates the clause matrix: a clause is met only when every expected output has
its own evidence.

- **Quoin 0.46.0 and earlier do not apply it.** Their `quoin discharge`, and the
  matrix in the submission packages they generate, show a clause as "Compliant"
  when one record fits one of its outputs.
- **Quoin 0.47.0 and later do not evaluate the matrix.** The package consumer
  evaluates it, and applies the rule from release 0.3.0 onward.

With an older version, one customer document can show these clauses as
"Compliant" although evidence is missing:

- 5 clauses that must stay open, because another of their outputs accepts
  no evidence yet, for example `11.300(a)` of Part 11;
- 45 clauses that need more than that one record, such as a second customer
  document or a typed record of your repository.

An older version also shows 5 clauses as "Compliant" on a test run or a scan
alone, and earlier versions of the pack have such clauses too. Four of them also
expect a customer document, and one such document alone has the same effect:
`524B(b)(1)`, `11.10(a)`, `VII.C.1` and `VII.C.2`. The last one is among the 5.

Do not update the pack before you use a release with the rule. The git command
below installs the current default branch. To stay on the last release, name its
tag:

```sh
quoin module install github:agent-ix/spec-clauses-us-health//spec_clauses_us_health@v0.4.0
```

### The FDA premarket profile after version 0.4.0

`us-fda-premarket-software` now names documents that the package consumer renders
from your records, where version 0.4.0 asked you to supply your own. It needs
package consumer release 0.3.0 or later. The
`configuration_management_plan` record needs `spec-objects-safety` 0.12.0 or
later. Package consumer 0.2.0 and earlier and Quoin refuse the whole profile and
write nothing.

| Section | Version 0.4.0 asked you for | Now | What you do |
| --- | --- | --- | --- |
| `VI.G` | `development-practices` | `DOS-LIFE` | Write a `lifecycle_practices` record in `dossier/sources/lifecycle_practices/`, with your declaration of conformity if you make one |
| `VI.G-enhanced` | `configuration-management-plan` | `DOS-CMP` and `software-maintenance-plan` | Write a `configuration_management_plan` record that names your `lifecycle_practices` record, and supply the maintenance plan |
| `CYB-2` | `security-risk-assessment` | `DOS-CRA` and `risk-scoring-and-transfer` | Write `risk` and `control` records, with `## Residual Risk` and `## Decision Rationale` on each risk and `## Verification` on each control, and supply your risk scoring methods before and after mitigation, your acceptance criteria and your method for transferring security risks into the safety risk assessment |
| `CYB-2-processes` (new, `VII.C.2`) | Part of `CYB-2` | `DOS-CRA` and `cybersecurity-processes` | Supply the description of your cybersecurity processes |
| `524B(b)(2)` | `security-risk-records` | `DOS-CRA` and `cybersecurity-processes` | Supply the description of your processes and procedures |
| `524B(b)(2)(A)`, `524B(b)(2)(B)` | `security-risk-records` | `DOS-CRA` | Nothing more than the `risk` and `control` records |

A file that you attached to one of the removed items is no longer read or
listed by the package. The file in your repository is not changed. A
`confirmation` that you added to the installed profile is lost when you install
the new version. Move what the file says into the records above. If it holds
material that the records do not, send the file to FDA with the package. A
file you recorded with `quoin evidence record-customer-artifact` for
`security-risk-assessment` or `configuration-management-plan` still counts in
the requirements mapping matrix.

If the only thing you give for `VI.G` is a declaration of conformity, `DOS-LIFE`
reports three gaps: software development, configuration management and
maintenance practices are not stated. This is expected.

## Install

From npm, once the package is published:

```sh
quoin module install package:@agent-ix/spec-clauses-us-health
```

From git, which works today:

```sh
quoin module install github:agent-ix/spec-clauses-us-health//spec_clauses_us_health
```

Check it with `quoin module list`.

Several commands in the tables below are `engineering-assurance` commands.
That CLI is a native binary and is not part of the npm toolchain.
On Linux x86-64, download the latest release binary and put it on your `PATH`:

```sh
curl -fsSL -o engineering-assurance \
  https://github.com/agent-ix/engineering-assurance/releases/latest/download/engineering-assurance
chmod +x engineering-assurance
```

Move `engineering-assurance` into a directory on your `PATH`.

On other platforms, build it with Cargo:

```sh
cargo install --git https://github.com/agent-ix/engineering-assurance \
  --locked --features full --bin engineering-assurance
```

## Use it

The pack needs three programs: [Quoin](https://github.com/agent-ix/quoin) to
install the module and record evidence, Quire to evaluate a clause set, and the
package consumer to record discharge facts and render the matrix. Use Quoin
0.54.0, Quire CLI 0.60.0 and package consumer 0.3.0. Set `PACKAGE_CONSUMER` to
the path of the private consumer executable.

1. Declare your context, for example `system_type=closed`. Applicability is
   computed from context you supply. The pack never guesses it, and a clause
   whose context is missing shows as unresolved.
2. Evaluate a clause set to get a binding report with
   `quire clauses evaluate --module <installed module path> --authority <a> --set <s> --version <v> --json --context key=value`.
3. Record your discharge facts with the package consumer's
   `evidence record-discharge`. A fact is either direct (evidence references
   plus an attestation) or a disposition. A disposition has a `decision`
   (`delegated`, `accepted_risk` or `temporary_exception`), an `owner`, a
   `rationale` and an `approvalRef`. Every fact, direct or disposition, needs an
   `attestation` object (`attestedBy`, `authority`, `attestedAt`, `expiresAt`).
   A `temporary_exception` also needs `decisionExpiresAt`, no later than the
   attestation's `expiresAt`.
4. Render the matrix with the package consumer's `discharge --rmm`:
   `--binding binding.json` for the set you evaluated, or
   `--pack spec_clauses_us_health` with `--context` for every set.

### Example

The blocks below run in order in one shell, in an empty git repository with the
module installed. They record evidence for one Part 11 clause, file a temporary
exception for another and leave the rest open. A direct fact cites a record in
the evidence store by its `evidence://` reference; a file path is refused. Here
the record is the access-control settings that a person at your organization
wrote down, the only output 11.10(d) expects.

```sh
M=$HOME/.ix/filament/modules/spec_clauses_us_health   # installed module path

quire clauses evaluate --module $M --authority us-fda --set 21-cfr-11 \
  --version 2026-12-21 --json \
  --context system_type=closed --context electronic_signatures=not_used \
  --context handwritten_signatures_on_electronic_records=not_used \
  > binding.json
```

```sh
cat > access-settings.json <<'JSON'
{"artifactId": "access-settings",
 "title": "Repository permission and branch-rule settings",
 "location": "quality share, access-settings.md",
 "suppliedBy": "qa@example.com", "suppliedAt": "2026-11-14T00:00:00Z"}
JSON

quoin evidence record-customer-artifact --artifact access-settings.json
```

```text
access-settings created ./spec/evidence/customer-artifacts/access-settings.json
```

```sh
cat > facts.json <<'JSON'
[{"kind": "direct", "clauseId": "11.10(d)",
  "evidenceRefs": ["evidence://customer-artifacts/access-settings"],
  "attestation": {"attestedBy": "qa@example.com", "authority": "quality-lead",
                  "attestedAt": "2026-11-14T00:00:00Z",
                  "expiresAt": "2027-11-14T00:00:00Z"}},
 {"kind": "disposition", "clauseId": "11.10(c)", "decision": "temporary_exception",
  "owner": "qa@example.com", "rationale": "Audit trail export is delivered next quarter.",
  "approvalRef": "evidence/approval.json", "decisionExpiresAt": "2027-02-01T00:00:00Z",
  "attestation": {"attestedBy": "qa@example.com", "authority": "quality-lead",
                  "attestedAt": "2026-11-14T00:00:00Z",
                  "expiresAt": "2027-11-14T00:00:00Z"}}]
JSON

"$PACKAGE_CONSUMER" evidence record-discharge --binding binding.json --facts facts.json
```

```text
11.10(d) ./spec/evidence/discharge/us-fda/21-cfr-11/2026-12-21/11~2e10~28d~29.json
11.10(c) ./spec/evidence/discharge/us-fda/21-cfr-11/2026-12-21/11~2e10~28c~29.json
```

```sh
"$PACKAGE_CONSUMER" discharge --rmm --repo . --binding binding.json \
  --as-of 2026-11-14T00:00:00Z
```

```text
# Requirements mapping matrix: us-fda/21-cfr-11@2026-12-21

- Evaluated as of: 2026-11-14T00:00:00Z
- State of the controls: no evidence run is recorded. A reassessment of a control is not counted.

| Req# | Applicability | Compliance | Evidence | Tailoring Description | Tailoring Rationale | Owner |
| --- | --- | --- | --- | --- | --- | --- |
| 11.10(a) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| 11.10(b) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| 11.10(c) | Applicable | Tailored | - | temporary_exception (approval evidence/approval.json) | Audit trail export is delivered next quarter. | - |
| 11.10(d) | Applicable | Attested, not judged | evidence://customer-artifacts/access-settings (not judged: evidence://customer-artifacts/access-settings: the record exists, and its content is not judged) | - | - | - |
| 11.10(e) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| 11.10(f) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| 11.10(g) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| 11.10(h) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| 11.10(i) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| 11.10(j) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| 11.10(k) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - | no owner |
| 11.30 | Not applicable | Not applicable | - | Not applicable per binding derivation | system_type is "closed" | - |
| 11.50(a) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.50(a)-handwritten | Not applicable | Not applicable | - | Not applicable per binding derivation | handwritten_signatures_on_electronic_records is "not_used" | - |
| 11.50(b) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.50(b)-handwritten | Not applicable | Not applicable | - | Not applicable per binding derivation | handwritten_signatures_on_electronic_records is "not_used" | - |
| 11.70 | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.70-handwritten | Not applicable | Not applicable | - | Not applicable per binding derivation | handwritten_signatures_on_electronic_records is "not_used" | - |
| 11.100(a) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.100(b) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.100(c) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.200(a) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.200(b) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.300(a) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.300(b) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.300(c) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.300(d) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |
| 11.300(e) | Not applicable | Not applicable | - | Not applicable per binding derivation | electronic_signatures is "not_used" | - |


## Related clauses

Shown for reading; these links never count toward discharge.

No related clauses

```

## What each clause set needs

"Tool produces" lists outputs whose catalog entry names the package consumer, Quoin,
Quire or engineering-assurance command or capability. "You supply" lists everything
else: records you author, documents, procedures and settings. The tool never
fills these in.

Some of what you supply has a shipped record type, and `quire validate`
checks those records against its schema. The schema check does not judge
content. The record types the US tables rely on are `soup_record` (read by
the package consumer's `soup report`), Anomaly documents (read by the package consumer's `anomaly report`), and
the security records `control` (shown as `security.control`), `audit_event`,
`role`, `permission` and the other security record types for access control.
Requirements, architecture, threat, risk and hazard records have shipped types
too. Documents, procedures and records with no shipped type (the 820.35
complaint, service and device-identification records, the vulnerability
management plan under VI.B, the 164.314 contracts and the 164.316 procedures) are checked
by nothing. "Nothing" under "Tool produces" means no command writes a report for
that clause, not that nothing checks your records.

### 21 CFR Part 11

Context: `system_type`, `electronic_signatures`,
`handwritten_signatures_on_electronic_records`, `signature_basis`,
`non_biometric_signature_elements`, `signature_method`, and for open systems one appropriateness choice per
paragraph of 11.10.

11.50 and 11.70 cover both kinds of signature, each through its own clauses:
`11.50(a)`, `11.50(b)` and `11.70` for electronic signatures, and the same IDs
with the suffix `-handwritten` for handwritten ones. Answer
`handwritten_signatures_on_electronic_records=used` when someone signs an
electronic record by hand, for example with a stylus on a signature pad.
11.100 to 11.300 bind only for electronic signatures. The answers describe one
system and one kind of electronic signature: if you have a closed and an open
system, or biometric and other signatures, evaluate the set once for each. For
a signature based on biometrics, `non_biometric_signature_elements` says whether
it also has an element that is not, such as a badge or a password. With `used`,
both 11.200(a) and 11.200(b) bind. Answer `not_used` only when biometrics are
used alone.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| 11.10 controls | Test and verification records (`quire matrix`, `quoin matrix`, `quoin evidence record`); audit trail (engineering-assurance `approval-trail` capability) | System validation evidence, access-control settings, written procedures, training records | 11.10(i) and 11.10(j) are your procedures and training |
| 11.30 | Signed-record verification (`signature-verify` capability) | Access-control settings | Open systems only |
| 11.50, 11.70 (electronic) | Signed-record verification, signer registry and audit trail (`approval-trail`, `signature-verify`), signature meaning (`approval-verify`) | Nothing beyond signing your records | Needs signed commits and an allowed-signers file |
| 11.50, 11.70 (`-handwritten`) | Nothing | How each handwritten signature shows its details and is linked to its record | No command checks it |
| 11.100 | Signer registry and approval trail (`approval-trail`) | Evidence that the certification was submitted to FDA | The FDA certification is yours |
| 11.200, 11.300 | Signer registry (`approval-trail`) | Access-control settings, written procedures, validation evidence | 11.300(b) and (c) are your procedures |

For the access-control settings, a person at your organization exports the
settings or writes them down, and gives that file as evidence (11.10(d),
11.10(g), 11.200(b), 11.300(d)).

### 21 CFR Part 820

Context: five `qmsr_*_applicability` choices (traceability, advisory notices,
design and development, life support, servicing).

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| 820.10(a) | Nothing | Documentation of your quality management system | No command checks it |
| 820.10(b) to (d) | Verification records (`quire matrix`, `quoin evidence record`), risk summary (the package consumer's `risk-summary`) | Requirements and architecture records, device identification, written procedures, traceability, complaint, report and advisory-notice records | Most records are yours |
| 820.35 | Nothing | Complaint, service and device-identification records | Entirely customer records |
| 820.45 | Release snapshot (the package consumer's `release snapshot`) | Written procedures, labeling inspection records | Procedures are yours |

### FD&C Act section 524B

Context: `cyber_device`, `additional_cybersecurity_regulation`.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| All 524B clauses | Component report (the package consumer's `soup report`), anomaly report (the package consumer's `anomaly report`), recorded scanner and SBOM results (`quoin evidence record --adapter osv-scanner`, `--adapter sbom`) | Security risk records, the SBOM itself (for example generated with Syft through `producer-execute`), vulnerability-management plan, evidence for any additional requirements FDA issues by regulation | The assessment of each finding is written by a person |

### FDA premarket cybersecurity guidance

Context: `cyber_device`. It affects only VII.C.1 to VII.C.3; the other clauses
do not depend on it.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| V.A to V.C | Threat model document (the package consumer's `generate --doc threat-model`), cybersecurity risk assessment (the package consumer's `generate --doc cybersecurity-risk-assessment`), data-flow findings (`quire relations --flow`), SBOM and component report, anomaly report, recorded test results (`quoin evidence record`) | Security `risk` and `control` records, architecture views document, dynamic and penetration test results | Threat model and assessment need your security records first |
| VI.B | Nothing | Vulnerability-management plan | Customer document |
| VII.C | Cybersecurity risk assessment (the package consumer's `generate --doc cybersecurity-risk-assessment`), anomaly report, data-flow findings, SBOM and component report, recorded test results | Vulnerability-management plan, description of your cybersecurity processes | Findings need a person's assessment |

### FDA device-software guidance

Context: `documentation_level` (`basic` or `enhanced`). You choose the level;
the tool never assigns it.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| VI.A to VI.J | Risk summary (the package consumer's `risk-summary`), verification records (`quire matrix`, `quoin evidence record`), release snapshot (the package consumer's `release snapshot`), anomaly list (the package consumer's `anomaly report`), lifecycle practices (the package consumer's `generate --doc lifecycle-practices`), configuration management plan (the package consumer's `generate --doc configuration-management-plan`) | Documentation-level statement, software description, requirements, architecture, design, procedures, `lifecycle_practices` and `configuration_management_plan` records, software maintenance plan | Enhanced-level clauses apply only if you declare it |

### HIPAA Security Rule

Context: `hipaa_role` (`covered_entity` or `business_associate`),
`clearinghouse_in_larger_organization` (`yes` or `no`) and
`business_associate_arrangement` (`contract` or `other_arrangement`).
The first affects only 164.314(a)(2)(i), (ii) and (iii). The second affects only
164.308(a)(4)(ii)(A), which binds a health care clearinghouse that is part of a
larger organization. The third affects only a covered entity, at
164.314(a)(2)(i) and (ii): answer `other_arrangement` when it relies on an
arrangement that meets 164.504(e)(3) in place of a contract, and evaluate once
for each kind you have. Such an arrangement is a memorandum of understanding or
other law between governmental entities; for an associate that acts under a
legal mandate, a good-faith attempt to obtain the assurances and, if it fails,
a record of the attempt and the reasons; or, when you disclose only a limited
data set for health care operations, a data use agreement with the associate
(164.504(e)(3)(iv)).
Required and addressable implementation specifications are handled separately;
an addressable one can be met directly, by an alternative measure, or by a
recorded decision that it is not reasonable and appropriate.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| 164.306(e) maintenance | Nothing | Records of each review of the security measures, what was changed and the documentation updated | - |
| 164.308 administrative | Nothing | Security controls, risk records, written procedures, audit-logging and access-control records, security incident records, the evaluation report, business associate contracts | Mostly procedures |
| 164.310 physical | Nothing | Security controls, written procedures, records of hardware and media movements | Mostly procedures |
| 164.312 technical | Health-data flow projection (`quire relations --health-data-flows`) | Access-control records, security controls, audit-logging records, procedures | Needs a declared architecture model |
| 164.314 | Nothing | Business associate contracts or other arrangements | Documents only |
| 164.316 | Nothing | Written procedures and documentation | Procedures only |

The submission profile `us-hhs-hipaa-security-rule` lays these documents out by
standard. Give `--submission us-hhs-hipaa-security-rule` to the package
consumer's `generate`: it writes the documents that your records fill and lists
what you still have to supply. The rule names no form for this documentation, so
the order is ours.

## The documentation level is checked against your decision

The `us-fda-premarket-software` profile compares `documentation_level` in your
source-profile context with `level` in your documentation level decision record
(`documentation_level_decision`). The comparison is exact, so write the level as
`basic` or `enhanced` in both places. When they differ, the package document
`DOS-PKG` carries a `context_decision_mismatch` gap that names both values. A
level missing on either side is a `context_decision_missing` gap. `generate` and
`check` still finish when the levels differ. Both exit 1 for any gap, so read the
gap list, not the exit status.

Package consumer release 0.3.0 reads this profile. Package consumer 0.2.0 and
earlier and Quoin refuse it and write nothing: see
[The FDA premarket profile after version 0.4.0](#the-fda-premarket-profile-after-version-040).

## Check when you update

Each new version of a clause set replaces the older one in the pack. Evaluate
the set again, and compare the result with your last binding report. Profiles
and scripts that name the older version must name the new one.

### `us-fda/21-cfr-820@2026-12-22`

Replaces 2026-11-12. The regulation did not change.

- **Summaries.** All 13 clauses had one text that pointed to the source. Each
  now says what a manufacturer must do. Check that your evidence does it.
- **Quality system documentation.** 820.10(a) now expects
  `quality-management-system-documentation`, a document that you supply, in
  place of `software-requirements` and `release-record`. File the documentation
  of your quality management system there.

### `us-fda/premarket-device-software@2023-06-14`

The version is the issue date of the guidance, so it did not change. `VI.G` and
`VI.G.enhanced` now name the standard: a declaration of conformity is to the
FDA-recognized version of IEC 62304 (ANSI/AAMI/IEC 62304). A declaration that
names no standard does not meet the recommendation.

### `us-fda/21-cfr-11@2026-12-21`

Replaces 2026-11-12. The regulation did not change; the pack applied four
sections to too few users.

- **Handwritten signatures on electronic records.** The older version said that
  11.50 and 11.70 do not bind when `electronic_signatures=not_used`. They also
  bind for handwritten signatures executed to electronic records. If you
  answered `not_used`, check whether anyone signs electronic records by hand.
  Your old answers alone leave the `-handwritten` clauses unresolved. Add
  `handwritten_signatures_on_electronic_records` with `used` or `not_used` to
  resolve them.
- **Clauses of their own for handwritten signatures.** 11.50(a), 11.50(b) and
  11.70 now cover electronic signatures. `11.50(a)-handwritten`,
  `11.50(b)-handwritten` and `11.70-handwritten` cover handwritten ones and
  accept a document that you supply. If you filed a disposition under 11.50 or
  11.70 for handwritten signatures, move it.
- **Identification codes with passwords.** 11.300 now follows
  `signature_method` alone. The older version said that it does not bind when
  `signature_basis=biometric`. If you answered `biometric`, state
  `signature_method`; without it, 11.300(a) to (e) are unresolved.
- **Biometrics combined with another element.** The older version said that
  11.200(a) does not bind when `signature_basis=biometric`. FDA applies the
  requirements for each element of a combined signature (62 FR 13459), so
  11.200(a) also binds when the signature needs, for example, a fingerprint and
  a badge or a password. If you answered `biometric`, your old answers alone
  leave 11.200(a) unresolved, unless you also answered
  `signature_method=identification_code_password`: then it binds. Add
  `non_biometric_signature_elements` with `used` or `not_used`. With `used`, check
  that you have evidence for 11.200(a).
- With `electronic_signatures=used` and `signature_basis=non_biometric`, no
  outcome changes.

### `us-hhs/45-cfr-164-subpart-c@2026-12-21`

Replaces 2026-11-12. The regulation did not change, and no clause changes its
force or its style. Every clause was compared with the regulation.

- **A new clause.** 164.306(e) asks you to review and modify your security
  measures as needed and to update their documentation. The set had no clause
  for it. It expects `security-measure-review-records`, a document that you
  supply.
- **Three clauses bind fewer users.** 164.308(a)(4)(ii)(A) binds only a health
  care clearinghouse that is part of a larger organization; state
  `clearinghouse_in_larger_organization`. 164.314(a)(2)(ii) binds only a
  covered entity that relies on another arrangement; state
  `business_associate_arrangement`. 164.314(a)(2)(i), the contract terms, binds
  a business associate, and a covered entity only with
  `business_associate_arrangement=contract`. Without an answer the clause is
  unresolved.
- **Movement records.** 164.310(d)(2)(iii) now expects
  `hardware-media-movement-records`, records that you supply, in place of
  `security-controls` and `written-procedure`. File the record of movements
  there; a procedure does not show it.
- **Reports and contracts.** 164.308(a)(8) now expects
  `security-evaluation-report` in place of `security-controls` and
  `security-risk-records`. 164.308(b), 164.308(b)(3), 164.314(a)(1),
  164.314(a)(2)(i), 164.314(a)(2)(ii) and 164.314(a)(2)(iii) now expect
  `business-associate-contract` in place of `written-procedure`. Move the
  evidence you filed. A contract is a document you supply, so record it as
  evidence instead of a `delegated` disposition.

- **Evidence under a wrong duty.** Three clauses carried the duty of another
  clause. Check the evidence and dispositions that you filed under them, and
  move what belongs elsewhere:

  | Clause | The older text asked for | The regulation asks for |
  | --- | --- | --- |
  | 164.308(a)(3)(ii)(B) | authorization and supervision, which is 164.308(a)(3)(ii)(A) | a decision whether each person's access is appropriate |
  | 164.308(a)(6)(i) | response to incidents and their documentation, which is 164.308(a)(6)(ii) | policies and procedures for security incidents |
  | 164.308(a)(6)(ii) | procedures for incidents, which is 164.308(a)(6)(i) | response to incidents and their documentation |

- **Incident records.** 164.308(a)(6)(ii) now expects
  `security-incident-records`, a document that you supply, in place of
  `audit-logging` and `written-procedure`.
- **Procedures.** These clauses now also expect `written-procedure`, because
  the regulation asks for procedures: 164.308(a)(1)(ii)(D), 164.308(a)(4)(i),
  164.308(a)(4)(ii)(A), 164.308(a)(5)(ii)(B), 164.308(a)(5)(ii)(C),
  164.308(a)(7)(ii)(A), 164.308(a)(7)(ii)(B), 164.308(a)(7)(ii)(C),
  164.310(a)(1), 164.310(d)(1), 164.312(a)(1), 164.312(c)(1) and 164.312(d).
- **Other corrected clauses.** For each of these clauses, check that your
  evidence covers what the older version left out or stated wrongly:

  | Clause | What was wrong in the older version |
  | --- | --- |
  | 164.308(a)(1)(i) | Named the reduction of risks, which is 164.308(a)(1)(ii)(B). |
  | 164.308(a)(1)(ii)(A) | Left out confidentiality, integrity and availability. |
  | 164.308(a)(1)(ii)(B) | Was limited to identified risks and left out the measure, which is compliance with 164.306(a). |
  | 164.308(a)(1)(ii)(D) | The text and the expected outputs named no procedure. |
  | 164.308(a)(2) | Left out what the official is responsible for: the policies and procedures. |
  | 164.308(a)(3)(i) | Left out policies, the information concerned, and that all members are covered. |
  | 164.308(a)(3)(ii)(A) | Left out supervision and the places where the information can be reached. |
  | 164.308(a)(3)(ii)(C) | Left out that a clearance decision also ends access. |
  | 164.308(a)(4)(i) | Left out consistency with subpart E. The expected outputs named no procedure. |
  | 164.308(a)(4)(ii)(A) | Bound everyone. The older text and expected outputs named no procedure. |
  | 164.308(a)(4)(ii)(B) | Asked only to establish the policies, not to implement them, and limited the ways of access to appropriate system resources. |
  | 164.308(a)(4)(ii)(C) | The text named no procedure and left out what the rights give access to. |
  | 164.308(a)(5)(i) | Left out that all members are covered. |
  | 164.308(a)(5)(ii)(B) | The text and the expected outputs named no procedure. |
  | 164.308(a)(5)(ii)(C) | The text and the expected outputs named no procedure. |
  | 164.308(a)(5)(ii)(D) | Left out the protection of passwords. |
  | 164.308(a)(7)(i) | Left out other occurrences than emergencies, and implementation as needed. |
  | 164.308(a)(7)(ii)(A) | Left out creating the copies. The text and the expected outputs named no procedure. |
  | 164.308(a)(7)(ii)(B) | Was limited to emergencies and left out implementation as needed. The text and the expected outputs named no procedure. |
  | 164.308(a)(7)(ii)(C) | Left out implementation as needed and which processes are meant: those that protect the information. The text and the expected outputs named no procedure. |
  | 164.308(a)(7)(ii)(D) | Named emergency procedures in place of contingency plans, which can be read as 164.312(a)(2)(ii). |
  | 164.308(a)(7)(ii)(E) | Left out data and the purpose for the contingency plan. |
  | 164.308(a)(8) | Left out the measure of the evaluation: how far policies and procedures meet the rule. |
  | 164.308(b) | Covers (b)(1) for a covered entity and (b)(2) for a business associate; the text left out (b)(2). |
  | 164.308(b)(3) | Left out that the contract meets 164.314(a). |
  | 164.310(a)(1) | Left out the information systems. The text and the expected outputs named no procedure. |
  | 164.310(a)(2)(i) | Left out lost data, the two plans, and implementation as needed. |
  | 164.310(a)(2)(ii) | The text asked for plans, not for policies and procedures, and left out the equipment. |
  | 164.310(a)(2)(iii) | Left out visitors and access to software for testing and revision. The text named no procedure. |
  | 164.310(a)(2)(iv) | The text named no policy or procedure. |
  | 164.310(b) | Left out what the policies specify: the proper functions, the manner of performing them, and the physical surroundings. |
  | 164.310(c) | Left out that all workstations are covered, and the purpose: access only for authorized users. |
  | 164.310(d)(1) | Left out hardware, and the difference between movement into, out of and within a facility. The expected outputs named no procedure. |
  | 164.310(d)(2)(i) | Left out hardware. The text named no policy or procedure. |
  | 164.310(d)(2)(ii) | The text named no procedure. |
  | 164.310(d)(2)(iii) | The expected outputs asked for no record of movements. |
  | 164.310(d)(2)(iv) | Left out that the copy is exact and made when needed. |
  | 164.312(a)(1) | Left out the systems concerned, and that the access rights come from 164.308(a)(4). The expected outputs named no procedure. |
  | 164.312(a)(2)(ii) | Left out implementation as needed. |
  | 164.312(a)(2)(iii) | Left out that the system ends the session, not a person. The electronic procedure is a function of the system, not a written procedure. |
  | 164.312(a)(2)(iv) | Added the limit "as appropriate", which belongs to 164.312(e)(2)(ii). |
  | 164.312(b) | Left out systems that use the information without containing it, and the kinds of mechanism. |
  | 164.312(c)(1) | The expected outputs named no procedure. |
  | 164.312(d) | Left out the information concerned. The text and the expected outputs named no procedure. |
  | 164.312(e)(2)(i) | Left out detection and that the duty lasts until disposal. |
  | 164.314(a)(1) | Named safeguards; the regulation refers to the content rules of 164.314(a)(2). |
  | 164.314(a)(2)(i) | Left out breaches of unsecured information. Bound a covered entity with another arrangement, which has no contract. |
  | 164.314(a)(2)(ii) | Bound every covered entity, although the regulation offers it in place of a contract. The older text did not name the requirements that the arrangement meets. |
  | 164.316(a) | Left out the factors to take into account and the documentation of changes. |
  | 164.316(b)(1) | Left out that policies and procedures may be kept in electronic form, and records of activities. |
  | 164.316(b)(2)(iii) | Asked for an update at every periodic review; the regulation asks for updates as needed. |

- **Titles.** All 63 older clauses have a new title that names the subject. The older
  title only repeated the clause number. For the clauses that this list does not
  name, the title is the only change.

## What the tool does not do

- It never assigns risk scores, safety or security classes, documentation
  levels or acceptability. People accept risk, choose levels and approve.
- It never decides compliance. A clause state is a report of the evidence you
  recorded, as of the `--as-of` time you give. The package consumer's matrix
  prints these states:
  - **Compliant**: a direct fact is current at `--as-of`, and every record it
    cites has a good result that the program judged.
  - **Attested, not judged**: a direct fact is current and rests on a record
    whose content nothing judged, such as a document you supplied. Only the
    person who attested the fact says that it proves the clause.
  - **Needs disposition**: the cited evidence has findings that a person has to
    decide.
  - **Tailored**: a disposition is recorded with an owner, rationale and
    approval reference, and its attestation is current.
  - **Not compliant - undischarged**: nothing closes the clause.
  - **Not compliant - attestation not current**: a fact exists but its
    attestation has expired or is not yet valid. A `temporary_exception` past
    its end date prints **Not compliant - temporary exception expired**.
  - **Undetermined**: a context value the clause depends on is not declared.
    The applicability column shows Unresolved.
  - **Not applicable**: the declared context excludes the clause.

  "Not compliant" only means nothing current closes that clause. It is not a
  finding that you fail the regulation.
- Customer-owned clauses, where every expected output is a procedure, need
  your own written procedures. The pack records that you own them, not that
  they exist or are adequate.
- It gives no legal opinion and does not certify anything.

## Known limits

- **Your documents prove little by themselves.** An output that lists
  `customer-artifact` under `producers` accepts a document you supply, recorded
  with `quoin evidence record-customer-artifact`. The record shows who supplied
  the document, when, and where it is kept. It does not show that the content
  is adequate or unchanged, and nothing reads the document. A clause that rests
  on it prints as `Attested, not judged`: check that each reference points to
  the intended record.
- **Some outputs accept no evidence yet.** Their description says why after
  `No accepted evidence:`. A clause that expects such an output stays open
  unless you record a disposition for it. The most common causes are the output
  of a command and the check of a signature or approval.
  An older program version can show such a clause as "Compliant": see
  [Before you install or update](#before-you-install-or-update).
- **Typed records of your repository need a newer program.** An output that
  lists `repository-record:<type>` under `producers` accepts a record of that
  type, such as a requirement or a risk, cited in `evidenceRefs` as
  `repository-record://<commit>/<path>#sha256:<digest>`: the full commit id, the
  path from the root of the repository and the SHA-256 of the file. The record
  states `type: <type>`. An `FR`, `NFR`, `StR` or `ADR` record states no
  `object`; a record of any other type states `object: <type>` too. A clause
  that rests on it prints as `Attested, not judged`: nothing judges what the
  record says. No release of the program that records discharge facts reads such
  a record yet, so the record closes no clause there. A program version without
  the rule in [Before you install or update](#before-you-install-or-update) can
  still show the clause as "Compliant" on another record, such as a customer
  document.

## Development

Specification: [`spec/spec.md`](spec/spec.md). Clause data:
`spec_clauses_us_health/clauses/`. Content rules: [`CONTENT_RIGHTS.md`](CONTENT_RIGHTS.md).
Licensed under the AGPL-3.0-or-later.

The tests are Rust and run the Quire CLI pinned in `tools/package.json`.
There is no Python.

```bash
make modules        # npm ci in tools/: the pinned Quire CLI and modules
make test           # cargo test
make test-package   # the profiles, the matrix and this page with the installed programs
make publish-check  # quire publish-check on the module
make lint           # cargo fmt --check, clippy
make pack           # npm pack --dry-run
```

The main test suites: `clauses` evaluates each case in
`tests/fixtures/evaluate/<set file>/<case>.tsv`, whose `# set:` and
`# context:` lines name the set and context and whose body is the exact
`quire clauses evaluate --format tsv` output, and requires each
`tests/fixtures/invalid/<case>/` (a changed clause-set file, `command.txt`
and `expected-diagnostic.txt`) to fail with its named diagnostic. `publish`
runs `quire publish-check` on the module. `spec` validates `spec/` and the
synthetic corpus in `tests/corpus/`. `signatures` checks which Part 11 clauses
bind for which signatures against the recorded comparison with the regulation
in `tests/comparison/`; `source_comparison` does the same for the subject, the
duty, the style and the bound party of every HIPAA clause. The Cargo package is test-only: it is
never published and is not in the npm package.

When a clause changes, update its evaluation cases and review the TSV diff:
it shows every outcome the change moves. When a clause set gets a new version,
compare each clause with the source and record the result in
`tests/comparison/`. CI (`.github/workflows/ci.yml`) runs
the same targets and is dispatched manually; the release workflow runs
`make publish-check` before publishing.

`regulation_text`, `sources` and `crosswalk` compare the sets with the stored
text of the regulations and with the NIST workbook rows.
[`tests/fixtures/ecfr/README.md`](tests/fixtures/ecfr/README.md) says how to move
a set to a later date. [`spec/spec.md`](spec/spec.md#verification) lists the
other suites.

`make test-package` installs the module and prints the requirements matrix and
the trace matrix from recorded evidence, checks the documentation level against
the decision record (FR-022-AC-7 and AC-8), and runs the command blocks of this
page (FR-025). Set `PACKAGE_CONSUMER`, `QUOIN` and
`QUIRE` to the three programs. The person who releases the module runs it before
the tag; CI does not run it.

## Typed records that are not accepted yet

No output accepts these typed records of your repository: `vulnerability_management_plan`.
The authoring skeleton or example of each type is a valid record before you edit it, so
it could close a clause. Give the customer document that the output names.

Outputs still accept these other types, and their authoring skeletons are valid records
before you edit them too: `FR`, `NFR`, `StR`, `ADR`, `part`, `port`, `connection`,
`allocation`, `hazard`, `failure_mode`, `threat`, `risk`, `control` and `audit_event`.
The pack does not refuse such a record. Until the program that reads it refuses an
unedited skeleton, a person must check that each record you cite is filled in and is
about your product.

The key of each changed set ends in `-data2` because the
descriptions of its outputs changed: `us-congress/fdca-524b@2026-10-15-data2`, `us-fda/premarket-cybersecurity@2026-02-03-data2`.
Decisions and evidence recorded for a former key do not carry over.
