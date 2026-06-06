//! Verdict-fixture tests.
//!
//! Each `tests/fixtures/cases/<name>/` holds a small Zone/Link source plus
//! `EXPECTED.{stdout,exit}` — the **`awk -f checklinks.awk` oracle verdict** for
//! that case. `meta.txt` names the source file and an optional `backcheck`.
//! checklinks-rs must reproduce the verdict (stdout + exit) byte-for-byte.

use std::fs;
use std::path::PathBuf;

use checklinks_rs::{check, Options, Source};

fn cases_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cases")
}

fn meta_value<'a>(meta: &'a str, key: &str) -> &'a str {
    meta.lines()
        .find_map(|l| l.strip_prefix(&format!("{key}=")))
        .unwrap_or("")
        .trim()
}

fn run_case(name: &str) {
    let dir = cases_dir().join(name);
    let meta = fs::read_to_string(dir.join("meta.txt")).expect("meta.txt");
    let source_name = meta_value(&meta, "source");
    let backcheck = meta_value(&meta, "backcheck");

    let content = fs::read_to_string(dir.join(source_name)).expect("source");
    let v = check(&Options {
        dataform: "main".to_string(),
        backcheck: (!backcheck.is_empty()).then(|| backcheck.to_string()),
        sources: vec![Source {
            name: source_name.to_string(),
            content,
        }],
    });

    let exp_out = fs::read_to_string(dir.join("EXPECTED.stdout")).unwrap_or_default();
    let exp_exit: i32 = fs::read_to_string(dir.join("EXPECTED.exit"))
        .unwrap_or_default()
        .trim()
        .parse()
        .unwrap_or(0);
    assert_eq!(
        v.stdout, exp_out,
        "[{name}] stdout diverged from the awk oracle"
    );
    assert_eq!(
        v.status, exp_exit,
        "[{name}] exit diverged from the awk oracle"
    );
}

macro_rules! case {
    ($fn:ident, $name:literal) => {
        #[test]
        fn $fn() {
            run_case($name);
        }
    };
}

case!(baseline_clean, "baseline");
case!(link_to_nowhere, "nowhere");
case!(link_to_link, "linktolink");
case!(duplicate_link, "dup_link");
case!(duplicate_zone, "dup_zone");
case!(link_same_name_as_zone, "link_eq_zone");
case!(link_to_both, "link_both");
case!(backcheck_not_in_backward, "backcheck");
