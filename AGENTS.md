# spec-clauses-us-health

## Commands

```bash
make modules        # npm ci in tools/: the pinned Quire CLI and modules
make test           # cargo test: Quire evaluates the clause sets, refuses each
                    # invalid case, runs publish-check, validates spec/ and tests/corpus/
make publish-check  # quire publish-check on the module
make lint           # cargo fmt --check, clippy
make format         # cargo fmt
```

The clause sets are JSON under `spec_clauses_us_health/clauses/`, listed by
`spec_clauses_us_health/manifest.yaml`. Tests are Rust (`tests/*.rs`) over
`tests/fixtures/`. There is no Python in this repository.

Use the installed Quire schema and templates when authoring additional spec
artifacts. Clause descriptions must be original wording. Public law may be
named and cited; do not reproduce or paraphrase paywalled standards.
