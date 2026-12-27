//! The FDA design-controls trace matrix after installation (FR-023-AC-6).
//!
//! `make test-package` runs this test; see `tests/consumer/mod.rs`.

mod consumer;
mod support;

use std::fs;

use consumer::{Installation, printed};
use ix_trace_rs::trace;
use support::fixtures;

/// The profile is found by its name alone: no option points to the module.
#[test]
#[trace("FR-023-AC-6")]
fn the_installed_trace_profile_renders_with_its_labels() {
    let installation = Installation::new("trace-matrix");
    let fixture = fixtures().join("fda-trace-package");
    installation.install(&fixture.join("requirements-module"));
    let out = installation.repository().join("output");
    let generated = installation.run(
        "PACKAGE_CONSUMER",
        &[
            "generate",
            "--scope",
            &consumer::text(&fixture.join("scope")),
            "--doc",
            "trace-matrix",
            "--trace-matrix-profile",
            "fda-design-controls",
            "--version",
            "1",
            "--out",
            &consumer::text(&out),
        ],
    );
    // Exit code 1 reports the gaps of the small fixture.
    assert!(
        matches!(generated.status.code(), Some(0 | 1)),
        "{}",
        printed(&generated)
    );
    let report = fs::read_to_string(out.join("DOS-TRACE.md"))
        .unwrap_or_else(|e| panic!("DOS-TRACE.md: {e}: {}", printed(&generated)));
    for heading in [
        "## User need",
        "## Design input",
        "#### Design output",
        "#### Verification",
        "#### Design review",
        "## Validation",
        "## Design transfer",
        "### FR-1",
    ] {
        assert!(
            report.lines().any(|line| line == heading),
            "no heading {heading:?} in {report}"
        );
    }
    for expected in [
        r"Trace: ix://agent-ix/spec-clauses-us-health/FR-1 -\-satisfies (SourceToTarget)-\-> StR-1",
        "no design-output-to-release relationship is recorded",
        "Review-1",
    ] {
        assert!(report.contains(expected), "no {expected:?} in {report}");
    }
}
