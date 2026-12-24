//! Each clause of the HIPAA Security Rule set states the duty of its own
//! paragraph.
//!
//! `tests/comparison/us-hhs-45-cfr-164-subpart-c-2026-12-21.tsv` records the
//! comparison of every clause with the regulation. Its duty words tie a clause
//! ID to the text, so two exchanged texts fail.

mod support;

use std::{collections::BTreeSet, fs};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{clause_set, comparison, root};

const SET: &str = "us-hhs/45-cfr-164-subpart-c";
const COMPARISON: &str = "us-hhs-45-cfr-164-subpart-c-2026-12-21.tsv";

/// The recorded comparison of one clause.
struct Recorded {
    id: String,
    subject: String,
    style: String,
    bound: String,
    asks_for_procedures: bool,
    duty_words: Vec<String>,
    is_unchanged: bool,
}

impl Recorded {
    /// Whether `text` states the duty of this clause.
    fn is_stated_in(&self, text: &str) -> bool {
        let text = text.to_lowercase();
        self.duty_words.iter().all(|words| text.contains(words))
    }
}

/// One clause as the set declares it.
#[derive(Clone)]
struct Clause {
    id: String,
    title: String,
    text: String,
    style: String,
    applicability: Value,
    outputs: Vec<String>,
}

fn recorded() -> Vec<Recorded> {
    let rows: Vec<Recorded> = comparison(COMPARISON)
        .rows
        .into_iter()
        .map(|row| {
            let [id, subject, style, bound, procedures, duty_words, result, _]: [String; 8] = row
                .try_into()
                .unwrap_or_else(|row| panic!("not eight cells: {row:?}"));
            let asks_for_procedures = match procedures.as_str() {
                "yes" => true,
                "no" => false,
                other => panic!("{id}: procedures: {other}"),
            };
            let is_unchanged = match result.as_str() {
                "unchanged" => true,
                "corrected" | "open" => false,
                other => panic!("{id}: result: {other}"),
            };
            Recorded {
                id,
                subject,
                style,
                bound,
                asks_for_procedures,
                duty_words: duty_words.split("; ").map(str::to_owned).collect(),
                is_unchanged,
            }
        })
        .collect();
    assert!(!rows.is_empty(), "no recorded clauses");
    rows
}

fn clauses() -> Vec<Clause> {
    let (_, set) = clause_set(SET);
    set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| {
            let field = |name: &str| clause[name].as_str().expect(name).to_owned();
            Clause {
                id: field("id"),
                title: field("title"),
                text: field("text"),
                style: clause["styles"]["implementation"]
                    .as_str()
                    .expect("implementation style")
                    .to_owned(),
                applicability: clause["applicability"].clone(),
                outputs: clause["expectedOutputs"]
                    .as_array()
                    .expect("expected outputs")
                    .iter()
                    .map(|output| output.as_str().expect("output").to_owned())
                    .collect(),
            }
        })
        .collect()
}

/// Each clause with its recorded comparison.
fn pairs() -> Vec<(Clause, Recorded)> {
    let pairs: Vec<(Clause, Recorded)> = clauses().into_iter().zip(recorded()).collect();
    for (clause, row) in &pairs {
        assert_eq!(clause.id, row.id);
    }
    pairs
}

/// The clauses whose text does not state their own duty, or states another's.
fn duty_errors(clauses: &[Clause], recorded: &[Recorded]) -> Vec<String> {
    let mut errors = Vec::new();
    for clause in clauses {
        for row in recorded {
            let own = clause.id == row.id;
            if row.is_stated_in(&clause.text) != own {
                let fault = if own {
                    "does not state its duty"
                } else {
                    "states the duty of"
                };
                errors.push(format!(
                    "{} {fault} {}: {:?}",
                    clause.id, row.id, clause.text
                ));
            }
        }
    }
    errors
}

/// The applicability of a clause that binds the recorded party.
fn applicability(bound: &str) -> Value {
    let eq =
        |dimension: &str, value: &str| json!({"op": "eq", "dimension": dimension, "value": value});
    let role = |value: &str| eq("hipaa_role", value);
    match bound {
        "covered entity" => role("covered_entity"),
        "business associate" => role("business_associate"),
        "covered entity with another arrangement" => json!({"op": "all", "terms": [
            role("covered_entity"),
            eq("business_associate_arrangement", "other_arrangement"),
        ]}),
        "business associate, or covered entity with a contract" => json!({"op": "any", "terms": [
            role("business_associate"),
            eq("business_associate_arrangement", "contract"),
        ]}),
        "clearinghouse in a larger organization" => {
            eq("clearinghouse_in_larger_organization", "yes")
        }
        "covered entity and business associate" => Value::Null,
        other => panic!("unknown bound party: {other}"),
    }
}

#[test]
#[trace("FR-012-AC-8")]
fn the_hipaa_comparison_covers_the_set_version_and_every_clause() {
    let ids: Vec<String> = clauses().into_iter().map(|clause| clause.id).collect();
    let rows: Vec<String> = recorded().into_iter().map(|row| row.id).collect();
    assert_eq!(rows, ids);
    assert_eq!(comparison(COMPARISON).key, clause_set(SET).0);
}

#[test]
#[trace("FR-012-AC-8")]
fn each_title_names_the_subject_of_its_clause() {
    let pairs = pairs();
    let errors: Vec<String> = pairs
        .iter()
        .filter(|(clause, row)| clause.title != row.subject)
        .map(|(clause, row)| {
            format!(
                "{}: {:?}, expected {:?}",
                clause.id, clause.title, row.subject
            )
        })
        .collect();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    let subjects: BTreeSet<&str> = pairs.iter().map(|(_, row)| row.subject.as_str()).collect();
    assert_eq!(subjects.len(), pairs.len(), "a subject occurs twice");
}

#[test]
#[trace("FR-012-AC-9")]
fn each_text_states_the_duty_of_its_own_paragraph() {
    let errors = duty_errors(&clauses(), &recorded());
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[trace("FR-012-AC-9")]
fn any_two_exchanged_texts_are_refused() {
    let recorded = recorded();
    let clauses = clauses();
    for (position, first) in clauses.iter().enumerate() {
        for second in &clauses[position + 1..] {
            let mut exchanged = [first.clone(), second.clone()];
            exchanged[0].text.clone_from(&second.text);
            exchanged[1].text.clone_from(&first.text);
            let errors = duty_errors(&exchanged, &recorded);
            for id in [&first.id, &second.id] {
                let start = format!("{id} ");
                assert!(
                    errors.iter().any(|error| error.starts_with(&start)),
                    "{id} is accepted when {} and {} exchange their texts",
                    first.id,
                    second.id
                );
            }
        }
    }
}

#[test]
#[trace("FR-012-AC-10")]
fn each_clause_has_the_recorded_style_and_bound_party() {
    for (clause, row) in pairs() {
        assert_eq!(clause.style, row.style, "{}", clause.id);
        assert_eq!(
            clause.applicability,
            applicability(&row.bound),
            "{}",
            clause.id
        );
    }
}

#[test]
#[trace("FR-012-AC-11")]
fn each_clause_expects_the_evidence_its_paragraph_asks_for() {
    let pairs = pairs();
    let without_procedure: Vec<&str> = pairs
        .iter()
        .filter(|(clause, row)| {
            row.asks_for_procedures
                && !clause
                    .outputs
                    .iter()
                    .any(|name| name == "written-procedure")
        })
        .map(|(clause, _)| clause.id.as_str())
        .collect();
    let listing = |output: &str| -> Vec<&str> {
        pairs
            .iter()
            .filter(|(clause, _)| clause.outputs.iter().any(|name| name == output))
            .map(|(clause, _)| clause.id.as_str())
            .collect()
    };
    assert_eq!(without_procedure, Vec::<&str>::new());
    assert_eq!(listing("security-incident-records"), ["164.308(a)(6)(ii)"]);
    assert_eq!(
        listing("audit-logging"),
        ["164.308(a)(1)(ii)(D)", "164.308(a)(5)(ii)(C)", "164.312(b)"]
    );
}

#[test]
#[trace("FR-012-AC-12")]
fn the_update_notes_name_every_corrected_clause() {
    let readme = fs::read_to_string(root().join("README.md")).expect("README.md");
    let (key, _) = clause_set(SET);
    let (_, notes) = readme
        .split_once(&format!("\n### `{key}`\n"))
        .unwrap_or_else(|| panic!("README.md has no update notes for {key}"));
    let notes = notes.split("\n#").next().unwrap_or(notes);
    let named: BTreeSet<&str> = notes
        .split(|c: char| c.is_whitespace() || ",;:|`".contains(c))
        .map(|word| word.trim_end_matches('.'))
        .collect();
    let missing: Vec<String> = recorded()
        .into_iter()
        .filter(|row| !row.is_unchanged && !named.contains(row.id.as_str()))
        .map(|row| row.id)
        .collect();
    assert!(missing.is_empty(), "not named: {}", missing.join(", "));
}
