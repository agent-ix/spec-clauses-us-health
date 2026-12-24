//! The premarket profile checks the source profile's documentation level
//! against the decision record (FR-022).
//!
//! The profile names documents that only a newer package consumer renders.
//! `make test-package` runs the behaviour tests with the program that
//! `PACKAGE_CONSUMER` names; `make test` ignores them. The published Quoin pinned in `tools/package.json`
//! shows what an older program does with the profile.

mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{module_args, package, quire, root, scratch};

const PROFILE: &str = "submissions/us-fda-premarket-software.yaml";
const ESTAR_PROFILE: &str = "submissions/us-fda-estar-software.yaml";

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("create dir");
    fs::write(path, contents).expect("write");
}

/// A repository whose source-profile context says `context` and whose signed
/// documentation level decision says `decided`.
fn repository(work: &Path, context: &str, decided: &str) {
    write(
        &work.join("dossier/sources/documentation_level_decision/DL-1.json"),
        &json!({
            "schema_version": 1, "id": "DL-1",
            "record_type": "documentation_level_decision", "software_id": "SW-1",
            "level": decided, "decided_by": "Reviewer", "decided_on": "2026-12-01",
            "rationale": "Recorded decision",
            "source_records": [{"id": "SW-REC", "record_type": "software_description"}]
        })
        .to_string(),
    );
    write(
        &work.join("dossier/sources/software_description/SW-REC.json"),
        &json!({
            "schema_version": 1, "id": "SW-REC", "record_type": "software_description",
            "software_id": "SW-1", "name": "Example software"
        })
        .to_string(),
    );
    write(
        &work.join("evaluation.json"),
        &json!({
            "schemaVersion": "source-profile-evaluation-v1", "profile": "test",
            "context": {"documentation_level": context}, "sets": [],
            "summary": {"setsEvaluated": 0, "setsUnavailable": 0,
                "clauses": {"binding": 0, "not_binding": 0, "unresolved": 0}}
        })
        .to_string(),
    );
    fs::create_dir_all(work.join("spec")).expect("spec dir");
}

/// Run `program <command>` over the repository with the shipped profile.
fn run(program: &mut Command, work: &Path, command: &str, extra: &[&str]) -> Output {
    program
        .env("IX_HOME", work.join("ix-home"))
        .current_dir(work)
        .args([command, "--scope", "."])
        .args(module_args())
        .args(["--submission", "us-fda-premarket-software"])
        .args(["--applicability", "evaluation.json", "--version", "1.0"])
        .args(extra)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("{command}: {e}"))
}

/// Run the package consumer's `<command>` with the shipped profile and return its report.
fn consumer(work: &Path, command: &str, extra: &[&str]) -> Value {
    let program = std::env::var_os("PACKAGE_CONSUMER")
        .expect("set PACKAGE_CONSUMER; see `make test-package`");
    let output = run(&mut Command::new(program), work, command, extra);
    serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "{command}: {e}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn git(work: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(work)
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}: {status}");
}

/// The context-decision gaps of `DOS-PKG`, as (kind, subject, detail).
fn context_gaps(report: &Value) -> Vec<(String, String, String)> {
    let package = &report["documents"][0];
    assert_eq!(package["id"], "DOS-PKG", "{report}");
    let text = |value: &Value| value.as_str().expect("string").to_owned();
    package["gaps"]
        .as_array()
        .expect("gaps")
        .iter()
        .filter(|gap| text(&gap["gap_kind"]).starts_with("context_decision_"))
        .map(|gap| {
            (
                text(&gap["gap_kind"]),
                text(&gap["subject"]),
                text(&gap["detail"]),
            )
        })
        .collect()
}

/// `generate`, `check` and `export` over one repository.
fn gaps_of_every_command(
    name: &str,
    context: &str,
    decided: &str,
) -> [Vec<(String, String, String)>; 3] {
    let work = scratch(name);
    repository(&work, context, decided);
    // The package reports the repository state of each client item, so the
    // records are committed before the first document is written.
    git(&work, &["init", "-q"]);
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-qm", "records"]);
    let generated = consumer(&work, "generate", &[]);
    let checked = consumer(&work, "check", &[]);
    git(&work, &["add", "dossier"]);
    git(&work, &["commit", "-qm", "generated documents"]);
    // Export compares the committed documents and reports their gaps before
    // it hands them to Quire, so the report does not depend on the converter.
    let quire = quire();
    let exported = consumer(
        &work,
        "export",
        &[
            "--to",
            "docx",
            "--output",
            "package.docx",
            "--quire",
            quire.to_str().expect("quire path"),
        ],
    );
    assert_eq!(
        exported["documents"][0]["comparison"], "matches",
        "{exported}"
    );
    let gaps = [&generated, &checked, &exported].map(context_gaps);
    fs::remove_dir_all(work).expect("remove scratch");
    gaps
}

/// Implements: FR-022-AC-6, FR-028-AC-6.
#[test]
fn the_profile_maps_documentation_level_to_its_decision_record() {
    for profile in [PROFILE, ESTAR_PROFILE] {
        let text = fs::read_to_string(package().join(profile)).expect("profile");
        assert!(
            text.contains(
                "\ncontextDecisions:\n  - dimension: documentation_level\n    \
                 document: documentation-level-decision\n    \
                 recordType: documentation_level_decision\n    field: level\nsections:\n"
            ),
            "{profile} does not map documentation_level"
        );
    }
}

/// Implements: FR-022-AC-7.
#[test]
#[cfg_attr(
    not(feature = "package-consumer"),
    ignore = "needs PACKAGE_CONSUMER; run make test-package"
)]
fn a_documentation_level_that_differs_from_the_decision_is_flagged() {
    let expected = vec![(
        "context_decision_mismatch".to_owned(),
        "documentation_level".to_owned(),
        "documentation-level-decision source documentation_level_decision/DL-1.level is \
         \"enhanced\"; source-profile-evaluation.context.documentation_level is \"basic\""
            .to_owned(),
    )];
    for gaps in gaps_of_every_command("level-differs", "basic", "enhanced") {
        assert_eq!(gaps, expected);
    }
}

/// Implements: FR-022-AC-8.
#[test]
#[cfg_attr(
    not(feature = "package-consumer"),
    ignore = "needs PACKAGE_CONSUMER; run make test-package"
)]
fn a_documentation_level_that_matches_the_decision_is_not_flagged() {
    for gaps in gaps_of_every_command("level-matches", "enhanced", "enhanced") {
        assert_eq!(gaps, Vec::new());
    }
}

#[test]
#[trace("FR-022-AC-13")]
fn quoin_refuses_the_profile_and_writes_nothing() {
    let work = scratch("quoin-refuses");
    repository(&work, "basic", "basic");
    let quoin = root().join("tools/node_modules/.bin/quoin");
    let output = run(Command::new(&quoin).arg("dossier"), &work, "generate", &[]);
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(2), "{said}");
    assert!(said.contains("VI.G"), "{said}");
    assert!(said.contains("lifecycle-practices"), "{said}");
    assert!(!work.join("dossier/DOS-PKG.md").exists(), "{said}");
    fs::remove_dir_all(work).expect("remove scratch");
}
