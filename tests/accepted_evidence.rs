//! Each output of this pack names the evidence that satisfies it, or says why
//! none does yet. Only the reviewed customer documents accept a document that
//! the customer supplies.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use ix_trace_rs::trace;
use serde_json::Value;
use support::{clause_set_files, package, root};

/// The retained kinds an output may name: the closed list of quoin FR-211 for
/// the record families of the evidence store.
const KINDS: [&str; 6] = [
    "run",
    "scan",
    "mock-inspection",
    "analysis-report",
    "scenario",
    "customer-artifact",
];

/// The kind of a document that the customer supplies.
const CUSTOMER_ARTIFACT: &str = "customer-artifact";

/// The marker that starts a catalog entry's reason for listing no producer.
const REASON: &str = "No accepted evidence: ";

/// The words with which a catalog description names who supplies an output.
const SUPPLIED_BY: [&str; 3] = ["customer-supplied", "customer-provided", "customer-owned"];

/// The place name of the entries that `spec.md` declares for the whole pack.
const PACK_CATALOG: &str = "spec.md";

/// One output as a clause set or `spec.md` declares it.
#[derive(Clone)]
struct Entry {
    place: String,
    name: String,
    kind: String,
    description: String,
    producers: Vec<String>,
}

/// One row of the Customer Documents table in FR-005.
#[derive(Clone)]
struct CustomerDocument {
    name: String,
    pack_text: String,
    place: String,
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The trimmed cells of a Markdown table line.
fn cells(line: &str) -> Option<Vec<&str>> {
    let row = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    Some(row.split('|').map(str::trim).collect())
}

/// A table cell without its code marks.
fn code(cell: &str) -> &str {
    cell.trim_matches('`')
}

/// The rows of the three-column table under `heading`, without its header.
fn table<'a>(text: &'a str, heading: &str) -> Vec<[&'a str; 3]> {
    let rows: Vec<[&str; 3]> = text
        .lines()
        .skip_while(|line| *line != heading)
        .skip(1)
        .take_while(|line| !line.starts_with('#'))
        .filter_map(cells)
        .skip(2)
        .map(|row| {
            row.try_into()
                .unwrap_or_else(|row| panic!("{heading}: not three cells: {row:?}"))
        })
        .collect();
    assert!(!rows.is_empty(), "{heading}: no table");
    rows
}

/// The outputs each clause set declares, among them every expected output.
fn set_entries() -> Vec<Entry> {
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
fn pack_entries() -> Vec<Entry> {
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

fn all_entries() -> Vec<Entry> {
    let mut entries = pack_entries();
    entries.extend(set_entries());
    entries
}

fn customer_documents() -> Vec<CustomerDocument> {
    table(
        &read("spec/functional/FR-005-pack-wide-output-catalog.md"),
        "### Customer Documents",
    )
    .into_iter()
    .map(|[name, pack_text, place]| CustomerDocument {
        name: code(name).to_owned(),
        pack_text: pack_text.to_owned(),
        place: place.to_owned(),
    })
    .collect()
}

/// The cells under "You supply" in the README tables.
fn supplied_cells(readme: &str) -> Vec<&str> {
    let mut column = None;
    let mut supplied = Vec::new();
    for line in readme.lines() {
        match (cells(line), column) {
            (None, _) => column = None,
            (Some(row), None) => column = row.iter().position(|cell| *cell == "You supply"),
            (Some(row), Some(index)) => supplied.extend(row.get(index)),
        }
    }
    supplied
}

fn accepts_customer_document(entry: &Entry) -> bool {
    entry.producers.iter().any(|kind| kind == CUSTOMER_ARTIFACT)
}

/// Whether the quoted text stands at the place the row names.
fn text_stands(document: &CustomerDocument, entries: &[Entry], readme: &str) -> bool {
    let text = document.pack_text.as_str();
    let mut own = entries.iter().filter(|entry| entry.name == document.name);
    match document.place.as_str() {
        "catalog" => {
            let lower = text.to_lowercase();
            SUPPLIED_BY.iter().any(|words| lower.contains(words))
                && own.all(|entry| entry.description.contains(text))
        }
        "README, You supply" => supplied_cells(readme)
            .iter()
            .any(|cell| cell.contains(text)),
        _ => false,
    }
}

/// Every way in which the outputs differ from the reviewed customer documents.
fn customer_document_errors(
    entries: &[Entry],
    documents: &[CustomerDocument],
    readme: &str,
) -> Vec<String> {
    let listed: BTreeSet<&str> = documents.iter().map(|row| row.name.as_str()).collect();
    let mut errors = Vec::new();
    if listed.len() != documents.len() {
        errors.push("an output has two rows".to_owned());
    }
    for entry in entries {
        if accepts_customer_document(entry) != listed.contains(entry.name.as_str()) {
            errors.push(format!(
                "{}: {}: producers {:?} do not match the Customer Documents table",
                entry.place, entry.name, entry.producers
            ));
        }
    }
    for document in documents {
        if !entries.iter().any(|entry| entry.name == document.name) {
            errors.push(format!("{}: no such output", document.name));
        }
        if !text_stands(document, entries, readme) {
            errors.push(format!(
                "{}: {:?} does not name the supplier in {}",
                document.name, document.pack_text, document.place
            ));
        }
    }
    errors
}

/// The kinds that no evidence record can have.
fn unknown_kinds(entries: &[Entry]) -> Vec<String> {
    entries
        .iter()
        .flat_map(|entry| entry.producers.iter().map(move |kind| (entry, kind)))
        .filter(|(_, kind)| !KINDS.contains(&kind.as_str()))
        .map(|(entry, kind)| format!("{}: {}: {kind}", entry.place, entry.name))
        .collect()
}

#[test]
#[trace("FR-005-AC-7")]
fn every_expected_output_names_a_producer_or_a_stated_reason() {
    let failures: Vec<String> = all_entries()
        .iter()
        .filter(|entry| {
            let reason = entry
                .description
                .split_once(REASON)
                .is_some_and(|(_, reason)| !reason.trim().is_empty());
            entry.producers.is_empty() != reason
        })
        .map(|entry| format!("{}: {}", entry.place, entry.name))
        .collect();
    assert!(
        failures.is_empty(),
        "these outputs need either producers or a stated reason:\n{}",
        failures.join("\n")
    );
}

#[test]
#[trace("FR-005-AC-6")]
fn every_catalog_entry_matches_the_specification_tables() {
    let pack: BTreeMap<String, Entry> = pack_entries()
        .into_iter()
        .map(|entry| (entry.name.clone(), entry))
        .collect();
    let failures: Vec<String> = set_entries()
        .iter()
        .filter(|entry| {
            !pack.get(&entry.name).is_some_and(|canonical| {
                entry.kind == canonical.kind
                    && entry.description == canonical.description
                    && entry.producers == canonical.producers
            })
        })
        .map(|entry| format!("{}: {}", entry.place, entry.name))
        .collect();
    assert!(
        failures.is_empty(),
        "these outputs differ from spec.md:\n{}",
        failures.join("\n")
    );
}

#[test]
#[trace("FR-005-AC-5")]
fn every_producer_is_a_known_evidence_kind() {
    assert_eq!(unknown_kinds(&all_entries()), Vec::<String>::new());
}

#[test]
#[trace("FR-005-AC-5")]
fn a_misspelled_kind_in_the_table_and_the_sets_is_refused() {
    let mut entries = all_entries();
    let mut changed = 0;
    for producer in entries.iter_mut().flat_map(|entry| &mut entry.producers) {
        if producer == CUSTOMER_ARTIFACT {
            "customer-artefact".clone_into(producer);
            changed += 1;
        }
    }
    assert!(changed > 0);
    assert_eq!(unknown_kinds(&entries).len(), changed);
}

#[test]
#[trace("FR-005-AC-8")]
fn customer_documents_are_exactly_the_reviewed_ones() {
    let errors =
        customer_document_errors(&all_entries(), &customer_documents(), &read("README.md"));
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[trace("FR-005-AC-8")]
fn no_other_output_can_accept_a_customer_document() {
    let entries = all_entries();
    let documents = customer_documents();
    let readme = read("README.md");
    let open: BTreeSet<&str> = entries
        .iter()
        .filter(|entry| !accepts_customer_document(entry))
        .map(|entry| entry.name.as_str())
        .collect();
    assert!(open.contains("security-controls"));
    for name in open {
        let mut changed = entries.clone();
        for entry in changed.iter_mut().filter(|entry| entry.name == name) {
            entry.producers.push(CUSTOMER_ARTIFACT.to_owned());
        }
        let errors = customer_document_errors(&changed, &documents, &readme);
        assert!(
            errors.iter().any(|error| error.contains(name)),
            "{name}: {errors:?}"
        );
    }
}

#[test]
#[trace("FR-005-AC-8")]
fn a_customer_document_needs_text_that_names_its_supplier() {
    let name = "security-controls";
    let mut entries = all_entries();
    let mut pack_text = String::new();
    for entry in entries.iter_mut().filter(|entry| entry.name == name) {
        entry.producers.push(CUSTOMER_ARTIFACT.to_owned());
        pack_text.clone_from(&entry.description);
    }
    let mut documents = customer_documents();
    documents.push(CustomerDocument {
        name: name.to_owned(),
        pack_text,
        place: "catalog".to_owned(),
    });
    let errors = customer_document_errors(&entries, &documents, &read("README.md"));
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with(name), "{errors:?}");
}
