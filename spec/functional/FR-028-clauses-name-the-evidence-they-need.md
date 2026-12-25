---
id: FR-028
title: "Clauses name the kind of evidence and the facts that they need"
type: FR
relationships:
  - target: "ix://agent-ix/quire-rs/FR-106"
    type: references
  - target: "ix://agent-ix/spec-artifacts-process/FR-029"
    type: references
---
# FR-028: Clauses name the kind of evidence and the facts that they need

## Description

Some outputs are documents that the customer keeps, such as a written procedure. Any
module can declare a record for one, and this pack does not know which modules are
installed. A clause that such a record can answer SHALL therefore name with `needs` the
kind of evidence and the facts that the record must show, and no record type.

## Behavior

- Exactly these clauses SHALL name `needs`, with the kinds and facts of
  spec-artifacts-process [FR-029](ix://agent-ix/spec-artifacts-process/FR-029):

| Clause set | Output | Kind | Facts | Clauses |
|---|---|---|---|---|
| `21-cfr-11` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `11.10(f)`, `11.200(a)`, `11.300(d)` |
| `21-cfr-820` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `820.10(b)(2)`, `820.10(b)(4)`, `820.45(a)`, `820.45(c)` |
| `45-cfr-164-subpart-c` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `164.308(a)(1)(i)`, `164.308(a)(1)(ii)(D)`, `164.308(a)(3)(i)`, `164.308(a)(3)(ii)(A)`, `164.308(a)(3)(ii)(B)`, `164.308(a)(3)(ii)(C)`, `164.308(a)(4)(i)`, `164.308(a)(4)(ii)(A)`, `164.308(a)(4)(ii)(B)`, `164.308(a)(4)(ii)(C)`, `164.308(a)(5)(i)`, `164.308(a)(5)(ii)(B)`, `164.308(a)(5)(ii)(C)`, `164.308(a)(5)(ii)(D)`, `164.308(a)(6)(i)`, `164.308(a)(7)(i)`, `164.308(a)(7)(ii)(A)`, `164.308(a)(7)(ii)(B)`, `164.308(a)(7)(ii)(C)`, `164.308(a)(7)(ii)(D)`, `164.310(a)(1)`, `164.310(a)(2)(i)`, `164.310(a)(2)(ii)`, `164.310(a)(2)(iii)`, `164.310(a)(2)(iv)`, `164.310(b)`, `164.310(d)(1)`, `164.310(d)(2)(i)`, `164.310(d)(2)(ii)`, `164.312(a)(1)`, `164.312(a)(2)(ii)`, `164.312(c)(1)`, `164.312(d)` |
| `45-cfr-164-subpart-c` | `security-controls` | `recovery-drill` | `plan`, `backup_check`, `timed_restore`, `lessons` | `164.308(a)(7)(i)` |
| `45-cfr-164-subpart-c` | `security-controls` | `recovery-drill` | `backup_check`, `timed_restore` | `164.308(a)(7)(ii)(A)` |
| `45-cfr-164-subpart-c` | `security-controls` | `recovery-drill` | `plan`, `timed_restore` | `164.308(a)(7)(ii)(B)` |
| `45-cfr-164-subpart-c` | `security-controls` | `recovery-drill` | `timed_restore`, `lessons` | `164.308(a)(7)(ii)(D)` |

- `written-procedure`: A written procedure answers the clause when its record gives the place of the original, the approval and the date from which it applies. A person reads whether the approval is one, and whether the procedure covers the clause.
- `recovery-drill`: the kind is declared by spec-objects-operational
  [FR-012](ix://agent-ix/spec-objects-operational/FR-012). Each such clause also needs
  `timed_restore`, so that a failed drill never counts. Whether the drill is signed by a
  trusted key is checked by `quoin recovery-evidence`.
- A clause on contract terms SHALL NOT name a kind for them. No kind shows terms, so a person reads the contract.
- `needs` SHALL NOT change what the output accepted before. The producers of its catalog entry stay as they are.
- A record that shows the facts is evidence that was supplied. Whether what it says is true and enough stays a person's judgment.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-028-AC-1 | The clauses that name `needs`, and what each names, are those of the table. | Test |
| FR-028-AC-2 | Each output under `needs` is an expected output of its clause. | Test |

## Dependencies

- **Upstream**: quire-rs FR-106, which reads `needs`, and spec-artifacts-process FR-029,
  which declares the kinds. An engine without FR-106 ignores `needs`,
  or refuses the clause set when it checks the members of one (quire-rs FR-073-AC-15).
- **Downstream**: `agent-ix/dossier`, which accepts a record by the facts that it shows.
