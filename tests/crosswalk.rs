//! The published NIST relationships of the HIPAA set (FR-013).
//!
//! `tests/fixtures/cprt-hipaa-nist-relationships.csv` lists the rows of the
//! NIST workbook: worksheet, row, control and HIPAA element. The records of the
//! set are compared with it, and their targets with the NIST catalog of the
//! installed security module.

mod support;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::PathBuf;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{clause_set_files, fixtures, package, root};

/// The number of workbook rows in scope, counted in the NIST workbook.
const ROWS: usize = 274;
const RELATED_CONTROLS: &str = "Relationships-AC";

/// Worksheet, row, control and HIPAA element of one workbook row.
type Row = (String, u64, String, String);

fn workbook_rows() -> Vec<Row> {
    let text = fs::read_to_string(fixtures().join("cprt-hipaa-nist-relationships.csv"))
        .expect("workbook rows");
    text.lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.trim_end().split(',').collect();
            let [worksheet, row, control, element] = cells[..] else {
                panic!("not four cells: {line}");
            };
            let row = row.parse().expect("row number");
            (
                worksheet.to_owned(),
                row,
                control.to_owned(),
                element.to_owned(),
            )
        })
        .collect()
}

fn hipaa_set() -> Value {
    let (file, _) = clause_set_files()
        .into_iter()
        .find(|(_, key)| key.starts_with("us-hhs/45-cfr-164-subpart-c@"))
        .expect("the HIPAA set");
    let text = fs::read_to_string(package().join("clauses").join(file)).expect("clause set");
    serde_json::from_str(&text).expect("clause set JSON")
}

fn records(set: &Value) -> Vec<Value> {
    set["cprtCrosswalks"].as_array().expect("records").clone()
}

/// The control IDs of `nist/sp800-53@5.2.0` in the installed security module.
fn catalog() -> BTreeSet<String> {
    let modules = env::var_os("MODULES_DIR").map_or_else(
        || root().join("tools/node_modules/@agent-ix"),
        PathBuf::from,
    );
    let path = modules.join("spec-objects-security/clauses/nist-sp800-53-5.2.0.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", path.display()));
    let set: Value = serde_json::from_str(&text).expect("NIST catalog JSON");
    set["clauses"]
        .as_array()
        .expect("controls")
        .iter()
        .map(|control| control["id"].as_str().expect("control ID").to_owned())
        .collect()
}

/// `control` without the leading zeroes of its numbers: `AC-02(01)` is
/// `AC-2(1)`.
fn without_leading_zeroes(control: &str) -> String {
    let mut out = String::new();
    let mut in_number = false;
    for c in control.chars() {
        if c == '0' && !in_number {
            continue;
        }
        in_number = c.is_ascii_digit();
        out.push(c);
    }
    out
}

/// What a diagnostic calls a record.
fn label(record: &Value) -> String {
    let text = |value: &Value| value.as_str().unwrap_or("?").to_owned();
    let set = &record["target"]["set"];
    format!(
        "cprtCrosswalks {} -> {}/{}@{} {}",
        text(&record["sourceElementId"]),
        text(&set["authority"]),
        text(&set["id"]),
        text(&set["version"]),
        text(&record["target"]["clause"])
    )
}

/// Why the target of `record` is no control of the pinned catalog.
fn target_error(record: &Value, catalog: &BTreeSet<String>) -> Option<String> {
    let set = json!({"authority": "nist", "id": "sp800-53", "version": "5.2.0"});
    let known = record["target"]["set"] == set
        && record["target"]["clause"]
            .as_str()
            .is_some_and(|control| catalog.contains(control));
    (!known).then(|| format!("{}: no such control in the catalog", label(record)))
}

/// The workbook row that `record` says it comes from.
fn row(record: &Value) -> Row {
    let from = &record["provenance"];
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    (
        text(&from["worksheet"]),
        from["row"].as_u64().unwrap_or_default(),
        text(&from["focalElement"]),
        text(&from["referenceElement"]),
    )
}

/// How the parts of one record disagree with each other or with the workbook.
fn record_errors(record: &Value) -> Vec<String> {
    let (worksheet, _, control, element) = row(record);
    let target = without_leading_zeroes(&control);
    let mut errors = Vec::new();
    let mut expect = |what: &str, holds: bool| {
        if !holds {
            errors.push(format!("{}: {what}", label(record)));
        }
    };
    expect(
        "another HIPAA element",
        record["sourceElementId"] == element,
    );
    expect("another control", record["target"]["clause"] == target);
    let relation = if worksheet == RELATED_CONTROLS {
        "informative"
    } else {
        "partial"
    };
    expect("another relation", record["relation"] == relation);
    expect(
        "no rationale",
        record["rationale"]
            .as_str()
            .is_some_and(|text| !text.trim().is_empty()),
    );
    expect(
        "another direction",
        record["provenance"]["direction"] == "focal-to-reference",
    );
    expect(
        "another workbook",
        record["provenance"]["workbook"]
            == json!({
                "id": "SP800-66R2-800-53R5.1.1",
                "title": "SP-800-66-Rev-2-to-SP-800-53-Rev-5.1.1",
                "version": "1.0.0",
                "released": "2024-03-20",
                "url": "https://csrc.nist.gov/csrc/media/Projects/olir/documents/submissions/SP800-53_SecurityRule_Crosswalk_2024.xlsx",
            }),
    );
    let changed = &record["normalization"];
    expect(
        "another normalization",
        if control == target {
            changed.is_null()
        } else {
            changed["method"] == "leading-zero-removal"
                && changed["from"] == control
                && changed["to"] == target
                && changed["reason"]
                    .as_str()
                    .is_some_and(|text| !text.trim().is_empty())
        },
    );
    errors
}

/// Every difference between the records and the workbook rows.
fn crosswalk_errors(records: &[Value], rows: &[Row]) -> Vec<String> {
    let mut errors: Vec<String> = records.iter().flat_map(record_errors).collect();
    let mut open: Vec<&Row> = rows.iter().collect();
    for record in records {
        let from = row(record);
        match open.iter().position(|row| **row == from) {
            Some(at) => drop(open.swap_remove(at)),
            None => errors.push(format!("{}: no such workbook row", label(record))),
        }
    }
    errors.extend(open.iter().map(|row| format!("no record for {row:?}")));
    errors
}

#[test]
#[trace("FR-013-AC-1", "FR-013-AC-3")]
fn the_records_are_exactly_the_workbook_rows() {
    let rows = workbook_rows();
    assert_eq!(rows.len(), ROWS);
    let errors = crosswalk_errors(&records(&hipaa_set()), &rows);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[trace("FR-013-AC-1")]
fn a_dropped_added_or_redirected_record_is_refused() {
    let rows = workbook_rows();
    let records = records(&hipaa_set());
    for at in 0..records.len() {
        let mut dropped = records.clone();
        let gone = dropped.remove(at);
        assert_eq!(
            crosswalk_errors(&dropped, &rows).len(),
            1,
            "{}",
            label(&gone)
        );

        let mut added = records.clone();
        added.push(gone);
        assert_eq!(crosswalk_errors(&added, &rows).len(), 1);

        // Another control of the catalog, in the target alone.
        let mut redirected = records.clone();
        let other = &records[(at + ROWS / 2) % ROWS]["target"]["clause"];
        if *other != records[at]["target"]["clause"] {
            redirected[at]["target"]["clause"] = other.clone();
            assert!(!crosswalk_errors(&redirected, &rows).is_empty());
        }

        // The same change made through the whole record.
        let mut moved = records.clone();
        moved[at]["sourceElementId"] = json!("164.308(a)(1)");
        moved[at]["provenance"]["referenceElement"] = json!("164.308(a)(1)");
        assert_eq!(
            crosswalk_errors(&moved, &rows).is_empty(),
            records[at]["sourceElementId"] == "164.308(a)(1)"
        );
    }
}

#[test]
#[trace("FR-013-AC-2")]
fn every_target_is_a_control_of_the_nist_catalog() {
    let catalog = catalog();
    let errors: Vec<String> = records(&hipaa_set())
        .iter()
        .filter_map(|record| target_error(record, &catalog))
        .collect();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[trace("FR-013-AC-2")]
fn an_unknown_control_is_refused_with_the_name_of_its_crosswalk() {
    let text = fs::read_to_string(fixtures().join("cprt-invalid-target-ac-999.json"))
        .expect("invalid record");
    let record: Value = serde_json::from_str(&text).expect("invalid record JSON");
    assert_eq!(
        target_error(&record, &catalog()).as_deref(),
        Some(
            "cprtCrosswalks 164.308(a)(3) -> nist/sp800-53@5.2.0 AC-999: \
             no such control in the catalog"
        )
    );
}

#[test]
#[trace("FR-013-AC-2")]
fn each_section_has_a_relationship_and_group_health_plans_have_none() {
    let elements: Vec<String> = records(&hipaa_set())
        .iter()
        .map(|record| row(record).3)
        .collect();
    for section in ["164.308", "164.310", "164.312", "164.314(a)", "164.316"] {
        assert!(
            elements.iter().any(|element| element.starts_with(section)),
            "{section} has no relationship"
        );
    }
    assert!(!elements.iter().any(|e| e.starts_with("164.314(b)")));
}

#[test]
#[trace("FR-013-AC-3")]
fn the_clauses_without_a_relationship_are_listed() {
    let set = hipaa_set();
    let mapped: BTreeSet<String> = workbook_rows().into_iter().map(|row| row.3).collect();
    let expected: Vec<&str> = set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("id"))
        .filter(|id| !mapped.contains(*id))
        .collect();
    assert_eq!(expected.len(), 15);
    assert_eq!(set["unmappedSourceClauses"], json!(expected));
}
