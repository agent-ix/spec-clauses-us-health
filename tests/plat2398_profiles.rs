//! PLAT-2398's FDCA 524B and QMSR submission mappings.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn section_clause_ids(path: &str, authority: &str, set_id: &str, version: &str) -> Vec<String> {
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
            let rest = parts.next().expect("set id and version");
            let mut id_version = rest.split(", version: ");
            let found_id = id_version.next().expect("set id");
            let found_version = id_version
                .next()
                .expect("set version")
                .trim_end_matches('}')
                .trim_matches('"');
            matches_set =
                found_authority == authority && found_id == set_id && found_version == version;
        } else if matches_set && let Some(rest) = trimmed.strip_prefix("ids: [") {
            result.extend(
                rest.strip_suffix(']')
                    .expect("one-line id list")
                    .split(',')
                    .map(|id| id.trim().to_owned()),
            );
        }
    }
    result
}

fn section_body<'a>(text: &'a str, section_id: &str) -> &'a str {
    text.split("\n  - id: ")
        .find(|section| section.starts_with(section_id))
        .unwrap_or_else(|| panic!("missing section {section_id}"))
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
            "2026-10-15-data2",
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
        section_clause_ids(path, "us-fda", "21-cfr-820", "2026-12-22"),
        declared_ids("spec_clauses_us_health/clauses/us-fda-21-cfr-820-2026-12-22.json"),
        "QMSR",
    );
    for (section, mappings) in [
        (
            "820.10(a)",
            &["id: quality-management-system-documentation"][..],
        ),
        ("820.10(b)(1)", &["id: device-identification-record"][..]),
        (
            "820.10(b)(2)",
            &["id: written-procedure", "id: traceability-records"][..],
        ),
        (
            "820.10(b)(3)",
            &["id: complaint-records", "id: regulatory-report-records"][..],
        ),
        (
            "820.10(b)(4)",
            &["id: written-procedure", "id: advisory-notice-records"][..],
        ),
        (
            "820.10(c)",
            &["documents: [srs, architecture, risk-management, verification-report]"][..],
        ),
        (
            "820.10(d)",
            &["id: life-support-device-traceability-records"][..],
        ),
        ("820.35(a)", &["id: complaint-records"][..]),
        ("820.35(b)", &["id: service-records"][..]),
        ("820.35(c)", &["id: device-identification-record"][..]),
        (
            "820.45(a)",
            &["id: written-procedure", "id: labeling-inspection-records"][..],
        ),
        ("820.45(b)", &["documents: [release-record]"][..]),
        (
            "820.45(c)",
            &["id: written-procedure", "id: labeling-inspection-records"][..],
        ),
    ] {
        let body = section_body(&text, section);
        for mapping in mappings {
            assert!(body.contains(mapping), "{section} is missing {mapping}");
        }
    }
    assert!(!text.contains("applicability:"));
    assert!(!text.contains("satisfied:"));
}

#[test]
/// Implements: FR-022-AC-5.
fn the_fda_profile_retains_both_original_set_versions_and_clause_coverage() {
    let path = "spec_clauses_us_health/submissions/us-fda-premarket-software.yaml";
    for (authority, id, version, clause_path) in [
        (
            "us-fda",
            "premarket-device-software",
            "2023-06-14",
            "spec_clauses_us_health/clauses/us-fda-premarket-device-software-2023-06-14.json",
        ),
        (
            "us-fda",
            "premarket-cybersecurity",
            "2026-02-03-data2",
            "spec_clauses_us_health/clauses/us-fda-premarket-cybersecurity-2026-02-03.json",
        ),
    ] {
        assert_exactly_once(
            section_clause_ids(path, authority, id, version),
            declared_ids(clause_path),
            id,
        );
    }
}

#[test]
/// Implements: FR-022-AC-5.
fn fdca_profile_maps_each_expected_output_to_evidence() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(
        root.join("spec_clauses_us_health/submissions/us-fda-premarket-software.yaml"),
    )
    .expect("FDA package");
    for (section, required) in [
        (
            "524B(a)",
            &[
                "documents: [threat-model, risk-management, cybersecurity-risk-assessment, soup]",
                "id: 524b-premarket-cybersecurity-information",
            ][..],
        ),
        (
            "524B(b)(1)",
            &[
                "documents: [vulnerability-management-plan, anomalies]",
                "id: vulnerability-assessment",
            ][..],
        ),
        (
            "524B(b)(2)",
            &[
                "documents: [vulnerability-management-plan, risk-management, cybersecurity-risk-assessment]",
                "id: cybersecurity-processes",
            ][..],
        ),
        (
            "524B(b)(2)(A)",
            &[
                "documents: [vulnerability-management-plan, risk-management, cybersecurity-risk-assessment]",
            ][..],
        ),
        (
            "524B(b)(2)(B)",
            &[
                "documents: [vulnerability-management-plan, risk-management, cybersecurity-risk-assessment, anomalies]",
            ][..],
        ),
        ("524B(b)(3)", &["documents: [soup]", "id: sbom"][..]),
        (
            "524B(b)(4)",
            &["id: additional-cybersecurity-requirements"][..],
        ),
    ] {
        let body = section_body(&text, section);
        for item in required {
            assert!(body.contains(item), "{section} is missing {item}");
        }
    }
}
