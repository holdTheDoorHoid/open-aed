#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# Runs one list of hold_wpf.cir cases. Usage: bash run_cases.sh <case-list> <output-file> [parallel jobs]
# A case list has one case per line: "<label>|<.param assignments>" (lines starting with # are skipped).
# Each case is written to out/cases/<label>.cir (CASE_PARAMS -> ".param <assignments>", CASE_LABEL -> label,
# CASE_TEMP -> the case's tc), run with ngspice in batch mode; its WPF result line is collected into <output-file>
# in list order, followed by the case's own parameters (every swept parameter printed back). A case whose run
# aborted is re-run once with Gear integration; a case with no result line is reported as FAILED.
set -u
cd "$(dirname "$0")"
list=$1; outf=$2; jobs=${3:-4}
mkdir -p out/cases
here=$PWD
mk() {
  local label=$1 params=$2 gear=$3
  local f="out/cases/$label.cir"
  local t; t=$(echo " $params" | grep -o " tc=[-0-9.]*" | tail -1 | cut -d= -f2); [ -n "$t" ] || t=-20
  sed -e "s|^CASE_PARAMS\$|.param $params|" -e "s|CASE_LABEL|$label|g" -e "s|CASE_TEMP|$t|" \
      -e "s|^\.include \.\./charger-storage/|.include $here/../charger-storage/|" hold_wpf.cir > "$f"
  [ "$gear" = 1 ] && sed -i 's/^\* GEAR_OPTION.*/option method=gear/' "$f"
  echo "$f"
}
run_one() {
  local label=$1 params=$2 f
  f=$(mk "$label" "$params" 0)
  ngspice -b "$f" > "$f.log" 2>&1 || echo "ngspice exit code $? for $label" >> "$f.log"
  if ! grep -q '^WPF ' "$f.log"; then
    # no result at all (process killed by the system under load): run the same case once more
    ngspice -b "$f" > "$f.log" 2>&1 || echo "ngspice exit code $? for $label" >> "$f.log"
  fi
  if grep -q 'RUN ABORTED' "$f.log"; then
    f=$(mk "$label" "$params" 1)
    ngspice -b "$f" > "$f.log" 2>&1 || echo "ngspice exit code $? for $label" >> "$f.log"
    sed -i 's/^\(WPF [^|]*\)|/\1[gear] |/' "$f.log"
  fi
}
n=0
while IFS='|' read -r label params; do
  case "$label" in ''|'#'*) continue ;; esac
  run_one "$label" "$params" &
  n=$((n+1))
  if [ $((n % jobs)) -eq 0 ]; then wait; fi
done < "$list"
wait
: > "$outf"
while IFS='|' read -r label params; do
  case "$label" in ''|'#'*) continue ;; esac
  line=$(grep -h '^WPF ' "out/cases/$label.cir.log" 2>/dev/null | head -1)
  fb=$(grep -c -i 'transient op\|gmin stepping failed\|source stepping failed' "out/cases/$label.cir.log" 2>/dev/null)
  if [ -z "$line" ]; then echo "FAILED $label (no result; see out/cases/$label.cir.log)" >> "$outf"
  else echo "$line | op_fallback_lines=$fb  [params: $params]" >> "$outf"; fi
done < "$list"
