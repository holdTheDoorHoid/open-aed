#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# SIM-DA2: g1_arm.cir cases (rev 0.5 K-3 effect on the double fault 'fast idle path dead + shorted low side').
# One netlist copy per case with .param values replaced; includes point at ../rev4-wpg. Output: out/sim_da2.txt
set -euo pipefail
cd "$(dirname "$0")"
WPG=$(cd ../rev4-wpg && pwd)
mkdir -p out/g1cases
: > out/g1.list
mk() {
  local label=$1 params=$2
  local f="out/g1cases/$1.cir"
  cp g1_arm.cir "$f"
  for kv in $params; do
    k=${kv%%=*}; v=${kv#*=}
    grep -Eq "^\.param.* $k=" "$f" || { echo "no .param $k" >&2; exit 1; }
    sed -i -E "/^\.param/ s/ $k=[^ ]+/ $k=$v/" "$f"
  done
  sed -i "s|CASE_LABEL|$label $params|; s|WPG/|$WPG/|" "$f"
  echo "$f" >> out/g1.list
}
for v0 in 1950 2200; do
  mk "D_V${v0}_R25_fastDEAD_tarm0_rev4" "v0=$v0 rp=25 sla=1e9 slb=0.05 fast=0 tc=70"
  for ta in 22u 51u; do
    mk "D_V${v0}_R25_fastDEAD_tarm${ta}_oc" "v0=$v0 rp=25 sla=1e9 slb=0.05 fast=0 tc=70 tarm=$ta oc=1"
    mk "S_V${v0}_fastDEAD_tarm${ta}_oc" "v0=$v0 rp=25 sla=0.05 slb=1e9 fast=0 tc=70 tarm=$ta oc=1"
  done
  mk "D_V${v0}_R175_fastDEAD_tarm51u_oc" "v0=$v0 rp=175 sla=1e9 slb=0.05 fast=0 tc=70 tarm=51u oc=1"
  mk "S_V${v0}_fastDEAD_tarm0_oc" "v0=$v0 rp=25 sla=0.05 slb=1e9 fast=0 tc=70 oc=1"
done
xargs -P "${JOBS:-6}" -I{} sh -c 'ngspice -b {} > {}.log 2>&1' < out/g1.list
{
  echo "# SIM-DA2 [SIM] g1_arm.cir (sha256 $(sha256sum g1_arm.cir | cut -c1-12)), $(ngspice -v 2>/dev/null | grep -o 'ngspice-[0-9]*' | head -1), run $(date -u +%F)"
  echo "# NOT FOR CONSTRUCTION - unreviewed design. Hand-built models (../rev4-wpg/notes.md); junction start 70 C (Tj_start_proof)."
  while read -r f; do grep -h '^RESULT' "$f.log" || echo "FAILED $f (no RESULT line)"; done < out/g1.list
} > out/sim_da2.txt
rm -rf out/g1cases out/g1.list
cat out/sim_da2.txt
