//! The command blocks of `README.md` run as written and print what the page
//! shows (FR-025).
//!
//! The blocks of the usage sections run in the order of the page, in one shell,
//! in an empty git repository with this module installed. The blocks that
//! install the module from GitHub run too, each with a home of its own. `make
//! test-package` runs these tests; see `tests/consumer/mod.rs`.

#[allow(dead_code)]
mod consumer;
mod support;

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;
use std::{env, fs};

use ix_trace_rs::trace;
use support::{package, root, run, scratch};

/// What a command block of the page is to the test.
#[derive(Debug)]
enum Kind {
    /// A step of the usage walk, run in one shell with the others.
    Step,
    /// An installation from GitHub, run by itself.
    Install,
    /// Not run, for this reason.
    NotRun(&'static str),
}

/// Text that only one block of the page has, and what the block is.
const BLOCKS: [(&str, Kind); 10] = [
    (
        "package:@agent-ix/spec-clauses-us-health",
        Kind::NotRun("the npm package is not published yet"),
    ),
    ("//spec_clauses_us_health@v0.4.0", Kind::Install),
    ("//spec_clauses_us_health\n", Kind::Install),
    (
        "curl -fsSL -o engineering-assurance",
        Kind::NotRun("downloads a binary that runs on Linux x86-64 only"),
    ),
    (
        "cargo install --git",
        Kind::NotRun("builds another program from its source"),
    ),
    ("quire clauses evaluate", Kind::Step),
    ("record-customer-artifact --artifact", Kind::Step),
    ("evidence record-discharge", Kind::Step),
    ("discharge --rmm", Kind::Step),
    (
        "make test-package",
        Kind::NotRun("the development targets, which include this test"),
    ),
];

/// One command block of the page and the output shown after it.
struct Block {
    commands: String,
    shown: String,
}

/// Every fenced block of the page is a command block (`sh`, `bash`) or output
/// (`text`); any other tag, or none, is refused.
fn blocks(page: &str) -> Result<Vec<Block>, String> {
    let mut lines = page.lines().peekable();
    let mut found: Vec<Block> = Vec::new();
    // Whether nothing but blank lines and one introducing line stands since the
    // last command block.
    let mut open = 0;
    while let Some(line) = lines.next() {
        let fence = line.trim_start();
        if fence.starts_with("~~~") {
            return Err(format!("a fence of tildes: {line}"));
        }
        let Some(language) = fence.strip_prefix("```") else {
            if line.starts_with('#') {
                open = 0;
            } else if !line.is_empty() {
                open = u8::saturating_sub(open, 1);
            }
            continue;
        };
        let mut body = String::new();
        for inner in lines.by_ref().take_while(|inner| inner.trim() != "```") {
            body.push_str(inner);
            body.push('\n');
        }
        match language {
            "sh" | "bash" => {
                found.push(Block {
                    commands: body,
                    shown: String::new(),
                });
                open = 2;
            }
            "text" => {
                if open == 0 {
                    return Err(format!("an output block without its command: {body}"));
                }
                found.last_mut().expect("a command block").shown = body;
                open = 0;
            }
            _ => {
                return Err(format!(
                    "a block tagged {language:?}, not sh, bash or text:\n{body}"
                ));
            }
        }
    }
    Ok(found)
}

/// The kind of the block, or why the page and `BLOCKS` disagree.
fn kind(block: &Block) -> Result<&'static Kind, String> {
    let matching: Vec<&(&str, Kind)> = BLOCKS
        .iter()
        .filter(|(text, _)| block.commands.contains(text))
        .collect();
    match matching.as_slice() {
        [(_, kind)] => Ok(kind),
        _ => Err(format!(
            "{} entries of BLOCKS name this block:\n{}",
            matching.len(),
            block.commands
        )),
    }
}

/// A shell in `directory` with `home` as the home directory, where `quoin` and
/// `quire` are the programs under test.
fn shell(script: &str, base: &Path, home: &Path, directory: &Path) -> support::Outcome {
    let tools = base.join("tools");
    if !tools.exists() {
        fs::create_dir_all(&tools).expect("tools");
        for (name, variable) in [("quoin", "QUOIN"), ("quire", "QUIRE")] {
            std::os::unix::fs::symlink(consumer::tool(variable), tools.join(name)).expect("link");
        }
    }
    let path = env::join_paths(
        std::iter::once(tools).chain(env::split_paths(&env::var_os("PATH").expect("PATH"))),
    )
    .expect("PATH");
    run(Command::new("sh")
        .args(["-e", "-c", &format!("exec 2>&1\n{script}")])
        .current_dir(directory)
        .env("HOME", home)
        .env("PATH", path)
        .env("PACKAGE_CONSUMER", consumer::tool("PACKAGE_CONSUMER"))
        .env_remove("IX_HOME")
        .env_remove("IX_CONFIG_ROOT")
        .env_remove("XDG_CONFIG_HOME"))
}

/// A new empty git repository and home directory under `base`.
fn places(base: &Path, name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let (home, project) = (
        base.join(name).join("home"),
        base.join(name).join("project"),
    );
    fs::create_dir_all(&home).expect("home");
    fs::create_dir_all(&project).expect("project");
    let initialised = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&project)
        .status()
        .expect("git");
    assert!(initialised.success());
    (home, project)
}

fn page() -> String {
    fs::read_to_string(root().join("README.md")).expect("README.md")
}

#[test]
#[trace("FR-025-AC-1")]
fn each_usage_block_prints_what_the_page_shows() {
    let page = page();
    let blocks = blocks(&page).expect("README.md");
    let base = scratch("readme-steps");
    let (home, project) = places(&base, "steps");
    let installed = shell(
        &format!("quoin module install 'path:{}'", package().display()),
        &base,
        &home,
        &project,
    );
    assert!(installed.success, "{}", installed.text);

    let steps: Vec<&Block> = blocks
        .iter()
        .filter(|block| matches!(kind(block), Ok(Kind::Step)))
        .collect();
    assert!(steps.len() >= 4, "{} steps", steps.len());
    let end = "@@ end of step @@\n";
    let mut script = String::new();
    for step in &steps {
        writeln!(script, "{}echo '{}'", step.commands, end.trim_end()).expect("script");
    }
    let outcome = shell(&script, &base, &home, &project);
    assert!(outcome.success, "{}", outcome.text);
    let printed: Vec<&str> = outcome.stdout.split(end).collect();
    assert_eq!(printed.len(), steps.len() + 1, "{}", outcome.stdout);
    let wrong: Vec<String> = steps
        .iter()
        .zip(printed)
        .filter(|(step, printed)| !step.shown.is_empty() && step.shown != *printed)
        .map(|(step, printed)| format!("$ {}{printed}", step.commands))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let _ = fs::remove_dir_all(&base);
}

#[test]
#[trace("FR-025-AC-1")]
fn each_installation_from_github_runs_as_written() {
    let page = page();
    let base = scratch("readme-install");
    let installs: Vec<Block> = blocks(&page)
        .expect("README.md")
        .into_iter()
        .filter(|block| matches!(kind(block), Ok(Kind::Install)))
        .collect();
    assert_eq!(installs.len(), 2);
    for (index, block) in installs.iter().enumerate() {
        let (home, project) = places(&base, &format!("install-{index}"));
        let outcome = shell(
            &format!("{}quoin module list", block.commands),
            &base,
            &home,
            &project,
        );
        assert!(outcome.success, "{}{}", block.commands, outcome.text);
        assert!(
            outcome.stdout.contains("spec_clauses_us_health"),
            "{}{}",
            block.commands,
            outcome.text
        );
    }
    let _ = fs::remove_dir_all(&base);
}

#[test]
#[trace("FR-025-AC-2")]
fn every_command_block_is_run_or_has_a_reason() {
    let page = page();
    let found = blocks(&page).expect("README.md");
    let unknown: Vec<String> = found.iter().filter_map(|block| kind(block).err()).collect();
    assert!(unknown.is_empty(), "{}", unknown.join("\n"));
    for (text, kind) in &BLOCKS {
        assert!(
            found.iter().any(|block| block.commands.contains(text)),
            "no block of the page has {text:?}"
        );
        if let Kind::NotRun(reason) = kind {
            assert!(!reason.is_empty(), "{text}");
        }
    }

    let added = Block {
        commands: "quoin matrix\n".to_owned(),
        shown: String::new(),
    };
    assert!(kind(&added).is_err(), "a new block passes unnoticed");

    // Commands under another tag, or none, would not be run.
    for tag in ["", "console", "shell", "Sh"] {
        let changed = format!("{page}\n```{tag}\nquoin matrix\n```\n");
        assert!(
            blocks(&changed).is_err(),
            "a block tagged {tag:?} passes unnoticed"
        );
    }
    let tildes = format!("{page}\n~~~sh\nquoin matrix\n~~~\n");
    assert!(
        blocks(&tildes).is_err(),
        "a fence of tildes passes unnoticed"
    );
}
