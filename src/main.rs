//! `checklinks-rs` — CLI front end for the [`checklinks_rs`] checker.
//!
//! ```text
//! checklinks-rs --tzdb-dir .          # runs back.ck (source) + links.ck (tzdata.zi)
//! checklinks-rs --backcheck backward africa antarctica … backward
//! checklinks-rs tzdata.zi             # link-graph check of a compiled tzdata.zi
//! ```
//!
//! Diagnostics go to stdout exactly as `checklinks.awk` emits them; the process
//! exit status is `1` if any problem was found, else `0`.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use checklinks_rs::{check, Options, Source};

// $(TDATA_TO_CHECK) = $(YDATA) $(NDATA) backward.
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

const USAGE: &str = "\
checklinks-rs — Rust port of upstream checklinks.awk (tzdb Zone/Link graph checker)

USAGE:
    checklinks-rs --tzdb-dir <DIR>                 # back.ck (source) + links.ck (tzdata.zi)
    checklinks-rs [--backcheck <FILE>] [--dataform <F>] <SOURCE...>

OPTIONS:
    --tzdb-dir <DIR>     run the standard checks in a tzdb source tree
    --backcheck <FILE>   require every Link to live in <FILE> (e.g. backward), like back.ck
    --dataform <F>       main | vanguard | rearguard  [default: main] (vanguard permits link-to-link)
    -h, --help           print this help
    -V, --version        print the tool version
";

fn main() -> ExitCode {
    match run() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("checklinks-rs: {e}");
            ExitCode::FAILURE
        }
    }
}

fn read(p: &Path) -> Result<Source, String> {
    let content =
        std::fs::read_to_string(p).map_err(|e| format!("reading {}: {e}", p.display()))?;
    let name = p
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string());
    Ok(Source { name, content })
}

fn run() -> Result<i32, String> {
    let mut tzdb_dir: Option<PathBuf> = None;
    let mut backcheck: Option<String> = None;
    let mut dataform = "main".to_string();
    let mut files: Vec<PathBuf> = Vec::new();

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(0);
            }
            "-V" | "--version" => {
                println!("checklinks-rs {}", env!("CARGO_PKG_VERSION"));
                return Ok(0);
            }
            "--tzdb-dir" => {
                tzdb_dir = Some(args.next().ok_or("--tzdb-dir requires a value")?.into())
            }
            "--backcheck" => backcheck = Some(args.next().ok_or("--backcheck requires a value")?),
            "--dataform" => dataform = args.next().ok_or("--dataform requires a value")?,
            "--" => {
                files.extend(args.by_ref().map(PathBuf::from));
                break;
            }
            s if s.starts_with('-') && s != "-" => {
                return Err(format!("unknown option '{s}' (try --help)"));
            }
            _ => files.push(arg.into()),
        }
    }

    if let Some(dir) = tzdb_dir {
        return run_tree(&dir, &dataform);
    }

    let sources: Vec<Source> = files.iter().map(|p| read(p)).collect::<Result<_, _>>()?;
    let v = check(&Options {
        dataform,
        backcheck,
        sources,
    });
    print!("{}", v.stdout);
    Ok(v.status)
}

/// `--tzdb-dir`: mirror the Makefile — `back.ck` (source files, `backcheck=backward`)
/// and `links.ck` (over `tzdata.zi`, if present).
fn run_tree(dir: &Path, dataform: &str) -> Result<i32, String> {
    let mut status = 0;

    // back.ck — the source files, backcheck=backward.
    let mut sources: Vec<Source> = Vec::new();
    for f in TDATA_TO_CHECK {
        let p = dir.join(f);
        if p.is_file() {
            sources.push(read(&p)?);
        }
    }
    if !sources.is_empty() {
        let v = check(&Options {
            dataform: dataform.to_string(),
            backcheck: Some("backward".to_string()),
            sources,
        });
        print!("{}", v.stdout);
        if v.status != 0 {
            status = 1;
        }
    }

    // links.ck — over tzdata.zi (no backcheck).
    let tz = dir.join("tzdata.zi");
    if tz.is_file() {
        let v = check(&Options {
            dataform: dataform.to_string(),
            backcheck: None,
            sources: vec![read(&tz)?],
        });
        print!("{}", v.stdout);
        if v.status != 0 {
            status = 1;
        }
    }

    Ok(status)
}
