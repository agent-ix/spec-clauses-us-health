//! Evaluate this module's clause sets with Quire.
//!
//! - Each `tests/fixtures/evaluate/<file>/<case>.tsv` names one clause set
//!   (`# set:`) and its context (`# context:`, one per line), then holds the
//!   exact TSV `quire clauses evaluate` must print: every clause id, force,
//!   outcome, expected outputs and reason codes.
//! - Every clause-set file under `clauses/` loads from the module and has an
//!   `empty.tsv` case under its own file name.
//! - Each `tests/fixtures/invalid/<case>` overlays its files on a copy of the
//!   module and must make the command in `command.txt` (`evaluate <key>` or
//!   `publish-check`) fail with every diagnostic named in
//!   `expected-diagnostic.txt` (one per line).

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use serde_json::Value;
use support::{
    Query, clause_set_files, copy_tree, evaluate, files, fixtures, package, publish_check, root,
    scratch,
};

struct Case {
    query: Query,
    expected: String,
}

fn read_case(path: &Path) -> Case {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut key = None;
    let mut context = Vec::new();
    let mut expected = String::new();
    for line in text.lines() {
        if let Some(set) = line.strip_prefix("# set: ") {
            key = Some(set.to_string());
        } else if let Some(entry) = line.strip_prefix("# context: ") {
            context.push(entry.to_string());
        } else {
            expected.push_str(line);
            expected.push('\n');
        }
    }
    let key = key.unwrap_or_else(|| panic!("{}: no `# set:` line", path.display()));
    Case {
        query: Query::parse(&key, context),
        expected,
    }
}

fn cases() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = files(&fixtures().join("evaluate"))
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "tsv"))
        .collect();
    out.sort();
    out
}

#[test]
fn each_evaluation_prints_its_expected_binding() {
    let dir = fixtures().join("evaluate");
    let mut failures = Vec::new();
    for path in cases() {
        let case = read_case(&dir.join(&path));
        let outcome = evaluate(&package(), &case.query);
        if !outcome.success || outcome.stdout != case.expected {
            failures.push(format!(
                "evaluate/{}: exit ok: {}\n--- expected\n{}--- got\n{}",
                path.display(),
                outcome.success,
                case.expected,
                outcome.text
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_clause_set_file_loads_and_has_an_empty_context_case() {
    let sets = clause_set_files();
    assert!(!sets.is_empty(), "no clause sets");
    for (file, key) in sets {
        let stem = file.trim_end_matches(".json");
        let empty = fixtures().join("evaluate").join(stem).join("empty.tsv");
        let case = read_case(&empty);
        assert_eq!(case.query.key, key, "{}", empty.display());
        assert!(case.query.context.is_empty(), "{}", empty.display());
    }
}

#[test]
fn each_invalid_case_raises_its_diagnostic() {
    let Ok(entries) = fs::read_dir(fixtures().join("invalid")) else {
        return;
    };
    let mut cases: Vec<PathBuf> = entries.map(|e| e.expect("case").path()).collect();
    cases.sort();
    let mut failures = Vec::new();
    for case in cases {
        let name = case
            .file_name()
            .expect("case name")
            .to_string_lossy()
            .into_owned();
        let read = |file: &str| {
            fs::read_to_string(case.join(file))
                .unwrap_or_else(|e| panic!("invalid/{name}/{file}: {e}"))
        };
        let expected: Vec<String> = read("expected-diagnostic.txt")
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        let command = read("command.txt");
        let command = command.trim();
        let module = scratch(&name);
        copy_tree(&package(), &module);
        for path in files(&case) {
            let file = path.to_string_lossy();
            if file != "expected-diagnostic.txt" && file != "command.txt" {
                let target = module.join(&path);
                fs::create_dir_all(target.parent().expect("parent")).expect("create dir");
                fs::copy(case.join(&path), target).expect("overlay");
            }
        }
        let outcome = if command == "publish-check" {
            publish_check(&module)
        } else {
            let key = command
                .strip_prefix("evaluate ")
                .unwrap_or_else(|| panic!("invalid/{name}/command.txt: {command}"));
            evaluate(&module, &Query::parse(key, Vec::new()))
        };
        let missing: Vec<&String> = expected
            .iter()
            .filter(|want| !outcome.text.contains(want.as_str()))
            .collect();
        if outcome.success || !missing.is_empty() {
            failures.push(format!(
                "invalid/{name}: expected {missing:?} (exit ok: {})\n  {}",
                outcome.success,
                outcome.text.trim()
            ));
        }
        let _ = fs::remove_dir_all(&module);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Every clause set of the pack with its file name.
fn clause_sets() -> Vec<(String, Value)> {
    clause_set_files()
        .into_iter()
        .map(|(file, _)| {
            let text = fs::read_to_string(package().join("clauses").join(&file))
                .unwrap_or_else(|error| panic!("{file}: {error}"));
            (file, serde_json::from_str(&text).expect("clause set JSON"))
        })
        .collect()
}

/// The marker that starts a catalog entry's reason for listing no producer.
const REASON: &str = "No accepted evidence: ";

/// `(set file, clause, output, catalog entry)` for every expected output.
fn expected_outputs() -> Vec<(String, String, String, Value)> {
    let mut out = Vec::new();
    for (file, set) in clause_sets() {
        for clause in set["clauses"].as_array().expect("clauses") {
            for output in clause["expectedOutputs"].as_array().expect("outputs") {
                let name = output.as_str().expect("output name");
                out.push((
                    file.clone(),
                    clause["id"].as_str().expect("clause id").to_owned(),
                    name.to_owned(),
                    set["outputCatalog"][name].clone(),
                ));
            }
        }
    }
    assert!(!out.is_empty(), "no expected outputs");
    out
}

fn description(entry: &Value) -> &str {
    entry["description"].as_str().expect("output description")
}

fn producers(entry: &Value) -> Vec<&str> {
    entry["producers"].as_array().map_or_else(Vec::new, |list| {
        list.iter()
            .map(|kind| kind.as_str().expect("producer kind"))
            .collect()
    })
}

#[test]
#[trace("FR-005-AC-7")]
fn every_expected_output_names_a_producer_or_a_stated_reason() {
    let failures: Vec<String> = expected_outputs()
        .iter()
        .filter(|(_, _, _, entry)| {
            let reason = description(entry)
                .split_once(REASON)
                .is_some_and(|(_, reason)| !reason.trim().is_empty());
            producers(entry).is_empty() != reason
        })
        .map(|(file, clause, output, _)| format!("{file} {clause}: {output}"))
        .collect();
    assert!(
        failures.is_empty(),
        "{} expected outputs need either producers or a stated reason:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
#[trace("FR-005-AC-6", "FR-005-AC-8")]
fn every_catalog_entry_matches_the_specification_tables() {
    let spec = fs::read_to_string(root().join("spec/spec.md")).expect("pack specification");
    let (before, table) = spec
        .split_once("### US Output Producers")
        .expect("producer table");
    let table = table.split("\n##").next().expect("producer table body");
    let mut failures = Vec::new();
    for (file, set) in clause_sets() {
        for (name, entry) in set["outputCatalog"].as_object().expect("output catalog") {
            let kind = entry["kind"].as_str().expect("output kind");
            let row = format!("| `{name}` | `{kind}` | {} |", description(entry));
            if !before.contains(&row) {
                failures.push(format!("{file}: {name}: no catalog row {row}"));
            }
            let kinds: Vec<String> = producers(entry)
                .iter()
                .map(|kind| format!("`{kind}`"))
                .collect();
            let want = format!("| `{name}` | {} |", kinds.join(", "));
            let given = table
                .lines()
                .find(|line| line.starts_with(&format!("| `{name}` |")));
            let matches = given.map_or(kinds.is_empty(), |line| {
                !kinds.is_empty() && line.starts_with(&want)
            });
            if !matches {
                failures.push(format!(
                    "{file}: {name}: producer row is {given:?}, not {want}"
                ));
            }
            if kinds.iter().any(|kind| kind.contains("customer-artifact"))
                && !given.is_some_and(|line| {
                    ["customer", "manufacturer", "supplier"]
                        .iter()
                        .any(|who| line.to_lowercase().contains(who))
                })
            {
                failures.push(format!(
                    "{file}: {name}: the row does not say who supplies it"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
