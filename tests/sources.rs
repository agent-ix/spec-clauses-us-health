//! The source, the edition and the date of every clause set (FR-026-AC-5).
//!
//! `tests/fixtures/sources.tsv` is the reviewed list. `<version>` in a cell
//! stands for the version of the set, which is the date of the source.

mod support;

use std::collections::BTreeMap;
use std::fs;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{clause_set_files, fixtures, package, root};

struct Source {
    versions: Vec<String>,
    title: String,
    identifier: String,
    url: String,
}

fn reviewed() -> BTreeMap<String, Source> {
    let text = fs::read_to_string(fixtures().join("sources.tsv")).expect("sources.tsv");
    text.lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            let [set, versions, title, identifier, url] = cells[..] else {
                panic!("sources.tsv: not five cells: {line}");
            };
            let source = Source {
                versions: versions.split(", ").map(str::to_owned).collect(),
                title: title.to_owned(),
                identifier: identifier.to_owned(),
                url: url.to_owned(),
            };
            (set.to_owned(), source)
        })
        .collect()
}

fn sets() -> Vec<Value> {
    clause_set_files()
        .into_iter()
        .map(|(file, _)| {
            let text = fs::read_to_string(package().join("clauses").join(file)).expect("set");
            serde_json::from_str(&text).expect("clause set JSON")
        })
        .collect()
}

fn name(set: &Value) -> String {
    let field = |field: &str| set[field].as_str().expect("string").to_owned();
    format!("{}/{}", field("authority"), field("id"))
}

/// How the version and the source of `set` differ from the reviewed list.
fn source_errors(set: &Value, reviewed: &BTreeMap<String, Source>) -> Vec<String> {
    let name = name(set);
    let Some(source) = reviewed.get(&name) else {
        return vec![format!("{name}: not in the reviewed list")];
    };
    let version = set["version"].as_str().expect("version");
    let mut errors = Vec::new();
    if !source.versions.iter().any(|reviewed| reviewed == version) {
        errors.push(format!("{name}: version {version} is not reviewed"));
    }
    for (field, expected) in [
        ("title", &source.title),
        ("identifier", &source.identifier),
        ("officialUrl", &source.url),
    ] {
        let expected = expected.replace("<version>", version);
        if set["source"][field] != expected.as_str() {
            errors.push(format!(
                "{name}: {field} is {}, not {expected:?}",
                set["source"][field]
            ));
        }
    }
    errors
}

#[test]
#[trace(
    "FR-026-AC-5",
    "FR-003-AC-1",
    "FR-008-AC-1",
    "FR-009-AC-1",
    "FR-012-AC-1",
    "FR-014-AC-1",
    "FR-015-AC-1"
)]
fn every_set_names_its_reviewed_source() {
    let reviewed = reviewed();
    let sets = sets();
    let names: Vec<String> = sets.iter().map(name).collect();
    assert_eq!(names.len(), reviewed.len(), "{names:?}");
    let errors: Vec<String> = sets
        .iter()
        .flat_map(|set| source_errors(set, &reviewed))
        .collect();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

/// The version is the date of the source, so the specification must name the
/// same one.
#[test]
#[trace("FR-026-AC-5")]
fn the_specification_names_the_version_of_every_set() {
    let spec = fs::read_to_string(root().join("spec/spec.md")).expect("spec.md");
    for (_, key) in clause_set_files() {
        assert!(spec.contains(&format!("`{key}`")), "spec.md: no `{key}`");
    }
}

#[test]
#[trace("FR-026-AC-5")]
fn a_changed_source_field_is_refused() {
    let reviewed = reviewed();
    for set in sets() {
        for field in ["title", "identifier", "officialUrl"] {
            let mut changed = set.clone();
            let value = changed["source"][field].as_str().expect(field).to_owned();
            changed["source"][field] = json!(format!("{value}x"));
            assert_eq!(source_errors(&changed, &reviewed).len(), 1, "{field}");
        }
        let mut changed = set.clone();
        changed["version"] = json!("2026-01-01");
        assert!(!source_errors(&changed, &reviewed).is_empty());
    }
}
