#!/usr/bin/env bash
# CHECKLINKS-RS.1 all-IANA-releases verdict sweep.
#
# For every signed tzdb-*.tar.lz that ships checklinks.awk, run both upstream
# checks over the release tree three ways and compare the combined verdict
# (exit + stdout):
#   back.ck  : checklinks over $(TDATA_TO_CHECK), -v backcheck=backward
#   links.ck : checklinks over tzdata.zi (if the bundle ships it), no backcheck
#   awkR  = release's own checklinks.awk ; awk26 = pinned 2026b ; rs = checklinks-rs
#
#   A_set  = verdict SET == awk26 (port fidelity; END array-loop order may differ).
#   A_exact / B_exact = byte-exact vs awk26 / awkR.
set -u
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
LAB=$ROOT/lab/releases; WORK=$LAB/work
CL26=$ROOT/lab/admit/tzdb-2026b/checklinks.awk
C26_SHA=$(sha256sum "$CL26" | cut -c1-12)
RSBIN=$ROOT/target/release/checklinks-rs
TSV=$LAB/releases.tsv; LOG=$LAB/run.log
mkdir -p "$WORK"; : > "$LOG"
printf 'release\tbundle_sha256\tsig\tchecklinks_sha\tscript_eq_2026b\tlinks_ck\tA_set\tA_exact\tB_exact\tclassification\n' > "$TSV"
log(){ echo "$@" | tee -a "$LOG"; }
TDATA="africa antarctica asia australasia europe northamerica southamerica etcetera factory backward"

run_with() { # run_with <dir> <outfile> <awkscript|RS>
  local d=$1 out=$2 how=$3; : > "$out"
  ( cd "$d"
    SRC=""; for f in $TDATA; do [ -f "$f" ] && SRC="$SRC $f"; done
    if [ "$how" = RS ]; then
      o=$("$RSBIN" --backcheck backward --dataform main $SRC 2>/dev/null); e=$?
    else
      o=$(awk -v DATAFORM=main -v backcheck=backward -f "$how" $SRC 2>/dev/null); e=$?
    fi
    printf '== back exit=%d ==\n%s\n' "$e" "$o" >> "$out"
    if [ -f tzdata.zi ]; then
      if [ "$how" = RS ]; then o=$("$RSBIN" --dataform main tzdata.zi 2>/dev/null); e=$?
      else o=$(awk -v DATAFORM=main -f "$how" tzdata.zi 2>/dev/null); e=$?; fi
      printf '== links exit=%d ==\n%s\n' "$e" "$o" >> "$out"
    fi )
}

BUNDLES=$(curl -s https://data.iana.org/time-zones/releases/ | grep -oE 'tzdb-[0-9]{4}[a-z]?\.tar\.lz' | sort -u)
total=$(echo "$BUNDLES" | wc -l); log "campaign: $total bundles; 2026b checklinks.awk sha=$C26_SHA"
i=0
for b in $BUNDLES; do
  i=$((i+1)); rel=${b#tzdb-}; rel=${rel%.tar.lz}; d="$WORK/tzdb-$rel"
  curl -sf -o "$WORK/$b" "https://data.iana.org/time-zones/releases/$b" || { log "[$i/$total] $rel fetch FAIL"; continue; }
  curl -sf -o "$WORK/$b.asc" "https://data.iana.org/time-zones/releases/$b.asc" 2>/dev/null
  bsha=$(sha256sum "$WORK/$b" | cut -c1-16)
  sig=unverified; [ -f "$WORK/$b.asc" ] && { gpg --verify "$WORK/$b.asc" "$WORK/$b" >/dev/null 2>&1 && sig=GOODSIG || sig=BADSIG; }
  rm -rf "$d"; bsdtar -xf "$WORK/$b" -C "$WORK" 2>/dev/null || { log "[$i/$total] $rel extract FAIL"; continue; }
  [ -d "$d" ] || d=$(find "$WORK" -maxdepth 1 -type d -name "tzdb-$rel*" | head -1)
  if [ ! -f "$d/checklinks.awk" ]; then
    printf '%s\t%s\t%s\t-\t-\t-\t-\t-\t-\t%s\n' "$rel" "$bsha" "$sig" no_checklinks_predates_tool >> "$TSV"
    log "[$i/$total] $rel: no checklinks.awk"; rm -f "$WORK/$b" "$WORK/$b.asc"; rm -rf "$d"; continue
  fi
  csha=$(sha256sum "$d/checklinks.awk" | cut -c1-12)
  script_eq=$([ "$csha" = "$C26_SHA" ] && echo yes || echo no)
  lck=$([ -f "$d/tzdata.zi" ] && echo yes || echo no)
  run_with "$d" "$WORK/v_awkR" "$d/checklinks.awk"
  run_with "$d" "$WORK/v_awk26" "$CL26"
  run_with "$d" "$WORK/v_rs" RS
  A_set=$(cmp -s <(sort "$WORK/v_rs") <(sort "$WORK/v_awk26") && echo yes || echo no)
  A_exact=$(cmp -s "$WORK/v_rs" "$WORK/v_awk26" && echo yes || echo no)
  B_exact=$(cmp -s "$WORK/v_rs" "$WORK/v_awkR" && echo yes || echo no)
  if [ "$A_set" = no ]; then cls=PORT_BUG_investigate
  elif [ "$B_exact" = yes ]; then cls=reproduces_release_exactly
  elif [ "$A_exact" = no ]; then cls=verdict_match_gawk_order_differs
  else cls=check_evolution_expected; fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$rel" "$bsha" "$sig" "$csha" "$script_eq" "$lck" "$A_set" "$A_exact" "$B_exact" "$cls" >> "$TSV"
  log "[$i/$total] $rel: links_ck=$lck eq=$script_eq Aset=$A_set Aexact=$A_exact Bexact=$B_exact -> $cls"
  rm -f "$WORK/$b" "$WORK/$b.asc" "$WORK"/v_*; rm -rf "$d"
done
log "=== done ==="
awk -F'\t' 'NR>1{c[$10]++} END{for(k in c)printf "  %-34s %d\n",k,c[k]}' "$TSV" | tee -a "$LOG"
log "A_set failures: $(awk -F"\t" 'NR>1 && $7=="no"{n++} END{print n+0}' "$TSV")"
