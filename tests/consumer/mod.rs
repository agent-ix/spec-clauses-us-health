//! Run the package consumer and Quoin over this module as a customer installs
//! it.
//!
//! `PACKAGE_CONSUMER` names the program that reads the submission and trace
//! profiles and prints the requirements matrix, `QUOIN` names Quoin and `QUIRE`
//! names Quire. `make test-package` checks that all three are set.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::support::{package, scratch};

/// The program that the variable `name` names.
pub fn tool(name: &str) -> PathBuf {
    let path = env::var_os(name).map(PathBuf::from).unwrap_or_else(|| {
        panic!("set {name} to the path of the program; see `make test-package`")
    });
    assert!(path.is_file(), "{name}: no program at {}", path.display());
    path
}

/// Everything a run printed.
pub fn printed(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// A scratch directory with an empty specification and a home where this module
/// is installed. It is removed when the test ends.
pub struct Installation {
    work: PathBuf,
}

impl Installation {
    pub fn new(name: &str) -> Installation {
        let installation = Installation {
            work: scratch(name),
        };
        fs::create_dir_all(installation.repository().join("spec")).expect("repository");
        installation.install(&package());
        installation
    }

    /// Install the module directory `module`.
    pub fn install(&self, module: &Path) {
        let source = format!("path:{}", text(module));
        let installed = self.run("QUOIN", &["module", "install", &source]);
        assert!(installed.status.success(), "{}", printed(&installed));
    }

    pub fn repository(&self) -> PathBuf {
        self.work.join("repository")
    }

    /// Run the program that the variable `name` names, in the repository.
    pub fn run(&self, name: &str, arguments: &[&str]) -> Output {
        let program = tool(name);
        Command::new(&program)
            .args(arguments)
            .current_dir(self.repository())
            .env("IX_HOME", self.work.join("home"))
            .output()
            .unwrap_or_else(|e| panic!("{}: {e}", program.display()))
    }
}

impl Drop for Installation {
    fn drop(&mut self) {
        // A directory that stays behind is harmless: `scratch` empties it.
        let _ = fs::remove_dir_all(&self.work);
    }
}

pub fn text(path: &Path) -> String {
    path.to_str().expect("UTF-8 path").to_owned()
}
