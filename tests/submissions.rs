//! The FDA premarket software submission profile (FR-022).
//!
//! The profile is YAML read by quoin (FR-244). This repository has no YAML
//! parser, and the profile keeps to one shape on purpose: every clause list is
//! a one-line flow sequence `ids: [A, B]` directly under the line naming its
//! set. The test reads that shape and fails on any line it does not expect.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;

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

/// (section id, authority, set id, version, clause ids) for every list.
fn clause_lists() -> Vec<(String, String, String, String, Vec<String>)> {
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

/// The dossier documents and the client-provided item ids of each section.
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
    let lists = clause_lists();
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
    let lists = clause_lists();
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
    let lists = clause_lists();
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
/// Implements: FR-023-AC-6.
#[ignore = "requires QUOIN_BIN from the Quoin FR-253 implementation worktree"]
fn installed_fda_profile_renders_through_dossier_generate() {
    let quoin = std::env::var_os("QUOIN_BIN").expect("set QUOIN_BIN to the tested Quoin binary");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = root.join("tests/fixtures/fda-trace-dossier");
    let temporary =
        std::env::temp_dir().join(format!("fda-profile-dossier-{}", std::process::id()));
    if temporary.exists() {
        fs::remove_dir_all(&temporary).unwrap();
    }
    fs::create_dir_all(&temporary).unwrap();
    let installed_module = if let Some(module_root) = std::env::var_os("FDA_MODULE_ROOT") {
        Path::new(&module_root).to_owned()
    } else {
        let module_root = temporary.join("installed-module");
        fs::create_dir_all(module_root.join("trace-matrices")).unwrap();
        fs::copy(
            root.join("spec_clauses_us_health/manifest.yaml"),
            module_root.join("manifest.yaml"),
        )
        .unwrap();
        fs::copy(
            root.join(TRACE_PROFILE),
            module_root.join("trace-matrices/fda-design-controls.yaml"),
        )
        .unwrap();
        module_root
    };
    let output = temporary.join("output");
    let quoin_path = Path::new(&quoin);
    let old_path = std::env::var_os("PATH").unwrap_or_default();
    let path = format!(
        "{}:{}",
        quoin_path.parent().unwrap().display(),
        old_path.to_string_lossy()
    );
    let result = Command::new(&quoin)
        .args([
            "dossier",
            "generate",
            "--scope",
            fixture.join("scope").to_str().unwrap(),
            "--module",
            installed_module.to_str().unwrap(),
            "--module",
            fixture.join("requirements-module").to_str().unwrap(),
            "--doc",
            "trace-matrix",
            "--trace-matrix-profile",
            "fda-design-controls",
            "--version",
            "1",
            "--out",
            output.to_str().unwrap(),
        ])
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        result.status.code().is_some_and(|code| code <= 1),
        "Dossier generation failed with {:?}: {}{}",
        result.status.code(),
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let report = fs::read_to_string(output.join("DOS-TRACE.md")).unwrap();
    for label in [
        "## User need",
        "## Design input",
        "#### Design output",
        "#### Verification",
        "#### Design review",
        "## Validation",
        "## Design transfer",
    ] {
        assert!(report.contains(label), "Dossier output is missing {label}");
    }
    assert!(report.contains("### FR-1"));
    assert!(report.contains("Trace: FR-1 --satisfies (SourceToTarget)--> StR-1"));
    assert!(report.contains("no design-output-to-release relationship is recorded"));
    assert!(report.contains("Review-1"));
    fs::remove_dir_all(temporary).unwrap();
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
