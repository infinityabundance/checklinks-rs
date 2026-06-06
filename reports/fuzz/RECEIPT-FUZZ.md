# RECEIPT — CHECKLINKS-RS.1 fuzzing — 2026-06-06

> **Claim:** *checklinks-rs's `check` was fuzzed; no crash in a bounded smoke run. A target existing is
> not a result; this is a smoke run, not saturation.*

Detached `fuzz/` crate. One target `check` — `check(...)` over arbitrary Zone/Link source bytes (input
split on NUL into two source files), via `__fuzz_check`; both back.ck and links.ck shapes. Corpus seeded
from the fixtures. Toolchain `cargo-fuzz 0.13.1`, `rustc 1.98.0-nightly`, libFuzzer + ASan,
`debug-assertions`+`overflow-checks`.

| target | runs | wall | crashes | exit |
|---|---|---|---|---|
| `check` | **399,849** | 21 s | **0** | 0 |

Non-claims: a bounded smoke run, not saturation; results for this host / build / corpus.

```sh
cd fuzz && cargo +nightly fuzz run check -- -max_total_time=20
```
