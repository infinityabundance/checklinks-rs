# STATUS — checklinks-rs

**CHECKLINKS-RS.1 — sealed.** A faithful Rust port of upstream `checklinks.awk`, the IANA tzdb Zone/Link
graph consistency checker.

## Live status

- **2026b verdict: byte-identical to the `awk` oracle** — both `back.ck` and `links.ck` yield the pass
  verdict (exit 0, no output); admitted source `ffad46a0…` + OpenPGP **GOODSIG**; `checklinks.awk` `9ff2404c…`.
- **8 negative fixtures** (link-to-nowhere · link-to-link · duplicate link/zone · link-same-name-as-zone ·
  link-to-both · backcheck) — each reproduces awk's exact stdout + exit.
- **All-release verdict sweep**: **48** signed bundles (all ship `checklinks.awk`, 42 also ship
  `tzdata.zi`); **verdict-set fidelity 48/48 (0 port bugs)**; 13 reproduce the release's own checklinks
  byte-for-byte; 35 check evolution.
- **Kani**: the field-index arithmetic is total. **Fuzzing**: 399,849 runs, 0 crashes.
- **Zero runtime dependencies**; `#![forbid(unsafe_code)]`; gate `fmt` · `clippy -D warnings` · **9 tests**.

## Published

- **crates.io:** `checklinks-rs` v0.1.0 (Apache-2.0) — `cargo install checklinks-rs`
- **GitHub:** <https://github.com/infinityabundance/checklinks-rs>

## Place in the ecosystem

```text
ziguard-rs    source-profile transform
zishrink-rs   compact-source emission
checktab-rs   table consistency checker
checklinks-rs Zone/Link graph consistency checker   <- this crate
zic-rs        compilation to TZif
```

## Non-claims

Does **not** define tzdb policy or civil-time truth, is **not** a stricter checker, and does **not**
reproduce older releases' verdicts when their check differs. Multi-issue END-loop line order follows
sorted order, not gawk's hash order (verdict set identical). Bounded to the admitted releases, this awk,
this host.
