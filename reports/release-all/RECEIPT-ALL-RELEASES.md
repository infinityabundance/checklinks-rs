# RECEIPT — CHECKLINKS-RS.1 all-IANA-releases verdict sweep — 2026-06-06

> **Claim (binding):** *checklinks-rs reproduces the **verdict** (stdout diagnostics + exit status) of
> the 2026b `checklinks.awk` it ports over **every** IANA release tree (48/48), and reproduces the
> byte-exact output of each release's own `checklinks.awk` where the check is unchanged. Differences are
> the check's evolution, never a wrong verdict.*

## Method

For every signed `tzdb-*.tar.lz` (48, **2016g → 2026b** — all ship `checklinks.awk`): download,
**OpenPGP-verify**, `sha256`-pin, extract. Run both upstream checks over the tree three ways
(`awkR` = release's own, `awk26` = pinned 2026b, `rs` = checklinks-rs) and concatenate the verdicts:

- **back.ck** — `checklinks` over `$(TDATA_TO_CHECK)`, `-v backcheck=backward`;
- **links.ck** — `checklinks` over `tzdata.zi` (if the bundle ships it), no backcheck.

Compare `A_set` (verdict SET == `awk26`, the port-fidelity claim), `A_exact`/`B_exact` (byte-exact vs
`awk26`/`awkR`). Harness `lab/releases/run.sh`; raw `lab/releases/releases.tsv`. Oracle GNU Awk 5.4.0.

## Results

| metric | value |
|---|---|
| bundles | **48** (2016g → 2026b), **48/48 GOODSIG**; all ship `checklinks.awk`; 42 also ship `tzdata.zi` (so `links.ck` ran) |
| **A_set — verdict-set fidelity (`rs == awk26`)** | **48 / 48** ✓ |
| **PORT_BUG** | **0** |
| `reproduces_release_exactly` (`rs == awkR` byte-exact) | **13** |
| `check_evolution_expected` (`rs == awk26` exact; release's older script verdicts differently) | **35** |

Because `A_set` holds for every release, checklinks-rs's verdict equals the 2026b-checklinks verdict over
every historical tree. A `check_evolution_expected` release is one whose *own* older `checklinks.awk`
gives a different verdict (it checked fewer/different things) — corroborated by `script_eq = no`; rs still
matches the 2026b checker exactly (`A_exact = yes`).

## Non-claims

- Does **not** define tzdb policy or civil-time truth; it ports the **2026b** check behaviour.
- Does **not** reproduce older releases' own `checklinks.awk` verdicts when their check differs.
- END array-loop **line order** follows sorted order, not gawk's hash order (the verdict *set* is
  identical). Bounded to these 48 bundles, this oracle awk, this host.

## Reproduce

```sh
bash lab/releases/run.sh
```
