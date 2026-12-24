---
id: FR-025
title: The README command blocks run as written
type: FR
---
# FR-025: The README command blocks run as written

## Description

`README.md` tells a reader which commands to run and shows what they print. A
reader copies them, so each command block must work as written, and the output
shown after a block must be what the block prints.

## Behavior

- The command blocks of the "Use it" section SHALL run, in the order of the
  page, in one shell in an empty git repository with an empty home directory and
  this module installed.
- Each command block that installs the module from GitHub SHALL run by itself,
  with an empty home directory, and leave the module installed.
- The text block that follows a command block SHALL be exactly what that block
  prints. A block without one SHALL print nothing that the page shows.
- The test SHALL name every command block of the page it does not run, with the
  reason; a block that is in neither group fails the test.
- A command block SHALL be tagged `sh` or `bash`, and an output block `text`. A
  fenced block with another tag, or none, fails the test.
- The usage sections SHALL name the package consumer and the release of it that
  behaves as the page says. The package consumer is not public, so the page
  SHALL NOT name its repository or program; the reader puts the path of the
  program in `PACKAGE_CONSUMER`.
- The test SHALL run with the package consumer and the current Quoin and Quire
  releases, under `make test-package`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-025-AC-1 | A test runs the command blocks of the README usage sections as written, every command succeeds, and what each block prints equals the text block shown after it, or is not shown. | Test |
| FR-025-AC-2 | A test fails for a command block of the README that it neither runs nor lists with the reason for not running it, and for a fenced block tagged other than `sh`, `bash` or `text`, or not tagged. | Test |

## Dependencies

- Uses `quoin module install`, `quoin evidence record-customer-artifact`,
  `quire clauses evaluate`, and the package consumer's
  `evidence record-discharge` and `discharge --rmm`.
