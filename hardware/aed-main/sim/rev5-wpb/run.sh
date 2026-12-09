#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Calculated results only; nothing has been built or measured.
# Nothing here describes building or powering anything.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-B, design revision 0.5: CALC-B1 (levels of CHILD_OK_RB_N, DRY_OK_RB_N, LOWV_OK_M at U401), reading the parts
# from specs/04_main_mcu.toml as drawn. No ngspice run is needed (static levels from maker maximum figures).
# Writes out/summary.txt (committed). Needs Python 3.11+ (stdlib only).
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out
python3 -I calc_b1.py > out/summary.txt
cat out/summary.txt
