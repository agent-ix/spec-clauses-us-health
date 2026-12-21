//! PLAT-2398's FDCA 524B and QMSR submission mappings.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn section_clause_ids(path: &str, authority: &str, set_id: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(path)).expect("profile");
    let mut result = Vec::new();
    let mut matches_set = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if line.starts_with("  - id: ") {
            matches_set = false;
        } else if let Some(rest) = trimmed.strip_prefix("- set: {authority: ") {
            let mut parts = rest.split(", id: ");
            let found_authority = parts.next().expect("authority");
            let found_id = parts.next().expect("set id").split(',').next().unwrap();
            matches_set = found_authority == authority && found_id == set_id;
        } else if matches_set {
            if let Some(rest) = trimmed.strip_prefix("ids: [") {
                result.extend(
                    rest.strip_suffix(']')
                        .expect("one-line id list")
                        .split(',')
                        .map(|id| id.trim().to_owned()),
                );
            }
        }
    }
    result
}

fn declared_ids(path: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(path)).expect("clause set");
    let json: serde_json::Value = serde_json::from_str(&text).expect("clause set json");
    json["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("id").to_owned())
        .collect()
}

fn assert_exactly_once(actual: Vec<String>, declared: Vec<String>, label: &str) {
    let mut counts = BTreeMap::new();
    for id in actual {
        *counts.entry(id).or_insert(0usize) += 1;
    }
    for id in &declared {
        assert_eq!(counts.get(id), Some(&1), "{label} {id} must appear once");
    }
    assert_eq!(
        counts.len(),
        declared.len(),
        "{label} has an undeclared clause"
    );
}

#[test]
/// Implements: FR-022-AC-5.
fn the_fda_package_maps_each_section_524b_clause_once() {
    assert_exactly_once(
        section_clause_ids(
            "spec_clauses_us_health/submissions/us-fda-premarket-software.yaml",
            "us-congress",
            "fdca-524b",
        ),
        declared_ids("spec_clauses_us_health/clauses/us-congress-fdca-524b-2026-10-15.json"),
        "FDCA 524B",
    );
}

#[test]
/// Implements: FR-024-AC-1, FR-024-AC-2, FR-024-AC-3.
fn qmsr_profile_maps_each_clause_once_without_asserting_applicability() {
    let path = "spec_clauses_us_health/submissions/us-fda-qmsr-design-release.yaml";
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(path)).expect("QMSR profile");
    assert_exactly_once(
        section_clause_ids(path, "us-fda", "21-cfr-820"),
        declared_ids("spec_clauses_us_health/clauses/us-fda-21-cfr-820-2026-11-12.json"),
        "QMSR",
    );
    for section in text.split("\n  - id: ").skip(1) {
        let body = section.split("\n  - id: ").next().unwrap_or(section);
        assert!(
            body.contains("documents:") || body.contains("clientProvided:"),
            "every QMSR section must map to a generated or supplied output"
        );
    }
    assert!(!text.contains("applicability:"));
    assert!(!text.contains("satisfied:"));
}
