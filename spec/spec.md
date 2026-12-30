---
type: master-requirements
name: spec-clauses-us-health
org: agent-ix
component_type: clause-set-module
implementation_language: markdown
tags:
  - us-health-law
  - clause-sets
  - 21-cfr-part-11
  - 45-cfr-part-164-subpart-c
security_critical: false
---
# Master Requirements Specification

## Purpose

This specification defines the shared module and content conventions for the US
Health-Law Compliance Pack. Its sets describe obligations in 21 CFR Parts 11
and 820, 45 CFR Part 164 Subpart C, section 524B of the FD&C Act, and FDA
premarket guidance as original, concise clause summaries linked to public
sources. The pack lets a project record evidence or a customer-owned disposition
against each applicable clause and produce a requirements mapping matrix (RMM).
It does not determine whether a customer is legally compliant.

## Scope

### In Scope

- Repository `agent-ix/spec-clauses-us-health`, npm package
  `@agent-ix/spec-clauses-us-health`, and one quire module, the
  `spec_clauses_us_health` directory named by its package manifest.
- The Part 11, Part 820, and HIPAA Security Rule set identities, rights
  metadata, sources, clause identifiers, force, classification dimensions,
  applicability expressions, and expected outputs.
- The section 524B, FDA cybersecurity, and FDA device-software guidance set
  identities, rights metadata, clause tables, applicability and expected
  outputs.
- A stable output catalog for all US Health-Law sets in this repository; the
  EU pack may adopt the names in its own specification.
- Customer-owned obligations, the synthetic discharge corpus, and module
  packaging and CI boundaries.
- Public source attribution and the rule against reproducing paywalled standards.
- The Part 820 Quality Management System Regulation and FDA's June 2023
  premarket device-software guidance, with original clause summaries.

### Out of Scope

- Authored clause JSON, module implementation, CI workflow, publication gate,
  output bindings, and executable reference-corpus tests; these are subsequent
  implementation tickets.
- Legal interpretation, legal advice, certification, or a claim that use of this
  pack establishes regulatory compliance.
- Other US authorities and regulations not expressly named in the M1, M2, M3,
  M4, or cybersecurity milestones; these belong to later milestones.
- HIPAA Security Rule § 164.314(b), which applies specifically to group health
  plans and is outside the covered-entity/business-associate roles modeled here.
- Licensed packs, text incorporated by reference, and any engine change.

## System Overview

The repository ships a clause-only quire module. Its manifest lists every pack
set using module-relative paths in `clause_sets`; it declares no object types,
archetypes, or edges. It contains the sets defined in this specification. The
M1 set is `us-fda/21-cfr-11@2026-12-21`; the M4 set is
`us-hhs/45-cfr-164-subpart-c@2026-12-21`. Each version is the eCFR “up to date
as of” date read for that snapshot. A later eCFR snapshot is a new set version,
compared with `quire clauses diff`.

The M2 sets are `us-fda/21-cfr-820@2026-12-22` and
`us-fda/premarket-device-software@2023-06-14`. Their clause IDs and outputs
are defined in the M2 tables below. The pack does not determine regulatory
scope or infer product-specific applicability decisions.

Each set carries `rights.structure: citation_only`, `rights.text: original`,
`rights.clearance_ref: null`, plus an informational public-source
`rights.licence` basis. Each set's source metadata cites the public legal or
FDA source it describes. Clause titles and summaries are original wording.
Public law and FDA guidance may be named and cited; no text from a paywalled
standard, including material incorporated by reference, is included or
paraphrased.

The Part 11 set uses `system_type` (`closed`, `open`),
`electronic_signatures` (`used`, `not_used`),
`handwritten_signatures_on_electronic_records` (`used`, `not_used`),
`signature_basis`
(`non_biometric`, `biometric`),
`non_biometric_signature_elements` (`used`, `not_used`), `signature_method`
(`identification_code_password`, `other`). For each § 11.10 paragraph, the pack
also declares an unordered
`open_system_11_10_<letter>_applicability` dimension with values `appropriate`
and `not_appropriate`. The signature method and each open-system applicability
value are supplied by the user; the pack does not infer them. Section 11.10
controls bind for closed systems. For open systems, each control remains
unresolved until the user classifies that control as appropriate or not
appropriate under § 11.30. Sections 11.50 and 11.70 bind when electronic
signatures or handwritten signatures executed to electronic records are used,
each kind through its own clauses, because each has its own evidence;
§§ 11.100–11.300 concern electronic signatures only. Section 11.300 binds only
for signatures that the user classifies as using an identification-code/password
method. Section 11.200(a) also binds when biometrics are combined with any
element that is not based on biometrics. Applicability uses the existing
`clause-set-v1` expression model. The Part 11 clause table below is normative
for identifiers, applicability, and output names. The clause content ticket
authors original concise summaries from the listed citations.

### Part 11 Clause Table

All clauses have force `mandatory`. Each output name resolves to the shared
catalog below. `all[...]` denotes the engine's `all` expression and each
`eq` is an equality condition.

| Clause ID | Applicability | Expected outputs |
|---|---|---|
| `11.10(a)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_a_applicability appropriate]]` | `system-validation`, `verification-records` |
| `11.10(b)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_b_applicability appropriate]]` | `verification-records` |
| `11.10(c)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_c_applicability appropriate]]` | `audit-trail` |
| `11.10(d)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_d_applicability appropriate]]` | `access-control` |
| `11.10(e)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_e_applicability appropriate]]` | `audit-trail` |
| `11.10(f)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_f_applicability appropriate]]` | `system-validation`, `written-procedure` |
| `11.10(g)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_g_applicability appropriate]]` | `access-control` |
| `11.10(h)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_h_applicability appropriate]]` | `system-validation` |
| `11.10(i)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_i_applicability appropriate]]` | `training-record` |
| `11.10(j)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_j_applicability appropriate]]` | `written-procedure` |
| `11.10(k)` | `any[eq system_type closed, all[eq system_type open, eq open_system_11_10_k_applicability appropriate]]` | `access-control`, `audit-trail` |
| `11.30` | `eq system_type open` | `signed-record`, `access-control` |
| `11.50(a)` | `eq electronic_signatures used` | `signed-record`, `signer-registry`, `signature-meaning` |
| `11.50(a)-handwritten` | `eq handwritten_signatures_on_electronic_records used` | `handwritten-signature-records` |
| `11.50(b)` | `eq electronic_signatures used` | `signed-record`, `audit-trail` |
| `11.50(b)-handwritten` | `eq handwritten_signatures_on_electronic_records used` | `handwritten-signature-records` |
| `11.70` | `eq electronic_signatures used` | `signed-record` |
| `11.70-handwritten` | `eq handwritten_signatures_on_electronic_records used` | `handwritten-signature-records` |
| `11.100(a)` | `eq electronic_signatures used` | `signer-registry` |
| `11.100(b)` | `eq electronic_signatures used` | `signer-registry`, `approval-trail` |
| `11.100(c)` | `eq electronic_signatures used` | `fda-certification-record` |
| `11.200(a)` | `all[eq electronic_signatures used, any[eq signature_basis non_biometric, eq signature_method identification_code_password, eq non_biometric_signature_elements used]]` | `signer-registry`, `access-control`, `written-procedure` |
| `11.200(b)` | `all[eq electronic_signatures used, eq signature_basis biometric]` | `access-control`, `system-validation` |
| `11.300(a)` | `all[eq electronic_signatures used, eq signature_method identification_code_password]` | `signer-registry`, `access-control` |
| `11.300(b)` | `all[eq electronic_signatures used, eq signature_method identification_code_password]` | `written-procedure` |
| `11.300(c)` | `all[eq electronic_signatures used, eq signature_method identification_code_password]` | `written-procedure` |
| `11.300(d)` | `all[eq electronic_signatures used, eq signature_method identification_code_password]` | `access-control`, `written-procedure` |
| `11.300(e)` | `all[eq electronic_signatures used, eq signature_method identification_code_password]` | `system-validation` |

Sections 11.1–11.3 establish scope, implementation, and definitions and are not
clauses in this set. Paragraph IDs retain the CFR designator, including
subparagraph letters. The `-handwritten` suffix marks the duty of the same
paragraph for handwritten signatures. The list above contains 28 clause IDs.

### Section 524B Clause Table

The set identity is `us-congress/fdca-524b@2026-10-15-data2`, matching the US Code
source text in effect through Public Law 119-124 (October 15, 2026). Clause
summaries use original wording. The user supplies `cyber_device` as `yes` or
`no`, recording an assessment of the definition in 21 U.S.C. § 360n-2(c); the
pack never derives this value. Every clause has force `mandatory` and applies
only when `cyber_device=yes`. With the value absent, applicability is
unresolved; with `no`, each clause is not binding. Section 524B(b)(4) requires
compliance with additional cybersecurity requirements established by regulation.
No such regulation has been issued, so `524B(b)(4)` also depends on the
user-supplied `additional_cybersecurity_regulation` dimension (`issued` or
`none_issued`): with `none_issued` the clause is not binding, with `issued` it
binds and its output is customer-supplied, and with the value absent it is
unresolved. With `none_issued` the clause is not binding even when `cyber_device`
is absent. The pack never derives this value.

| Clause ID | Applicability | Expected outputs |
|---|---|---|
| `524B(a)` | `eq cyber_device yes` | `security-risk-records`, `soup-list` |
| `524B(b)(1)` | `eq cyber_device yes` | `vulnerability-management-plan`, `vulnerability-assessment` |
| `524B(b)(2)` | `eq cyber_device yes` | `security-risk-records`, `vulnerability-management-plan` |
| `524B(b)(2)(A)` | `eq cyber_device yes` | `security-risk-records`, `vulnerability-management-plan` |
| `524B(b)(2)(B)` | `eq cyber_device yes` | `security-risk-records`, `vulnerability-management-plan` |
| `524B(b)(3)` | `eq cyber_device yes` | `sbom` |
| `524B(b)(4)` | `all[eq cyber_device yes, eq additional_cybersecurity_regulation issued]` | `additional-cybersecurity-requirement-records` |

### FDA Premarket Cybersecurity Guidance Clause Table

The set identity is `us-fda/premarket-cybersecurity@2026-02-03-data2`, matching the
date on the FDA's current final guidance PDF. Its general recommendation clauses
have force `recommended` and always apply. The section VII clauses are
recommended and apply only when `cyber_device=yes`. For guidance applicability,
the user supplies the same `cyber_device` value; the pack does not infer it.

| Clause ID | Applicability | Expected outputs |
|---|---|---|
| `V.A.1` | Always | `threat-model` |
| `V.A.2` | Always | `security-risk-assessment` |
| `V.A.4` | Always | `sbom` |
| `V.A.5` | Always | `vulnerability-assessment` |
| `V.B.2` | Always | `security-architecture-views` |
| `V.C` | Always | `cybersecurity-test-results` |
| `VI.B` | Always | `vulnerability-management-plan` |
| `VII.C.1` | `eq cyber_device yes` | `vulnerability-management-plan`, `vulnerability-assessment` |
| `VII.C.2` | `eq cyber_device yes` | `security-risk-assessment`, `security-architecture-views`, `cybersecurity-test-results` |
| `VII.C.3` | `eq cyber_device yes` | `sbom` |

### HIPAA Security Rule Clause Table

The M4 set identity is `us-hhs/45-cfr-164-subpart-c@2026-12-21`; its source is
45 CFR Part 164 Subpart C, Security Standards for the Protection of Electronic
Protected Health Information. The source is the official eCFR snapshot linked in
References. Each standard and each implementation specification listed below
is one `mandatory` clause. A standard without implementation specifications
has style `required`. `required` and `addressable` are styles, not force
values. For an addressable specification, `direct` means implemented as
written. Another disposition is not inferred from the style or from an
applicability result: only a human may record a disposition fact with decision
`accepted_risk`, non-empty rationale, and a named person in `approvalRef`.
That decision and its rationale and approver SHALL be visible in the RMM
tailoring columns. The module SHALL NOT choose or generate a disposition.

`hipaa_role` has unordered values `covered_entity` and
`business_associate`. Clauses not marked role-specific apply to both roles.
The role-specific clauses under § 164.314(a)(2) apply as shown; the dimension
does not make any legal determination. `clearinghouse_in_larger_organization`
(`yes`, `no`) and `business_associate_arrangement` (`contract`,
`other_arrangement`) are supplied by the user. § 164.314(b) is excluded because it
addresses group health plans and their plan sponsors, a role outside this
covered-entity/business-associate set. It must not be silently treated as
covered by either value.

| Clause ID | Type | Style | Applicability | Expected outputs |
|---|---|---|---|---|
| `164.306(e)` | Standard | required | both roles | `security-measure-review-records` |
| `164.308(a)(1)(i)` | Standard | required | both roles | `security-controls`, `security-risk-records`, `written-procedure` |
| `164.308(a)(1)(ii)(A)` | Implementation specification | required | both roles | `security-risk-records` |
| `164.308(a)(1)(ii)(B)` | Implementation specification | required | both roles | `security-controls`, `security-risk-records` |
| `164.308(a)(1)(ii)(C)` | Implementation specification | required | both roles | `written-procedure` |
| `164.308(a)(1)(ii)(D)` | Implementation specification | required | both roles | `audit-logging`, `written-procedure` |
| `164.308(a)(2)` | Standard | required | both roles | `security-controls` |
| `164.308(a)(3)(i)` | Standard | required | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(3)(ii)(A)` | Implementation specification | addressable | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(3)(ii)(B)` | Implementation specification | addressable | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(3)(ii)(C)` | Implementation specification | addressable | both roles | `ephi-access-control`, `security-controls`, `written-procedure` |
| `164.308(a)(4)(i)` | Standard | required | both roles | `ephi-access-control`, `security-controls`, `written-procedure` |
| `164.308(a)(4)(ii)(A)` | Implementation specification | required | `clearinghouse_in_larger_organization=yes` | `ephi-access-control`, `written-procedure` |
| `164.308(a)(4)(ii)(B)` | Implementation specification | addressable | both roles | `ephi-access-control`, `written-procedure` |
| `164.308(a)(4)(ii)(C)` | Implementation specification | addressable | both roles | `ephi-access-control`, `written-procedure` |
| `164.308(a)(5)(i)` | Standard | required | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(5)(ii)(A)` | Implementation specification | addressable | both roles | `written-procedure` |
| `164.308(a)(5)(ii)(B)` | Implementation specification | addressable | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(5)(ii)(C)` | Implementation specification | addressable | both roles | `audit-logging`, `security-controls`, `written-procedure` |
| `164.308(a)(5)(ii)(D)` | Implementation specification | addressable | both roles | `ephi-access-control`, `security-controls`, `written-procedure` |
| `164.308(a)(6)(i)` | Standard | required | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(6)(ii)` | Implementation specification | required | both roles | `security-incident-records` |
| `164.308(a)(7)(i)` | Standard | required | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(7)(ii)(A)` | Implementation specification | required | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(7)(ii)(B)` | Implementation specification | required | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(7)(ii)(C)` | Implementation specification | required | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(7)(ii)(D)` | Implementation specification | addressable | both roles | `security-controls`, `written-procedure` |
| `164.308(a)(7)(ii)(E)` | Implementation specification | addressable | both roles | `security-risk-records` |
| `164.308(a)(8)` | Standard | required | both roles | `security-evaluation-report` |
| `164.308(b)` | Standard | required | both roles | `business-associate-contract` |
| `164.308(b)(3)` | Implementation specification | required | both roles | `business-associate-contract` |
| `164.310(a)(1)` | Standard | required | both roles | `security-controls`, `written-procedure` |
| `164.310(a)(2)(i)` | Implementation specification | addressable | both roles | `security-controls`, `written-procedure` |
| `164.310(a)(2)(ii)` | Implementation specification | addressable | both roles | `security-controls`, `written-procedure` |
| `164.310(a)(2)(iii)` | Implementation specification | addressable | both roles | `security-controls`, `written-procedure` |
| `164.310(a)(2)(iv)` | Implementation specification | addressable | both roles | `security-controls`, `written-procedure` |
| `164.310(b)` | Standard | required | both roles | `security-controls`, `written-procedure` |
| `164.310(c)` | Standard | required | both roles | `security-controls` |
| `164.310(d)(1)` | Standard | required | both roles | `security-controls`, `written-procedure` |
| `164.310(d)(2)(i)` | Implementation specification | required | both roles | `security-controls`, `written-procedure` |
| `164.310(d)(2)(ii)` | Implementation specification | required | both roles | `security-controls`, `written-procedure` |
| `164.310(d)(2)(iii)` | Implementation specification | addressable | both roles | `hardware-media-movement-records` |
| `164.310(d)(2)(iv)` | Implementation specification | addressable | both roles | `security-controls` |
| `164.312(a)(1)` | Standard | required | both roles | `ephi-access-control`, `security-controls`, `written-procedure` |
| `164.312(a)(2)(i)` | Implementation specification | required | both roles | `ephi-access-control` |
| `164.312(a)(2)(ii)` | Implementation specification | required | both roles | `ephi-access-control`, `written-procedure` |
| `164.312(a)(2)(iii)` | Implementation specification | addressable | both roles | `ephi-access-control`, `security-controls` |
| `164.312(a)(2)(iv)` | Implementation specification | addressable | both roles | `security-controls` |
| `164.312(b)` | Standard | required | both roles | `audit-logging` |
| `164.312(c)(1)` | Standard | required | both roles | `security-controls`, `written-procedure` |
| `164.312(c)(2)` | Implementation specification | addressable | both roles | `security-controls` |
| `164.312(d)` | Standard | required | both roles | `ephi-access-control`, `security-controls`, `written-procedure` |
| `164.312(e)(1)` | Standard | required | both roles | `health-data-flows`, `security-controls` |
| `164.312(e)(2)(i)` | Implementation specification | addressable | both roles | `health-data-flows`, `security-controls` |
| `164.312(e)(2)(ii)` | Implementation specification | addressable | both roles | `health-data-flows`, `security-controls` |
| `164.314(a)(1)` | Standard | required | both roles | `business-associate-contract` |
| `164.314(a)(2)(i)` | Implementation specification | required | `hipaa_role=business_associate`, or `business_associate_arrangement=contract` | `business-associate-contract` |
| `164.314(a)(2)(ii)` | Implementation specification | required | `hipaa_role=covered_entity`, `business_associate_arrangement=other_arrangement` | `business-associate-contract` |
| `164.314(a)(2)(iii)` | Implementation specification | required | `hipaa_role=business_associate` | `business-associate-contract` |
| `164.316(a)` | Standard | required | both roles | `written-procedure` |
| `164.316(b)(1)` | Standard | required | both roles | `written-procedure` |
| `164.316(b)(2)(i)` | Implementation specification | required | both roles | `written-procedure` |
| `164.316(b)(2)(ii)` | Implementation specification | required | both roles | `written-procedure` |
| `164.316(b)(2)(iii)` | Implementation specification | required | both roles | `written-procedure` |

Each clause has at least one expected output. `access-control` and
`audit-trail` describe the development repository (repository permissions,
branch rules, git and signed-approval history) and are not used by this set:
the Security Rule safeguards concern the customer's ePHI system, so access
control uses `ephi-access-control` and audit controls use `audit-logging`.
Physical-access clause § 164.310(a)(2)(iii) uses `security-controls` and
`written-procedure`, and encryption clause § 164.312(a)(2)(iv) uses
`security-controls` only, rather than an access-control record. `security-controls` denotes
customer control records, cited as `repository-record:control`.
`health-data-flows` is produced by `quire relations --health-data-flows` from
the declared architecture model. The table specifies
the required clause and output design.

### NIST SP 800-66 Rev. 2 Crosswalk Plan

The crosswalk source is NIST CPRT's published SP 800-66 Rev. 2 to SP 800-53
Rev. 5.1.1 workbook, framework identifier `SP800-66R2-800-53R5.1.1`, version
`1.0.0`. The exact source-element-to-target pair table and one-based workbook
row locators are normative in [FR-013](./functional/FR-013-hipaa-nist-crosswalk-source-and-target.md). The workbook does not expose CPRT internal relationship IDs. Its row locator, source element, target, workbook identity, and retained focal-to-reference direction identify each published relationship without inventing an ID. PLAT-1616 SHALL verify target control identifiers in the
installed `nist/sp800-53@5.2.0` catalog and record any source-to-target
normalization. The crosswalk SHALL include at least one verified target for
each of §§ 164.308, 164.310, 164.312, 164.314(a), and 164.316, and SHALL mark
unmapped source clauses explicitly rather than infer a match from similar
wording.

| Security Rule standard | Source in the crosswalk | Target version | Minimum coverage |
|---|---|---|---|
| `164.308` Administrative safeguards | NIST CPRT published SP 800-66 Rev. 2 to SP 800-53 Rev. 5.1.1 workbook; exact pairs and row locators in FR-013 | `nist/sp800-53@5.2.0` | At least one source-backed target for each standard; retain worksheet/row provenance and source direction |
| `164.310` Physical safeguards | Same workbook and FR-013 pair table | `nist/sp800-53@5.2.0` | Same; list source elements with no relationship as unmapped |
| `164.312` Technical safeguards | Same workbook and FR-013 pair table | `nist/sp800-53@5.2.0` | Same; verify each target exists in the installed target catalog |
| `164.314(a)` Organizational requirements | Same workbook and FR-013 pair table | `nist/sp800-53@5.2.0` | Same; do not extend mapping to excluded § 164.314(b) |
| `164.316` Policies and procedures and documentation requirements | Same workbook and FR-013 pair table | `nist/sp800-53@5.2.0` | Same; retain exact workbook row provenance and source direction |

### M2 Part 820 Quality Management System Regulation Clause Table

The M2 Part 820 set is `us-fda/21-cfr-820@2026-12-22`, sourced from the eCFR
snapshot for Title 21 up to date as of 2026-12-22. Only sections imposing an
actionable manufacturer obligation are clauses. §§ 820.1, 820.3, and 820.7
provide scope, definitions, and incorporation-by-reference information; §
820.5 and §§ 820.20–820.30 are reserved. None is a clause. Each clause summary
says in original wording who must do what, and names an incorporated clause of
ISO 13485 only by its number, without restating its requirements.

All clauses have force `mandatory`. Applicability dimensions are human-supplied
facts. The evaluator does not infer whether a statutory condition applies to a
device or manufacturer. A missing dimension leaves that dependent clause
unresolved; `not_applicable` leaves it not binding.

| Clause ID | Applicability | Expected outputs | IBR relationship in source |
|---|---|---|---|
| `820.10(a)` | unconditional | `quality-management-system-documentation` | yes |
| `820.10(b)(1)` | unconditional | `device-identification-record` | yes |
| `820.10(b)(2)` | `eq qmsr_traceability_applicability applies` | `written-procedure`, `traceability-records` | yes |
| `820.10(b)(3)` | unconditional | `complaint-records`, `regulatory-report-records` | yes |
| `820.10(b)(4)` | `eq qmsr_advisory_notice_applicability applies` | `written-procedure`, `advisory-notice-records` | yes |
| `820.10(c)` | `eq qmsr_design_development_applicability applies` | `software-requirements`, `software-architecture`, `verification-records`, `risk-management-records` | yes |
| `820.10(d)` | `eq qmsr_life_support_applicability applies` | `traceability-records` | yes |
| `820.35(a)` | unconditional | `complaint-records` | yes |
| `820.35(b)` | `eq qmsr_servicing_applicability applies` | `service-records` | yes |
| `820.35(c)` | unconditional | `device-identification-record` | yes |
| `820.45(a)` | unconditional | `written-procedure`, `labeling-inspection-records` | yes |
| `820.45(b)` | unconditional | `release-record` | yes |
| `820.45(c)` | unconditional | `written-procedure`, `labeling-inspection-records` | yes |

The dimension declarations are `qmsr_traceability_applicability`,
`qmsr_advisory_notice_applicability`,
`qmsr_design_development_applicability`, `qmsr_life_support_applicability`,
and `qmsr_servicing_applicability`; each has unordered values `applies` and
`not_applicable`. A person selects each value. In particular, the class and
device-category conditions in § 820.10(c) are not inferred from a `device_class`
value. The table records every clause identifier, applicability condition,
output, and incorporated-by-reference boundary required for the Part 820 set.

### M2 FDA Premarket Device-Software Guidance Clause Table

The M2 premarket set is `us-fda/premarket-device-software@2023-06-14`, sourced
from FDA's *Content of Premarket Submissions for Device Software Functions*
guidance issued June 14, 2023. The guidance is nonbinding and the set's clauses
have force `recommended`. IDs refer to Sections VI.A–VI.J. Clause content uses
original summaries. Where the guidance offers a declaration of conformity to a
consensus standard, the summary names that standard and the subclauses the
guidance lists, without restating them; a consensus standard is not a clause
source.

`documentation_level` is an ordered dimension `[[basic], [enhanced]]` selected
by a person. `at_least documentation_level basic` binds a baseline row at either
level. `at_least documentation_level enhanced` binds only at the enhanced
level. A missing value leaves every row unresolved. No set logic selects or
infers a documentation level.

| Clause ID | Documentation level | Applicability | Expected outputs |
|---|---|---|---|
| `VI.A` | basic and enhanced | `at_least documentation_level basic` | `documentation-level-decision` |
| `VI.B` | basic and enhanced | `at_least documentation_level basic` | `software-description` |
| `VI.C` | basic and enhanced | `at_least documentation_level basic` | `risk-management-records` |
| `VI.D` | basic and enhanced | `at_least documentation_level basic` | `software-requirements` |
| `VI.E` | basic and enhanced | `at_least documentation_level basic` | `software-architecture` |
| `VI.F.enhanced` | enhanced | `at_least documentation_level enhanced` | `software-design` |
| `VI.G` | basic and enhanced | `at_least documentation_level basic` | `written-procedure` |
| `VI.G.enhanced` | enhanced | `at_least documentation_level enhanced` | `configuration-management-plan` |
| `VI.H` | basic and enhanced | `at_least documentation_level basic` | `verification-records` |
| `VI.H.enhanced` | enhanced | `at_least documentation_level enhanced` | `verification-records` |
| `VI.I` | basic and enhanced | `at_least documentation_level basic` | `release-record` |
| `VI.J` | basic and enhanced | `at_least documentation_level basic` | `anomaly-list` |

These are the complete Section VI clause identifiers. The §
VI.F software-design specification is an enhanced-only submission clause; the
basic-level treatment is not a premarket-submission recommendation. Enhanced
§ VI.G and VI.H rows state only the added documentation beyond their baseline
rows. The table is the normative source for ids, force, level, and output names.

### M2 Output Producer Mapping

The M2 output map is normative for the premarket device-software and Part 820
sets. It connects each clause output to the capability or command that can
produce its artifact. A listed producer is a command or module artifact type
in the installed toolchain, except a command of the package consumer, which comes from the
first package consumer release after 0.2.0 and not from the installed toolchain. Naming a
capability does not assert that an instance exists in
a customer's repository. An output with no producer is customer-provided or
customer-owned. Its clause stays open until a customer supplies evidence.

Customer-provided outputs and customer-owned procedures are not generated by
this toolchain. Their output rows identify the customer as owner. The map never creates facts;
facts are recorded against artifact instances with a person's attestation.

| M2 clause IDs | Output name | Kind | Producer or customer owner |
|---|---|---|---|
| `VI.C`, `820.10(c)` | `risk-management-records` | `record` | `spec-objects-safety` `hazard` and `failure_mode` artifacts; the package consumer's `risk-summary`; rendered by the package consumer's `generate --doc risk-management` |
| `VI.A` | `documentation-level-decision` | `document` | Customer-provided statement of the chosen documentation level (basic or enhanced) and the reasons for the choice; a person decides the level and the toolchain never assigns it; no toolchain producer |
| `VI.B` | `software-description` | `document` | Customer-provided software function, input, output, and platform description; no toolchain producer |
| `820.10(a)` | `quality-management-system-documentation` | `document` | Customer-provided documentation of the manufacturer's quality management system; no toolchain producer |
| `VI.D`, `820.10(c)` | `software-requirements` | `record` | Requirements authored with the `spec-artifacts-iso` StR, FR, and NFR archetypes; rendered as the SRS by the package consumer's `generate --doc srs` |
| `VI.E`, `820.10(c)` | `software-architecture` | `record` | `spec-objects-architecture` `part`, `port`, `connection`, and `allocation` artifacts; ADR artifacts from `spec-artifacts-process`; rendered by the package consumer's `generate --doc architecture` |
| `VI.F.enhanced` | `software-design` | `document` | Customer-provided software design specification; no toolchain producer |
| `VI.G`, `820.10(b)(2)`, `820.10(b)(4)`, `820.45(a)`, `820.45(c)` | `written-procedure` | `procedure` | Customer-owned written procedure; no toolchain producer |
| `VI.G.enhanced` | `configuration-management-plan` | `document` | Configuration-management and maintenance plans: the package consumer's `generate --doc configuration-management-plan` renders the configuration management plan from the `configuration_management_plan` record the customer authors, or it is a customer-provided document; the maintenance plan is always a customer-provided document |
| `VI.H`, `VI.H.enhanced`, `820.10(c)` | `verification-records` | `record` | `quire matrix` / `quoin matrix` results and `quoin evidence record`; rendered by the package consumer's `generate --doc verification-report` and `--doc trace-matrix` |
| `VI.I`, `820.45(b)` | `release-record` | `record` | Release evidence snapshot produced by the package consumer's `release snapshot`; rendered by the package consumer's `generate --doc release-record` |
| `VI.J` | `anomaly-list` | `record` | Unresolved anomalies reported by the package consumer's `anomaly report`; rendered by the package consumer's `generate --doc anomalies` |
| `820.10(b)(1)`, `820.35(c)` | `device-identification-record` | `record` | Customer-provided device identity and UDI assignment records; no toolchain producer |
| `820.10(b)(2)`, `820.10(d)` | `traceability-records` | `record` | Customer-provided traceability procedures and device or batch records; no toolchain producer |
| `820.10(b)(3)`, `820.35(a)` | `complaint-records` | `record` | Customer-provided complaint intake, evaluation, investigation, and response records; no toolchain producer |
| `820.10(b)(3)` | `regulatory-report-records` | `record` | Customer-provided records of reports to regulatory authorities; no toolchain producer |
| `820.10(b)(4)` | `advisory-notice-records` | `record` | Customer-provided records of advisory notices and related actions; no toolchain producer |
| `820.35(b)` | `service-records` | `record` | Customer-provided device servicing records; no toolchain producer |
| `820.45(a)`, `820.45(c)` | `labeling-inspection-records` | `record` | Customer-provided labeling and packaging inspection records; no toolchain producer |

The eight Part 820 outputs for quality-system documentation, device identity,
traceability, complaints, regulatory reports, advisory notices, servicing, and
labeling inspection are customer-provided documents. No toolchain command produces them, and no clause
fact is created from the catalog or this map.

### US Health-Law Output Catalog

Every US set in this repository declares only the outputs it uses. When an
output name is reused here, its kind and description remain identical across
the US sets. The cross-set test enforces this local convention; there is no
engine-level pack catalog. The EU pack may adopt these names, but this spec
does not claim cross-repository enforcement.

| Name | Kind | Description |
|---|---|---|
| `audit-trail` | `record` | Git history and signed-approval history produced by the `approval-trail` capability for the record. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| `signed-record` | `record` | Signed commits and tags verified by the `signature-verify` capability. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| `signer-registry` | `record` | Allowed-signers mapping from signing key to named person, read by the `approval-trail` capability. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| `signature-meaning` | `record` | The `Signed-off-meaning:` trailer verified by the `approval-verify` capability. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| `fda-certification-record` | `record` | Evidence that the electronic-signature certification was submitted to FDA. |
| `approval-trail` | `record` | Signed approval history for a record produced by the `approval-trail` capability. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| `access-control` | `record` | Repository permission and branch-rule settings, in a file that a person at the customer exported or wrote down. |
| `system-validation` | `record` | Validation evidence for the toolchain's intended use. |
| `written-procedure` | `procedure` | Customer-owned written procedure. |
| `training-record` | `procedure` | Customer-owned training record. |
| `handwritten-signature-records` | `record` | Customer-provided evidence of how each handwritten signature executed to an electronic record shows its details and is linked to its record. |
| `security-measure-review-records` | `record` | Customer-provided records of each review of the security measures: what was reviewed, what was modified, and the documentation updated. |
| `security-evaluation-report` | `document` | Customer-provided report of the periodic technical and nontechnical evaluation: how far the security policies and procedures meet the Security Rule. |
| `hardware-media-movement-records` | `record` | Customer-provided records of the movements of hardware and electronic media, and of the person responsible for each. |
| `business-associate-contract` | `document` | Customer-provided business associate contract or other arrangement. |
| `risk-management-records` | `record` | `spec-objects-safety` `hazard` and `failure_mode` artifacts; the package consumer's `risk-summary`. |
| `software-requirements` | `record` | Requirements authored with the `spec-artifacts-iso` StR, FR, and NFR archetypes. |
| `software-architecture` | `record` | `spec-objects-architecture` `part`, `port`, `connection`, and `allocation` artifacts; ADR artifacts from `spec-artifacts-process`. |
| `verification-records` | `record` | `quire matrix` / `quoin matrix` results and `quoin evidence record`. |
| `soup-list` | `record` | Software of unknown provenance (SOUP) report produced by the package consumer's `soup report`. No accepted evidence: only the output of the command proves this, and this set names no evidence record kind for it yet. |
| `security-risk-records` | `record` | `spec-objects-security` threat, risk, and control records. |
| `anomaly-list` | `record` | Unresolved anomalies reported by the package consumer's `anomaly report`. No accepted evidence: only the output of the command proves this, and this set names no evidence record kind for it yet. |
| `release-record` | `record` | Release evidence snapshot produced by the package consumer's `release snapshot`. No accepted evidence: only the output of the command proves this, and this set names no evidence record kind for it yet. |
| `audit-logging` | `record` | `security.audit_event` records and associated retention evidence. |
| `security-incident-records` | `record` | Customer-provided records of security incidents: what happened, the response, the harm reduced, and the outcome; no toolchain producer. |
| `security-controls` | `record` | `security.control` records. |
| `health-data-flows` | `record` | Health-data flow projection produced by `quire relations --health-data-flows` from the declared architecture model. No accepted evidence: only the output of the command proves this, and this set names no evidence record kind for it yet. |
| `ephi-access-control` | `record` | Access-control records for the ePHI system: `spec-objects-security` `security.role`, `security.permission`, `security.auth_flow`, `security.mfa_method`, `security.password_policy` and `security.session_config` records the customer authors, or customer-supplied evidence; the clause set defines no producer. |
| `threat-model` | `record` | Product threat model and trust-boundary analysis, generated from `spec-objects-security` threat model records. No accepted evidence: only the document generated from those records proves this, and this set names no evidence record kind for it yet. |
| `security-risk-assessment` | `document` | Cybersecurity risk assessment covering risks, controls, residual risk, and the rationale for each risk decision: the package consumer's `generate --doc cybersecurity-risk-assessment` renders it from the `spec-objects-security` risk and control records the customer authors, or it is a customer-provided document. The generated document has no risk scoring methods, acceptance criteria or method for transferring security risks into the safety risk assessment; the customer supplies these. |
| `security-architecture-views` | `record` | Security-relevant data-flow findings reported by `quire relations --flow` over `spec-objects-security` trust boundaries; the architecture views document itself is customer-provided. No accepted evidence: the customer's document alone does not show the result of the data-flow check, and this set names no evidence record kind for that result yet. |
| `vulnerability-assessment` | `record` | Unresolved anomalies reported by the package consumer's `anomaly report` and vulnerability findings recorded with `quoin evidence record --adapter osv-scanner`; the assessment of each is authored by a person. |
| `cybersecurity-test-results` | `record` | Security test runs recorded with `quoin evidence record` using the `sarif`, `osv-scanner`, `cargo-deny`, or `junit` adapter; dynamic and penetration test results are customer-supplied. |
| `vulnerability-management-plan` | `document` | Customer-provided postmarket vulnerability monitoring, patching, and coordinated vulnerability disclosure plan; no toolchain producer. A typed `vulnerability_management_plan` record is not accepted yet. |
| `sbom` | `record` | CycloneDX or SPDX SBOM recorded with `quoin evidence record --adapter sbom`, with component support status and end-of-support dates from the package consumer's `soup report`. The customer generates the SBOM, for example with Syft run through the engineering-assurance `producer-execute` command. |
| `additional-cybersecurity-requirement-records` | `document` | Customer-provided evidence of compliance with cybersecurity requirements FDA establishes by regulation under 524B(b)(4); no toolchain producer. |
| `device-identification-record` | `record` | Customer-provided device identity and UDI assignment records; no toolchain producer. |
| `traceability-records` | `record` | Customer-provided traceability procedures and device or batch records; no toolchain producer. |
| `complaint-records` | `record` | Customer-provided complaint intake, evaluation, investigation, and response records; no toolchain producer. |
| `regulatory-report-records` | `record` | Customer-provided records of reports to regulatory authorities; no toolchain producer. |
| `advisory-notice-records` | `record` | Customer-provided records of advisory notices and related actions; no toolchain producer. |
| `service-records` | `record` | Customer-provided device servicing records; no toolchain producer. |
| `labeling-inspection-records` | `record` | Customer-provided labeling and packaging inspection records; no toolchain producer. |
| `quality-management-system-documentation` | `document` | Customer-provided documentation of the manufacturer's quality management system; no toolchain producer. |
| `documentation-level-decision` | `document` | Customer-provided statement of the chosen documentation level (basic or enhanced) and the reasons for the choice; a person decides the level and the toolchain never assigns it; no toolchain producer. |
| `software-description` | `document` | Customer-provided software function, input, output, and platform description; no toolchain producer. |
| `software-design` | `document` | Customer-provided software design specification; no toolchain producer. |
| `configuration-management-plan` | `document` | Configuration-management and maintenance plans: the package consumer's `generate --doc configuration-management-plan` renders the configuration management plan from the `configuration_management_plan` record the customer authors, or it is a customer-provided document; the maintenance plan is always a customer-provided document. |

### US Output Producers

An output whose evidence is a retained record in the quoin evidence store, or
a typed record of the repository, carries `producers` in the catalog entry of
every set that declares it. The member lists the kinds quoin FR-211 resolves an
`evidenceRefs` entry to: `run` for a run record, `scan` for a finding-shaped scan record. The kind
follows the record the adapter writes: the `sbom` and `junit` adapters write
run records, and the `sarif`, `osv-scanner` and `cargo-deny` adapters write
scan records. `customer-artifact` is the record of a document that the customer
supplies. `repository-record:<type>` is a typed record of the repository, with
the `type` that the record states. No output of this repository is satisfied by a mock-inspection,
analysis-report, scenario, experiment or operational record. An output without
`producers` states the reason in its description after `No accepted evidence:`
([FR-005](./functional/FR-005-pack-wide-output-catalog.md)).

| Name | Producers | Evidence |
|---|---|---|
| `verification-records` | `run` | `quoin evidence record` run records of test suites. |
| `sbom` | `run` | `quoin evidence record --adapter sbom` run record. |
| `vulnerability-assessment` | `scan` | `quoin evidence record --adapter osv-scanner` scan record. |
| `cybersecurity-test-results` | `run`, `scan` | `junit` run records and `sarif`, `osv-scanner` or `cargo-deny` scan records. |
| `fda-certification-record` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `handwritten-signature-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `security-measure-review-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `security-evaluation-report` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `hardware-media-movement-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `business-associate-contract` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `access-control` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `system-validation` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `written-procedure` | `customer-artifact` | Procedure or record that the customer owns and supplies; no command makes it. |
| `training-record` | `customer-artifact` | Procedure or record that the customer owns and supplies; no command makes it. |
| `ephi-access-control` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `security-incident-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `security-risk-assessment` | `customer-artifact` | `customer-artifact` stands for the document the customer supplies; the package consumer's `generate --doc cybersecurity-risk-assessment` also renders it from the customer's records. |
| `vulnerability-management-plan` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `additional-cybersecurity-requirement-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `quality-management-system-documentation` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `device-identification-record` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `traceability-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `complaint-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `regulatory-report-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `advisory-notice-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `service-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `labeling-inspection-records` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `documentation-level-decision` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `software-description` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `software-design` | `customer-artifact` | Document or record that the customer supplies; no command makes it. |
| `configuration-management-plan` | `customer-artifact` | `customer-artifact` stands for the document the customer supplies; the package consumer's `generate --doc configuration-management-plan` also renders the configuration management plan from the customer's record. The customer always supplies the maintenance plan. |
| `risk-management-records` | `repository-record:hazard`, `repository-record:failure_mode` | A typed record of the repository, cited at its commit; its content is not judged. |
| `software-requirements` | `repository-record:FR`, `repository-record:NFR`, `repository-record:StR` | A typed record of the repository, cited at its commit; its content is not judged. |
| `software-architecture` | `repository-record:part`, `repository-record:port`, `repository-record:connection`, `repository-record:allocation`, `repository-record:ADR` | A typed record of the repository, cited at its commit; its content is not judged. |
| `security-risk-records` | `repository-record:threat`, `repository-record:risk`, `repository-record:control` | A typed record of the repository, cited at its commit; its content is not judged. |
| `audit-logging` | `repository-record:audit_event` | A typed record of the repository, cited at its commit; its content is not judged. |
| `security-controls` | `repository-record:control` | A typed record of the repository, cited at its commit; its content is not judged. |

### Customer-Owned Obligations

A non-addressable clause of any set is customer-owned when every
expected output has kind `procedure`, as specified by
[FR-006](./functional/FR-006-customer-owned-obligations.md). Addressable
clauses are excluded even when all expected outputs have kind `procedure`.
The customer discharges a listed clause using a `disposition` fact whose
decision is `delegated`, rationale is non-empty, and `approvalRef` names the
customer's acceptance. A `direct` fact is not accepted for this case. The pack
toolchain does not claim or generate a procedure output. The customer-owned
clause table is:

| Clause ID | Expected outputs |
|---|---|
| `11.10(i)` | `training-record` |
| `11.10(j)` | `written-procedure` |
| `11.300(b)` | `written-procedure` |
| `11.300(c)` | `written-procedure` |
| `VI.G` | `written-procedure` |
| `164.308(a)(1)(ii)(C)` | `written-procedure` |
| `164.316(a)` | `written-procedure` |
| `164.316(b)(1)` | `written-procedure` |
| `164.316(b)(2)(i)` | `written-procedure` |
| `164.316(b)(2)(ii)` | `written-procedure` |
| `164.316(b)(2)(iii)` | `written-procedure` |

This table contains exactly the non-addressable clauses of the six sets whose
expected outputs are all kind `procedure`. No customer-owned flag or other
field is added to the clause-set schema.

### Reference Corpus and Delivery Architecture

`tests/corpus/` is a minimal synthetic project used by discharge tests. Any
synthetic identifiers and evidence references authored for it use the reserved
`example.invalid` domain. Tests generate a fixture SSH key and signed commits
and tag at runtime; each test writes discharge facts to a temporary evidence
store. The package includes a single-repository US catalog consistency test.
The module package contains its manifest and clause JSON; CI runs the Rust tests
(`cargo test`) over the module with the pinned Quire CLI, as Verification states. The module remains clause-only and
sets `pack: false` when installed.

## Requirements Architecture

The functional requirements define the module boundary, truthful rights,
Part 11, Part 820, FDA guidance, section 524B, and HIPAA Security Rule
identifiers and outputs, applicability, the shared output catalog, the
published NIST HIPAA relationship records,
customer-owned discharge, and the reference corpus. NFR-001 constrains the
licensing boundary for every published file. The module uses existing
`clause-set-v1`, `clause_sets`, clause evaluation, publication checking, and
discharge/RMM commands; no engine changes are in scope.

The module also ships a quoin submission profile,
[FR-022](./functional/FR-022-fda-premarket-submission-profile.md), for the FDA
premarket software and cybersecurity documentation. It names clause ids only
and decides no applicability.
[FR-029](./functional/FR-029-hipaa-security-rule-submission-profile.md) does the
same for the HIPAA Security Rule. A separate FDA design-controls trace-matrix
profile, [FR-023](./functional/FR-023-fda-design-controls-trace-profile.md),
provides module-owned labels and selectors for Quoin FR-253's generic trace
view. It uses existing records and evidence and makes no compliance claim.
[FR-025](./functional/FR-025-readme-example.md) keeps the README command
blocks runnable and their shown output true.

### Upstream Contracts

- `quire-rs` FR-073 and FR-083: clause-set model, validation, and publication
  checks.
- `quoin` FR-133, FR-135, and FR-140: discharge evidence and RMM.
- `quoin` FR-244 to FR-246: submission profiles, the package document and
  submission export.
- `quoin` FR-253: generic module-installed trace-matrix profile contract.
- Existing implementations: `quire-rs/src/clauses.rs`,
  `quire-rs/src/loader/manifest.rs`, `quire-cli/src/commands/clauses.rs`,
  `quire-cli/src/commands/publish_check.rs`, and
  `quoin/rust/crates/quoin-cli/src/discharge.rs`.

## Verification

Since 2026-12-20 the repository has no Python. The tests are Rust (`cargo test`,
a test-only Cargo package that is never published) and observe the pack only
through the Quire CLI pinned in `tools/package.json`:

- `clauses`: each `tests/fixtures/evaluate/<set file>/<case>.tsv` names a set
  and a context and holds the exact `quire clauses evaluate --format tsv`
  output, so it pins every clause id, force, outcome, expected output and
  reason code for that context. Each set has an empty-context case, a
  baseline that declares every dimension, one case per other dimension value,
  and the contexts the former tests used (unknown values and undeclared
  dimensions included). Each `tests/fixtures/invalid/<case>/` overlays a
  changed clause-set file on the module and must fail `quire clauses evaluate`
  or `quire publish-check` with the named diagnostic: an undeclared output, an
  undeclared applicability dimension or value, a crosswalk with an unknown
  source clause or no relation, and restricted (`licensed`) text.
- `accepted_evidence`: every output of the sets and of the catalog above names a
  known evidence kind or a reason, the sets match the producer table, and only
  the reviewed customer documents list `customer-artifact` (FR-005-AC-5 to
  AC-8).
- `signatures`: a table of signature answers and the outcome that each
  condition in the recorded Part 11 comparison must have (FR-003-AC-6, FR-004-AC-4,
  FR-004-AC-7 to AC-9).
- `evidence_for_each_duty`: the clearinghouse and arrangement clauses bind only
  the users the regulation names, and each duty expects a document a user can
  give (FR-004-AC-10, FR-012-AC-13, FR-012-AC-14).
- `source_comparison`: every clause of the HIPAA set has the subject, the duty
  words, the style, the bound party, and the outputs that the recorded
  comparison asks for; exchanged summaries are refused (FR-012-AC-8 to AC-12).
- `publish`: `quire publish-check` accepts the module.
- `submissions`: the FDA submission profile names every clause of the two FDA
  guidance sets exactly once and nothing else, gives each enhanced-level clause
  a section of its own, names the generated documents that render the evidence in
  place of items the manufacturer supplies, and is in the npm package (FR-022).
- `spec`: `quire validate` accepts `spec/**/*.md` and the Markdown of
  `tests/corpus/`.
- `submission_documents`: every section of the FDA submission profile holds the
  documents of the reviewed list (FR-022-AC-14).
- `hipaa_documents`: the HIPAA profile names every clause once, and each section
  holds the documents and items that its clauses' outputs give (FR-029).
- `regulation_text`: the paragraphs and the words "Required" and "Addressable"
  of the stored regulation text match the three regulation sets, and each
  summary states the duty of its own paragraph (FR-026-AC-1 to AC-4). No two
  clauses of any set carry the same text (FR-026-AC-6).
- `sources`: the version, title, identifier and address of the source of every
  set match the reviewed list (FR-026-AC-5).
- `crosswalk`: the NIST relationships of the HIPAA set are the rows of the
  workbook, and their targets are controls of the NIST catalog (FR-013).
- `handwritten_signatures`: Part 11 for a customer who signs electronic records
  by hand (FR-004).
- `spec_tables`: the clause sets against the tables of this specification:
  rights and public sources (FR-002-AC-1, NFR-001-AC-2, NFR-001-M-1), the output
  catalog (FR-005-AC-1 to AC-4, FR-010-AC-1 to AC-3), the producer mapping
  (FR-018), the documentation levels (FR-015-AC-4) and the customer-owned
  clauses (FR-006-AC-1).
- `clause_needs`: the clauses that name the kind of evidence and the facts that they
  need are those of the table (FR-028).

`make test-package` runs five more suites with the package consumer, Quoin and
Quire (FR-027). The person who releases the module runs it before the tag:

- `readme_example`: the command blocks of the README usage sections run as
  written and print what the page shows (FR-025).
- `discharge`: the requirements matrix after installation, for each set.
- `trace_matrix`: the installed trace profile renders with its FDA labels
  (FR-023-AC-6).
- `documentation_level`: the checks of FR-022-AC-7 and AC-8, which `make test`
  ignores.
- `consumer_commands`: each command and document kind of the package consumer
  that a clause set or this specification names exists (FR-018-AC-4).

These criteria have no automated test, and no suite makes the discharge runs
over `tests/corpus/` that they describe: the signing, verification and
temporary-store steps of the signed-corpus tests (FR-007-AC-2 to AC-7), the
corpus facts and their matrices (FR-006-AC-2 and AC-3, FR-012-AC-4,
FR-019-AC-2, FR-020-AC-5) and the matrix without a `health-data-flows` fact
(FR-021-AC-2). `tests/corpus/` keeps the evidence for them.

## References

- Electronic Code of Federal Regulations, 21 CFR Part 11, Title 21 up to date
  as of 2026-12-21: <https://www.ecfr.gov/current/title-21/chapter-I/subchapter-A/part-11>.
- FDA, *Electronic Records; Electronic Signatures*, final rule, 62 FR 13430,
  March 20, 1997: <https://www.govinfo.gov/content/pkg/FR-1997-03-20/html/97-6833.htm>.
  Its preamble states which signatures §§ 11.50 and 11.100–11.300 cover.
- FDA, *Part 11, Electronic Records; Electronic Signatures — Scope and
  Application* (2003). This public guidance may be cited for context, but is
  not an M1 set and no guidance text is incorporated here.
- United States Code, 21 U.S.C. § 360n-2, text in effect through Public Law
  119-124 (October 15, 2026):
  <https://uscode.house.gov/us/usc/119-124/t21/s360n-2/>.
- FDA, *Cybersecurity in Medical Devices: Quality Management System
  Considerations and Content of Premarket Submissions*, issued February 3,
  2026: <https://www.fda.gov/media/119933/download>. This edition supersedes
  the June 27, 2025 final guidance.
- Electronic Code of Federal Regulations, 21 CFR Part 820, Title 21 up to date
  as of 2026-12-22: <https://www.ecfr.gov/current/title-21/chapter-I/subchapter-H/part-820>.
- FDA, *Content of Premarket Submissions for Device Software Functions*,
  issued June 14, 2023: <https://www.fda.gov/regulatory-information/search-fda-guidance-documents/content-premarket-submissions-device-software-functions>.
- Electronic Code of Federal Regulations, 45 CFR Part 164 Subpart C, Title 45
  up to date as of 2026-12-21:
  <https://www.ecfr.gov/on/2026-12-21/title-45/subtitle-A/subchapter-C/part-164/subpart-C>.
- NIST, *Implementing the Health Insurance Portability and Accountability Act
  (HIPAA) Security Rule: A Cybersecurity Resource Guide*, SP 800-66 Rev. 2
  (2024), CPRT dataset `SP800_66_2_0_0`:
  <https://csrc.nist.gov/pubs/sp/800/66/r2/final> and
  <https://csrc.nist.gov/projects/cprt/catalog>.
- NIST SP 800-53 Rev. 5, set key `nist/sp800-53@5.2.0`, supplied by the
  `spec-objects-security` module for crosswalk target resolution.
