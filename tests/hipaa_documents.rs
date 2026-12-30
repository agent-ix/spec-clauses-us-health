//! The documents of the HIPAA Security Rule file (FR-029).
//!
//! The profile is YAML in one fixed shape, which this test reads line by line.
//! What a section has to name follows from the clause set beside it.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use ix_trace_rs::trace;
use serde_json::Value;
use support::{clause_set, package};

const SET: &str =
    r#"      - set: {authority: us-hhs, id: 45-cfr-164-subpart-c, version: "2026-12-21"}"#;
const PRODUCED: [(&str, &str); 6] = [
    ("security-controls", "security-controls"),
    ("audit-logging", "security-controls"),
    ("health-data-flows", "security-controls"),
    ("ephi-access-control", "security-controls"),
    ("security-risk-records", "cybersecurity-risk-assessment"),
    ("security-incident-records", "incidents"),
];

#[derive(Debug, Default)]
struct Section {
    id: String,
    clauses: Vec<String>,
    documents: BTreeSet<String>,
    items: BTreeSet<String>,
}

fn profile() -> String {
    fs::read_to_string(package().join("submissions/us-hhs-hipaa-security-rule.yaml"))
        .expect("submission profile")
}

/// The entries of `[a, b]`.
fn list(text: &str) -> impl Iterator<Item = String> + '_ {
    text.strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or_else(|| panic!("not a one-line list: {text}"))
        .split(", ")
        .map(str::to_owned)
}

fn sections(profile: &str) -> Vec<Section> {
    let (_, body) = profile.split_once("\nsections:\n").expect("sections");
    let mut sections: Vec<Section> = Vec::new();
    for line in body.lines() {
        if let Some(id) = line.strip_prefix("  - id: ") {
            sections.push(Section {
                id: id.trim_matches('"').to_owned(),
                ..Section::default()
            });
            continue;
        }
        let section = sections.last_mut().expect("a section first");
        if let Some(ids) = line.strip_prefix("        ids: ") {
            section.clauses.extend(list(ids));
        } else if let Some(documents) = line.strip_prefix("    documents: ") {
            section.documents.extend(list(documents));
        } else if let Some(id) = line.strip_prefix("      - id: ") {
            assert!(section.items.insert(id.to_owned()), "{id} twice");
        } else if line.starts_with("      - set: ") {
            assert_eq!(line, SET);
        }
    }
    sections
}

/// What is wrong with the clauses, documents and items of a profile.
fn faults(profile: &str) -> Vec<String> {
    let (_, set) = clause_set("us-hhs/45-cfr-164-subpart-c");
    let clauses: BTreeMap<&str, &Value> = set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| (clause["id"].as_str().expect("id"), clause))
        .collect();
    let mut left: BTreeSet<&str> = clauses.keys().copied().collect();
    let mut faults = Vec::new();
    for section in sections(profile) {
        if section.id == "RMM" {
            assert!(section.clauses.is_empty() && section.items.is_empty());
            assert_eq!(section.documents, BTreeSet::from(["rmm".to_owned()]));
            continue;
        }
        let mut outputs = BTreeSet::new();
        for id in &section.clauses {
            if !left.remove(id.as_str()) {
                faults.push(format!("{id}: unknown or named twice"));
                continue;
            }
            let expected = clauses[id.as_str()]["expectedOutputs"].as_array();
            outputs.extend(expected.expect("outputs").iter().filter_map(Value::as_str));
        }
        let documents: BTreeSet<String> = PRODUCED
            .iter()
            .filter(|(output, _)| outputs.contains(output))
            .map(|(_, document)| (*document).to_owned())
            .collect();
        let items: BTreeSet<String> = outputs
            .iter()
            .filter(|output| {
                set["outputCatalog"][output]["producers"]
                    .as_array()
                    .is_some_and(|kinds| kinds.iter().any(|kind| kind == "customer-artifact"))
            })
            .map(|output| (*output).to_owned())
            .collect();
        if section.documents != documents {
            faults.push(format!("{}: documents {documents:?}", section.id));
        }
        if section.items != items {
            faults.push(format!("{}: items {items:?}", section.id));
        }
    }
    faults.extend(left.into_iter().map(|id| format!("{id}: in no section")));
    faults
}

#[test]
#[trace("FR-029-AC-1", "FR-029-AC-2")]
fn every_clause_has_its_section_with_the_documents_and_items_it_needs() {
    assert_eq!(faults(&profile()), Vec::<String>::new());
}

#[test]
#[trace("FR-029-AC-1", "FR-029-AC-2")]
fn a_lost_repeated_or_invented_entry_is_refused() {
    let profile = profile();
    for (from, to, fault) in [
        (
            "ids: [164.308(a)(8)]",
            "ids: []",
            "164.308(a)(8): in no section",
        ),
        (
            "ids: [164.312(b)]",
            "ids: [164.312(b), 164.312(d)]",
            "164.312(d): unknown or named twice",
        ),
        (
            "ids: [164.312(b)]",
            "ids: [164.312(b), 164.312(f)]",
            "164.312(f): unknown or named twice",
        ),
        (
            "documents: [security-controls, incidents]",
            "documents: [security-controls]",
            "164.308(a)(6): documents",
        ),
        (
            "      - id: hardware-media-movement-records\n",
            "",
            "164.310(d): items",
        ),
    ] {
        assert!(profile.contains(from), "{from}");
        let found = faults(&profile.replacen(from, to, 1));
        assert!(found.iter().any(|one| one.starts_with(fault)), "{found:?}");
    }
}

#[test]
#[trace("FR-029-AC-3")]
fn a_section_applies_as_a_whole() {
    let (_, set) = clause_set("us-hhs/45-cfr-164-subpart-c");
    let rule = |id: &String| {
        let mut clauses = set["clauses"].as_array().expect("clauses").iter();
        clauses.find(|clause| clause["id"] == *id).expect("clause")["applicability"].clone()
    };
    for section in sections(&profile()) {
        let rules: Vec<Value> = section.clauses.iter().map(rule).collect();
        assert!(
            rules.windows(2).all(|two| two[0] == two[1]),
            "{}",
            section.id
        );
    }
}

#[test]
#[trace("FR-029-AC-4")]
fn the_profile_decides_nothing() {
    let profile = profile();
    for member in ["confirmation:", "decision:", "contextDecisions:", "applies"] {
        let (_, data) = profile.split_once("schemaVersion:").expect("data");
        assert!(!data.contains(member), "{member}");
    }
    let text = profile.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.contains("it does not decide whether the organization complies"));
}
