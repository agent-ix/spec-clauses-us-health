//! The clause sets against the tables of the specification: rights and public
//! sources, the output catalog, the Part 820 and premarket producer mapping,
//! the documentation levels and the customer-owned clauses.

mod catalog;
mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::Command;

use catalog::{Entry, code, pack_entries, read, rows, set_entries};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{clause_set, clause_set_files, consumer_commands, package, root};

const SPEC: &str = "spec/spec.md";

/// The page each set's source is published on.
const PUBLIC_SOURCES: [(&str, &str); 6] = [
    ("us-congress/fdca-524b", "https://uscode.house.gov/"),
    ("us-fda/21-cfr-11", "https://www.ecfr.gov/"),
    ("us-fda/21-cfr-820", "https://www.ecfr.gov/"),
    ("us-fda/premarket-cybersecurity", "https://www.fda.gov/"),
    ("us-fda/premarket-device-software", "https://www.fda.gov/"),
    ("us-hhs/45-cfr-164-subpart-c", "https://www.ecfr.gov/"),
];

/// Every clause set with its `authority/id`.
fn sets() -> Vec<(String, Value)> {
    clause_set_files()
        .into_iter()
        .map(|(file, key)| {
            let text = fs::read_to_string(package().join("clauses").join(file)).expect("set");
            let set = serde_json::from_str(&text).expect("clause set JSON");
            (key.split('@').next().expect("id").to_owned(), set)
        })
        .collect()
}

/// What the rights and the source of the set `id` lack.
fn rights_errors(id: &str, set: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let rights = &set["rights"];
    if rights["structure"] != "citation_only" {
        errors.push(format!("{id}: structure"));
    }
    if rights["text"] != "original" {
        errors.push(format!("{id}: text"));
    }
    if !rights["clearance_ref"].is_null() {
        errors.push(format!("{id}: clearance_ref"));
    }
    let licence = rights["licence"].as_str().unwrap_or_default();
    if !licence.starts_with("Public domain: ") {
        errors.push(format!("{id}: licence {licence:?}"));
    }
    let page = PUBLIC_SOURCES.iter().find(|(set, _)| *set == id);
    let url = set["source"]["officialUrl"].as_str().unwrap_or_default();
    if !page.is_some_and(|(_, page)| url.starts_with(page)) {
        errors.push(format!("{id}: source {url:?}"));
    }
    errors
}

#[test]
#[trace("FR-002-AC-1", "FR-012-AC-1", "NFR-001-AC-2", "NFR-001-M-1")]
fn every_set_declares_original_text_from_a_public_source() {
    let sets = sets();
    assert_eq!(sets.len(), PUBLIC_SOURCES.len());
    for (id, set) in &sets {
        assert_eq!(rights_errors(id, set), Vec::<String>::new());
        let licence = set["rights"]["licence"].as_str().expect("licence");
        let basis = match id.as_str() {
            "us-fda/21-cfr-11" | "us-fda/21-cfr-820" | "us-hhs/45-cfr-164-subpart-c" => {
                "US federal regulation"
            }
            "us-congress/fdca-524b" => "US statute",
            _ => "U.S. Government guidance",
        };
        assert!(licence.contains(basis), "{id}: {licence}");
    }
}

#[test]
#[trace("FR-002-AC-1", "NFR-001-M-1")]
fn a_missing_or_blank_licence_is_refused() {
    for (id, set) in sets() {
        for licence in [json!(""), json!("  "), Value::Null] {
            let mut changed = set.clone();
            changed["rights"]["licence"] = licence;
            assert_eq!(rights_errors(&id, &changed).len(), 1, "{id}");
        }
    }
}

/// The names that two declarations give different kinds or descriptions.
fn conflicts(entries: &[Entry]) -> Vec<String> {
    let mut first: BTreeMap<&str, &Entry> = BTreeMap::new();
    entries
        .iter()
        .filter_map(|entry| {
            let other = first.entry(&entry.name).or_insert(entry);
            (other.kind != entry.kind || other.description != entry.description)
                .then(|| format!("{}: {}", entry.place, entry.name))
        })
        .collect()
}

fn names(entries: &[Entry]) -> BTreeSet<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}

#[test]
#[trace("FR-005-AC-1")]
fn the_sets_declare_exactly_the_outputs_of_the_catalog() {
    let (pack, sets) = (pack_entries(), set_entries());
    assert_eq!(names(&pack).len(), pack.len(), "a name occurs twice");
    assert_eq!(names(&sets), names(&pack));
    assert_eq!(
        conflicts(&[pack.clone(), sets].concat()),
        Vec::<String>::new()
    );
    let first: Vec<&str> = pack.iter().take(10).map(|e| e.name.as_str()).collect();
    assert_eq!(
        first,
        [
            "audit-trail",
            "signed-record",
            "signer-registry",
            "signature-meaning",
            "fda-certification-record",
            "approval-trail",
            "access-control",
            "system-validation",
            "written-procedure",
            "training-record",
        ]
    );
}

#[test]
#[trace("FR-005-AC-2", "FR-005-AC-3", "FR-010-AC-2", "FR-018-AC-3")]
fn a_declaration_that_differs_from_another_is_named_with_its_set() {
    let entries = set_entries();
    assert_eq!(conflicts(&entries), Vec::<String>::new());

    // A further set that reuses a name as it is declared passes.
    let mut reused = entries.clone();
    reused.push(Entry {
        place: "fixture".to_owned(),
        ..entries[0].clone()
    });
    assert_eq!(conflicts(&reused), Vec::<String>::new());

    for field in ["kind", "description"] {
        let mut changed = reused.clone();
        let last = changed.last_mut().expect("fixture entry");
        match field {
            "kind" => "other".clone_into(&mut last.kind),
            _ => "Other.".clone_into(&mut last.description),
        }
        assert_eq!(
            conflicts(&changed),
            [format!("fixture: {}", entries[0].name)]
        );
    }
}

#[test]
#[trace("FR-005-AC-4")]
fn the_module_defines_no_catalog_of_its_own() {
    let manifest = fs::read_to_string(package().join("manifest.yaml")).expect("manifest");
    let lower = manifest.to_lowercase();
    assert!(!lower.contains("outputcatalog") && !lower.contains("output_catalog"));
}

/// The names in a table cell such as `` `a`, `b` ``.
fn codes(cell: &str) -> impl Iterator<Item = &str> {
    cell.split(", ").map(code)
}

/// Each `(clause ID, output)` of a clause table whose outputs are in `column`.
fn pairs(heading: &str, column: usize) -> Vec<(String, String)> {
    let spec = read(SPEC);
    rows(&spec, heading)
        .iter()
        .flat_map(|row| {
            codes(row[column]).map(|output| (code(row[0]).to_owned(), output.to_owned()))
        })
        .collect()
}

/// The outputs of the two cybersecurity tables, each with what produces it: a
/// command, the records of a module, or the customer.
const CYBERSECURITY: [(&str, &str); 10] = [
    ("additional-cybersecurity-requirement-records", "customer"),
    ("cybersecurity-test-results", "command"),
    ("sbom", "command"),
    ("security-architecture-views", "command"),
    ("security-risk-records", "module"),
    ("soup-list", "command"),
    ("threat-model", "module"),
    ("vulnerability-assessment", "command"),
    ("vulnerability-management-plan", "customer"),
    // Rendered by a later command, from records, or supplied by the customer.
    ("security-risk-assessment", "rendered"),
];

#[test]
#[trace("FR-010-AC-1")]
fn every_cybersecurity_output_has_a_catalog_row() {
    let used: BTreeSet<String> = [
        pairs("### Section 524B Clause Table", 2),
        pairs("### FDA Premarket Cybersecurity Guidance Clause Table", 2),
    ]
    .concat()
    .into_iter()
    .map(|(_, output)| output)
    .collect();
    let listed: BTreeSet<String> = CYBERSECURITY.map(|(name, _)| name.to_owned()).into();
    assert_eq!(used, listed);
    let pack = pack_entries();
    for name in &used {
        let row = pack.iter().find(|entry| &entry.name == name);
        assert!(
            row.is_some_and(|row| !row.kind.is_empty() && !row.description.is_empty()),
            "{name}"
        );
    }
}

/// The commands that `text` writes in code marks, such as `quoin matrix`.
fn commands(text: &str) -> Vec<Vec<&str>> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|code| code.starts_with("quoin ") || code.starts_with("quire "))
        .map(|code| {
            code.split_whitespace()
                .take_while(|word| !word.starts_with('-') && !word.starts_with('<'))
                .collect()
        })
        .collect()
}

/// What the pinned CLI prints for `arguments`.
fn said(program: &str, arguments: &[&str]) -> String {
    let path = root().join("tools/node_modules/.bin").join(program);
    let output = Command::new(&path)
        .args(arguments)
        .current_dir(root())
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", path.display()));
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// Whether the help of the pinned CLI has a usage line for `command`.
fn installed(command: &[&str]) -> bool {
    let (program, words) = command.split_first().expect("a program");
    let help = said(program, &[words, &["--help"]].concat());
    let usage = command.join(" ");
    help.lines().any(|line| {
        let line = line.trim_start();
        line.strip_prefix("Usage: ")
            .or_else(|| line.strip_prefix("$ "))
            .and_then(|line| line.strip_prefix(&usage))
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    })
}

fn names_a_ticket(text: &str) -> bool {
    ["PLAT-", "QSL-", "STD-", "IR-", "/issues/"]
        .iter()
        .any(|mark| text.contains(mark))
}

#[test]
#[trace("FR-010-AC-3")]
fn each_cybersecurity_row_says_what_produces_its_output() {
    let pack = pack_entries();
    for (name, class) in CYBERSECURITY {
        let row = pack
            .iter()
            .find(|entry| entry.name == name)
            .expect("catalog row");
        let text = row.description.as_str();
        let commands = commands(text);
        let consumers = consumer_commands(text);
        let produced = !commands.is_empty() || !consumers.is_empty();
        let supplied = text.starts_with("Customer-provided");
        match class {
            "command" => assert!(produced && !supplied, "{name}"),
            "module" => assert!(
                !produced && !supplied && text.contains("`spec-objects-security"),
                "{name}"
            ),
            "customer" => assert!(supplied && !produced, "{name}"),
            _ => assert!(
                text.contains("package consumer's `generate --doc cybersecurity-risk-assessment`")
                    && text.contains("`spec-objects-security`")
                    && text.contains("customer-provided document"),
                "{name}"
            ),
        }
        for command in commands {
            assert!(installed(&command), "{name}: no command {command:?}");
        }
        assert!(!names_a_ticket(text), "{name}");
    }
    assert!(!installed(&["quoin", "no-such-command"]));
}

/// The rows of the producer mapping: clause IDs, output, kind, producer.
fn mapping(spec: &str) -> Vec<(Vec<&str>, &str, &str, &str)> {
    rows(spec, "### M2 Output Producer Mapping")
        .into_iter()
        .map(|row| (codes(row[0]).collect(), code(row[1]), code(row[2]), row[3]))
        .collect()
}

#[test]
#[trace("FR-018-AC-1")]
fn the_mapping_has_each_output_of_each_clause_once() {
    let spec = read(SPEC);
    let mut mapped: Vec<(String, String)> = mapping(&spec)
        .into_iter()
        .flat_map(|(ids, output, ..)| {
            ids.into_iter()
                .map(move |id| (id.to_owned(), output.to_owned()))
        })
        .collect();
    let mut expected = [
        pairs(
            "### M2 Part 820 Quality Management System Regulation Clause Table",
            2,
        ),
        pairs(
            "### M2 FDA Premarket Device-Software Guidance Clause Table",
            3,
        ),
    ]
    .concat();
    mapped.sort();
    expected.sort();
    assert_eq!(mapped, expected);
}

#[test]
#[trace("FR-018-AC-2", "FR-018-AC-5")]
fn each_mapped_output_is_produced_or_the_customers() {
    let spec = read(SPEC);
    let pack = pack_entries();
    for (_, output, kind, producer) in mapping(&spec) {
        let entry = pack
            .iter()
            .find(|entry| entry.name == output)
            .expect("catalog row");
        assert_eq!(kind, entry.kind, "{output}");
        let supplied =
            producer.starts_with("Customer-provided") || producer.starts_with("Customer-owned");
        match (kind, supplied) {
            ("record", false) => assert!(!producer.contains("no toolchain producer"), "{output}"),
            ("record" | "document" | "procedure", true) => {
                assert!(producer.contains("no toolchain producer"), "{output}");
                assert!(commands(producer).is_empty(), "{output}");
                assert!(consumer_commands(producer).is_empty(), "{output}");
            }
            // The one document that a command renders in part.
            ("document", false) => {
                assert_eq!(output, "configuration-management-plan");
                assert!(
                    producer.contains("package consumer's `generate --doc"),
                    "{output}"
                );
                assert!(
                    producer.contains("maintenance plan is always a customer-provided document"),
                    "{output}"
                );
            }
            _ => panic!("{output}: {kind} in no class"),
        }
        assert!(!names_a_ticket(producer), "{output}");
        assert!(!names_a_ticket(&entry.description), "{output}");
    }
    let level = mapping(&spec)
        .into_iter()
        .find(|row| row.1 == "documentation-level-decision")
        .expect("mapped");
    assert_eq!(level.2, "document");
    assert!(level.3.starts_with("Customer-provided"));
}

#[test]
#[trace("FR-018-AC-4")]
fn each_named_quoin_and_quire_command_is_installed() {
    let spec = read(SPEC);
    let mut checked = 0;
    for (_, output, _, producer) in mapping(&spec) {
        for command in commands(producer) {
            assert!(installed(&command), "{output}: no command {command:?}");
            checked += 1;
        }
    }
    assert!(checked > 0);
}

/// The commands of Quoin that the current release has and this pack may name.
const QUOIN_COMMANDS: [&[&str]; 4] = [
    &["quoin", "matrix"],
    &["quoin", "module"],
    &["quoin", "evidence", "record"],
    &["quoin", "evidence", "record-customer-artifact"],
];

/// The `quoin` commands that `text` names and the current release does not have.
fn removed_commands(text: &str) -> Vec<String> {
    commands(text)
        .into_iter()
        .filter(|command| command.first() == Some(&"quoin"))
        .filter(|command| {
            !QUOIN_COMMANDS
                .iter()
                .any(|known| command.starts_with(known))
        })
        .map(|command| command.join(" "))
        .collect()
}

#[test]
#[trace("FR-018-AC-6")]
fn no_description_names_a_command_that_quoin_no_longer_has() {
    let spec = read(SPEC);
    let mut texts: Vec<(String, String)> = pack_entries()
        .into_iter()
        .map(|entry| (format!("catalog {}", entry.name), entry.description))
        .collect();
    for (id, set) in sets() {
        for (output, entry) in set["outputCatalog"].as_object().expect("catalog") {
            let description = entry["description"].as_str().expect("description");
            texts.push((format!("{id} {output}"), description.to_owned()));
        }
    }
    for (_, output, _, producer) in mapping(&spec) {
        texts.push((format!("mapping {output}"), producer.to_owned()));
    }
    let errors: Vec<String> = texts
        .iter()
        .flat_map(|(place, text)| {
            removed_commands(text)
                .into_iter()
                .map(move |command| format!("{place}: {command}"))
        })
        .collect();
    assert_eq!(errors, Vec::<String>::new());

    for command in [
        "quoin release snapshot",
        "quoin risk-summary",
        "quoin anomaly report",
        "quoin soup report",
        "quoin dossier generate",
    ] {
        let text = format!("Produced by `{command}`.");
        assert_eq!(removed_commands(&text), [command], "{text}");
    }
}

#[test]
#[trace("FR-015-AC-4")]
fn the_documentation_levels_are_basic_below_enhanced() {
    let (_, set) = clause_set("us-fda/premarket-device-software");
    assert_eq!(
        set["classificationDimensions"]["documentation_level"],
        json!({"values": ["basic", "enhanced"], "order": [["basic"], ["enhanced"]]})
    );
}

/// The non-addressable clauses of every set whose expected outputs are all
/// procedures, with those outputs.
fn procedure_clauses() -> BTreeMap<String, Vec<String>> {
    let mut found = BTreeMap::new();
    for (_, set) in sets() {
        for clause in set["clauses"].as_array().expect("clauses") {
            let outputs: Vec<String> = clause["expectedOutputs"]
                .as_array()
                .expect("outputs")
                .iter()
                .map(|output| output.as_str().expect("name").to_owned())
                .collect();
            let procedures = outputs
                .iter()
                .all(|name| set["outputCatalog"][name.as_str()]["kind"] == "procedure");
            if clause["styles"]["implementation"] != "addressable" && procedures {
                let id = clause["id"].as_str().expect("id").to_owned();
                assert!(found.insert(id, outputs).is_none(), "a clause ID twice");
            }
        }
    }
    found
}

#[test]
#[trace("FR-006-AC-1")]
fn the_customer_owned_table_lists_the_procedure_clauses_of_every_set() {
    let spec = read(SPEC);
    let table = rows(&spec, "### Customer-Owned Obligations");
    let listed: BTreeMap<String, Vec<String>> = table
        .iter()
        .map(|row| {
            let outputs = codes(row[1]).map(str::to_owned).collect();
            (code(row[0]).to_owned(), outputs)
        })
        .collect();
    assert_eq!(listed.len(), table.len(), "a clause has two rows");
    assert_eq!(listed, procedure_clauses());
    for id in ["11.10(i)", "11.10(j)", "11.300(b)", "11.300(c)"] {
        assert!(listed.contains_key(id), "{id}");
    }
}
