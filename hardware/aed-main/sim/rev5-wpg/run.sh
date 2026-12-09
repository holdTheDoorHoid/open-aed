#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-G revision 0.5 check of sheet 13_hv_bridge AS DRAWN (rev5-changes.md WP-G: CALC-G1, SIM-G3, the R1327 preload,
# the shock with the R_S bank, and the K-29 phase-2-lead double faults). See notes.md.
# The R_S elements are read from ../../specs/13_hv_bridge.toml (every part whose DocRef starts "R_S"; all equal);
# corners are their +-5 % tolerance. As drawn after P5-1: four 16 ohm (R1301, R1397, R1398, R1399). The ordered
# three-element bank (3 x 12 ohm) is run beside it for comparison (cases labelled x3_). One netlist copy per case under out/cases/ with .param values replaced; a case that stops early
# is retried with other solver settings; one RESULT line per case. JOBS (default 6), ONLY=<regex>, COLLECT_ONLY=1.
# Writes out/summary.txt (dated, netlist hashes). Simulation only: nothing here describes building or powering anything.
set -euo pipefail
cd "$(dirname "$0")"
OUT=out; CASES=$OUT/cases; JOBS=${JOBS:-6}
WPG=$(cd ../rev4-wpg && pwd)
mkdir -p "$CASES"
: > "$OUT/joblist"

read -r NEL RN < <(python3 -I - <<'PY'
import tomllib
s = tomllib.load(open('../../specs/13_hv_bridge.toml', 'rb'))
v = [p['value'] for p in s['part'] if p.get('fields', {}).get('DocRef', '').startswith('R_S')]
assert len(v) in (3, 4) and len(set(v)) == 1, v
print(len(v), float(v[0].split()[0].rstrip('R')))
PY
)
RLO=$(python3 -c "print(round($RN*0.95,4))"); RHI=$(python3 -c "print(round($RN*1.05,4))")
echo "run.sh: drawn R_S = $NEL x $RN ohm (corners $RLO / $RHI)"
[ "$NEL" = 4 ] || { echo "run.sh: this case list expects the four-element bank as drawn" >&2; exit 1; }
# bank configurations (r1..r4; 1e9 = open / not fitted): nominal; worst imbalance (hottest element at -5 %, the others
# at +5 %); one element open (lowest left, others +5 %), and one open with all remaining at +5 % (highest R_S);
# the rev-0.4 single 3.9 ohm part for reference
declare -A BANK=( [nom]="r1=$RN r2=$RN r3=$RN r4=$RN" [imb]="r1=$RLO r2=$RHI r3=$RHI r4=$RHI"
                  [open1]="r1=$RLO r2=$RHI r3=$RHI r4=1e9" [open1hi]="r1=$RHI r2=$RHI r3=$RHI r4=1e9"
                  [oy39]="r1=3.9 r2=1e9 r3=1e9 r4=1e9" )
# comparison: the ordered bank, 3 x 251AS 12 ohm (finding P5-1)
declare -A BANK3=( [nom]="r1=12 r2=12 r3=12 r4=1e9" [imb]="r1=11.4 r2=12.6 r3=12.6 r4=1e9"
                   [open1]="r1=11.4 r2=12.6 r3=1e9 r4=1e9" [open1hi]="r1=12.6 r2=12.6 r3=1e9 r4=1e9" )
par() { python3 -c "import sys; r=[float(x) for x in sys.argv[1:]]; print(round(1/sum(1/x for x in r),4))" "$@"; }
RS_NOM=$(par $RN $RN $RN $RN); RS_LO=$(par $RLO $RLO $RLO $RLO); RS_HI=$(par $RHI $RHI $RHI $RHI)
RS_OPEN=$(par $RN $RN $RN)

mk() { # mk <netlist> <label> "<param=value ...>"
  local src=$1 label=$2 params=$3
  local f="$CASES/${src%.cir}__${label}.cir"
  echo "$f" >> "$OUT/joblist"
  [ -n "${COLLECT_ONLY:-}" ] && return 0
  rm -f "$f"; cp "$src" "$f"
  local kv k v
  for kv in $params; do
    k=${kv%%=*}; v=${kv#*=}
    grep -Eq "^\.param.* $k=" "$f" || { echo "run.sh: no .param $k in $src" >&2; exit 1; }
    sed -i -E "/^\.param/ s/ $k=[^ ]+/ $k=$v/" "$f"
  done
  sed -i "s|CASE_LABEL|$label $params|; s|DFWLIB|$WPG/dfw_nom.lib|; s|WPG/|$WPG/|" "$f"
}

########## SIM-G3: case-B dump into the bank (../rev4-wpg/g3_dump.cir with the drawn bank) ##########
Q=g3_dump5.cir
for vc in "1972 100u" "2140 105u" "2200 105u"; do set -- $vc
  for b in nom imb open1; do for rq in 0.05 1; do
    mk $Q "dump_V$1_C$2_${b}_Rshort${rq}_QLB0" "v0=$1 c=$2 rq=$rq qlb=0 ${BANK[$b]}"
  done; done
  mk $Q "dump_V$1_C$2_imb_Rshort1_QLB1" "v0=$1 c=$2 rq=1 qlb=1 ${BANK[imb]}"
done
mk $Q "dump_V1972_C100u_oy39_Rshort0.05_QLB0_rev4reference" "v0=1972 c=100u rq=0.05 qlb=0 ${BANK[oy39]}"
for vc in "1972 100u" "2140 105u" "2200 105u"; do set -- $vc
  for b in nom imb open1; do for rq in 0.05 1; do
    mk $Q "x3_dump_V$1_C$2_${b}_Rshort${rq}_QLB0" "v0=$1 c=$2 rq=$rq qlb=0 ${BANK3[$b]}"
  done; done
done

########## SIM-G6: normal adult shock with the bank, both pad-impedance ends ##########
Q=g6_shock.cir
for rp in 25 175; do
  read -r P1 P2 < <(python3 -I calc_g5.py --plan $rp)
  for v0 in 1950 1991; do for b in nom imb open1 open1hi oy39; do
    mk $Q "shock_V${v0}_R${rp}_${b}" "v0=$v0 rp=$rp p1=${P1}u p2=${P2}u ${BANK[$b]}"
  done; done
  mk $Q "shock_V1991_R${rp}_imb_C105u" "v0=1991 rp=$rp p1=${P1}u p2=${P2}u c=105u ${BANK[imb]}"
  for v0 in 1950 1991; do for b in nom imb open1 open1hi; do
    mk $Q "x3_shock_V${v0}_R${rp}_${b}" "v0=$v0 rp=$rp p1=${P1}u p2=${P2}u ${BANK3[$b]}"
  done; done
done

########## SIM-G1 (K-29): phase-2-lead double faults, fast path dead, slow path armed at the carrier (tarm 0), 80 A on ##########
Q=g1_arm5.cir
for rs in $RS_NOM $RS_LO $RS_OPEN; do
  for v0 in 1950 2200; do
    for r in 25 175; do mk $Q "D_V${v0}_R${r}_fastDEAD_tarm0_oc_rs$rs" "v0=$v0 rp=$r sla=1e9 slb=0.05 fast=0 tc=70 oc=1 rs=$rs"; done
    mk $Q "S_V${v0}_fastDEAD_tarm0_oc_rs$rs" "v0=$v0 rp=25 sla=0.05 slb=1e9 fast=0 tc=70 oc=1 rs=$rs"
  done
done
# reference: protection working (fast path at its band top 3.87 A), as ../rev4-wpg SIM-G1, with the bank
for rs in $RS_NOM $RS_LO; do
  mk $Q "S_V2200_ith3.87_oc_rs$rs" "v0=2200 rp=25 sla=0.05 slb=1e9 ith=3.87 tc=70 oc=1 rs=$rs"
  mk $Q "D_V2200_R25_ith3.87_oc_rs$rs" "v0=2200 rp=25 sla=1e9 slb=0.05 ith=3.87 tc=70 oc=1 rs=$rs"
done

########## run ##########
if [ -n "${ONLY:-}" ]; then grep -E "$ONLY" "$OUT/joblist" > "$OUT/joblist.tmp" || true; mv "$OUT/joblist.tmp" "$OUT/joblist"; fi
if [ -z "${COLLECT_ONLY:-}" ]; then
while read -r f; do rm -f "${f%.cir}".alt*.cir "${f%.cir}".alt*.cir.log "$f.log"; done < "$OUT/joblist"
cat > "$OUT/runcase.sh" <<'RC'
#!/usr/bin/env bash
f=$1
complete() { grep -h '^RESULT' "$1" 2>/dev/null | head -1 | awk '{n=split($0,a,"t_end="); if (n<2) exit 1; split(a[n],b," of "); exit !((b[1]+0) >= 0.999*(b[2]+0))}'; }
ngspice -b "$f" > "$f.log" 2>&1 || true
complete "$f.log" && exit 0
i=0
for opt in "method=gear reltol=2e-3 trtol=1 rshunt=1e10 gmin=1e-10" "method=gear" "method=trap reltol=2e-3"; do
  i=$((i+1)); g="${f%.cir}.alt$i.cir"
  sed "s/^\.options .*/.options $opt abstol=1e-6 vntol=1e-4 itl4=200/; s/^echo \"RESULT \(.*\)\"$/echo \"RESULT \1 [solver: $opt]\"/" "$f" > "$g"
  ngspice -b "$g" > "$g.log" 2>&1 || true
  if complete "$g.log"; then cp "$g.log" "$f.log"; exit 0; fi
done
exit 0
RC
chmod +x "$OUT/runcase.sh"
echo "run.sh: $(wc -l < "$OUT/joblist") cases, $JOBS at a time"
xargs -P "$JOBS" -n 1 "$OUT/runcase.sh" < "$OUT/joblist"
fi
########## collect ##########
{
  echo "# WP-G revision 0.5 check [SIM]/[CALC], $(ngspice -v 2>/dev/null | grep -o 'ngspice-[0-9]*' | head -1), run $(date -u +%F)"
  echo "# NOT FOR CONSTRUCTION — unreviewed design. Simulated with hand-built models; nothing built or measured."
  echo "# sheet 13 as drawn: R_S element $RN ohm x $NEL (corners $RLO / $RHI); bank $RS_NOM ohm ($RS_LO-$RS_HI), one open $RS_OPEN ohm; x3_ cases = the ordered 3 x 12 ohm bank"
  for n in g3_dump5.cir g6_shock.cir g1_arm5.cir calc_g5.py ../rev4-wpg/wpg4_common.inc ../rev4-wpg/dfw_nom.lib ../rev3-wpg/wpg_common.inc; do
    echo "# sha256 $(sha256sum "$n" | cut -c1-12) $n"; done
  echo "## calc_g5.py"
  python3 -I calc_g5.py
  for q in g3_dump5 g6_shock g1_arm5; do
    grep -q "/${q}__" "$OUT/joblist" || continue
    echo "## $q"
    { grep "/${q}__" "$OUT/joblist" || true; } | while read -r f; do
      line=$(grep -h '^RESULT' "$f.log" 2>/dev/null | head -1 || true)
      if [ -z "$line" ]; then echo "FAILED $(basename "$f" .cir) (no result)"
      else echo "$line" | awk '{ s=$0; n=split(s,a,"t_end="); split(a[n],b," of "); if ((b[1]+0) < 0.999*(b[2]+0)) print "INCOMPLETE " s; else print s }'; fi
      grep -qi "transient op\|gmin stepping failed\|source stepping failed" "$f.log" 2>/dev/null && echo "  WARNING: operating-point fallback in $(basename "$f")" || true
      grep -qi "^Error" "$f.log" 2>/dev/null && echo "  WARNING: ngspice error line in $(basename "$f"): $(grep -i -m1 '^Error' "$f.log")" || true
    done
  done
} > "$OUT/summary.txt"
echo "wrote $OUT/summary.txt"
