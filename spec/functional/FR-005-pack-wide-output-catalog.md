---
id: FR-005
title: Reused output names preserve one US pack definition
type: FR
---
# FR-005: Reused output names preserve one US pack definition

## Description

The output catalog in `spec/spec.md` is the local convention for every US set
in this repository, including the M2 Part 820 and premarket device-software
sets. Because the engine stores an output catalog per set, each US set declares
its used subset with the catalog's exact kind and description. The same names
are offered to the EU pack for reuse, but cross-repository consistency is
outside this requirement's enforceable scope.

## Behavior

- The M1 set SHALL use only names in the US catalog.
- A pack test SHALL compare each output's kind and description across all US
  sets in this repository and fail on any conflict.
- The module SHALL NOT add a pack-level catalog field to the engine schema.
- The module SHALL list `producers` in each set's catalog entry for the outputs
  the "US Output Producers" table in [the master specification](../spec.md)
  names, with the retained kinds that table gives. Quoin resolves an
  `evidenceRefs` entry against this list (quoin FR-211). This module uses only
  the family kinds `run`, `scan`, `mock-inspection`, `analysis-report`,
  `scenario` and `customer-artifact`; it names no experiment or operational
  `subject.kind`.
- Every expected output of a clause needs its own evidence, so each catalog
  entry SHALL either list `producers` or end its description with a sentence
  that starts with `No accepted evidence:` and states the reason.
- An output SHALL list `customer-artifact` only where the text of this pack
  already says that the customer supplies or owns the document and no command
  makes it. The effect on a clause's discharge SHALL NOT be a reason for the
  decision.
- Typed records in the evaluated repository, the output of a command, and
  signature or approval evidence SHALL NOT list `customer-artifact`. A pointer
  to a document would bypass the check that proves them.
- `customer-artifact` shows that a named person supplied a described document
  and said where it is kept. It does not show that the content is adequate or
  unchanged.
- A `procedure` output MAY list `customer-artifact`. The entry matters only for
  a clause that also expects a record or a document; a clause whose outputs are
  all procedures stays under [FR-006](./FR-006-customer-owned-obligations.md).

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-005-AC-1 | A catalog test finds exactly the names listed in `spec/spec.md`, with the stated kind and description; it confirms that the first ten entries are the M1 catalog entries. | Test |
| FR-005-AC-2 | A test over every US set in this repository fails when two declarations of one output name differ in kind or description. | Test |
| FR-005-AC-3 | A fixture US set that reuses a catalog name with its declared kind and description passes the catalog test. | Test |
| FR-005-AC-4 | The module schema defines no pack-level output catalog field. | Test |
| FR-005-AC-5 | Every kind in the US Output Producers table is one of `run`, `scan`, `mock-inspection`, `analysis-report`, `scenario`, `customer-artifact`. | Test |
| FR-005-AC-6 | Each set's catalog entry for an output in the "US Output Producers" table carries the `producers` that table lists. | Test |
| FR-005-AC-7 | Every expected output of every clause lists at least one producer, or its catalog description states a reason after `No accepted evidence:`; no entry does both. | Test |
| FR-005-AC-8 | The outputs that list `customer-artifact` are exactly the ones the "US Output Producers" table gives that kind, and each row says who supplies or owns the document. | Test |

## Dependencies

- Defines the catalog for later US sets, including M2; the EU pack may adopt the same names in its own specification.
