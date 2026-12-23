//! 21 CFR Part 11 for a customer who signs electronic records by hand and uses
//! no electronic signatures.
//!
//! § 11.70 names "handwritten signatures executed to electronic records", so it
//! applies to this customer, as do the signature details of § 11.50. The set
//! states these as clauses suffixed `-handwritten`. §§ 11.100 to 11.300 are
//! Subpart C, on electronic signatures.

mod support;

use std::collections::BTreeMap;

use ix_trace_rs::trace;
use support::{Query, clause_set_files, evaluate, package};

/// The outcome of every Part 11 clause for `context`.
fn outcomes(context: &[&str]) -> BTreeMap<String, String> {
    let (_, key) = clause_set_files()
        .into_iter()
        .find(|(_, key)| key.starts_with("us-fda/21-cfr-11@"))
        .expect("the Part 11 set");
    let context = context.iter().map(|&entry| entry.to_owned()).collect();
    let outcome = evaluate(&package(), &Query::parse(&key, context));
    assert!(outcome.success, "{}", outcome.text);
    outcome
        .stdout
        .lines()
        .skip(1)
        .map(|line| {
            let mut cells = line.split('\t');
            let id = cells.next().expect("clause ID").to_owned();
            (id, cells.nth(1).expect("outcome").to_owned())
        })
        .collect()
}

const NO_ELECTRONIC_SIGNATURE: [&str; 2] = ["system_type=closed", "electronic_signatures=not_used"];
const SIGNED_BY_HAND: [&str; 3] = [
    "system_type=closed",
    "electronic_signatures=not_used",
    "handwritten_signatures_on_electronic_records=used",
];

#[test]
#[trace("FR-004-AC-8")]
fn the_rules_on_electronic_signatures_do_not_bind_without_one() {
    for context in [&NO_ELECTRONIC_SIGNATURE[..], &SIGNED_BY_HAND[..]] {
        let outcomes = outcomes(context);
        let subpart_c: Vec<_> = outcomes
            .iter()
            .filter(|(id, _)| {
                ["11.100(", "11.200(", "11.300("]
                    .iter()
                    .any(|section| id.starts_with(section))
            })
            .collect();
        assert_eq!(subpart_c.len(), 10);
        for (id, outcome) in subpart_c {
            assert_eq!(outcome, "not_binding", "{id} with {context:?}");
        }
    }
}

const HANDWRITTEN: [&str; 3] = [
    "11.50(a)-handwritten",
    "11.50(b)-handwritten",
    "11.70-handwritten",
];

#[test]
#[trace("FR-004-AC-7", "FR-004-AC-10")]
fn a_signature_by_hand_binds_its_own_three_clauses() {
    let signed = outcomes(&SIGNED_BY_HAND);
    // The customer did not say whether anyone signs by hand.
    let not_stated = outcomes(&NO_ELECTRONIC_SIGNATURE);
    for id in HANDWRITTEN {
        assert_eq!(signed[id], "binding", "{id}");
        assert_eq!(not_stated[id], "unresolved", "{id}");
        let electronic = id.trim_end_matches("-handwritten");
        assert_eq!(signed[electronic], "not_binding", "{electronic}");
        assert_eq!(not_stated[electronic], "not_binding", "{electronic}");
    }
}

#[test]
#[trace("FR-004-AC-1")]
fn without_any_signature_only_the_closed_system_controls_bind() {
    let outcomes = outcomes(&[
        "system_type=closed",
        "electronic_signatures=not_used",
        "handwritten_signatures_on_electronic_records=not_used",
    ]);
    let controls: Vec<String> = ('a'..='k').map(|p| format!("11.10({p})")).collect();
    for id in &controls {
        assert_eq!(outcomes[id], "binding", "{id}");
    }
    let others: Vec<_> = outcomes
        .iter()
        .filter(|(id, _)| !controls.contains(id))
        .collect();
    assert_eq!(others.len(), 17);
    for (id, outcome) in others {
        assert_eq!(outcome, "not_binding", "{id}");
    }
}
