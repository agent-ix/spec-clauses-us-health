//! Each output of this pack names the evidence that satisfies it, or says why
//! none does yet. Only the reviewed customer documents accept a document that
//! the customer supplies.

mod catalog;
mod support;

use std::collections::{BTreeMap, BTreeSet};

use catalog::{Entry, cells, code, pack_entries, read, set_entries, table};
use ix_trace_rs::trace;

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

/// The record types that an output may ask a typed record of the repository for.
const RECORD_TYPES: [&str; 15] = [
    "FR",
    "NFR",
    "StR",
    "part",
    "port",
    "connection",
    "allocation",
    "ADR",
    "hazard",
    "failure_mode",
    "threat",
    "risk",
    "control",
    "audit_event",
    "vulnerability_management_plan",
];

/// The kind of a document that the customer supplies.
const CUSTOMER_ARTIFACT: &str = "customer-artifact";

/// The marker that starts a catalog entry's reason for listing no producer.
const REASON: &str = "No accepted evidence: ";

/// The words with which a catalog description names who supplies an output.
const SUPPLIED_BY: [&str; 3] = ["customer-supplied", "customer-provided", "customer-owned"];

fn all_entries() -> Vec<Entry> {
    let mut entries = pack_entries();
    entries.extend(set_entries());
    entries
}

/// One row of the Customer Documents table in FR-005.
#[derive(Clone)]
struct CustomerDocument {
    name: String,
    pack_text: String,
    place: String,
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

fn known_kind(kind: &str) -> bool {
    KINDS.contains(&kind)
        || kind
            .strip_prefix("repository-record:")
            .is_some_and(|record_type| RECORD_TYPES.contains(&record_type))
}

/// The kinds that no evidence record can have.
fn unknown_kinds(entries: &[Entry]) -> Vec<String> {
    entries
        .iter()
        .flat_map(|entry| entry.producers.iter().map(move |kind| (entry, kind)))
        .filter(|(_, kind)| !known_kind(kind))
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

#[test]
#[trace("FR-005-AC-5")]
fn a_misspelled_record_type_is_refused() {
    assert!(known_kind("repository-record:hazard"));
    assert!(!known_kind("repository-record:hazards"));
    assert!(!known_kind("repository-record:"));
}

/// The sentence that says which typed records do not count.
const NOT_COUNTED: &str = "A record does not count if it is a placeholder, unfinished, \
    unapproved, rejected, failed, expired, not yet in effect or about another subject; \
    no command checks this.";

#[test]
#[trace("FR-005-AC-9")]
fn an_output_with_a_typed_record_says_which_records_do_not_count() {
    let silent = |entries: &[Entry]| -> Vec<String> {
        entries
            .iter()
            .filter(|entry| {
                accepts_customer_document(entry)
                    && entry
                        .producers
                        .iter()
                        .any(|kind| kind.starts_with("repository-record:"))
                    && !entry.description.contains(NOT_COUNTED)
            })
            .map(|entry| format!("{}: {}", entry.place, entry.name))
            .collect()
    };
    let mut entries = all_entries();
    assert_eq!(silent(&entries), Vec::<String>::new());
    for entry in &mut entries {
        entry.description = entry.description.replace(NOT_COUNTED, "");
    }
    assert!(!silent(&entries).is_empty());
}

#[test]
#[trace("FR-005-AC-5")]
fn an_incident_record_is_no_security_incident_record() {
    assert!(!known_kind("repository-record:incident"));
    let entries = all_entries();
    let mut incidents = entries
        .iter()
        .filter(|entry| entry.name == "security-incident-records")
        .peekable();
    assert!(incidents.peek().is_some());
    for entry in incidents {
        assert_eq!(entry.producers, [CUSTOMER_ARTIFACT], "{}", entry.place);
    }
}
