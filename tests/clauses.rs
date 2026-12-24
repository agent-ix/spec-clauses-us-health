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

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use support::{
    Query, clause_set, clause_set_files, copy_tree, evaluate, files, fixtures, package,
    publish_check, scratch,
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

/// The clauses of `set` whose text an earlier clause of the set also carries.
fn repeated_texts(set: &serde_json::Value) -> Vec<String> {
    let mut seen = BTreeMap::new();
    let mut repeated = Vec::new();
    for clause in set["clauses"].as_array().expect("clauses") {
        let id = clause["id"].as_str().expect("id");
        let text = clause["text"].as_str().expect("text").trim().to_lowercase();
        match seen.get(&text) {
            Some(first) => repeated.push(format!("{id} has the text of {first}")),
            None => {
                seen.insert(text, id);
            }
        }
    }
    repeated
}

#[test]
#[trace("FR-026-AC-6")]
fn no_two_clauses_of_a_set_carry_the_same_text() {
    for (_, key) in clause_set_files() {
        let (name, _) = key.split_once('@').expect("version");
        let (_, set) = clause_set(name);
        assert_eq!(repeated_texts(&set), Vec::<String>::new(), "{name}");

        let mut copied = set.clone();
        let text = copied["clauses"][0]["text"].clone();
        copied["clauses"][1]["text"] = text;
        assert_eq!(repeated_texts(&copied).len(), 1, "{name}");
    }
}

#[test]
#[trace("FR-015-AC-6")]
fn the_development_practice_clauses_name_the_standard_of_the_guidance() {
    let (_, set) = clause_set("us-fda/premarket-device-software");
    let text = |id: &str| {
        set["clauses"]
            .as_array()
            .expect("clauses")
            .iter()
            .find(|clause| clause["id"] == id)
            .and_then(|clause| clause["text"].as_str())
            .unwrap_or_else(|| panic!("no clause {id}"))
    };
    for (id, parts) in [
        ("VI.G", "subclauses 5.1.1 to 5.1.3 and 5.1.6 to 5.1.9"),
        ("VI.G.enhanced", "subclause 5.1,"),
    ] {
        for words in [
            "FDA-recognized version of IEC 62304 (ANSI/AAMI/IEC 62304)",
            parts,
            "clause 6",
            "clause 8",
        ] {
            assert!(text(id).contains(words), "{id}: no {words:?}");
        }
    }
}
