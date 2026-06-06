# RECEIPT — CHECKLINKS-RS.1 (Rust port of upstream `checklinks.awk`) — 2026-06-06

> **Claim (binding):** *checklinks-rs ports the upstream `checklinks.awk` (pinned tzdb-2026b, sha256
> `9ff2404c…`) into Rust and reproduces its **verdict** — the stdout diagnostics and exit status —
> verified against the real `awk` oracle on 2026b, on negative fixtures, and across all IANA releases.
> It does not define tzdb policy or civil-time truth.*

## Acceptance — all met

| # | gate | result |
|---|---|---|
| 1 | Admit `checklinks.awk` + inputs (hash + signature) | ✓ `reports/admission/`: bundle `ffad46a0…` + GOODSIG; `checklinks.awk` `9ff2404c…` |
| 2 | Detached tool, no zic-rs dependency | ✓ standalone crate; **zero runtime dependencies** |
| 3 | Verify pinned 2026b verdict | ✓ back.ck + links.ck → **exit 0, no output**, byte-for-byte == awk oracle |
| 4 | Negative fixtures | ✓ 8 cases (link-to-nowhere · link-to-link · duplicate link/zone · link-same-name-as-zone · link-to-both · backcheck) |
| 5 | class/exit parity | ✓ every fixture's stdout + exit byte-identical to `awk` |
| 6 | All-release sweep, port-bug vs check-evolution | ✓ `reports/release-all/`: 48 bundles, **verdict-set fidelity 48/48** (0 port bugs); 13 reproduce exactly; 35 check-evolution |
| 7 | Fuzz target | ✓ `reports/fuzz/`: 399,849 runs, 0 crashes |
| 8 | Formal microproof | ✓ `reports/kani/`: field-index arithmetic is total |
| 9 | Gate | ✓ `fmt` · `clippy -D warnings` · **9 tests** · oracle verdict-identity |

## Place in the ecosystem

```text
ziguard-rs    source-profile transform
zishrink-rs   compact-source emission
checktab-rs   table consistency checker
checklinks-rs Zone/Link graph consistency checker   <- this crate
zic-rs        compilation to TZif
```

## Non-claims

- Does **not** define tzdb policy / civil-time truth, or add a stricter Link policy.
- Does **not** reproduce **older** releases' own `checklinks.awk` verdicts when their check differs
  (`check_evolution_expected`).
- END array-loop **line order** follows sorted order, not gawk's hash order (the *verdict set* is identical).
