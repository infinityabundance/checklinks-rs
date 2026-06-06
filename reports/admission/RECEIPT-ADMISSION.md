# RECEIPT — CHECKLINKS-RS.1 reference admission (tzdb-2026b) — 2026-06-06

> Oracle + inputs admitted by signature + hash.

| item | value |
|---|---|
| archive | `tzdb-2026b.tar.lz`, sha256 `ffad46a04c8d1624197056630af475a35f3556d0887f028ac1bd33b7d47dc653` |
| OpenPGP | **GOODSIG** — key `7E37 92A9 D8AC F7D6 33BC 1588 ED97 E90E 62AA 7E34` ("Paul Eggert") |
| **`checklinks.awk`** | sha256 `9ff2404ca781…` (line-cited in `src/lib.rs`) |

Oracle GNU Awk 5.4.0. Invocations (Makefile):
`awk -v DATAFORM=main -v backcheck=backward -f checklinks.awk $(TDATA_TO_CHECK)` (back.ck) and
`awk -v DATAFORM=main -f checklinks.awk tzdata.zi` (links.ck). For clean 2026b both yield the **pass**
verdict: exit 0, no output — reproduced byte-for-byte by checklinks-rs.

```sh
curl -sO https://data.iana.org/time-zones/releases/tzdb-2026b.tar.lz{,.asc}
gpg --verify tzdb-2026b.tar.lz.asc tzdb-2026b.tar.lz   # GOODSIG
bsdtar -xf tzdb-2026b.tar.lz && cd tzdb-2026b
awk -v backcheck=backward -f checklinks.awk africa antarctica asia australasia europe \
    northamerica southamerica etcetera factory backward; echo "back exit=$?"
awk -f checklinks.awk tzdata.zi; echo "links exit=$?"
```
