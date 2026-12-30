//! The HIPAA Security Rule file that a customer generates (FR-029).
//!
//! `make test-package` runs this test with the program that `PACKAGE_CONSUMER`
//! names.

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{module_args, package, quire, scratch};

const VERSION: &str = "2026-12-21";

/// Generate the package for `context` and return the applicability of each
/// section as the package page prints it.
fn applicability(name: &str, context: &[(&str, &str)]) -> BTreeMap<String, String> {
    let work = scratch(name);
    fs::create_dir_all(work.join("spec")).expect("repository");
    let pairs = context.iter().map(|(key, value)| format!("{key}={value}"));
    let evaluated = Command::new(quire())
        .args(["clauses", "evaluate", "--authority", "us-hhs"])
        .args(["--set", "45-cfr-164-subpart-c", "--version", VERSION])
        .args(["--format", "json", "--module"])
        .arg(package())
        .args(pairs.flat_map(|pair| ["--context".to_owned(), pair]))
        .output()
        .expect("quire");
    let report: Value = serde_json::from_slice(&evaluated.stdout).expect("binding report");
    let clauses = report["clauses"].as_array().expect("clauses");
    let count = |outcome: &str| clauses.iter().filter(|c| c["outcome"] == outcome).count();
    let evaluation = json!({
        "schemaVersion": "source-profile-evaluation-v1", "profile": "test",
        "context": context.iter().copied().collect::<BTreeMap<_, _>>(),
        "sets": [{
            "key": {"authority": "us-hhs", "id": "45-cfr-164-subpart-c", "version": VERSION},
            "layer": "profile", "status": "evaluated", "report": report
        }],
        "summary": {"setsEvaluated": 1, "setsUnavailable": 0, "clauses": {
            "binding": count("binding"), "not_binding": count("not_binding"),
            "unresolved": count("unresolved")
        }}
    });
    fs::write(work.join("evaluation.json"), evaluation.to_string()).expect("evaluation");
    for arguments in [
        &["init", "-q"][..],
        &["add", "-A"],
        &["commit", "-qm", "records"],
    ] {
        let status = Command::new("git")
            .current_dir(&work)
            .args([
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args(["-c", "commit.gpgsign=false"])
            .args(arguments)
            .status();
        assert!(status.expect("git").success(), "git {arguments:?}");
    }

    let consumer = std::env::var_os("PACKAGE_CONSUMER")
        .expect("set PACKAGE_CONSUMER; see `make test-package`");
    let output = Command::new(consumer)
        .env("IX_HOME", work.join("ix-home"))
        .current_dir(&work)
        .args(["generate", "--scope", "."])
        .args(module_args())
        .args(["--submission", "us-hhs-hipaa-security-rule"])
        .args(["--applicability", "evaluation.json", "--version", "1.0"])
        .args(["--as-of", "2026-12-30T00:00:00Z"])
        .output()
        .expect("package consumer");
    let page = fs::read_to_string(work.join("dossier/DOS-PKG.md")).unwrap_or_else(|e| {
        panic!("{e}: {}", String::from_utf8_lossy(&output.stderr));
    });
    for document in ["DOS-SEC", "DOS-CRA", "DOS-INC", "DOS-RMM"] {
        let file = work.join(format!("dossier/{document}.md"));
        assert!(file.is_file(), "{document} was not written");
    }
    let (_, table) = page.split_once("| Section | Title |").expect("sections");
    table
        .lines()
        .skip(2)
        .map_while(|line| line.strip_prefix("| "))
        .map(|row| {
            let cells: Vec<&str> = row.split(" | ").collect();
            (cells[0].to_owned(), cells[2].to_owned())
        })
        .collect()
}

fn with(sections: &BTreeMap<String, String>, applicability: &str) -> Vec<String> {
    let of_kind = sections
        .iter()
        .filter(|(_, stated)| *stated == applicability);
    of_kind.map(|(id, _)| id.clone()).collect()
}

#[test]
#[trace("FR-029-AC-5")]
fn a_covered_entity_with_a_contract_gets_its_own_sections() {
    let sections = applicability(
        "hipaa-covered-entity",
        &[
            ("hipaa_role", "covered_entity"),
            ("business_associate_arrangement", "contract"),
            ("clearinghouse_in_larger_organization", "no"),
        ],
    );
    assert_eq!(
        with(&sections, "does not apply"),
        [
            "164.308(a)(4)(ii)(A)",
            "164.314(a)(2)(ii)",
            "164.314(a)(2)(iii)"
        ]
    );
    assert_eq!(with(&sections, "applies").len(), sections.len() - 3);
}

#[test]
#[trace("FR-029-AC-5")]
fn a_business_associate_gets_the_section_on_subcontractors() {
    let sections = applicability(
        "hipaa-business-associate",
        &[
            ("hipaa_role", "business_associate"),
            ("clearinghouse_in_larger_organization", "no"),
        ],
    );
    assert_eq!(sections["164.314(a)(2)(iii)"], "applies");
    assert_eq!(sections["164.314(a)(2)(i)"], "applies");
    assert_eq!(sections["164.314(a)(2)(ii)"], "does not apply");
}
