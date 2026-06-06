//! Full-source oracle test (the primary correctness proof).
//!
//! Runs both upstream checks over the pinned tzdb-2026b tree and asserts the
//! verdict matches the real `awk -f checklinks.awk` oracle: for clean 2026b both
//! are **exit 0 with no output** (`make back.ck` + `make links.ck`).
//!
//! The tree lives under `lab/admit/tzdb-2026b/` (admitted: bundle `ffad46a0…` +
//! GOODSIG; `checklinks.awk` `9ff2404c…`), excluded from the published crate, so
//! when absent the test **skips**. Set `CHECKLINKS_TZDB_DIR` to point elsewhere.

use std::path::{Path, PathBuf};

use checklinks_rs::{check, Options, Source};

const TDATA_TO_CHECK: [&str; 10] = [
    "africa",
    "antarctica",
    "asia",
    "australasia",
    "europe",
    "northamerica",
    "southamerica",
    "etcetera",
    "factory",
    "backward",
];

fn tzdb_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("CHECKLINKS_TZDB_DIR") {
        let p = PathBuf::from(d);
        if p.join("checklinks.awk").is_file() {
            return Some(p);
        }
    }
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lab/admit/tzdb-2026b");
    p.join("checklinks.awk").is_file().then_some(p)
}

fn src(dir: &Path, name: &str) -> Source {
    Source {
        name: name.to_string(),
        content: std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}")),
    }
}

#[test]
fn pinned_2026b_back_and_links_pass_clean() {
    let Some(dir) = tzdb_dir() else {
        eprintln!("SKIP: pinned tzdb-2026b tree not found (set CHECKLINKS_TZDB_DIR)");
        return;
    };

    // back.ck — source files, backcheck=backward.
    let sources: Vec<Source> = TDATA_TO_CHECK
        .iter()
        .filter(|f| dir.join(f).is_file())
        .map(|f| src(&dir, f))
        .collect();
    let back = check(&Options {
        dataform: "main".to_string(),
        backcheck: Some("backward".to_string()),
        sources,
    });
    assert_eq!(back.status, 0, "back.ck not clean:\n{}", back.stdout);
    assert!(back.stdout.is_empty(), "back.ck output:\n{}", back.stdout);

    // links.ck — over tzdata.zi, no backcheck.
    if dir.join("tzdata.zi").is_file() {
        let links = check(&Options {
            dataform: "main".to_string(),
            backcheck: None,
            sources: vec![src(&dir, "tzdata.zi")],
        });
        assert_eq!(links.status, 0, "links.ck not clean:\n{}", links.stdout);
        assert!(
            links.stdout.is_empty(),
            "links.ck output:\n{}",
            links.stdout
        );
    }
}
