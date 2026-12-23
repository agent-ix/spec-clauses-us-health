//! The premarket profile checks the source profile's documentation level
//! against the decision record (FR-022).
//!
//! The tests run the published Quoin pinned in `tools/package.json` over the
//! shipped profile. `make test-package` runs them with the program that
//! `PACKAGE_CONSUMER` names.

mod support;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use support::{module_args, package, quire, root, scratch};

const PROFILE: &str = "submissions/us-fda-premarket-software.yaml";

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

/// The program that reads the profile: the one `PACKAGE_CONSUMER` names, or the
/// pinned Quoin, where the commands stand under `dossier`.
fn package_program() -> (PathBuf, &'static [&'static str]) {
    match env::var_os("PACKAGE_CONSUMER") {
        Some(program) => (program.into(), &[]),
        None => (root().join("tools/node_modules/.bin/quoin"), &["dossier"]),
    }
}

/// Run `<command>` with the shipped profile and return its report.
fn dossier(work: &Path, command: &str, extra: &[&str]) -> Value {
    let (program, prefix) = package_program();
    let output = Command::new(&program)
        .env("IX_HOME", work.join("ix-home"))
        .current_dir(work)
        .args(prefix)
        .args([command, "--scope", "."])
        .args(module_args())
        .args(["--submission", "us-fda-premarket-software"])
        .args(["--applicability", "evaluation.json", "--version", "1.0"])
        .args(extra)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", program.display()));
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
    // The package states what the repository records, so it needs a commit.
    git(&work, &["init", "-q"]);
    git(&work, &["add", "."]);
    git(&work, &["commit", "-qm", "sources"]);
    let generated = dossier(&work, "generate", &[]);
    let checked = dossier(&work, "check", &[]);
    git(&work, &["add", "dossier"]);
    git(&work, &["commit", "-qm", "dossier"]);
    // Export compares the committed documents and reports their gaps before
    // it hands them to Quire, so the report does not depend on the converter.
    let quire = quire();
    let exported = dossier(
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

/// Implements: FR-022-AC-6.
#[test]
fn the_profile_maps_documentation_level_to_its_decision_record() {
    let text = fs::read_to_string(package().join(PROFILE)).expect("profile");
    assert!(
        text.contains(
            "\ncontextDecisions:\n  - dimension: documentation_level\n    \
             document: documentation-level-decision\n    \
             recordType: documentation_level_decision\n    field: level\nsections:\n"
        ),
        "the profile does not map documentation_level"
    );
}

/// Implements: FR-022-AC-7.
#[test]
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
fn a_documentation_level_that_matches_the_decision_is_not_flagged() {
    for gaps in gaps_of_every_command("level-matches", "enhanced", "enhanced") {
        assert_eq!(gaps, Vec::new());
    }
}
