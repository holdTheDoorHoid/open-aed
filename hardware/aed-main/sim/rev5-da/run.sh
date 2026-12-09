#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated and calculated results; models as stated; nothing has been built
# or measured. Nothing here describes building or powering anything.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# Design authority's checking runs for design revision 0.5 (9 December 2026). See notes.md.
#   SIM-DA1  k3_cases.py (+ k3_spec.py, sim12.py, gen12.py, models.lib copied from ../rev4-wpd): sheet 12 as drawn plus
#            the K-3 change-order rows, every part generated from the pin table; ~42 cases, JOBS parallel (default 6),
#            10-20 minutes
#   SIM-DA2  g1_run.sh: ../rev4-wpg SIM-G1 netlist with the slow path armed late and an 80 A comparator (14 cases)
#   CALC     bands5.py (band ordering with actuation latency, 0 mismatches against system-figures.toml issue 4),
#            calc_rev5.py (R1301 bank, R1327, readback levels, low-voltage bridge test, TLV9031 power-up windows)
# Writes out/summary.txt (committed). Needs ngspice 42 and Python 3.11+ (stdlib only).
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out
command -v ngspice >/dev/null || { echo "ngspice not found" >&2; exit 1; }
JOBS=${JOBS:-6} python3 -I k3_cases.py > out/sim_da1.log 2>&1
JOBS=${JOBS:-6} bash g1_run.sh > out/g1_run.log 2>&1
bash collect.sh

