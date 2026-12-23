---
id: FR-025
title: The README example runs as written
type: FR
---
# FR-025: The README example runs as written

## Description

`README.md` shows one run of the pack: evaluate a set, record what the customer
supplied, record discharge facts, and render the matrix. A reader copies it, so
it must work with the pinned Quoin and Quire CLIs.

## Behavior

- The command block of the example SHALL run as written in an empty git
  repository with the module installed.
- Each table row the example shows as output SHALL be a row the command block
  prints.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-025-AC-1 | A test runs the command block of the README example with the pinned Quoin and Quire CLIs, every command succeeds, and each table row of the shown output occurs in the printed matrix. | Test |

## Dependencies

- Uses `quoin evidence record-customer-artifact`, `quoin evidence record-discharge`
  and `quoin discharge --rmm --pack`.
