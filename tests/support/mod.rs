//! Shared helpers: run the Quire CLI over this module's clause sets.
//!
//! `QUIRE` names the Quire CLI and `MODULES_DIR` the installed modules the
//! specification is validated against; both default to what `make modules`
//! installs under `tools/`. The clause sets load from this repository's own
//! package directory.

#![allow(dead_code)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn fixtures() -> PathBuf {
    root().join("tests").join("fixtures")
}

/// The npm package name without its scope, such as `spec-clauses-eu-law`.
pub fn own_name() -> String {
    let package = fs::read_to_string(root().join("package.json")).expect("package.json");
    let start = package.find("\"@agent-ix/").expect("package name") + "\"@agent-ix/".len();
    let end = start + package[start..].find('"').expect("package name end");
    package[start..end].to_string()
}

/// The module directory: the npm package name with `_` for `-`.
pub fn package() -> PathBuf {
    root().join(own_name().replace('-', "_"))
}

pub fn quire() -> PathBuf {
    env::var_os("QUIRE").map_or_else(
        || root().join("tools/node_modules/.bin/quire"),
        PathBuf::from,
    )
}

/// `--module <dir>` for each installed `spec-*` module, then this one.
pub fn module_args() -> Vec<String> {
    let dir = env::var_os("MODULES_DIR").map_or_else(
        || root().join("tools/node_modules/@agent-ix"),
        PathBuf::from,
    );
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", dir.display()))
        .map(|entry| {
            entry
                .expect("module entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.starts_with("spec-"))
        .collect();
    names.sort();
    let mut args = Vec::new();
    for name in names {
        args.push("--module".to_string());
        args.push(dir.join(name).display().to_string());
    }
    args.push("--module".to_string());
    args.push(package().display().to_string());
    args
}

pub struct Outcome {
    pub success: bool,
    pub stdout: String,
    pub text: String,
}

pub fn run(command: &mut Command) -> Outcome {
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let text = format!("{stdout}\n{}", String::from_utf8_lossy(&output.stderr));
    Outcome {
        success: output.status.success(),
        stdout,
        text,
    }
}

/// One `quire clauses evaluate` call: `authority/set@version` and the
/// `key=value` context dimensions.
pub struct Query {
    pub key: String,
    pub context: Vec<String>,
}

impl Query {
    pub fn parse(key: &str, context: Vec<String>) -> Query {
        Query {
            key: key.trim().to_string(),
            context,
        }
    }

    fn parts(&self) -> (&str, &str, &str) {
        let (authority, rest) = self
            .key
            .split_once('/')
            .expect("<authority>/<set>@<version>");
        let (set, version) = rest.split_once('@').expect("<authority>/<set>@<version>");
        (authority, set, version)
    }
}

/// Evaluate one clause set of `module` as TSV.
pub fn evaluate(module: &Path, query: &Query) -> Outcome {
    let (authority, set, version) = query.parts();
    let mut command = Command::new(quire());
    command
        .args(["clauses", "evaluate", "--format", "tsv", "--module"])
        .arg(module)
        .args(["--authority", authority, "--set", set, "--version", version]);
    for entry in &query.context {
        command.args(["--context", entry]);
    }
    run(&mut command)
}

pub fn publish_check(module: &Path) -> Outcome {
    run(Command::new(quire())
        .args(["publish-check", "--module"])
        .arg(module))
}

/// `authority/id@version` of every clause-set file under `clauses/`.
pub fn clause_set_files() -> Vec<(String, String)> {
    let dir = package().join("clauses");
    let mut out: Vec<(String, String)> = fs::read_dir(&dir)
        .expect("clauses/")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .map(|path| {
            let set: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(&path).expect("clause set"))
                    .expect("clause set JSON");
            let key = format!(
                "{}/{}@{}",
                set["authority"].as_str().expect("authority"),
                set["id"].as_str().expect("id"),
                set["version"].as_str().expect("version")
            );
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            (name, key)
        })
        .collect();
    out.sort();
    out
}

/// Every file under `dir`, relative to it.
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(&next).expect("read dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path.strip_prefix(dir).expect("relative").to_path_buf());
            }
        }
    }
    out.sort();
    out
}

pub fn copy_tree(from: &Path, to: &Path) {
    for path in files(from) {
        let target = to.join(&path);
        fs::create_dir_all(target.parent().expect("parent")).expect("create dir");
        fs::copy(from.join(&path), target).expect("copy");
    }
}

pub fn scratch(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("{}-{name}-{}", own_name(), std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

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
