//! The module passes Quire's publication rights check: no clause set carries
//! restricted text. A restricted set is refused (see `invalid/`).

mod support;

use support::{package, publish_check};

#[test]
fn the_module_passes_publish_check() {
    let outcome = publish_check(&package());
    assert!(outcome.success, "{}", outcome.text);
    assert!(
        outcome.stdout.contains("no restricted clause sets"),
        "{}",
        outcome.text
    );
}
