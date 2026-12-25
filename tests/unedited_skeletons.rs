//! A record type whose unedited skeleton is a valid record is no evidence.

use std::fs;
use std::path::Path;

use ix_trace_rs::trace;
use serde_json::Value;

const PACK: &str = "spec_clauses_us_health";

/// Every clause set of the pack.
fn sets() -> Vec<Value> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(PACK)
        .join("clauses");
    let sets: Vec<Value> = fs::read_dir(dir)
        .expect("clauses")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.extension().is_some_and(|end| end == "json"))
        .map(|path| serde_json::from_str(&fs::read_to_string(path).expect("set")).expect("JSON"))
        .collect();
    assert!(!sets.is_empty());
    sets
}

/// The outputs of `set` that accept evidence of `kind`.
fn accepting(set: &Value, kind: &str) -> Vec<String> {
    set["outputCatalog"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, entry)| {
            entry["producers"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|listed| listed == kind))
        })
        .map(|(name, _)| name.clone())
        .collect()
}

fn check_not_accepted(record_type: &str, outputs: &[&str]) {
    let kind = format!("repository-record:{record_type}");
    let mut named = Vec::new();
    for mut set in sets() {
        assert_eq!(accepting(&set, &kind), Vec::<String>::new());
        let documents = accepting(&set, "customer-artifact");
        for output in outputs {
            let entry = &mut set["outputCatalog"][*output];
            let says = entry["description"].as_str().is_some_and(|text| {
                text.contains(&format!("`{record_type}`")) && text.contains("not accepted yet")
            });
            if !says {
                continue;
            }
            named.push(*output);
            assert!(documents.iter().any(|name| name == output), "{output}");
            entry["producers"]
                .as_array_mut()
                .expect("producers")
                .push(kind.clone().into());
            assert_eq!(accepting(&set, &kind), [*output]);
            set["outputCatalog"][*output]["producers"]
                .as_array_mut()
                .expect("producers")
                .pop();
        }
    }
    named.sort_unstable();
    named.dedup();
    assert_eq!(named, outputs, "outputs that name `{record_type}`");
}

macro_rules! not_accepted {
    ($($record_type:ident: $outputs:expr,)*) => {$(
        #[test]
        #[trace("FR-005-AC-9")]
        fn $record_type() {
            check_not_accepted(stringify!($record_type), &$outputs);
        }
    )*};
}

not_accepted! {
    vulnerability_management_plan: ["vulnerability-management-plan"],
}
