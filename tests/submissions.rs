//! The FDA premarket software submission profiles (FR-022, FR-028).
//!
//! A profile is YAML read by quoin (FR-244). This repository has no YAML
//! parser, and the profiles keep to one shape on purpose: every clause list is
//! a one-line flow sequence `ids: [A, B]` directly under the line naming its
//! set. The test reads that shape and fails on any line it does not expect.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;

const PROFILE: &str = "spec_clauses_us_health/submissions/us-fda-premarket-software.yaml";
const ESTAR_PROFILE: &str = "spec_clauses_us_health/submissions/us-fda-estar-software.yaml";
const ESTAR_HOW_TO: &str = "docs/us-fda-estar.md";
const TRACE_PROFILE: &str = "spec_clauses_us_health/trace-matrices/fda-design-controls.yaml";

const FDCA_524B: (&str, &str) = (
    "fdca-524b",
    "spec_clauses_us_health/clauses/us-congress-fdca-524b-2026-10-15.json",
);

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

fn read(file: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(file)).expect(file)
}

/// (section id, authority, set id, version, clause ids) for every list.
fn clause_lists(profile: &str) -> Vec<(String, String, String, String, Vec<String>)> {
    let text = read(profile);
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
        } else if let Some(rest) = trimmed.strip_prefix("- set: {authority: ") {
            let mut fields = rest.split(", id: ");
            let authority = fields.next().expect("authority").to_owned();
            let mut id_and_version = fields
                .next()
                .expect("set id and version")
                .split(", version: ");
            let id = id_and_version.next().expect("set id").to_owned();
            let version = id_and_version
                .next()
                .expect("set version")
                .trim_end_matches('}')
                .trim_matches('"')
                .to_owned();
            set = Some((authority, id, version));
        } else if let Some(rest) = trimmed.strip_prefix("ids: [") {
            let ids = rest
                .strip_suffix(']')
                .expect("ids is a one-line flow sequence")
                .split(',')
                .map(|id| id.trim().to_owned())
                .collect();
            if let Some((authority, id, version)) = set.take() {
                lists.push((
                    section.clone().expect("ids inside a section"),
                    authority,
                    id,
                    version,
                    ids,
                ));
            }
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

/// The generated documents and the client-provided item ids of each section.
fn sections() -> BTreeMap<String, (Vec<String>, Vec<String>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(PROFILE)).expect("profile");
    let mut sections: BTreeMap<String, (Vec<String>, Vec<String>)> = BTreeMap::new();
    let mut section = None;
    for line in text.lines() {
        if let Some(id) = line.strip_prefix("  - id: ") {
            section = Some(id.to_owned());
            sections.insert(id.to_owned(), (Vec::new(), Vec::new()));
            continue;
        }
        let Some((documents, items)) = section.as_ref().and_then(|id| sections.get_mut(id)) else {
            continue;
        };
        if let Some(rest) = line.strip_prefix("    documents: [") {
            let list = rest.strip_suffix(']').expect("a one-line document list");
            documents.extend(list.split(',').map(|kind| kind.trim().to_owned()));
        } else if let Some(id) = line.strip_prefix("      - id: ") {
            items.push(id.to_owned());
        }
    }
    sections
}

fn assert_section(id: &str, document: &str, items: &[&str]) {
    let sections = sections();
    let (documents, listed) = sections
        .get(id)
        .unwrap_or_else(|| panic!("no section {id}"));
    assert!(
        documents.iter().any(|kind| kind == document),
        "section {id} must name the document {document}: {documents:?}"
    );
    assert_eq!(listed, items, "client-provided items of section {id}");
}

#[test]
#[trace("FR-022-AC-10")]
fn practices_and_risk_assessment_are_named_with_only_the_unrendered_parts() {
    assert_section("VI.G", "lifecycle-practices", &[]);
    assert_section(
        "CYB-2",
        "cybersecurity-risk-assessment",
        &["risk-scoring-and-transfer"],
    );
}

#[test]
#[trace("FR-022-AC-11")]
fn only_the_parts_no_document_renders_stay_client_items() {
    assert_section(
        "VI.G-enhanced",
        "configuration-management-plan",
        &["software-maintenance-plan"],
    );
    assert_section(
        "CYB-2-processes",
        "cybersecurity-risk-assessment",
        &["cybersecurity-processes"],
    );
    let lists = clause_lists(PROFILE);
    let processes: Vec<&Vec<String>> = lists
        .iter()
        .filter(|(section, ..)| section == "CYB-2-processes")
        .map(|(.., ids)| ids)
        .collect();
    assert_eq!(processes, [&vec!["VII.C.2".to_owned()]]);
}

#[test]
#[trace("FR-022-AC-12")]
fn no_section_asks_for_what_a_document_renders() {
    for id in ["524B(a)", "524B(b)(2)", "524B(b)(2)(A)", "524B(b)(2)(B)"] {
        let sections = sections();
        let (documents, _) = sections
            .get(id)
            .unwrap_or_else(|| panic!("no section {id}"));
        assert!(
            documents
                .iter()
                .any(|kind| kind == "cybersecurity-risk-assessment"),
            "section {id}: {documents:?}"
        );
    }
    for (section, (_, items)) in sections() {
        for item in items {
            assert!(
                ![
                    "development-practices",
                    "configuration-management-plan",
                    "security-risk-assessment",
                    "security-risk-records",
                ]
                .contains(&item.as_str()),
                "section {section} still asks for {item}"
            );
        }
    }
}

#[test]
fn every_clause_of_both_sets_is_in_exactly_one_section() {
    let lists = clause_lists(PROFILE);
    for (set, file) in SETS {
        let mut named: BTreeMap<String, usize> = BTreeMap::new();
        for (_, _, list_set, _, ids) in &lists {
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
    let lists = clause_lists(PROFILE);
    for clause in ["VI.F.enhanced", "VI.G.enhanced", "VI.H.enhanced"] {
        let (section, _, _, _, ids) = lists
            .iter()
            .find(|(_, _, _, _, ids)| ids.iter().any(|id| id == clause))
            .unwrap_or_else(|| panic!("{clause} is in no section"));
        assert_eq!(ids, &[clause.to_owned()], "section {section}");
        assert_eq!(
            lists
                .iter()
                .filter(|(other, _, _, _, _)| other == section)
                .count(),
            1,
            "section {section} holds one clause list"
        );
    }
}

#[test]
/// Implements: FR-023-AC-1.
fn the_fda_trace_profile_uses_existing_design_control_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(TRACE_PROFILE)).expect("trace-matrix profile");
    for expected in [
        "schemaVersion: trace-matrix-profile-v1",
        "name: fda-design-controls",
        "userNeed:\n    label: User need\n    source: records\n    recordKinds: [StR]",
        "designInput:\n    label: Design input\n    source: records\n    recordKinds: [FR, NFR]",
        "designOutput:\n    label: Design output\n    source: matrix_design_elements",
        "verification:\n    label: Verification\n    source: matrix_criteria\n    recordKinds: [FR, NFR]",
        "validation:\n    label: Validation\n    source: matrix_criteria\n    recordKinds: [StR]",
        "designReview:\n    label: Design review\n    source: records\n    recordKinds: [Review]",
        "designTransfer:\n    label: Design transfer\n    source: release_snapshot",
        "name: satisfies\n    direction: source_to_target",
        "name: satisfied_by\n    direction: target_to_source",
        "name: reviews\n    direction: source_to_target",
        "name: reviewed_by\n    direction: target_to_source",
    ] {
        assert!(
            text.contains(expected),
            "trace profile is missing {expected:?}"
        );
    }
    assert!(!text.contains("recordKinds: []"));
    assert!(
        !text.contains("to: designTransfer"),
        "a release snapshot must not be bound to a design output"
    );
}

#[test]
/// Implements: FR-023-AC-2.
fn the_fda_profile_selects_verification_from_fr_and_nfr_criteria() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(TRACE_PROFILE)).expect("trace-matrix profile");
    assert!(text.contains(
        "verification:\n    label: Verification\n    source: matrix_criteria\n    recordKinds: [FR, NFR]"
    ));
}

#[test]
/// Implements: FR-023-AC-3.
fn the_fda_profile_selects_validation_from_stakeholder_criteria() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(TRACE_PROFILE)).expect("trace-matrix profile");
    assert!(text.contains(
        "validation:\n    label: Validation\n    source: matrix_criteria\n    recordKinds: [StR]"
    ));
}

#[test]
/// Implements: FR-023-AC-4.
fn the_fda_profile_leaves_design_transfer_unbound() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(TRACE_PROFILE)).expect("trace-matrix profile");
    assert!(
        text.contains("designTransfer:\n    label: Design transfer\n    source: release_snapshot")
    );
    assert!(!text.contains("to: designTransfer"));
}

#[test]
/// Implements: FR-023-AC-5.
fn interrupted_npm_staging_restores_a_preexisting_trace_matrices_directory() {
    let root =
        std::env::temp_dir().join(format!("spec-health-stage-recovery-{}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    let inner = root.join("spec_clauses_us_health");
    let script = root.join("scripts/stage-npm.mjs");
    fs::create_dir_all(inner.join("trace-matrices")).unwrap();
    fs::create_dir_all(inner.join("clauses")).unwrap();
    fs::create_dir_all(inner.join("submissions")).unwrap();
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    fs::create_dir_all(root.join("trace-matrices")).unwrap();
    fs::write(inner.join("manifest.yaml"), "name: fixture\n").unwrap();
    fs::write(
        inner.join("trace-matrices/fda-design-controls.yaml"),
        "name: staged profile\n",
    )
    .unwrap();
    fs::write(
        root.join("trace-matrices/preexisting-profile.yaml"),
        "keep me\n",
    )
    .unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/stage-npm.mjs"),
        &script,
    )
    .unwrap();

    let staged = Command::new("node").arg(&script).status().unwrap();
    assert!(staged.success(), "staging failed: {staged}");
    assert!(
        root.join("trace-matrices/fda-design-controls.yaml")
            .exists()
    );
    assert!(
        !root
            .join("trace-matrices/preexisting-profile.yaml")
            .exists()
    );

    let restored = Command::new("node")
        .arg(&script)
        .arg("--clean")
        .status()
        .unwrap();
    assert!(restored.success(), "cleanup failed: {restored}");
    assert_eq!(
        fs::read_to_string(root.join("trace-matrices/preexisting-profile.yaml")).unwrap(),
        "keep me\n"
    );
    assert!(
        !root
            .join("trace-matrices/fda-design-controls.yaml")
            .exists()
    );
    assert!(!root.join(".npm-stage-backup").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
/// Implements: FR-023-AC-5.
fn npm_staging_refuses_cleanup_when_an_original_profile_backup_is_missing() {
    let root = std::env::temp_dir().join(format!(
        "spec-health-stage-incomplete-{}",
        std::process::id()
    ));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    let inner = root.join("spec_clauses_us_health");
    let script = root.join("scripts/stage-npm.mjs");
    fs::create_dir_all(inner.join("trace-matrices")).unwrap();
    fs::create_dir_all(inner.join("clauses")).unwrap();
    fs::create_dir_all(inner.join("submissions")).unwrap();
    fs::create_dir_all(root.join("scripts")).unwrap();
    fs::create_dir_all(root.join("trace-matrices")).unwrap();
    fs::write(inner.join("manifest.yaml"), "name: fixture\n").unwrap();
    fs::write(
        inner.join("trace-matrices/fda-design-controls.yaml"),
        "profile\n",
    )
    .unwrap();
    fs::write(
        root.join("trace-matrices/preexisting-profile.yaml"),
        "keep me\n",
    )
    .unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/stage-npm.mjs"),
        &script,
    )
    .unwrap();

    assert!(
        Command::new("node")
            .arg(&script)
            .status()
            .unwrap()
            .success()
    );
    fs::remove_dir_all(root.join(".npm-stage-backup/trace-matrices")).unwrap();
    let refused = Command::new("node")
        .arg(&script)
        .arg("--clean")
        .status()
        .unwrap();
    assert!(
        !refused.success(),
        "cleanup must refuse to discard the marker"
    );
    assert!(root.join(".npm-stage-backup/owned.json").exists());
    assert!(
        root.join("trace-matrices/fda-design-controls.yaml")
            .exists()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
/// Implements: FR-023-AC-5.
fn old_v1_npm_cleanup_preserves_unbacked_preexisting_trace_matrices() {
    let root =
        std::env::temp_dir().join(format!("spec-health-stage-old-v1-{}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    let script = root.join("scripts/stage-npm.mjs");
    fs::create_dir_all(root.join("scripts")).unwrap();
    fs::create_dir_all(root.join(".npm-stage-backup")).unwrap();
    fs::create_dir_all(root.join("trace-matrices")).unwrap();
    fs::write(
        root.join(".npm-stage-backup/owned.json"),
        r#"{"version":1,"originals":[]}"#,
    )
    .unwrap();
    fs::write(
        root.join("trace-matrices/preexisting-local-profile.yaml"),
        "keep me\n",
    )
    .unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/stage-npm.mjs"),
        &script,
    )
    .unwrap();

    let cleaned = Command::new("node")
        .arg(&script)
        .arg("--clean")
        .status()
        .unwrap();
    assert!(cleaned.success(), "legacy cleanup failed: {cleaned}");
    assert_eq!(
        fs::read_to_string(root.join("trace-matrices/preexisting-local-profile.yaml")).unwrap(),
        "keep me\n"
    );
    assert!(!root.join(".npm-stage-backup").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
/// Implements: FR-022-AC-3, FR-023-AC-5.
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

/// The eSTAR 7.1 attachment slots shown to an FDA submission, in form order:
/// (section id, title, documents, client-provided item ids).
const ESTAR_SLOTS: [(&str, &str, &str, &str); 25] = [
    (
        "SW-DOC-LEVEL",
        "Documentation Level Evaluation",
        "documentation-level-decision",
        "",
    ),
    (
        "SW-DESCRIPTION",
        "Software/Firmware Description",
        "software-description, device-description",
        "software-description-details",
    ),
    (
        "SW-RISK-FILE",
        "Risk Management File (including Hazard Analysis)",
        "risk-management-plan, risk-management",
        "risk-management-report",
    ),
    (
        "SW-SRS",
        "Software Requirements Specifications (SRS)",
        "srs, trace-matrix",
        "",
    ),
    (
        "SW-ARCHITECTURE",
        "System and Software Architecture Design (SAD) Chart",
        "architecture",
        "data-flow-and-users",
    ),
    (
        "SW-SDS",
        "Software Design Specifications (SDS)",
        "software-design-specification",
        "software-design-details",
    ),
    (
        "SW-LIFE-CYCLE",
        "Software Life Cycle Process Description / Development, Configuration Management and Maintenance Practices",
        "",
        "development-practices",
    ),
    (
        "SW-TESTING",
        "Software Testing as Part of Verification and Validation",
        "verification-report",
        "test-protocols-and-reports",
    ),
    (
        "SW-VERSION-HISTORY",
        "Software Version / Revision Level History",
        "release-record",
        "tested-version-history",
    ),
    (
        "SW-ANOMALIES",
        "Unresolved Software Anomalies",
        "anomalies",
        "anomaly-analysis",
    ),
    (
        "CS-RISK-REPORT",
        "Cybersecurity, Risk Management - Report",
        "",
        "security-risk-management-report",
    ),
    (
        "CS-THREAT-MODEL",
        "Cybersecurity, Risk Management - Threat Model",
        "threat-model",
        "threat-methodology-rationale",
    ),
    (
        "CS-RISK-ASSESSMENT",
        "Cybersecurity, Risk Management - Cybersecurity Risk Assessment",
        "",
        "security-risk-assessment",
    ),
    (
        "CS-SBOM",
        "Cybersecurity, Risk Management - Software Bill of Materials (SBOM)",
        "",
        "sbom",
    ),
    (
        "CS-SUPPORT",
        "Cybersecurity, Risk Management - Software Level of Support and End-of-Support Date",
        "soup",
        "support-justification",
    ),
    (
        "CS-VULNERABILITY-ASSESSMENT",
        "Cybersecurity, Risk Management - Safety and Security Assessment of Component Vulnerabilities",
        "",
        "vulnerability-assessment",
    ),
    (
        "CS-UNCONTROLLED-CURRENT",
        "Cybersecurity, Vulnerabilities with Uncontrolled Risk - Current",
        "",
        "critical-vulnerability-statement",
    ),
    (
        "CS-UNCONTROLLED-REMEDIATED",
        "Cybersecurity, Vulnerabilities with Uncontrolled Risk - Remediated",
        "",
        "remediation-statement",
    ),
    (
        "CS-ANOMALIES",
        "Cybersecurity, Assessment of Unresolved Anomalies",
        "anomalies",
        "anomaly-security-assessment",
    ),
    (
        "CS-METRICS",
        "Cybersecurity, Cybersecurity Metrics",
        "",
        "cybersecurity-metrics",
    ),
    (
        "CS-CONTROLS",
        "Cybersecurity, Cybersecurity Controls",
        "security-controls",
        "security-control-categories",
    ),
    (
        "CS-ARCHITECTURE-VIEWS",
        "Cybersecurity, Architecture Views",
        "",
        "security-architecture-views",
    ),
    (
        "CS-TESTING",
        "Cybersecurity, Cybersecurity Testing",
        "verification-report",
        "security-test-reports",
    ),
    (
        "CS-MANAGEMENT-PLAN",
        "Cybersecurity, Cybersecurity Management Plan",
        "vulnerability-management-plan",
        "management-plan-elements",
    ),
    (
        "IOP-INTERFACE",
        "Interoperability, Risk Assessment / Verification and Validation",
        "",
        "interoperability-assessment",
    ),
];

/// The document kinds of package consumer 0.2.0 that the eSTAR profile may name.
const CONSUMER_0_2_0_DOCUMENTS: [&str; 16] = [
    "anomalies",
    "architecture",
    "device-description",
    "documentation-level-decision",
    "release-record",
    "risk-management",
    "risk-management-plan",
    "security-controls",
    "software-description",
    "software-design-specification",
    "soup",
    "srs",
    "threat-model",
    "trace-matrix",
    "verification-report",
    "vulnerability-management-plan",
];

/// The kinds named by the `documents: [..]` lines of a profile.
fn documents(profile: &str) -> Vec<String> {
    read(profile)
        .lines()
        .filter_map(|line| line.trim().strip_prefix("documents: ["))
        .flat_map(|rest| {
            rest.strip_suffix(']')
                .expect("documents is a one-line flow sequence")
                .split(',')
                .map(|kind| kind.trim().to_owned())
        })
        .collect()
}

#[test]
/// Implements: FR-028-AC-1.
fn the_estar_profile_lists_each_slot_once_in_form_order() {
    let text = read(ESTAR_PROFILE);
    let found: Vec<(String, String, String, String)> = text
        .split("\n  - id: ")
        .skip(1)
        .map(|section| {
            let line = |prefix| {
                section
                    .lines()
                    .filter_map(move |line| line.strip_prefix(prefix))
            };
            let id = section.lines().next().expect("section id");
            let title = line("    title: ").next().expect("title");
            let documents = line("    documents: [")
                .next()
                .map_or("", |rest| rest.trim_end_matches(']'));
            let items: Vec<&str> = line("      - id: ").collect();
            (
                id.to_owned(),
                title.to_owned(),
                documents.to_owned(),
                items.join(", "),
            )
        })
        .collect();
    let expected: Vec<(String, String, String, String)> = ESTAR_SLOTS
        .iter()
        .map(|&(id, title, documents, items)| {
            (id.into(), title.into(), documents.into(), items.into())
        })
        .collect();
    // The expected list has no repeated id, so equality also proves unique ids.
    assert_eq!(found, expected);
}

#[test]
/// Implements: FR-028-AC-2.
fn the_estar_profile_names_only_declared_clauses() {
    let lists = clause_lists(ESTAR_PROFILE);
    let written = read(ESTAR_PROFILE).matches("ids: [").count();
    assert_eq!(lists.len(), written, "every clause list was read");
    for (section, authority, list_set, version, ids) in &lists {
        let (_, file) = SETS
            .iter()
            .chain([&FDCA_524B])
            .find(|(set, _)| set == list_set)
            .unwrap_or_else(|| panic!("{section} names unknown set {list_set}"));
        let set: serde_json::Value = serde_json::from_str(&read(file)).expect("json");
        assert_eq!(
            [authority, list_set, version].map(String::as_str),
            ["authority", "id", "version"].map(|key| set[key].as_str().expect(key)),
            "{section} names a set that is not shipped"
        );
        let declared = declared(file);
        for id in ids {
            assert!(declared.contains(id), "{list_set} does not declare {id}");
        }
    }
}

#[test]
/// Implements: FR-028-AC-3.
fn no_clause_of_the_fda_profile_is_lost_without_a_reason() {
    let named = |profile| -> BTreeSet<(String, String)> {
        clause_lists(profile)
            .into_iter()
            .flat_map(|(_, _, set, _, ids)| ids.into_iter().map(move |id| (set.clone(), id)))
            .collect()
    };
    let estar = named(ESTAR_PROFILE);
    // Rows of the how-to's table: | clause | `authority/set` | reason |
    let without_slot: BTreeSet<(String, String)> = read(ESTAR_HOW_TO)
        .split("## Clauses without a slot")
        .nth(1)
        .expect("how-to section")
        .lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let set = cells
                .get(2)?
                .strip_prefix('`')?
                .strip_suffix('`')?
                .rsplit('/')
                .next()?;
            assert!(!cells[3].is_empty(), "{} has no reason", cells[1]);
            Some((set.to_owned(), cells[1].to_owned()))
        })
        .collect();
    let lost: BTreeSet<_> = named(PROFILE).difference(&estar).cloned().collect();
    assert_eq!(lost, without_slot);
}

#[test]
/// Implements: FR-028-AC-4.
fn the_estar_profile_names_only_released_consumer_documents() {
    let how_to = read(ESTAR_HOW_TO);
    for kind in documents(ESTAR_PROFILE) {
        assert!(
            CONSUMER_0_2_0_DOCUMENTS.contains(&kind.as_str()),
            "package consumer 0.2.0 has no document {kind}"
        );
        assert!(
            how_to.contains(&format!("`{kind}`")),
            "the how-to gives {kind} no slot"
        );
    }
}
