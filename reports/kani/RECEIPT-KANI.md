# RECEIPT — CHECKLINKS-RS.1 Kani bounded proof — 2026-06-06

> **Claim:** *Kani proves the field-index arithmetic is total. checklinks does no byte-slicing or
> regex; the checks are covered by the awk oracle and fuzzing.*

| harness | invariant | result |
|---|---|---|
| `field_index_is_total` | `fld(i)`'s `f.get(i.wrapping_sub(1))` is total: `i ∈ [1, nf]` ⇒ slot `i-1 < nf` (in bounds); any other `i` ⇒ out-of-range slot (`""`), for any `nf`/`i` — no panic | ✅ SUCCESSFUL |

**Headline: 1 bounded proof verified · 0 failed.** It is the only index arithmetic in the crate;
everything else is line iteration, field splitting, and HashMap lookups (total by construction).

```sh
cargo kani
```
