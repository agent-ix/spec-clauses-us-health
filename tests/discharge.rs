//! The requirements matrix that a customer prints from recorded evidence
//! (FR-027).
//!
//! `make test-package` runs these tests; see `tests/consumer/mod.rs`. Quire
//! decides which clauses apply. The tests record evidence for one clause of
//! each set and compare every row of the printed matrix.

mod consumer;
mod support;

use std::collections::BTreeMap;
use std::fs;

use consumer::{Installation, printed};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{Query, clause_set_files, evaluate, package, root};

impl Evidence {
    /// What the matrix calls the clause that this evidence covers. Nobody has
    /// judged the content of a customer's document, so it is only attested; a
    /// recorded run has a result that the consumer judges.
    fn compliance(self) -> &'static str {
        match self {
            Evidence::CustomerRecord => "attested",
            Evidence::BillOfMaterials => "compliant",
        }
    }
}

const AS_OF: &str = "2026-12-01T00:00:00Z";

/// One matrix: the context of the evaluation and the three clauses to look at.
struct Scenario {
    set: &'static str,
    context: &'static [&'static str],
    covered: &'static str,
    evidence: Evidence,
    uncovered: &'static str,
    /// A clause that does not bind in this context, where there is one.
    not_applicable: Option<&'static str>,
}

/// The kind of evidence that covers the clause.
#[derive(Clone, Copy)]
enum Evidence {
    /// A record of a document that the customer supplies.
    CustomerRecord,
    /// A recorded run: the software bill of materials of the corpus.
    BillOfMaterials,
}

const SCENARIOS: [Scenario; 6] = [
    Scenario {
        set: "us-fda/21-cfr-11",
        context: &["system_type=closed"],
        covered: "11.10(d)",
        evidence: Evidence::CustomerRecord,
        uncovered: "11.10(b)",
        not_applicable: Some("11.30"),
    },
    Scenario {
        set: "us-fda/21-cfr-820",
        context: &["qmsr_servicing_applicability=not_applicable"],
        covered: "820.35(a)",
        evidence: Evidence::CustomerRecord,
        uncovered: "820.35(c)",
        not_applicable: Some("820.35(b)"),
    },
    Scenario {
        set: "us-congress/fdca-524b",
        context: &[
            "cyber_device=yes",
            "additional_cybersecurity_regulation=issued",
        ],
        covered: "524B(b)(4)",
        evidence: Evidence::CustomerRecord,
        uncovered: "524B(b)(1)",
        not_applicable: None,
    },
    Scenario {
        set: "us-fda/premarket-cybersecurity",
        context: &["cyber_device=no"],
        covered: "V.A.2",
        evidence: Evidence::CustomerRecord,
        uncovered: "V.A.4",
        not_applicable: Some("VII.C.3"),
    },
    Scenario {
        set: "us-fda/premarket-device-software",
        context: &["documentation_level=basic"],
        covered: "VI.A",
        evidence: Evidence::CustomerRecord,
        uncovered: "VI.C",
        not_applicable: Some("VI.F.enhanced"),
    },
    Scenario {
        set: "us-hhs/45-cfr-164-subpart-c",
        context: &["hipaa_role=covered_entity"],
        covered: "164.312(a)(2)(i)",
        evidence: Evidence::CustomerRecord,
        uncovered: "164.312(b)",
        not_applicable: Some("164.314(a)(2)(iii)"),
    },
];

/// Section 524B as it stands today, with the software bill of materials.
const RECORDED_RUN: Scenario = Scenario {
    set: "us-congress/fdca-524b",
    context: &[
        "cyber_device=yes",
        "additional_cybersecurity_regulation=none_issued",
    ],
    covered: "524B(b)(3)",
    evidence: Evidence::BillOfMaterials,
    uncovered: "524B(b)(1)",
    not_applicable: Some("524B(b)(4)"),
};

const HIPAA: &Scenario = &SCENARIOS[5];

fn key(set: &str) -> String {
    clause_set_files()
        .into_iter()
        .map(|(_, key)| key)
        .find(|key| key.split('@').next() == Some(set))
        .unwrap_or_else(|| panic!("no clause set {set}"))
}

/// The outcome of every clause, as Quire evaluates it.
fn outcomes(scenario: &Scenario) -> BTreeMap<String, String> {
    let context = scenario.context.iter().map(|&c| c.to_owned()).collect();
    let evaluated = evaluate(&package(), &Query::parse(&key(scenario.set), context));
    assert!(evaluated.success, "{}", evaluated.text);
    evaluated
        .stdout
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            (cells[0].to_owned(), cells[2].to_owned())
        })
        .collect()
}

fn attestation() -> Value {
    json!({
        "attestedBy": "Synthetic Reviewer", "authority": "quality lead",
        "attestedAt": "2026-11-20T00:00:00Z", "expiresAt": "2027-11-20T00:00:00Z",
    })
}

fn direct(clause: &str, reference: &str) -> Value {
    json!({
        "kind": "direct", "clauseId": clause, "evidenceRefs": [reference],
        "attestation": attestation(),
    })
}

/// Write `contents` to the file `name` beside the repository; the path.
fn write(installation: &Installation, name: &str, contents: &str) -> String {
    let path = installation.repository().with_file_name(name);
    fs::write(&path, contents).expect("write");
    consumer::text(&path)
}

/// A repository, with the file that says which clauses of a set apply.
struct Assessment {
    installation: Installation,
    binding: String,
}

impl Assessment {
    fn new(name: &str, scenario: &Scenario) -> Assessment {
        let installation = Installation::new(name);
        let key = key(scenario.set);
        let (set, version) = key.split_once('@').expect("version");
        let (authority, id) = set.split_once('/').expect("authority");
        let module = consumer::text(&package());
        let mut arguments = vec![
            "clauses",
            "evaluate",
            "--format",
            "json",
            "--module",
            &module,
            "--authority",
            authority,
            "--set",
            id,
            "--version",
            version,
        ];
        for entry in scenario.context {
            arguments.extend(["--context", entry]);
        }
        let evaluated = installation.run("QUIRE", &arguments);
        assert!(evaluated.status.success(), "{}", printed(&evaluated));
        let binding = write(
            &installation,
            "binding.json",
            &String::from_utf8(evaluated.stdout).expect("UTF-8"),
        );
        Assessment {
            installation,
            binding,
        }
    }

    /// Record the customer's document `id` and return its reference.
    fn customer_record(&self, id: &str) -> String {
        let artifact = write(
            &self.installation,
            "artifact.json",
            &json!({
                "artifactId": id, "title": "Synthetic record",
                "location": "https://records.example.invalid/1",
                "suppliedBy": "Synthetic Customer", "suppliedAt": "2026-11-14T00:00:00Z",
            })
            .to_string(),
        );
        let recorded = self.installation.run(
            "QUOIN",
            &[
                "evidence",
                "record-customer-artifact",
                "--repo",
                ".",
                "--artifact",
                &artifact,
            ],
        );
        assert!(recorded.status.success(), "{}", printed(&recorded));
        format!("evidence://customer-artifacts/{id}")
    }

    /// Record the bill of materials of the corpus and return its reference.
    fn bill_of_materials(&self) -> String {
        let evidence = self.installation.repository().join("spec/evidence");
        fs::create_dir_all(&evidence).expect("evidence directory");
        fs::write(
            evidence.join("suites.md"),
            "## Suites\n\n| ID |\n|----|\n| SUITE-SBOM |\n",
        )
        .expect("declare the SBOM suite");
        // Quoin records a run only where a module says what a requirement is.
        let traceability =
            consumer::text(&root().join("tools/node_modules/@agent-ix/spec-artifacts-iso"));
        let results = consumer::text(&root().join("tests/corpus/evidence/m3-sbom.cdx.json"));
        let recorded = self.installation.run(
            "QUOIN",
            &[
                "evidence",
                "record",
                "--repo",
                ".",
                "--module",
                &traceability,
                "--suite",
                "SUITE-SBOM",
                "--tool",
                "syft 1.0.0",
                "--adapter",
                "sbom",
                "--results",
                &results,
                "--timestamp",
                "2026-11-14T00:00:00Z",
            ],
        );
        assert!(recorded.status.success(), "{}", printed(&recorded));
        let runs = self
            .installation
            .repository()
            .join("spec/evidence/runs/SUITE-SBOM");
        let run = fs::read_dir(&runs)
            .unwrap_or_else(|e| panic!("{}: {e}", runs.display()))
            .map(|entry| entry.expect("run").path())
            .find(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
            .expect("a recorded run");
        let name = run.file_stem().expect("name").to_string_lossy();
        format!("evidence://runs/SUITE-SBOM/{name}")
    }

    /// Store `facts`; the refusal when the consumer does not take them.
    fn store(&self, facts: &Value) -> Result<(), String> {
        let facts = write(&self.installation, "facts.json", &facts.to_string());
        let output = self.installation.run(
            "PACKAGE_CONSUMER",
            &[
                "evidence",
                "record-discharge",
                "--repo",
                ".",
                "--binding",
                &self.binding,
                "--facts",
                &facts,
            ],
        );
        if output.status.success() {
            Ok(())
        } else {
            Err(printed(&output))
        }
    }

    /// The rows of the requirements matrix.
    fn matrix(&self) -> Vec<Value> {
        let output = self.installation.run(
            "PACKAGE_CONSUMER",
            &[
                "discharge",
                "--rmm",
                "--repo",
                ".",
                "--binding",
                &self.binding,
                "--as-of",
                AS_OF,
                "--json",
            ],
        );
        assert!(output.status.success(), "{}", printed(&output));
        let matrix: Value = serde_json::from_slice(&output.stdout).expect("matrix JSON");
        matrix["rows"].as_array().expect("rows").clone()
    }
}

fn row<'a>(rows: &'a [Value], clause: &str) -> &'a Value {
    rows.iter()
        .find(|row| row["clauseId"] == clause)
        .unwrap_or_else(|| panic!("no row for {clause}"))
}

/// The matrix has a row for every clause: the covered one is closed, those that
/// do not apply say so, and nothing else is closed.
fn assert_matrix(name: &str, scenario: &Scenario) {
    let assessment = Assessment::new(name, scenario);
    let reference = match scenario.evidence {
        Evidence::CustomerRecord => assessment.customer_record("record-1"),
        Evidence::BillOfMaterials => assessment.bill_of_materials(),
    };
    assessment
        .store(&json!([direct(scenario.covered, &reference)]))
        .unwrap_or_else(|refusal| panic!("{}: {refusal}", scenario.set));

    let outcomes = outcomes(scenario);
    assert_eq!(outcomes[scenario.uncovered], "binding");
    if let Some(clause) = scenario.not_applicable {
        assert_eq!(outcomes[clause], "not_binding");
    }
    let expected: BTreeMap<&str, &str> = outcomes
        .iter()
        .map(|(clause, outcome)| {
            let compliance = match outcome.as_str() {
                _ if clause == scenario.covered => scenario.evidence.compliance(),
                "binding" => "undischarged",
                "not_binding" => "not_applicable",
                "unresolved" => "undetermined",
                other => panic!("{clause}: {other}"),
            };
            (clause.as_str(), compliance)
        })
        .collect();
    let rows = assessment.matrix();
    let found: BTreeMap<&str, &str> = rows
        .iter()
        .map(|row| {
            (
                row["clauseId"].as_str().expect("clause"),
                row["compliance"].as_str().expect("compliance"),
            )
        })
        .collect();
    assert_eq!(rows.len(), found.len(), "{}: a clause twice", scenario.set);
    assert_eq!(found, expected, "{}", scenario.set);
    assert_eq!(
        row(&rows, scenario.covered)["evidenceRefs"],
        json!([reference])
    );
}

#[test]
#[trace("FR-027-AC-1", "FR-019-AC-3", "FR-020-AC-3")]
fn the_matrix_of_each_set_shows_only_the_recorded_evidence() {
    for (index, scenario) in SCENARIOS.iter().enumerate() {
        assert_matrix(&format!("matrix-{index}"), scenario);
    }
}

/// Without a further regulation from FDA, § 524B(b)(4) is not asked for, and the
/// other six duties stay open until something is recorded.
#[test]
#[trace("FR-020-AC-3")]
fn section_524b_b4_does_not_apply_without_a_regulation() {
    let assessment = Assessment::new("no-regulation", &RECORDED_RUN);
    let rows = assessment.matrix();
    assert_eq!(rows.len(), 7);
    for found in &rows {
        let expected = if found["clauseId"] == "524B(b)(4)" {
            "not_applicable"
        } else {
            "undischarged"
        };
        assert_eq!(found["compliance"], expected, "{found}");
    }
}

/// Section 524B, where the evidence is a recorded bill of materials.
#[test]
#[trace("FR-027-AC-1", "FR-020-AC-2")]
fn the_matrix_shows_a_recorded_run_as_compliant() {
    assert_matrix("matrix-run", &RECORDED_RUN);
}

/// An addressable specification may be answered by a decision; without one it
/// stays open.
#[test]
#[trace("FR-027-AC-2", "FR-012-AC-5")]
fn an_accepted_risk_keeps_its_reason_and_its_approver() {
    const ADDRESSABLE: &str = "164.308(a)(3)(ii)(B)";
    let approval =
        fs::read_to_string(root().join("tests/corpus/approvals/hipaa-addressable-acceptance.json"))
            .expect("approval");
    let approval: Value = serde_json::from_str(&approval).expect("approval JSON");
    let clauses = approval["approvedClauseIds"].as_array().expect("clauses");
    assert!(clauses.contains(&json!(ADDRESSABLE)));

    let assessment = Assessment::new("accepted-risk", HIPAA);
    assert_eq!(
        row(&assessment.matrix(), ADDRESSABLE)["compliance"],
        "undischarged"
    );
    let rationale = "Synthetic: one owner has all access, so no clearance step exists.";
    assessment
        .store(&json!([{
            "kind": "disposition", "clauseId": ADDRESSABLE, "decision": "accepted_risk",
            "owner": approval["personName"], "rationale": rationale,
            "approvalRef": approval["recordId"], "attestation": attestation(),
        }]))
        .expect("the decision is stored");
    let rows = assessment.matrix();
    let decided = row(&rows, ADDRESSABLE);
    let reference = approval["recordId"].as_str().expect("record ID");
    assert_eq!(decided["compliance"], "tailored", "{decided}");
    assert_eq!(decided["tailoringRationale"], rationale);
    assert_eq!(
        decided["tailoringDescription"],
        format!("accepted_risk (approval {reference})")
    );
    for undecided in ["164.308(a)(3)(ii)(A)", "164.308(a)(3)(ii)(C)"] {
        assert_eq!(row(&rows, undecided)["compliance"], "undischarged");
    }
}

#[test]
#[trace("FR-027-AC-3", "FR-019-AC-4")]
fn evidence_that_is_not_in_the_store_is_refused() {
    let assessment = Assessment::new("missing-evidence", HIPAA);
    let missing = "evidence://customer-artifacts/not-recorded";
    let refusal = assessment
        .store(&json!([direct(HIPAA.covered, missing)]))
        .expect_err("a reference to nothing");
    assert!(refusal.contains(HIPAA.covered), "{refusal}");
    assert!(refusal.contains(missing), "{refusal}");
    assert_eq!(
        row(&assessment.matrix(), HIPAA.covered)["compliance"],
        "undischarged"
    );

    // The record goes missing after the fact was stored.
    let reference = assessment.customer_record("record-1");
    assessment
        .store(&json!([direct(HIPAA.covered, &reference)]))
        .expect("the evidence exists");
    assert_eq!(
        row(&assessment.matrix(), HIPAA.covered)["compliance"],
        "attested"
    );
    let record = assessment
        .installation
        .repository()
        .join("spec/evidence/customer-artifacts/record-1.json");
    fs::remove_file(record).expect("remove the record");
    assert_eq!(
        row(&assessment.matrix(), HIPAA.covered)["compliance"],
        "undischarged"
    );
}

/// `524B(b)(1)` asks for a management plan and for a scan of vulnerabilities.
#[test]
#[trace("FR-027-AC-4")]
fn one_document_does_not_cover_a_clause_that_asks_for_two() {
    let cyber_device = &SCENARIOS[2];
    let assessment = Assessment::new("two-outputs", cyber_device);
    let plan = assessment.customer_record("management-plan");
    // The consumer may refuse the fact or keep the clause open.
    let _ = assessment.store(&json!([direct("524B(b)(1)", &plan)]));
    assert_eq!(
        row(&assessment.matrix(), "524B(b)(1)")["compliance"],
        "undischarged"
    );
}

/// The customer answers for a written procedure: a document alone does not
/// cover the clause, a delegated decision does.
#[test]
#[trace("FR-027-AC-5")]
fn a_written_procedure_needs_a_delegated_decision() {
    const PROCEDURE: &str = "11.10(j)";
    let approval = fs::read_to_string(
        root().join("tests/corpus/approvals/customer-procedure-acceptance.json"),
    )
    .expect("approval");
    let approval: Value = serde_json::from_str(&approval).expect("approval JSON");
    let assessment = Assessment::new("procedure", &SCENARIOS[0]);
    let document = assessment.customer_record("procedure-1");
    let refusal = assessment
        .store(&json!([direct(PROCEDURE, &document)]))
        .expect_err("a document alone");
    assert!(refusal.contains(PROCEDURE), "{refusal}");

    assessment
        .store(&json!([{
            "kind": "disposition", "clauseId": PROCEDURE, "decision": "delegated",
            "owner": approval["personName"], "rationale": approval["rationale"],
            "approvalRef": approval["recordId"], "attestation": attestation(),
        }]))
        .expect("the decision is stored");
    let rows = assessment.matrix();
    let decided = row(&rows, PROCEDURE);
    let reference = approval["recordId"].as_str().expect("record ID");
    assert_eq!(decided["compliance"], "tailored", "{decided}");
    assert_eq!(decided["tailoringRationale"], approval["rationale"]);
    assert_eq!(
        decided["tailoringDescription"],
        format!("delegated (approval {reference})")
    );
}

/// The matrix of the installed module: every set, in order, with every clause.
#[test]
#[trace(
    "FR-027-AC-6",
    "FR-019-AC-1",
    "FR-019-AC-5",
    "FR-020-AC-1",
    "FR-020-AC-4",
    "FR-021-AC-1"
)]
fn the_matrix_of_the_module_lists_every_set_and_clause() {
    let installation = Installation::new("module-matrix");
    let mut arguments = vec![
        "discharge",
        "--rmm",
        "--pack",
        "spec_clauses_us_health",
        "--repo",
        ".",
        "--as-of",
        AS_OF,
    ];
    for entry in [
        "system_type=closed",
        "documentation_level=basic",
        "cyber_device=no",
        "hipaa_role=covered_entity",
    ] {
        arguments.extend(["--context", entry]);
    }
    let run = |arguments: &[&str]| {
        let output = installation.run("PACKAGE_CONSUMER", arguments);
        assert!(output.status.success(), "{}", printed(&output));
        output.stdout
    };
    assert_eq!(run(&arguments), run(&arguments), "two runs differ");
    arguments.push("--json");
    let report: Value = serde_json::from_slice(&run(&arguments)).expect("report JSON");
    let found: Vec<(String, usize)> = report["matrices"]
        .as_array()
        .expect("matrices")
        .iter()
        .map(|matrix| {
            let part = |name: &str| matrix["clauseSet"][name].as_str().expect("set").to_owned();
            (
                format!("{}/{}@{}", part("authority"), part("id"), part("version")),
                matrix["rows"].as_array().expect("rows").len(),
            )
        })
        .collect();
    let mut expected: Vec<(String, usize)> = clause_set_files()
        .into_iter()
        .map(|(file, key)| {
            let text = fs::read_to_string(package().join("clauses").join(file)).expect("set");
            let set: Value = serde_json::from_str(&text).expect("clause set JSON");
            (key, set["clauses"].as_array().expect("clauses").len())
        })
        .collect();
    expected.sort();
    assert_eq!(found, expected);

    // With `cyber_device=no`, no duty of section 524B applies.
    let matrices = report["matrices"].as_array().expect("matrices");
    let statute = matrices
        .iter()
        .find(|matrix| matrix["clauseSet"]["id"] == "fdca-524b")
        .expect("section 524B");
    for row in statute["rows"].as_array().expect("rows") {
        assert_eq!(row["compliance"], "not_applicable", "{row}");
    }
}

#[test]
#[trace("FR-001-AC-3")]
fn the_module_installs_as_a_module_and_not_as_a_pack() {
    let installation = Installation::new("installed");
    let listed = installation.run("QUOIN", &["module", "list"]);
    assert!(listed.status.success(), "{}", printed(&listed));
    let modules: Value = serde_json::from_slice(&listed.stdout).expect("module list JSON");
    let modules = modules["plugins"].as_array().expect("modules");
    assert_eq!(modules.len(), 1);
    assert_eq!(modules[0]["name"], "spec_clauses_us_health");
    assert_eq!(modules[0]["pack"], false);
}
