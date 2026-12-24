# Stored regulation text

The three files are the unchanged answers of the public eCFR service, a work of
the United States Government (17 U.S.C. 105):

| File | Address, with the date in place of `<date>` |
|---|---|
| `title-21-part-11.xml` | `https://www.ecfr.gov/api/versioner/v1/full/<date>/title-21.xml?part=11` |
| `title-21-part-820.xml` | `https://www.ecfr.gov/api/versioner/v1/full/<date>/title-21.xml?part=820` |
| `title-45-part-164-subpart-C.xml` | `https://www.ecfr.gov/api/versioner/v1/full/<date>/title-45.xml?part=164&subpart=C` |

Fetched on 2026-12-22 for the dates 2026-11-12 and 2026-12-21. The answers for
the two dates are the same, byte for byte, in all three files. Part 820 was
fetched again on 2026-12-23 for the date 2026-12-22: the same bytes.
`../sources.tsv` lists the dates as the versions that the sets may carry.

To move a set to a later date, fetch its file for that date, store it here if it
differs, read every changed paragraph against `../source-text/`, and add the date
to `../sources.tsv`.
