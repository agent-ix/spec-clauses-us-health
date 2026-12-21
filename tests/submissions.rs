//! The FDA premarket software submission profile (FR-022).
//!
//! The profile is YAML read by quoin (FR-244). This repository has no YAML
//! parser, and the profile keeps to one shape on purpose: every clause list is
//! a one-line flow sequence `ids: [A, B]` directly under the line naming its
//! set. The test reads that shape and fails on any line it does not expect.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const PROFILE: &str = "spec_clauses_us_health/submissions/us-fda-premarket-software.yaml";
const TRACE_PROFILE: &str = "spec_clauses_us_health/trace-matrices/fda-design-controls.yaml";

const SETS: [(&str, &str); 2] = [
    (
        "premarket-device-software",
        "spec_clauses_us_health/clauses/us-fda-premarket-device-software-2023-06-14.json",
    ),
    (
        "premarket-cybersecurity",
        "spec_clauses_us_health/clauses/us-fda-premarket-cybersecurity-2026-02-03.json",
    ),
];

/// (section id, set id, clause ids) for every clause list in the profile.
fn clause_lists() -> Vec<(String, String, Vec<String>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(PROFILE)).expect("profile");
    let mut lists = Vec::new();
    let mut section = None;
    let mut set = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(id) = trimmed
            .strip_prefix("- id: ")
            .filter(|_| line.starts_with("  - id: "))
        {
            section = Some(id.to_owned());
            set = None;
        } else if let Some(rest) = trimmed.strip_prefix("- set: {authority: us-fda, id: ") {
            let id = rest.split(',').next().expect("set id");
            set = Some(id.to_owned());
        } else if let Some(rest) = trimmed.strip_prefix("ids: [") {
            let ids = rest
                .strip_suffix(']')
                .expect("ids is a one-line flow sequence")
                .split(',')
                .map(|id| id.trim().to_owned())
                .collect();
            lists.push((
                section.clone().expect("ids inside a section"),
                set.take().expect("ids directly under its set"),
                ids,
            ));
        }
    }
    lists
}

fn declared(file: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(file)).expect("clause set");
    let value: serde_json::Value = serde_json::from_str(&text).expect("json");
    value["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("id").to_owned())
        .collect()
}

#[test]
fn every_clause_of_both_sets_is_in_exactly_one_section() {
    let lists = clause_lists();
    for (set, file) in SETS {
        let mut named: BTreeMap<String, usize> = BTreeMap::new();
        for (_, list_set, ids) in &lists {
            if list_set == set {
                for id in ids {
                    *named.entry(id.clone()).or_default() += 1;
                }
            }
        }
        let declared = declared(file);
        for id in &declared {
            assert_eq!(
                named.get(id),
                Some(&1),
                "{set} {id} must be named exactly once"
            );
        }
        for id in named.keys() {
            assert!(declared.contains(id), "{set} does not declare {id}");
        }
    }
}

#[test]
fn enhanced_clauses_have_sections_of_their_own() {
    let lists = clause_lists();
    for clause in ["VI.F.enhanced", "VI.G.enhanced", "VI.H.enhanced"] {
        let (section, _, ids) = lists
            .iter()
            .find(|(_, _, ids)| ids.iter().any(|id| id == clause))
            .unwrap_or_else(|| panic!("{clause} is in no section"));
        assert_eq!(ids, &[clause.to_owned()], "section {section}");
        assert_eq!(
            lists
                .iter()
                .filter(|(other, _, _)| other == section)
                .count(),
            1,
            "section {section} holds one clause list"
        );
    }
}

#[test]
/// Implements: FR-023-AC-1, FR-023-AC-2.
fn the_fda_trace_profile_uses_existing_design_control_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(TRACE_PROFILE)).expect("trace-matrix profile");
    for expected in [
        "schemaVersion: trace-matrix-profile-v1",
        "name: fda-design-controls",
        "userNeed:\n    label: User need\n    source: records\n    recordKinds: [StR]",
        "designInput:\n    label: Design input\n    source: records\n    recordKinds: [FR, NFR]",
        "designOutput:\n    label: Design output\n    source: matrix_design_elements\n    recordKinds: []",
        "verification:\n    label: Verification\n    source: matrix_criteria\n    recordKinds: [FR, NFR]",
        "validation:\n    label: Validation\n    source: matrix_criteria\n    recordKinds: [StR]",
        "designReview:\n    label: Design review\n    source: records\n    recordKinds: [Review]",
        "designTransfer:\n    label: Design transfer\n    source: release_snapshot\n    recordKinds: []",
        "name: satisfies\n    direction: source_to_target",
        "name: satisfied_by\n    direction: target_to_source",
        "name: reviews\n    direction: source_to_target",
        "name: reviewed_by\n    direction: target_to_source",
    ] {
        assert!(text.contains(expected), "trace profile is missing {expected:?}");
    }
    assert!(
        !text.contains("to: designTransfer"),
        "a release snapshot must not be bound to a design output"
    );
}

#[test]
/// Implements: FR-022-AC-3, FR-023-AC-3.
fn the_npm_package_ships_its_module_profiles() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let package = fs::read_to_string(root.join("package.json")).expect("package.json");
    let package: serde_json::Value = serde_json::from_str(&package).expect("json");
    assert!(
        package["files"]
            .as_array()
            .expect("files")
            .iter()
            .any(|entry| entry == "submissions/")
    );
    assert!(
        package["files"]
            .as_array()
            .expect("files")
            .iter()
            .any(|entry| entry == "trace-matrices/"),
        "package.json must include trace-matrices/"
    );
    let stage = fs::read_to_string(root.join("scripts/stage-npm.mjs")).expect("stage-npm");
    assert!(stage.contains(
        r#"const payload = ["manifest.yaml", "clauses", "submissions", "trace-matrices"];"#
    ));
}
