//! 21 CFR Part 11 for a customer who signs electronic records by hand and uses
//! no electronic signatures.
//!
//! § 11.70 names "handwritten signatures executed to electronic records", so it
//! can apply to this customer. §§ 11.100 to 11.300 are Subpart C, on electronic
//! signatures.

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
#[trace("FR-004-AC-1", "FR-004-AC-8")]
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

#[test]
#[trace("FR-004-AC-7")]
fn signature_linking_can_bind_without_an_electronic_signature() {
    // The customer did not say whether anyone signs by hand.
    assert_ne!(outcomes(&NO_ELECTRONIC_SIGNATURE)["11.70"], "not_binding");
    // The customer said so.
    assert_eq!(outcomes(&SIGNED_BY_HAND)["11.70"], "binding");
}
