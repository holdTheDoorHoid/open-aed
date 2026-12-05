#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# SIM-A1 (rev4-changes.md): battery load timer of sheet 01 as drawn in revision 0.4, R112 || R118 and each one open.
# One netlist per case under out/cases/ (generated from battery_rev4.cir; not committed), run in parallel
# (JOBS, default 4). Results: out/summary.txt (dated, hashed). Simulation only.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out/cases; rm -f out/cases/*
command -v ngspice >/dev/null || { echo "ngspice not found" >&2; exit 1; }
JOBS=${JOBS:-4}
OPEN=1e15
: > out/list
mk() { # label mode tc cf r111f vos rtop rbot r112 r118 f duty tend tmax tmeas
  local l=$1 f="out/cases/$1.cir"
  sed -e "s|^\.param .*|.param tc=$3 cf=$4 r111f=$5 vos=$6 rtop=$7 rbot=$8 r112v=$9 r118v=${10} fpwm=${11} duty=${12} tend=${13} tmax=${14} tmeas=${15} mode=$2|" \
      -e "s|TC_VALUE|$3|g; s|CF_VALUE|$4|; s|R111F_VALUE|$5|; s|VOS_VALUE|$6|; s|RTOP_VALUE|$7|; s|RBOT_VALUE|$8|; s|R112_VALUE|$9|; s|R118_VALUE|${10}|" \
      -e "s|TEND_VALUE|${13}|g; s|TMAX_VALUE|${14}|g; s|TMEAS_VALUE|${15}|g; s|MODE_VALUE|$2|; s|LABEL_VALUE|$l|; s|F_VALUE|${11}|; s|D_VALUE|${12}|" \
      -e "s|^\.include ../logic-relay|.include $PWD/../logic-relay|" battery_rev4.cir > "$f"
  echo "$f" >> out/list
}
declare -A CFG=( [both]="9.31Meg 9.31Meg" [R112open]="$OPEN 9.31Meg" [R118open]="9.31Meg $OPEN" )
# ---- stuck high: three configurations x three temperatures x slow / nominal / fast corner
for c in both R112open R118open; do read -r a b <<< "${CFG[$c]}"
  for t in -20 27 70; do
    # slow corner: C108 x1.265, R111 +1 %, offset -8 mV, R113 +1 % / R114 -1 % (lower threshold: lasts longest)
    mk "stuck_${c}_T${t}_slow" 1 $t 1.265 1.01 -8m 101k 99k $a $b 0.1 0.999 1.0 50u 0
    mk "stuck_${c}_T${t}_nom"  1 $t 1.000 1.00 0   100k 100k $a $b 0.1 0.999 1.0 50u 0
    mk "stuck_${c}_T${t}_fast" 1 $t 0.765 0.99 8m  99k 101k $a $b 0.1 0.999 1.0 50u 0
  done
done
# ---- toggled line at 27 C and at 70 C, nominal values
for c in both R112open; do read -r a b <<< "${CFG[$c]}"
  for t in 27 70; do
    for f in 0.2 0.5 1 2 10 100; do
      for d in 0.1 0.25 0.5; do
        if (( $(echo "$f <= 2" | bc -l) )); then tend=24; tmax=200u; tm=6; else tend=8; tmax=50u; tm=3; fi
        mk "toggle_${c}_T${t}_f${f}_d${d}" 2 $t 1.000 1.00 0 100k 100k $a $b $f $d $tend $tmax $tm
      done
    done
  done
done
xargs -P "$JOBS" -I{} sh -c 'ngspice -b "$1" > "$1.log" 2>&1 || true' _ {} < out/list
{ echo "# SIM-A1 results [SIM], ngspice 42, run $(date -u +%F), battery_rev4.cir sha256 $(sha256sum battery_rev4.cir | cut -c1-12)"
  echo "# model ../logic-relay/models/behavioural.lib sha256 $(sha256sum ../logic-relay/models/behavioural.lib | cut -c1-12)"
  for f in $(cat out/list); do
    r=$(grep '^RESULT' "$f.log" || true)
    if [ -z "$r" ]; then echo "INCOMPLETE $(basename "$f") (no RESULT line)"; else echo "$r"; fi
    if grep -qiE 'transient op|gmin stepping failed|source stepping failed|singular matrix|timestep too small' "$f.log"; then
      echo "WARNING $(basename "$f"): operating-point fallback or numerical trouble in the log"; fi
  done; } > out/summary.txt
echo "$(grep -c '^RESULT' out/summary.txt) results, $(grep -c 'INCOMPLETE\|WARNING' out/summary.txt) incomplete/warnings"
