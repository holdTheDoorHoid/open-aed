#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# SIM-G5 (idle detectors clearing after the phase-1 end). Needs the shunt waveforms written by run.sh's
# g4_false_trip cases (out/cases/*.wave). Each case: the waveform scaled to the wanted phase-end current, one
# netlist copy with the .param line edited; writes out/summary_g5.txt (appended to out/summary.txt by run.sh).
set -euo pipefail
cd "$(dirname "$0")"
C=out/cases; L=out/g5list; : > $L
mkw() { # mkw <wavefile> <label>: writes the (unscaled) PWL, prints the current at 399.5 us
  local w=$1 p="$C/g5wave_$2.pwl"
  awk 'BEGIN{print "Vkr kraw 0 PWL("; last=-1} NF>=2 && $1+0>last {printf "+ %s %s\n", $1, $2; last=$1+0} END{print "+ )"}' "$w" > "$p"
  awk 'NF>=2 && $1+0<=399.5e-6 {v=$2} END{printf "%.6g\n", v/2e-3}' "$w"
}
I25=$(mkw $C/g4_false_trip__V1950_R25_lsh1n_net.cir.wave R25)
I175=$(mkw $C/g4_false_trip__V1950_R175_lsh1n_net.cir.wave R175)
mk() { # mk <label> <R25|R175> <target A> "<param=value ...>"
  local f="$C/g5_idle_clear__$1.cir" ie k kv
  ie=$([ "$2" = R25 ] && echo "$I25" || echo "$I175")
  k=$(python3 -I -c "print('%.6g' % ($3/$ie))")
  cp g5_idle_clear.cir "$f"
  sed -i -E "/^\.param/ s/ kscale=[^ ]+/ kscale=$k/" "$f"
  for kv in $4; do
    grep -Eq "^\.param.* ${kv%%=*}=" "$f" || { echo "no .param ${kv%%=*}" >&2; exit 1; }
    sed -i -E "/^\.param/ s/ ${kv%%=*}=[^ ]+/ $kv/" "$f"
  done
  sed -i "s|CASE_LABEL|$1 target=$3A kscale=$k $4|; s|^\.include wpg4_common.inc|.include $PWD/wpg4_common.inc|; s|WAVEINC|$PWD/$C/g5wave_$2.pwl|" "$f"
  echo "$f" >> $L
}
for fx in 0 1; do
  for cor in "nom|sr=2 bw=400k" "slow|sr=1 bw=200k" "slowest|sr=0.5 bw=200k"; do
    IFS='|' read -r cn cp <<< "$cor"
    for t in 78 45 23; do mk "fix${fx}_${cn}_I${t}" R25 $t "fix=$fx $cp"; done
    for t in 12 6.5; do mk "fix${fx}_${cn}_I${t}" R175 $t "fix=$fx $cp"; done
  done
  mk "fix${fx}_nom_I23_fastith3.87_thrs0.129" R25 23 "fix=$fx ith=3.87 thrs=0.129"
done
for tor in 0 5u 10u; do mk "fix1_saturated_I120_tor${tor}" R25 120 "fix=1 tor=$tor"; done
mk "fix0_saturated_I120_tor0" R25 120 "fix=0 tor=0"
if [ -z "${COLLECT_ONLY:-}" ]; then xargs -P "${JOBS:-6}" -I{} sh -c 'ngspice -b "{}" > "{}.log" 2>&1 || true' < $L; fi
{ echo "## g5_idle_clear (phase-end currents of the 1,950 V 25 / 175 Ohm waveforms: $I25 / $I175 A, scaled)"
  while read -r f; do grep -h '^RESULT' "$f.log" 2>/dev/null | head -1 || echo "FAILED $(basename "$f")"; done < $L
} > out/summary_g5.txt
echo "wrote out/summary_g5.txt"
