//! The commands of the package consumer that the clause sets and the producer
//! mapping name are ones the program has (FR-018). `make test-package` runs
//! these tests; see `tests/consumer/mod.rs`.

#[allow(dead_code)]
mod consumer;
mod support;

use std::collections::BTreeSet;
use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use support::{clause_set_files, consumer_commands, package, root};

/// The text of every clause set and of the specification.
fn texts() -> Vec<String> {
    let mut texts: Vec<String> = clause_set_files()
        .into_iter()
        .map(|(file, _)| fs::read_to_string(package().join("clauses").join(file)).expect("set"))
        .collect();
    texts.push(fs::read_to_string(root().join("spec/spec.md")).expect("spec.md"));
    texts
}

/// What the package consumer prints for `arguments`.
fn said(arguments: &[&str]) -> String {
    let output = Command::new(consumer::tool("PACKAGE_CONSUMER"))
        .args(arguments)
        .current_dir(root())
        .output()
        .expect("the package consumer runs");
    consumer::printed(&output)
}

/// Whether the help of the program has a usage line for `command`, whatever
/// the line calls the program.
fn has(command: &[&str]) -> bool {
    let help = said(&[command, &["--help"]].concat());
    help.lines().any(|line| {
        let line = line.trim_start();
        line.strip_prefix("Usage: ")
            .or_else(|| line.strip_prefix("$ "))
            .is_some_and(|usage| {
                let mut words = usage.split_whitespace().skip(1);
                command.iter().all(|word| words.next() == Some(*word))
            })
    })
}

#[test]
#[trace("FR-018-AC-4")]
fn each_named_command_of_the_package_consumer_exists() {
    let texts = texts();
    let commands: BTreeSet<Vec<&str>> = texts
        .iter()
        .flat_map(|text| consumer_commands(text))
        .filter(|command| command.first().is_some_and(|word| !word.is_empty()))
        .collect();
    assert!(commands.len() > 3, "{commands:?}");
    for command in commands {
        assert!(has(&command), "no command {command:?}");
    }
    assert!(!has(&["no-such-command"]));
}

#[test]
#[trace("FR-018-AC-4")]
fn each_named_document_kind_is_registered() {
    let refusal = said(&["generate", "--doc", "no-such-kind"]);
    let (_, kinds) = refusal.split_once("the kinds are ").expect("kinds");
    let (kinds, _) = kinds.split_once('"').expect("end of kinds");
    let kinds: BTreeSet<&str> = kinds.split(", ").collect();
    let mut checked = 0;
    for text in texts() {
        for part in text.split("--doc ").skip(1) {
            let kind = part.split('`').next().expect("kind");
            assert!(kinds.contains(kind), "no document kind {kind}");
            checked += 1;
        }
    }
    assert!(checked > 0);
}
