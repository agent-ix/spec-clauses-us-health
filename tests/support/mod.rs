//! The helpers of clause-pack tests, bound to this repository. They come from
//! `agent-ix-clause-pack-test-support` (spec-objects-security FR-083).
//! `QUIRE`, `QUOIN` and `MODULES_DIR` override what `make modules` installs
//! under `tools/`.

#![allow(dead_code)]

use std::fs;

agent_ix_clause_pack_test_support::bind_pack!();

/// One recorded comparison of a clause set with its source, from
/// `tests/comparison/`.
pub struct Comparison {
    /// `authority/id@version` of the set that was compared.
    pub key: String,
    /// The cells of each row below the header row.
    pub rows: Vec<Vec<String>>,
}

/// Read a comparison file: `#` lines, a header row, then one row per clause.
pub fn comparison(file: &str) -> Comparison {
    let path = root().join("tests").join("comparison").join(file);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let key = text
        .lines()
        .find_map(|line| line.strip_prefix("# set: "))
        .unwrap_or_else(|| panic!("{file}: no `# set:` line"))
        .to_string();
    let rows = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect();
    Comparison { key, rows }
}

/// The key and the content of this module's clause set `authority/id`.
pub fn clause_set(name: &str) -> (String, serde_json::Value) {
    let (file, key) = clause_set_files()
        .into_iter()
        .find(|(_, key)| key.split('@').next() == Some(name))
        .unwrap_or_else(|| panic!("{name}: no clause set"));
    let text = fs::read_to_string(package().join("clauses").join(file)).expect("clause set");
    let set = serde_json::from_str(&text).expect("clause set JSON");
    (key, set)
}

/// The commands of the package consumer that `text` names, each written as
/// "the package consumer's `<command>`", without their flags.
pub fn consumer_commands(text: &str) -> Vec<Vec<&str>> {
    let parts: Vec<&str> = text.split('`').collect();
    parts
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|pair| pair[0].ends_with("package consumer's "))
        .map(|pair| {
            pair[1]
                .split_whitespace()
                .take_while(|word| !word.starts_with('-') && !word.starts_with('<'))
                .collect()
        })
        .collect()
}
