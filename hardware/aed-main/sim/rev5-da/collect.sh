#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Collects the revision 0.5 checking runs into out/summary.txt.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# Run after k3_cases.py (out/sim_da1.txt) and g1_run.sh (out/sim_da2.txt); run.sh calls the same steps.
set -euo pipefail
cd "$(dirname "$0")"
python3 -I bands5.py > out/bands5.txt
python3 -I calc_rev5.py > out/calc.txt
python3 -I r16_check.py > out/r16.txt
{
  echo "# Design authority revision 0.5 checks, run $(date -u +%F) on $(ngspice -v 2>/dev/null | grep -o 'ngspice-[0-9]*' | head -1)"
  echo "# specs/12 sha256 $(sha256sum ../../specs/12_bridge_logic.toml | cut -c1-12), system-figures.toml sha256 $(sha256sum ../../system-figures.toml | cut -c1-12)"
  echo "# NOT FOR CONSTRUCTION - unreviewed design. [SIM] hand-built behavioural models, [CALC] arithmetic; nothing measured."
  echo "# SIM-DA1: PASS means the case behaved as its 'expected:' line says (edge-demonstration cases expect phase 2 to be lost)."
  echo "## SIM-DA1 sheet 12 + K-3 rows (and the K-29 alternative, cases A*, D4, D5)"; cat out/sim_da1.txt
  echo "## SIM-DA2 double fault at the phase-2 lead (SIM-G1 netlist, slow path armed late)"; cat out/sim_da2.txt
  echo "## CALC band ordering with actuation latency (bands5.py)"; cat out/bands5.txt
  echo "## CALC revision 0.5 arithmetic (calc_rev5.py)"; cat out/calc.txt
  echo "## R16 read-through of the change order against the pin tables (r16_check.py)"; cat out/r16.txt
} > out/summary.txt
rm -rf out/cases out/sim_da1.log out/g1_run.log out/12_rev5_k3*.toml out/sim_da1.txt out/sim_da2.txt out/bands5.txt \
  out/calc.txt out/r16.txt out/sim_da1_partial.txt out/alt.log
echo "done: out/summary.txt"
