#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# Revision 0.4 checking runs: the band arithmetic (bands.py) and finding S-4 (s4_midphase_short.cir).
# One netlist copy per case under out/cases/, run in parallel (JOBS, default 4). Case B runs twice: pass 1 finds
# when the shunt current reaches the trip, pass 2 removes the commands tdoc + tlog later. A case that stops before
# 320 us is reported INCOMPLETE and its numbers must not be used. Simulation only (~5 minutes).
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out/cases
python3 -I bands.py > out/bands.txt
JOBS=${JOBS:-4}
INC="$PWD/../rev3-wpg/wpg_common.inc"
mk() { # list label "param=value ..." tev ioc
  local f="out/cases/s4__$2.cir" kv k v; cp s4_midphase_short.cir "$f"
  for kv in $3; do k=${kv%%=*}; v=${kv#*=}
    grep -Eq "^\.param.* $k=" "$f" || { echo "no .param $k" >&2; exit 1; }
    sed -i -E "/^\.param/ s/ $k=[^ ]+/ $k=$v/" "$f"; done
  sed -i "s|CASE_LABEL|$2 $3|; s|TEV_VALUE|$4|; s|IOC_VALUE|${5:-80}|; s|TF_VALUE|200e-6|; s|TK_VALUE|${6:-200.2e-6}|; s|^\.include ../rev3-wpg/wpg_common.inc|.include $INC|" "$f"
  echo "$f" >> "$1"
}
run_list() { xargs -P "$JOBS" -I{} sh -c 'ngspice -b "$1" > "$1.log" 2>&1 || true
  if ! grep -q "t_end=0.00032" "$1.log"; then  # stopped early: retry once with the trapezoidal integrator
    sed -i "s/^.options method=gear/.options method=trap/" "$1"; ngspice -b "$1" > "$1.log" 2>&1 || true
    grep -q "t_end=0.00032" "$1.log" && sed -i "s/^RESULT /RESULT [retried with trap] /" "$1.log"; fi' _ {} < "$1"; }
: > out/list1; : > out/listB
# Case A: capacitor at the voltage of the END of phase 1: V_start x exp(-T1/(C(R+5))), T1 from aed-waveform
# DESIGN_TABLE (3.000 / 3.339 / 5.552 / 9.011 ms); V_start 1,972 V (top of the rev-0.4 adult band) and 1,950 V.
for vs in 1972 1950; do
  for rt in "25 0.3679" "50 0.5449" "100 0.5893" "175 0.6062"; do set -- $rt
    v=$(python3 -c "print(round($vs*$2))")
    for tc in 70 55; do mk out/list1 "A_Vstart${vs}_R$1_tc$tc" "mode=1 v0=$v rp=$1 tc=$tc" 250e-6; done
  done
done
mk out/list1 "A_Vstart1972_R25_tc70_toff20u" "mode=1 v0=725 rp=25 tc=70 toff=20u" 250e-6
mk out/list1 "A_Vstart1972_R25_tc70_detDEAD" "mode=1 v0=725 rp=25 tc=70 det=0" 250e-6
# Case B pass 1 (no trip): QLA fails short 200 us into phase 1 with QHA fully on
B=("B_V1972_R50_tc70|v0=1972 rp=50 tc=70|80" "B_V1972_R50_tc55|v0=1972 rp=50 tc=55|80" "B_V1600_R50_tc70|v0=1600 rp=50 tc=70|80"
   "B_V1200_R50_tc70|v0=1200 rp=50 tc=70|80" "B_V1972_R50_tc70_ioc86|v0=1972 rp=50 tc=70|86"
   "B_V1972_R50_tc70_detDEAD|v0=1972 rp=50 tc=70 det=0|80" "B_V1972_R175_tc70|v0=1972 rp=175 tc=70|80")
for b in "${B[@]}"; do IFS='|' read -r l p i <<< "$b"; mk out/list1 "${l}_pass1" "mode=2 $p" 198e-6 "$i"; done
run_list out/list1
for b in "${B[@]}"; do IFS='|' read -r l p i <<< "$b"
  t80=$(grep '^T80' "out/cases/s4__${l}_pass1.cir.log" | awk '{print $2}')
  tk=$(python3 -c "print('%.4e' % ($t80 + 65e-9 + 60e-9))")
  mk out/listB "$l" "mode=2 $p tk=$tk" 198e-6 "$i" "$tk"
done
run_list out/listB
{ echo "# S-4 results [SIM], ngspice 42, run $(date -u +%F), s4_midphase_short.cir sha256 $(sha256sum s4_midphase_short.cir | cut -c1-12)"
  for f in $(grep -v pass1 out/list1) $(cat out/listB); do
    if grep -q '^RESULT' "$f.log"; then
      l=$(grep '^RESULT' "$f.log"); te=$(echo "$l" | sed -E 's/.*t_end=([^ ]+).*/\1/')
      if python3 -c "import sys; sys.exit(0 if float('$te')>=3.19e-4 else 1)"; then echo "$l"; else echo "INCOMPLETE $l"; fi
      grep -qi "transient op\|gmin stepping failed\|source stepping failed" "$f.log" && echo "  WARNING: operating-point fallback in $f" || true
    else echo "FAILED $f"; fi
  done; } > out/summary.txt
cat out/summary.txt
