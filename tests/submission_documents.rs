//! The documents of every section of the FDA software package (FR-022-AC-10).
//!
//! `tests/fixtures/submission-documents.tsv` is the reviewed list: section,
//! clauses, documents and the items the manufacturer supplies. The profile is
//! YAML in one fixed shape, which this test reads line by line.

mod support;

use std::fs;

use ix_trace_rs::trace;
use support::{fixtures, package};

#[derive(Debug, Default, PartialEq)]
struct Section {
    id: String,
    clauses: Vec<String>,
    documents: Vec<String>,
    client_items: Vec<String>,
}

fn list(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
        .collect()
}

fn profile() -> String {
    fs::read_to_string(package().join("submissions/us-fda-premarket-software.yaml"))
        .expect("submission profile")
}

/// The sections of a profile. A list in another shape than `key: [a, b]` is
/// refused, so that no document goes unread.
fn sections(profile: &str) -> Vec<Section> {
    let (_, body) = profile.split_once("\nsections:\n").expect("sections");
    let flow = |rest: &str| {
        let entries = rest
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'));
        list(entries.unwrap_or_else(|| panic!("not a one-line list: {rest}")))
    };
    let mut sections: Vec<Section> = Vec::new();
    for line in body.lines() {
        if let Some(id) = line.strip_prefix("  - id: ") {
            sections.push(Section {
                id: id.to_owned(),
                ..Section::default()
            });
            continue;
        }
        let Some(section) = sections.last_mut() else {
            panic!("before the first section: {line}");
        };
        if let Some(rest) = line.trim_start().strip_prefix("ids: ") {
            section.clauses.extend(flow(rest));
        } else if let Some(rest) = line.trim_start().strip_prefix("documents:") {
            section.documents.extend(flow(rest.trim()));
        } else if let Some(id) = line.strip_prefix("      - id: ") {
            section.client_items.push(id.to_owned());
        }
    }
    sections
}

fn reviewed() -> Vec<Section> {
    let text = fs::read_to_string(fixtures().join("submission-documents.tsv")).expect("list");
    text.lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            let [id, clauses, documents, client_items] = cells[..] else {
                panic!("not four cells: {line}");
            };
            Section {
                id: id.to_owned(),
                clauses: list(clauses),
                documents: list(documents),
                client_items: list(client_items),
            }
        })
        .collect()
}

/// The sections that differ from the reviewed list.
fn changed_sections(profile: &str) -> Vec<String> {
    let (found, reviewed) = (sections(profile), reviewed());
    let missing = reviewed
        .iter()
        .filter(|section| !found.iter().any(|other| other.id == section.id));
    found
        .iter()
        .filter(|section| !reviewed.contains(section))
        .chain(missing)
        .map(|section| section.id.clone())
        .collect()
}

#[test]
#[trace("FR-022-AC-10")]
fn every_section_keeps_its_documents() {
    assert_eq!(sections(&profile()), reviewed());
}

#[test]
#[trace("FR-022-AC-10")]
fn a_section_that_loses_or_changes_a_document_is_refused() {
    let profile = profile();
    for (section, from, to) in [
        (
            "VI.C",
            "documents: [risk-management-plan, risk-management]",
            "documents: [risk-management-plan]",
        ),
        (
            "VI.J",
            "ids: [VI.J]\n    documents: [anomalies]",
            "ids: [VI.J]\n    documents: [release-record]",
        ),
        (
            "VI.G",
            "      - id: development-practices",
            "      - id: other-practices",
        ),
    ] {
        assert_eq!(profile.matches(from).count(), 1, "{section}");
        assert_eq!(changed_sections(&profile.replace(from, to)), [section]);
    }
    // A section that is gone, for every section.
    for section in reviewed() {
        let start = profile
            .find(&format!("  - id: {}\n", section.id))
            .expect("section");
        let end = profile[start + 1..]
            .find("\n  - id: ")
            .map_or(profile.len(), |at| start + 1 + at + 1);
        let without = format!("{}{}", &profile[..start], &profile[end..]);
        assert_eq!(changed_sections(&without), [section.id]);
    }
}
