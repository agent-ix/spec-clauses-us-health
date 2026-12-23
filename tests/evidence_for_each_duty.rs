//! Each duty binds the users the regulation names and expects evidence that
//! a user can give.

mod support;

use std::collections::BTreeMap;

use ix_trace_rs::trace;
use serde_json::Value;
use support::{Query, clause_set, evaluate, package};

const PART_11: &str = "us-fda/21-cfr-11";
const HIPAA: &str = "us-hhs/45-cfr-164-subpart-c";

const YES: &str = "binding";
const NO: &str = "not_binding";
const OPEN: &str = "unresolved";

const ISOLATION: &str = "164.308(a)(4)(ii)(A)";
const OTHER_ARRANGEMENT: &str = "164.314(a)(2)(ii)";
const CONTRACT_TERMS: &str = "164.314(a)(2)(i)";
const SUBCONTRACTS: &str = "164.314(a)(2)(iii)";

/// The outcome of every clause of `set` for one user's answers.
fn outcomes(set: &str, answers: &[&str]) -> BTreeMap<String, String> {
    let (key, _) = clause_set(set);
    let context = answers.iter().map(|answer| (*answer).to_owned()).collect();
    let report = evaluate(&package(), &Query::parse(&key, context));
    assert!(report.success, "{answers:?}: {}", report.text);
    report
        .stdout
        .lines()
        .skip(1)
        .map(|line| {
            let mut cells = line.split('\t');
            let id = cells.next().expect("clause id").to_owned();
            let outcome = cells.nth(1).expect("outcome").to_owned();
            (id, outcome)
        })
        .collect()
}

/// The expected outputs of one clause of `set`.
fn expected_outputs(set: &Value, id: &str) -> Vec<String> {
    set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .find(|clause| clause["id"] == id)
        .unwrap_or_else(|| panic!("{id}: no such clause"))["expectedOutputs"]
        .as_array()
        .expect("expected outputs")
        .iter()
        .map(|output| output.as_str().expect("output").to_owned())
        .collect()
}

#[test]
#[trace("FR-012-AC-13")]
fn clearinghouse_isolation_binds_only_a_clearinghouse_in_a_larger_organization() {
    for role in ["hipaa_role=covered_entity", "hipaa_role=business_associate"] {
        for (answer, expected) in [
            (Some("clearinghouse_in_larger_organization=yes"), YES),
            (Some("clearinghouse_in_larger_organization=no"), NO),
            (None, OPEN),
        ] {
            let answers: Vec<&str> = [Some(role), answer].into_iter().flatten().collect();
            assert_eq!(
                outcomes(HIPAA, &answers)[ISOLATION],
                expected,
                "{answers:?}"
            );
        }
    }
}

#[test]
#[trace("FR-012-AC-3", "FR-012-AC-13")]
fn another_arrangement_binds_only_a_covered_entity_that_has_one() {
    let (_, set) = clause_set(HIPAA);
    assert_eq!(
        set["classificationDimensions"]["hipaa_role"]["values"],
        serde_json::json!(["covered_entity", "business_associate"])
    );
    let covered = "hipaa_role=covered_entity";
    let associate = "hipaa_role=business_associate";
    let other = "business_associate_arrangement=other_arrangement";
    let contract = "business_associate_arrangement=contract";
    // Outcomes of (a)(2)(i), (ii) and (iii).
    for (answers, expected) in [
        (vec![covered, other], [NO, YES, NO]),
        (vec![covered, contract], [YES, NO, NO]),
        (vec![covered], [OPEN, OPEN, NO]),
        (vec![associate, other], [YES, NO, YES]),
        (vec![associate, contract], [YES, NO, YES]),
        (vec![associate], [YES, NO, YES]),
    ] {
        let actual = outcomes(HIPAA, &answers);
        assert_eq!(
            [CONTRACT_TERMS, OTHER_ARRANGEMENT, SUBCONTRACTS].map(|id| actual[id].as_str()),
            expected,
            "{answers:?}"
        );
        assert_eq!(actual["164.314(a)(1)"], YES, "{answers:?}");
    }
}

#[test]
#[trace("FR-012-AC-14")]
fn each_hipaa_duty_expects_the_document_that_shows_it() {
    let (_, set) = clause_set(HIPAA);
    assert_eq!(
        expected_outputs(&set, "164.306(e)"),
        ["security-measure-review-records"]
    );
    assert_eq!(
        expected_outputs(&set, "164.310(d)(2)(iii)"),
        ["hardware-media-movement-records"]
    );
    assert_eq!(
        expected_outputs(&set, "164.308(a)(8)"),
        ["security-evaluation-report"]
    );
    for id in [
        "164.308(b)",
        "164.308(b)(3)",
        "164.314(a)(1)",
        "164.314(a)(2)(i)",
        "164.314(a)(2)(ii)",
        "164.314(a)(2)(iii)",
    ] {
        assert_eq!(
            expected_outputs(&set, id),
            ["business-associate-contract"],
            "{id}"
        );
    }
}

#[test]
#[trace("FR-004-AC-10")]
fn a_handwritten_signature_can_be_shown_with_accepted_evidence() {
    let (_, set) = clause_set(PART_11);
    let binding: Vec<String> = outcomes(
        PART_11,
        &[
            "system_type=closed",
            "electronic_signatures=not_used",
            "handwritten_signatures_on_electronic_records=used",
        ],
    )
    .into_iter()
    .filter(|(id, outcome)| !id.starts_with("11.10(") && outcome == YES)
    .map(|(id, _)| id)
    .collect();
    assert_eq!(
        binding,
        [
            "11.50(a)-handwritten",
            "11.50(b)-handwritten",
            "11.70-handwritten"
        ]
    );
    for id in binding {
        for output in expected_outputs(&set, &id) {
            assert!(
                set["outputCatalog"][&output]["producers"]
                    .as_array()
                    .is_some_and(|producers| !producers.is_empty()),
                "{id}: {output} accepts no evidence"
            );
        }
    }
}
