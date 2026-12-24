---
id: FR-004
title: The Part 11 set evaluates system and signature applicability
type: FR
---
# FR-004: The Part 11 set evaluates system and signature applicability

## Description

The set records system type, whether electronic signatures are used, whether
handwritten signatures are executed to electronic records, the signature basis,
whether a biometric signature has other elements too, the signature method, and the user's assessment of each § 11.10 control's
applicability to an open system. A missing input remains unresolved. The set
does not infer the open-system assessment or the signature method.

Subpart B of Part 11 covers both kinds of signature:
§ 11.70 names handwritten signatures executed to electronic records, and FDA
states in the preamble to the final rule that § 11.50 covers all types of
signings (62 FR 13453, comment 100). Subpart C, §§ 11.100–11.300, covers
electronic signatures only (62 FR 13435, comment 15).

## Behavior

- `system_type` SHALL have unordered values `closed`, `open`; 11.10 applies to
  closed systems, and its controls apply to open systems only as appropriate.
  For each 11.10 paragraph, the set SHALL leave open-system applicability
  unresolved until a user supplies that paragraph's
  `open_system_11_10_<letter>_applicability` value as `appropriate` or
  `not_appropriate`.
- `electronic_signatures` SHALL have unordered values `used`, `not_used`; the
  11.100–11.300 clauses require `used`.
- `handwritten_signatures_on_electronic_records` SHALL have unordered values
  `used`, `not_used`. It states whether anyone signs an electronic record by
  hand, for example with a stylus on a signature pad.
- 11.50(a), 11.50(b), and 11.70 SHALL bind when `electronic_signatures` is `used`.
  Their counterparts `11.50(a)-handwritten`, `11.50(b)-handwritten`, and
  `11.70-handwritten` SHALL bind when
  `handwritten_signatures_on_electronic_records` is `used`. Each is unresolved
  while its own input is not stated. A clause expects every output it lists, so
  the two kinds of signature have their own clauses and their own evidence.
- `signature_basis` SHALL have unordered values `non_biometric`, `biometric`;
  11.200(b) requires biometric.
- `non_biometric_signature_elements` SHALL have unordered values `used`,
  `not_used`. It states whether a signature based on biometrics also has an
  element that is not, for example a badge or a password.
- 11.200(a) SHALL bind for an electronic signature when `signature_basis` is
  `non_biometric`, when `signature_method` is `identification_code_password`,
  or when `non_biometric_signature_elements` is `used`. FDA states in the
  preamble that the requirements for each element of a combined signature apply
  (62 FR 13459).
- 11.200(a) SHALL be not_binding for an electronic signature only when the user
  answers `biometric`, `other` and `not_used`: biometrics are used alone.
- `signature_method` SHALL have unordered values `identification_code_password`,
  `other`; a user SHALL supply this dimension before the set resolves 11.300.
  11.300 applies only when the supplied method is
  `identification_code_password`. It does not depend on `signature_basis`,
  because § 11.300 names no exception for biometric signatures.
- One evaluation describes one system and one kind of electronic signature. A
  user with several SHALL evaluate each of them. A signature that combines
  biometrics with another element is one kind, with
  `signature_basis=biometric` and
  `non_biometric_signature_elements=used`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-004-AC-1 | With `system_type=closed,electronic_signatures=not_used,handwritten_signatures_on_electronic_records=not_used`, all 11.10 clauses bind, 11.30 and all 11.50–11.300 clauses are not_binding. | Test |
| FR-004-AC-2 | With `system_type=open,electronic_signatures=used,signature_basis=non_biometric` and no per-paragraph open-system 11.10 applicability values, all 11.10 clauses remain unresolved; 11.30 binds; 11.200(a) binds; and every 11.300 clause remains unresolved. | Test |
| FR-004-AC-3 | With an open system, when the user supplies 11.10(a) as `appropriate`, 11.10(a) binds; when the user supplies 11.10(b) as `not_appropriate`, 11.10(b) is not_binding; and 11.10(c) remains unresolved when its value is omitted. | Test |
| FR-004-AC-4 | With `electronic_signatures=used,signature_method=identification_code_password`, 11.300 clauses bind for either `signature_basis` and without one; with `signature_method=other`, they are not_binding; without a method, they are unresolved for either basis. | Test |
| FR-004-AC-5 | With an empty context, every clause evaluates unresolved. | Test |
| FR-004-AC-6 | Every applicability expression conforms to `clause-set-v1`; no undeclared dimension or value is accepted. | Test |
| FR-004-AC-7 | 11.50(a), 11.50(b), and 11.70 follow `electronic_signatures` alone, and their `-handwritten` counterparts follow `handwritten_signatures_on_electronic_records` alone: with handwritten signatures only the counterparts bind, with electronic only the three paragraphs bind, with both all six bind, and each is unresolved when its input is not stated. | Test |
| FR-004-AC-8 | With handwritten signatures only, every 11.100–11.300 clause is not_binding; when `electronic_signatures`, `signature_basis` and `signature_method` are not stated, every one of them is unresolved, whatever is stated about handwritten signatures. | Test |
| FR-004-AC-9 | With `electronic_signatures=used`, 11.200(a) binds with `signature_basis=non_biometric` for every method, with `signature_method=identification_code_password` for either basis and without one, and with `non_biometric_signature_elements=used` for either method and without one. With `signature_basis=biometric,signature_method=other`, it is unresolved until `non_biometric_signature_elements` is stated, and not_binding when that is `not_used`. 11.200(b) follows `signature_basis` alone. | Test |
| FR-004-AC-10 | With handwritten signatures only, the binding signature clauses are exactly `11.50(a)-handwritten`, `11.50(b)-handwritten`, and `11.70-handwritten`, and every output each of them expects lists a producer. | Test |

## Dependencies

- Uses the existing `quire clauses evaluate` contract.
