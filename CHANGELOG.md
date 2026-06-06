# Changelog

## 0.1.0

- Initial release. A faithful Rust port of upstream `checklinks.awk` (the tzdb Zone/Link graph
  consistency checker): reproduces its **verdict** (stdout diagnostics + exit status). For clean 2026b
  both `back.ck` and `links.ck` yield the pass verdict (exit 0, no output), byte-for-byte == the `awk`
  oracle; admitted source pinned by sha256 + OpenPGP signature.
- 8 negative fixtures (awk-derived stdout/exit). Verified across 48 signed tzdb release bundles:
  verdict-set fidelity 48/48 (zero port bugs); 13 reproduce the release's own checklinks byte-for-byte;
  35 check evolution.
- Kani bounded proof (field-index totality); fuzzing (399,849 runs, 0 crashes).
- **Zero runtime dependencies.** `#![forbid(unsafe_code)]`.
