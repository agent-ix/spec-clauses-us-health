//! Which Part 11 clauses bind for which signatures.
//!
//! `tests/comparison/us-fda-21-cfr-11-2026-12-21.tsv` records, for every
//! clause, the condition under which the regulation binds. Each case below
//! states a user's answers and the outcome that each condition must have.

mod support;

use std::{collections::BTreeMap, fs};

use ix_trace_rs::trace;
use support::{Query, clause_set, comparison, evaluate, package, root};

const SET: &str = "us-fda/21-cfr-11";
const COMPARISON: &str = "us-fda-21-cfr-11-2026-12-21.tsv";

/// The conditions that depend on signatures, in the order of `Case::outcomes`.
const CONDITIONS: [&str; 5] = [
    "handwritten signature",
    "electronic signature",
    "electronic signature with an element other than biometrics",
    "electronic signature with biometrics",
    "identification code with password",
];

/// The conditions that depend on the system; the `evaluate` cases cover them.
const SYSTEM_CONDITIONS: [&str; 2] = ["record system", "open system"];

const YES: &str = "binding";
const NO: &str = "not_binding";
const OPEN: &str = "unresolved";

const ELECTRONIC: &str = "electronic_signatures=used";
const NO_ELECTRONIC: &str = "electronic_signatures=not_used";
const HANDWRITTEN: &str = "handwritten_signatures_on_electronic_records=used";
const NO_HANDWRITTEN: &str = "handwritten_signatures_on_electronic_records=not_used";
const BIOMETRIC: &str = "signature_basis=biometric";
const NON_BIOMETRIC: &str = "signature_basis=non_biometric";
const CODE_AND_PASSWORD: &str = "signature_method=identification_code_password";
const OTHER_METHOD: &str = "signature_method=other";
const OTHER_ELEMENTS: &str = "non_biometric_signature_elements=used";
const NO_OTHER_ELEMENTS: &str = "non_biometric_signature_elements=not_used";

struct Case {
    name: &'static str,
    answers: &'static [&'static str],
    outcomes: [&'static str; 5],
}

/// Which signatures are used: handwritten, electronic, both, none, not stated.
const KINDS: [Case; 9] = [
    Case {
        name: "handwritten only",
        answers: &[NO_ELECTRONIC, HANDWRITTEN],
        outcomes: [YES, NO, NO, NO, NO],
    },
    Case {
        name: "electronic only",
        answers: &[ELECTRONIC, NO_HANDWRITTEN],
        outcomes: [NO, YES, OPEN, OPEN, OPEN],
    },
    Case {
        name: "both",
        answers: &[ELECTRONIC, HANDWRITTEN],
        outcomes: [YES, YES, OPEN, OPEN, OPEN],
    },
    Case {
        name: "none",
        answers: &[NO_ELECTRONIC, NO_HANDWRITTEN],
        outcomes: [NO, NO, NO, NO, NO],
    },
    Case {
        name: "no electronic, handwritten not stated",
        answers: &[NO_ELECTRONIC],
        outcomes: [OPEN, NO, NO, NO, NO],
    },
    Case {
        name: "electronic, handwritten not stated",
        answers: &[ELECTRONIC],
        outcomes: [OPEN, YES, OPEN, OPEN, OPEN],
    },
    Case {
        name: "handwritten, electronic not stated",
        answers: &[HANDWRITTEN],
        outcomes: [YES, OPEN, OPEN, OPEN, OPEN],
    },
    Case {
        name: "no handwritten, electronic not stated",
        answers: &[NO_HANDWRITTEN],
        outcomes: [NO, OPEN, OPEN, OPEN, OPEN],
    },
    Case {
        name: "nothing stated",
        answers: &[],
        outcomes: [OPEN, OPEN, OPEN, OPEN, OPEN],
    },
];

/// How electronic signatures are made: basis, method and elements.
const METHODS: [Case; 12] = [
    Case {
        name: "code and password",
        answers: &[ELECTRONIC, NON_BIOMETRIC, CODE_AND_PASSWORD],
        outcomes: [OPEN, YES, YES, NO, YES],
    },
    Case {
        name: "code and password, basis not stated",
        answers: &[ELECTRONIC, CODE_AND_PASSWORD],
        outcomes: [OPEN, YES, YES, OPEN, YES],
    },
    Case {
        name: "code and password combined with biometrics",
        answers: &[ELECTRONIC, BIOMETRIC, CODE_AND_PASSWORD],
        outcomes: [OPEN, YES, YES, YES, YES],
    },
    Case {
        name: "biometrics, method not stated",
        answers: &[ELECTRONIC, BIOMETRIC],
        outcomes: [OPEN, YES, OPEN, YES, OPEN],
    },
    Case {
        name: "no biometrics, method not stated",
        answers: &[ELECTRONIC, NON_BIOMETRIC],
        outcomes: [OPEN, YES, YES, NO, OPEN],
    },
    Case {
        name: "biometrics, other method, other elements not stated",
        answers: &[ELECTRONIC, BIOMETRIC, OTHER_METHOD],
        outcomes: [OPEN, YES, OPEN, YES, NO],
    },
    Case {
        name: "fingerprint combined with a badge",
        answers: &[ELECTRONIC, BIOMETRIC, OTHER_METHOD, OTHER_ELEMENTS],
        outcomes: [OPEN, YES, YES, YES, NO],
    },
    Case {
        name: "biometrics combined, method not stated",
        answers: &[ELECTRONIC, BIOMETRIC, OTHER_ELEMENTS],
        outcomes: [OPEN, YES, YES, YES, OPEN],
    },
    Case {
        name: "biometrics alone",
        answers: &[ELECTRONIC, BIOMETRIC, OTHER_METHOD, NO_OTHER_ELEMENTS],
        outcomes: [OPEN, YES, NO, YES, NO],
    },
    Case {
        name: "biometrics alone, method not stated",
        answers: &[ELECTRONIC, BIOMETRIC, NO_OTHER_ELEMENTS],
        outcomes: [OPEN, YES, OPEN, YES, OPEN],
    },
    Case {
        name: "no biometrics, other method",
        answers: &[ELECTRONIC, NON_BIOMETRIC, OTHER_METHOD],
        outcomes: [OPEN, YES, YES, NO, NO],
    },
    Case {
        name: "other method, basis not stated",
        answers: &[ELECTRONIC, OTHER_METHOD],
        outcomes: [OPEN, YES, OPEN, OPEN, NO],
    },
];

/// The outcome of every clause for one user's answers.
fn outcomes(key: &str, answers: &[&str]) -> BTreeMap<String, String> {
    let context = answers.iter().map(|answer| (*answer).to_owned()).collect();
    let report = evaluate(&package(), &Query::parse(key, context));
    assert!(report.success, "{answers:?}: {}", report.text);
    let rows: BTreeMap<String, String> = report
        .stdout
        .lines()
        .skip(1)
        .map(|line| {
            let mut cells = line.split('\t');
            let id = cells.next().expect("clause id").to_owned();
            let outcome = cells.nth(1).expect("outcome").to_owned();
            (id, outcome)
        })
        .collect();
    assert!(!rows.is_empty(), "{answers:?}: no clauses");
    rows
}

/// Every clause whose outcome is not the one its recorded condition requires.
fn wrong_outcomes(cases: &[Case]) -> Vec<String> {
    let (key, _) = clause_set(SET);
    let rows = comparison(COMPARISON).rows;
    let mut errors = Vec::new();
    for case in cases {
        let actual = outcomes(&key, case.answers);
        for (condition, expected) in CONDITIONS.iter().zip(case.outcomes) {
            let ids: Vec<&String> = rows
                .iter()
                .filter(|row| row[2] == *condition)
                .map(|row| &row[0])
                .collect();
            assert!(!ids.is_empty(), "{condition}: no clause has this condition");
            for id in ids {
                let outcome = actual.get(id).map_or("missing", String::as_str);
                if outcome != expected {
                    errors.push(format!(
                        "{}: {id} is {outcome}, expected {expected}",
                        case.name
                    ));
                }
            }
        }
    }
    errors
}

#[test]
#[trace("FR-004-AC-7", "FR-004-AC-8")]
fn each_kind_of_signature_binds_the_clauses_that_name_it() {
    let errors = wrong_outcomes(&KINDS);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[trace("FR-004-AC-4", "FR-004-AC-9")]
fn each_element_of_a_signature_binds_the_clauses_that_name_it() {
    let errors = wrong_outcomes(&METHODS);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[trace("FR-003-AC-2")]
fn the_part_11_set_has_the_clauses_of_the_normative_table() {
    let spec = fs::read_to_string(root().join("spec/spec.md")).expect("spec.md");
    let (_, table) = spec
        .split_once("\n### Part 11 Clause Table\n")
        .expect("Part 11 clause table");
    let table = table.split("\n### ").next().unwrap_or(table);
    let mut listed: Vec<&str> = table
        .lines()
        .filter_map(|line| line.strip_prefix("| `11.")?.split_once('`'))
        .map(|(id, _)| id)
        .collect();
    let (_, set) = clause_set(SET);
    let mut declared: Vec<&str> = set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("id"))
        .map(|id| id.strip_prefix("11.").unwrap_or_else(|| panic!("{id}")))
        .collect();
    listed.sort_unstable();
    declared.sort_unstable();
    assert_eq!(listed.len(), 28);
    assert_eq!(declared, listed);
}

#[test]
#[trace("FR-003-AC-6")]
fn the_part_11_comparison_covers_the_set_version_and_every_clause() {
    let (key, set) = clause_set(SET);
    let recorded = comparison(COMPARISON);
    let clauses: Vec<[&str; 2]> = set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| ["id", "force"].map(|field| clause[field].as_str().expect(field)))
        .collect();
    let rows: Vec<[&str; 2]> = recorded
        .rows
        .iter()
        .map(|row| [row[0].as_str(), row[1].as_str()])
        .collect();
    assert_eq!(rows, clauses);
    for row in &recorded.rows {
        let condition = row[2].as_str();
        assert!(
            CONDITIONS.contains(&condition) || SYSTEM_CONDITIONS.contains(&condition),
            "{}: {condition}: unknown condition",
            row[0]
        );
    }
    assert_eq!(recorded.key, key);
}
