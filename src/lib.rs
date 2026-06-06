//! checklinks-rs — a faithful Rust port of upstream `checklinks.awk` (tzdb).
//!
//! `checklinks.awk` (Paul Eggert, public domain) checks the tzdb Zone/Link graph
//! for consistency: every `Link` resolves to a real `Zone`, names don't collide,
//! links don't point at links (outside vanguard form), `#=` shortcut links agree
//! with their targets, and (with `backcheck`) links live in the `backward` file.
//! All diagnostics go to **stdout**; the process exits `status` (0 = clean).
//! This crate reproduces that **verdict** — the same diagnostics and exit status.
//!
//! It is a source-QA layer of the Rust tzdb toolchain, beside `checktab-rs`,
//! the producer tools `ziguard-rs` / `zishrink-rs`, and the compiler `zic-rs`.
//!
//! ## Fidelity discipline
//!
//! A *port*, not a reimagining: each rule mirrors a line of the pinned
//! tzdb-2026b `checklinks.awk` (sha256 `9ff2404c…`), cited in comments. It works
//! on both the shrunk form (`Z`/`L` lines, from `tzdata.zi`) and the source form
//! (`Zone`/`Link` lines) because the field positions align — exactly as the AWK
//! does (`/^Z/`, `/^L/`). Correctness is the verdict match against the real `awk`
//! oracle, not a reading of this code (`tests/oracle.rs`).
#![forbid(unsafe_code)]

use std::collections::{BTreeSet, HashMap, HashSet};

/// A named input (the diagnostic text uses `FILENAME`; only `backcheck` consults it).
#[derive(Clone, Debug)]
pub struct Source {
    pub name: String,
    pub content: String,
}

/// One `checklinks.awk` invocation.
#[derive(Clone, Debug)]
pub struct Options {
    /// `DATAFORM` — only `vanguard` changes behaviour (it permits link-to-link).
    pub dataform: String,
    /// `backcheck` — the file links must live in (`Some("backward")` for `back.ck`,
    /// `None` for `links.ck`).
    pub backcheck: Option<String>,
    /// The input files, in order.
    pub sources: Vec<Source>,
}

/// The verdict: stdout (checklinks writes nothing to stderr) and exit status.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    pub stdout: String,
    pub status: i32,
}

// The Zone marker (AWK uses "\n": cannot match a valid name, and is non-empty so
// the slot does not appear unset).
const ZONE: &str = "\n";

/// Run one `checklinks.awk` invocation and return its verdict.
pub fn check(opt: &Options) -> Verdict {
    let mut v = Verdict::default();
    let mut defined: HashMap<String, String> = HashMap::new(); // name -> ZONE or target
    let mut used: HashSet<String> = HashSet::new(); // link targets
    let mut shortcut: HashMap<String, String> = HashMap::new(); // $5 -> $3

    for src in &opt.sources {
        for line in src.content.lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            let fld = |i: usize| -> &str { f.get(i.wrapping_sub(1)).copied().unwrap_or("") };

            // :12  /^Z/ — a Zone (source "Zone" or shrunk "Z").
            if line.starts_with('Z') {
                let name = fld(2);
                if let Some(prev) = defined.get(name) {
                    if prev == ZONE {
                        v.stdout += &format!("{name}: Zone has duplicate definition\n");
                    } else {
                        v.stdout += &format!("{name}: Link with same name as Zone\n");
                    }
                    v.status = 1;
                }
                defined.insert(name.to_string(), ZONE.to_string());
            }

            // :24  /^L/ — a Link (source "Link" or shrunk "L").
            if line.starts_with('L') {
                let target = fld(2);
                let name = fld(3);
                if let Some(prev) = defined.get(name).cloned() {
                    if prev == ZONE {
                        v.stdout += &format!("{name}: Link with same name as Zone\n");
                    } else if prev == target {
                        v.stdout += &format!("{name}: Link has duplicate definition\n");
                    } else {
                        v.stdout += &format!("{name}: Link to both {prev} and {target}\n");
                    }
                    v.status = 1;
                }
                if let Some(bc) = &opt.backcheck {
                    if src.name != *bc && name != "GMT" {
                        v.stdout += &format!("{name}: Link should be in '{bc}'\n");
                        v.status = 1;
                    }
                }
                if fld(4) == "#=" {
                    shortcut.insert(fld(5).to_string(), name.to_string());
                }
                used.insert(target.to_string());
                defined.insert(name.to_string(), target.to_string());
            }
        }
    }

    // END. The array loops iterate in sorted order for determinism; gawk uses
    // hash order, so multi-issue line ORDER may differ (the verdict SET does
    // not) — see README. Every admitted-release and fixture case here is
    // single-issue or clean.
    for tz in used.iter().collect::<BTreeSet<_>>() {
        match defined.get(tz.as_str()) {
            Some(d) if d == ZONE => {}
            None => {
                v.stdout += &format!("{tz}: Link to nowhere\n");
                v.status = 1;
            }
            Some(_) => {
                if opt.dataform != "vanguard" {
                    v.stdout += &format!("{tz}: Link to link\n");
                    v.status = 1;
                }
            }
        }
    }
    for tz in shortcut.keys().collect::<BTreeSet<_>>() {
        let sc = &shortcut[tz];
        let def_sc = defined.get(sc.as_str()).map(String::as_str).unwrap_or("");
        let def_tz = defined.get(tz.as_str()).map(String::as_str);
        if def_sc != def_tz.unwrap_or("") {
            let target = match def_tz {
                None => "absence",
                Some(ZONE) => "zone",
                Some(d) => d,
            };
            v.stdout += &format!("{tz}: target {target} disagrees with {sc}'s target {def_sc}\n");
            v.status = 1;
        }
    }

    v
}

/// Fuzzing-only entry point (behind the `fuzzing` feature). Drives `check` with
/// arbitrary source bytes (back.ck and links.ck shapes).
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub fn __fuzz_check(a: &str, b: &str) {
    for bc in [None, Some("backward".to_string())] {
        let opt = Options {
            dataform: "main".to_string(),
            backcheck: bc,
            sources: vec![
                Source {
                    name: "africa".into(),
                    content: a.into(),
                },
                Source {
                    name: "backward".into(),
                    content: b.into(),
                },
            ],
        };
        let _ = check(&opt);
    }
}

#[cfg(kani)]
mod kani_harness {
    /// The 1-based field index arithmetic `fld` uses (`f.get(i.wrapping_sub(1))`)
    /// is total: whenever a field exists (`i >= 1 && i <= nf`), the slot `i - 1`
    /// is `< nf` (so the access is in bounds), and any other `i` maps to an
    /// out-of-range slot (yielding `""`), for any `nf`/`i` — no panic.
    #[kani::proof]
    fn field_index_is_total() {
        let nf: usize = kani::any();
        let i: usize = kani::any();
        let slot = i.wrapping_sub(1);
        if i >= 1 && i <= nf {
            assert!(slot < nf);
        } else {
            assert!(i == 0 || slot >= nf);
        }
    }
}
