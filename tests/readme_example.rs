//! The example in `README.md` runs as written with the pinned Quoin and Quire
//! CLIs and prints the rows the page shows.

mod support;

use std::{env, fs, path::Path, process::Command};

use ix_trace_rs::trace;
use support::{package, root, run, scratch};

/// The first fenced block of `language` after the "Example" heading.
fn block<'a>(readme: &'a str, language: &str) -> &'a str {
    let (_, example) = readme
        .split_once("\n### Example\n")
        .expect("README.md: no Example section");
    let (_, rest) = example
        .split_once(&format!("\n```{language}\n"))
        .unwrap_or_else(|| panic!("README.md: the example has no {language} block"));
    rest.split_once("\n```\n").expect("closed block").0
}

fn shell(script: &str, home: &Path, directory: &Path) -> support::Outcome {
    let tools = root().join("tools/node_modules/.bin");
    let path = env::join_paths(
        std::iter::once(tools).chain(env::split_paths(&env::var_os("PATH").expect("PATH"))),
    )
    .expect("PATH");
    run(Command::new("sh")
        .args(["-e", "-c", script])
        .current_dir(directory)
        .env("HOME", home)
        .env("PATH", path)
        .env_remove("XDG_CONFIG_HOME"))
}

#[test]
#[trace("FR-025-AC-1")]
fn the_readme_example_runs_as_written() {
    let readme = fs::read_to_string(root().join("README.md")).expect("README.md");
    let base = scratch("readme-example");
    let (home, project) = (base.join("home"), base.join("project"));
    fs::create_dir_all(&home).expect("home");
    fs::create_dir_all(&project).expect("project");
    let install = format!(
        "git init -q\nquoin module install '{}'",
        package().display()
    );
    let installed = shell(&install, &home, &project);
    assert!(installed.success, "{}", installed.text);

    let outcome = shell(block(&readme, "sh"), &home, &project);
    assert!(outcome.success, "{}", outcome.text);
    let rows: Vec<&str> = block(&readme, "text")
        .lines()
        .filter(|line| line.starts_with("| "))
        .collect();
    assert!(rows.len() > 2, "README.md: no rows in the example output");
    for row in rows {
        assert!(
            outcome.stdout.lines().any(|line| line == row),
            "the output has no row {row:?}\n{}",
            outcome.text
        );
    }
    let _ = fs::remove_dir_all(&base);
}
