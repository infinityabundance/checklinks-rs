# checklinks-rs fuzzing

Detached `cargo-fuzz` crate (empty `[workspace]` → parent gate never compiles it).

- **`check`** — `check(...)` over arbitrary Zone/Link bytes via `__fuzz_check`; must never panic.

```sh
cargo +nightly fuzz run check -- -max_total_time=60
```
> A fuzz target existing is not a fuzz result; admitted only by a receipt (`../reports/fuzz/`).
