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
| Clause set `us-fda/21-cfr-11` | 21 CFR Part 11, eCFR snapshot dated 2026-11-12 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Clause set `us-fda/21-cfr-820` | 21 CFR Part 820 (QMSR), eCFR snapshot dated 2026-11-12 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Clause set `us-congress/fdca-524b` | FD&C Act § 524B, 21 U.S.C. § 360n-2, source snapshot dated 2026-10-15 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Clause set `us-fda/premarket-cybersecurity` | FDA, *Cybersecurity in Medical Devices: Quality Management System Considerations and Content of Premarket Submissions*, issued 2026-02-03 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Clause set `us-fda/premarket-device-software` | FDA, *Content of Premarket Submissions for Device Software Functions*, issued 2023-06-14 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Clause set `us-hhs/45-cfr-164-subpart-c` | 45 CFR Part 164 Subpart C, eCFR snapshot dated 2026-11-12 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Profile `fda-design-controls` | 21 CFR Part 820 (QMSR), eCFR snapshot dated 2026-11-12 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Profile `us-fda-premarket-software` | FDA device-software guidance issued 2023-06-14; FDA medical-device cybersecurity guidance issued 2026-02-03; FD&C Act § 524B (21 U.S.C. § 360n-2), source snapshot dated 2026-10-15 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |
| Profile `us-fda-qmsr-design-release` | 21 CFR Part 820 (QMSR), eCFR snapshot dated 2026-11-12 | not independently verified; authored and reviewed by AI agents | 2026-12-22 |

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
- **Quoin 0.47.0 and later do not evaluate the matrix.** The program that took
  this over applies the rule from the first release after 0.2.0.

With an older version, one customer document can show these clauses as
"Compliant" although evidence is missing:

- 30 clauses that must stay open, because another of their outputs accepts
  no evidence yet, for example `524B(b)(2)` of the FD&C Act;
- 11 clauses that need several customer documents.

An older version also shows 5 clauses as "Compliant" on a test run or a scan
alone. That has nothing to do with the customer documents, and earlier versions
of the pack have such clauses too.

Do not update the pack before you use a release with the rule. The git command
below installs the current default branch. To stay on the last release, name its
tag:

```sh
quoin module install github:agent-ix/spec-clauses-us-health//spec_clauses_us_health@v0.4.0
```

### The FDA premarket profile after version 0.4.0

`us-fda-premarket-software` now names documents that Dossier renders from your
records, where version 0.4.0 asked you to supply your own. It needs the first
Dossier release after 0.2.0. The `configuration_management_plan` record needs
`spec-objects-safety` 0.12.0 or later. Dossier 0.2.0 and earlier and
Quoin refuse the whole profile and write nothing.

| Section | Version 0.4.0 asked you for | Now | What you do |
| --- | --- | --- | --- |
| `VI.G` | `development-practices` | `DOS-LIFE` | Write a `lifecycle_practices` record in `dossier/sources/lifecycle_practices/`, with your declaration of conformity if you make one |
| `VI.G-enhanced` | `configuration-management-plan` | `DOS-CMP` and `software-maintenance-plan` | Write a `configuration_management_plan` record that names your `lifecycle_practices` record, and supply the maintenance plan |
| `CYB-2` | `security-risk-assessment` | `DOS-CRA` | Write `risk` and `control` records, with `## Residual Risk` and `## Decision Rationale` on each risk and `## Verification` on each control |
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

1. Declare your context, for example `system_type=closed`. Applicability is
   computed from context you supply. The pack never guesses it, and a clause
   whose context is missing shows as unresolved.
2. Evaluate a clause set to get a binding report with
   `quire clauses evaluate --module <installed module path> --authority <a> --set <s> --version <v> --json --context key=value`.
3. Record your discharge facts with `quoin evidence record-discharge`. A fact is
   either direct (evidence references plus an attestation) or a disposition.
   A disposition has a `decision` (`delegated`, `accepted_risk` or
   `temporary_exception`), an `owner`, a `rationale` and an `approvalRef`.
   Every fact, direct or disposition, needs an `attestation` object
   (`attestedBy`, `authority`, `attestedAt`, `expiresAt`). A
   `temporary_exception` also needs `decisionExpiresAt`, no later than the
   attestation's `expiresAt`.
4. Render the matrix for every set with `quoin discharge --rmm --pack`.
   `quoin discharge` exists in Quoin 0.46.0 and earlier only, and those
   versions do not check every output: see
   [Before you install or update](#before-you-install-or-update).

### Example

This is a real run in an empty git repository with a throwaway home
directory. It records evidence for one Part 11 clause and leaves the rest
open.

```sh
M=$HOME/.ix/filament/modules/spec_clauses_us_health   # installed module path

quire clauses evaluate --module $M --authority us-fda --set 21-cfr-11 \
  --version 2026-11-12 --json \
  --context system_type=closed --context electronic_signatures=not_used \
  > binding.json

cat > facts.json <<'JSON'
[{"kind": "direct", "clauseId": "11.10(a)",
  "evidenceRefs": ["evidence/matrix.json"],
  "attestation": {"attestedBy": "qa@example.com", "authority": "quality-lead",
                  "attestedAt": "2026-11-14T00:00:00Z",
                  "expiresAt": "2027-11-14T00:00:00Z"}}]
JSON

quoin evidence record-discharge --binding binding.json --facts facts.json

quoin discharge --rmm --pack spec_clauses_us_health --repo . \
  --as-of 2026-11-14T00:00:00Z \
  --context system_type=closed --context electronic_signatures=not_used
```

Trimmed output (the other sets' matrices and most rows are left out; the rest
is verbatim, including the Markdown escaping):

```text
# Requirements mapping matrix: us-fda/21-cfr-11@2026-11-12

| Req# | Applicability | Compliance | Evidence | Tailoring Description | Tailoring Rationale |
| --- | --- | --- | --- | --- | --- |
| 11.10\(a\) | Applicable | Compliant | evidence/matrix.json | - | - |
| 11.10\(b\) | Applicable | Not compliant - undischarged: no discharge fact | - | - | - |
| 11.30 | Not applicable | Not applicable | - | Not applicable per binding derivation | no reason given by the binding report |
```

A disposition goes in the same facts file. This one, for a temporary
exception, was accepted by `record-discharge`:

```json
{"kind": "disposition", "clauseId": "11.10(c)", "decision": "temporary_exception",
 "owner": "qa@example.com", "rationale": "Audit trail export is delivered next quarter.",
 "approvalRef": "evidence/approval.json", "decisionExpiresAt": "2027-02-01T00:00:00Z",
 "attestation": {"attestedBy": "qa@example.com", "authority": "quality-lead",
                 "attestedAt": "2026-11-14T00:00:00Z", "expiresAt": "2027-11-14T00:00:00Z"}}
```

It renders as `Tailored`, with the decision and approval reference in the
Tailoring Description column and the rationale in the Tailoring Rationale
column.

The same run lists the 524B clauses as `Unresolved` because the context did
not declare `cyber_device`.

## What each clause set needs

"Tool produces" lists outputs whose catalog entry names a Dossier, Quoin, Quire
or engineering-assurance command or capability. "You supply" lists everything
else: records you author, documents, procedures and settings. The tool never
fills these in.

Some of what you supply has a shipped record type, and `quire validate`
checks those records against its schema. The schema check does not judge
content. The record types the US tables rely on are `soup_record` (read by
`quoin soup report`), Anomaly documents (read by `quoin anomaly report`), and
the security records `control` (shown as `security.control`), `audit_event`,
`role`, `permission` and the other security record types for access control.
Requirements, architecture, threat, risk and hazard records have shipped types
too. Documents, procedures and records with no shipped type (the 820.35
complaint, service and device-identification records, the vulnerability
management plan under VI.B, and the 164.314 and 164.316 procedures) are checked
by nothing. "Nothing" under "Tool produces" means no command writes a report for
that clause, not that nothing checks your records.

### 21 CFR Part 11

Context: `system_type`, `electronic_signatures`, `signature_basis`,
`signature_method`, and for open systems one appropriateness choice per
paragraph of 11.10.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| 11.10 controls | Test and verification records (`quire matrix`, `quoin matrix`, `quoin evidence record`); audit trail (engineering-assurance `approval-trail` capability) | System validation evidence, access-control settings, written procedures, training records | 11.10(i) and 11.10(j) are your procedures and training |
| 11.30 | Signed-record verification (`signature-verify` capability) | Access-control settings | Open systems only |
| 11.50, 11.70 | Signed-record verification, signer registry and audit trail (`approval-trail`, `signature-verify`), signature meaning (`approval-verify`) | None beyond signing your records | Needs signed commits and an allowed-signers file |
| 11.100 | Signer registry and approval trail (`approval-trail`) | Evidence that the certification was submitted to FDA | The FDA certification is yours |
| 11.200, 11.300 | Signer registry (`approval-trail`) | Access-control settings, written procedures, validation evidence | 11.300(b) and (c) are your procedures |

### 21 CFR Part 820

Context: five `qmsr_*_applicability` choices (traceability, advisory notices,
design and development, life support, servicing).

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| 820.10 quality system | Release snapshot (`quoin release snapshot`), verification records (`quire matrix`, `quoin evidence record`), risk summary (`quoin risk-summary`) | Requirements and architecture records, device identification, written procedures, traceability, complaint, report and advisory-notice records | Most records are yours |
| 820.35 | Nothing | Complaint, service and device-identification records | Entirely customer records |
| 820.45 | Release snapshot (`quoin release snapshot`) | Written procedures, labeling inspection records | Procedures are yours |

### FD&C Act section 524B

Context: `cyber_device`, `additional_cybersecurity_regulation`.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| All 524B clauses | Component report (`quoin soup report`), anomaly report (`quoin anomaly report`), recorded scanner and SBOM results (`quoin evidence record --adapter osv-scanner`, `--adapter sbom`) | Security risk records, the SBOM itself (for example generated with Syft through `producer-execute`), vulnerability-management plan, evidence for any additional requirements FDA issues by regulation | The assessment of each finding is written by a person |

### FDA premarket cybersecurity guidance

Context: `cyber_device`. It affects only VII.C.1 to VII.C.3; the other clauses
do not depend on it.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| V.A to V.C | Threat model document (`dossier generate --doc threat-model`), cybersecurity risk assessment (`dossier generate --doc cybersecurity-risk-assessment`), data-flow findings (`quire relations --flow`), SBOM and component report, anomaly report, recorded test results (`quoin evidence record`) | Security `risk` and `control` records, architecture views document, dynamic and penetration test results | Threat model and assessment need your security records first |
| VI.B | Nothing | Vulnerability-management plan | Customer document |
| VII.C | Cybersecurity risk assessment (`dossier generate --doc cybersecurity-risk-assessment`), anomaly report, data-flow findings, SBOM and component report, recorded test results | Vulnerability-management plan, description of your cybersecurity processes | Findings need a person's assessment |

### FDA device-software guidance

Context: `documentation_level` (`basic` or `enhanced`). You choose the level;
the tool never assigns it.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| VI.A to VI.J | Risk summary (`quoin risk-summary`), verification records (`quire matrix`, `quoin evidence record`), release snapshot (`quoin release snapshot`), anomaly list (`quoin anomaly report`), lifecycle practices (`dossier generate --doc lifecycle-practices`), configuration management plan (`dossier generate --doc configuration-management-plan`) | Documentation-level statement, software description, requirements, architecture, design, procedures, `lifecycle_practices` and `configuration_management_plan` records, software maintenance plan | Enhanced-level clauses apply only if you declare it |

### HIPAA Security Rule

Context: `hipaa_role` (`covered_entity` or `business_associate`). It affects only
164.314(a)(2)(ii) and (iii); the rest of the set does not depend on it. Required
and addressable implementation specifications are handled separately; an
addressable one can be met directly, by an alternative measure, or by a
recorded decision that it is not reasonable and appropriate.

| Clauses | Tool produces | You supply | Limits |
| --- | --- | --- | --- |
| 164.308 administrative | Nothing | Security controls, risk records, written procedures, audit-logging and access-control records | Mostly procedures |
| 164.310 physical | Nothing | Security controls, written procedures | Mostly procedures |
| 164.312 technical | Health-data flow projection (`quire relations --health-data-flows`) | Access-control records, security controls, audit-logging records, procedures | Needs a declared architecture model |
| 164.314, 164.316 | Nothing | Written procedures and documentation | Procedures only |

## The documentation level is checked against your decision

The `us-fda-premarket-software` profile compares `documentation_level` in your
source-profile context with `level` in your documentation level decision record
(`documentation_level_decision`). The comparison is exact, so write the level as
`basic` or `enhanced` in both places. When they differ, the package document
`DOS-PKG` carries a `context_decision_mismatch` gap that names both values. A
level missing on either side is a `context_decision_missing` gap. `generate` and
`check` still finish when the levels differ. Both exit 1 for any gap, so read the
gap list, not the exit status.

The first Dossier release after 0.2.0 reads this profile. Dossier 0.2.0 and
earlier and Quoin refuse it and write nothing: see
[The FDA premarket profile after version 0.4.0](#the-fda-premarket-profile-after-version-040).

## What the tool does not do

- It never assigns risk scores, safety or security classes, documentation
  levels or acceptability. People accept risk, choose levels and approve.
- It never decides compliance. A clause state is a report of the evidence you
  recorded, as of the `--as-of` time you give. The matrix prints these states:
  - **Compliant**: a direct fact is recorded and its attestation is current at
    `--as-of`.
  - **Tailored**: a disposition is recorded with an owner, rationale and
    approval reference, and its attestation is current.
  - **Not compliant - undischarged: no discharge fact**: nothing is recorded
    for the clause.
  - **Not compliant - attestation not current**: a fact exists but its
    attestation has expired at `--as-of` (the matrix says "discharge fact is
    expired"). A `temporary_exception` past its end date prints
    **Not compliant - temporary exception expired**.
  - **Undetermined**: a context value the clause depends on is not declared.
    The applicability column shows Unresolved.
  - **Not applicable**: the declared context excludes the clause.

  "Not compliant" only means nothing current is recorded for that clause. It
  is not a finding that you fail the regulation.
- Customer-owned clauses, where every expected output is a procedure, need
  your own written procedures. The pack records that you own them, not that
  they exist or are adequate.
- It gives no legal opinion and does not certify anything.

## Known limits

- **Evidence checks are shallow.** `quoin discharge` shows a clause as
  compliant when a direct fact with evidence references and an attestation is
  recorded. In a test run on the current release, a reference to a file that does not exist was
  accepted the same way. Check that each evidence reference points to the
  intended file and that the file exists; the matrix does not check the
  referenced file.
- **Your documents prove little by themselves.** An output that lists
  `customer-artifact` under `producers` accepts a document you supply, recorded
  with `quoin evidence record-customer-artifact`. The record shows who supplied
  the document, when, and where it is kept. It does not show that the content
  is adequate or unchanged.
- **Some outputs accept no evidence yet.** Their description says why after
  `No accepted evidence:`. A clause that expects such an output stays open
  unless you record a disposition for it. The most common cause is typed
  records in the evaluated repository, such as requirements, architecture and
  risk records: no evidence record kind covers them yet.
  An older program version can show such a clause as "Compliant": see
  [Before you install or update](#before-you-install-or-update).

## Development

Specification: [`spec/spec.md`](spec/spec.md). Clause data:
`spec_clauses_us_health/clauses/`. Content rules: [`CONTENT_RIGHTS.md`](CONTENT_RIGHTS.md).
Licensed under the AGPL-3.0-or-later.

The tests are Rust and run the Quire CLI pinned in `tools/package.json`.
There is no Python.

```bash
make modules        # npm ci in tools/: the pinned Quire CLI and modules
make test           # cargo test
make publish-check  # quire publish-check on the module
make lint           # cargo fmt --check, clippy
make pack           # npm pack --dry-run
```

`cargo test` runs three suites. `clauses` evaluates each case in
`tests/fixtures/evaluate/<set file>/<case>.tsv`, whose `# set:` and
`# context:` lines name the set and context and whose body is the exact
`quire clauses evaluate --format tsv` output, and requires each
`tests/fixtures/invalid/<case>/` (a changed clause-set file, `command.txt`
and `expected-diagnostic.txt`) to fail with its named diagnostic. `publish`
runs `quire publish-check` on the module. `spec` validates `spec/` and the
synthetic corpus in `tests/corpus/`. The Cargo package is test-only: it is
never published and is not in the npm package.

When a clause changes, update its evaluation cases and review the TSV diff:
it shows every outcome the change moves. CI (`.github/workflows/ci.yml`) runs
the same targets and is dispatched manually; the release workflow runs
`make publish-check` before publishing.
