//! The output catalog as `spec.md` and the clause sets declare it, and the
//! Markdown tables of the specification.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;

use serde_json::Value;

use crate::support::{clause_set_files, package, root};

/// The place name of the entries that `spec.md` declares for the whole pack.
pub const PACK_CATALOG: &str = "spec.md";

/// One output as a clause set or `spec.md` declares it.
#[derive(Clone)]
pub struct Entry {
    pub place: String,
    pub name: String,
    pub kind: String,
    pub description: String,
    pub producers: Vec<String>,
}

pub fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The trimmed cells of a Markdown table line.
pub fn cells(line: &str) -> Option<Vec<&str>> {
    let row = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    Some(row.split('|').map(str::trim).collect())
}

/// A table cell without its code marks.
pub fn code(cell: &str) -> &str {
    cell.trim_matches('`')
}

/// The rows of the table under `heading`, without its header.
pub fn rows<'a>(text: &'a str, heading: &str) -> Vec<Vec<&'a str>> {
    let rows: Vec<Vec<&str>> = text
        .lines()
        .skip_while(|line| *line != heading)
        .skip(1)
        .take_while(|line| !line.starts_with('#'))
        .filter_map(cells)
        .skip(2)
        .collect();
    assert!(!rows.is_empty(), "{heading}: no table");
    rows
}

/// The rows of the three-column table under `heading`.
pub fn table<'a>(text: &'a str, heading: &str) -> Vec<[&'a str; 3]> {
    rows(text, heading)
        .into_iter()
        .map(|row| {
            row.try_into()
                .unwrap_or_else(|row| panic!("{heading}: not three cells: {row:?}"))
        })
        .collect()
}

/// The outputs each clause set declares, among them every expected output.
pub fn set_entries() -> Vec<Entry> {
    let mut entries = Vec::new();
    for (file, _) in clause_set_files() {
        let text = fs::read_to_string(package().join("clauses").join(&file)).expect("clause set");
        let set: Value = serde_json::from_str(&text).expect("clause set JSON");
        let catalog = set["outputCatalog"].as_object().expect("output catalog");
        for clause in set["clauses"].as_array().expect("clauses") {
            for output in clause["expectedOutputs"].as_array().expect("outputs") {
                let name = output.as_str().expect("output name");
                assert!(catalog.contains_key(name), "{file}: {name} is undeclared");
            }
        }
        for (name, entry) in catalog {
            let text = |field: &str| entry[field].as_str().expect(field).to_owned();
            entries.push(Entry {
                place: file.clone(),
                name: name.clone(),
                kind: text("kind"),
                description: text("description"),
                producers: entry["producers"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|kind| kind.as_str().expect("producer kind").to_owned())
                    .collect(),
            });
        }
    }
    assert!(!entries.is_empty(), "no outputs");
    entries
}

/// The outputs `spec.md` declares, whether or not a clause set uses them.
pub fn pack_entries() -> Vec<Entry> {
    let spec = read("spec/spec.md");
    let mut producers: BTreeMap<&str, Vec<String>> = table(&spec, "### US Output Producers")
        .into_iter()
        .map(|[name, kinds, _]| {
            let kinds = kinds.split(", ").map(|kind| code(kind).to_owned());
            (code(name), kinds.collect())
        })
        .collect();
    let entries = table(&spec, "### US Health-Law Output Catalog")
        .into_iter()
        .map(|[name, kind, description]| Entry {
            place: PACK_CATALOG.to_owned(),
            name: code(name).to_owned(),
            kind: code(kind).to_owned(),
            description: description.to_owned(),
            producers: producers.remove(code(name)).unwrap_or_default(),
        })
        .collect();
    assert!(producers.is_empty(), "not in the catalog: {producers:?}");
    entries
}
