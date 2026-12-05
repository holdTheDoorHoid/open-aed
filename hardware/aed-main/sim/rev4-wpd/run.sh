#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-D revision 0.4 simulations (change order capture-notes/rev4-changes.md, SIM-D1, SIM-D2, SIM-D3 WP-D half).
#   SIM-D1  cases12.py (with sim12.py, gen12.py, models.lib): sheet 12 AS DRAWN, every part generated from
#           specs/12_bridge_logic.toml, behavioural gates; ~35 cases, ngspice 42, JOBS parallel (default 4),
#           about 15-40 minutes depending on load
#   SIM-D2  gate09.py: the SW2a enable of sheet 09 (D-1) read from specs/09_interlock.toml, every single fault,
#           voltage levels against datasheet thresholds at three supply corners (Python, behavioural)
#   SIM-D3  d3.sh: ../rev3-fix/hold_fix.cir driven by the translator U937 as drawn on sheet 09 (SCES515N output)
# Results: out/summary.txt (committed): a dated header with hashes, then every RESULT / FIX line.
set -u
cd "$(dirname "$0")"
mkdir -p out
command -v ngspice >/dev/null || { echo "ngspice not found" >&2; exit 1; }
python3 -I gate09.py > out/sim_d2.txt
bash xfer_d4.sh > /dev/null 2>&1
JOBS=${JOBS:-4} python3 -I cases12.py > out/sim_d1.log 2>&1
JOBS=${JOBS:-4} bash d3.sh > out/sim_d3.log 2>&1
{
  echo "# WP-D revision 0.4 simulation summary, run $(date -u +%F) on $(ngspice -v 2>/dev/null | grep -o 'ngspice-[0-9]*' | head -1)"
  echo "# specs/12 sha256 $(sha256sum ../../specs/12_bridge_logic.toml | cut -c1-12), specs/09 sha256 $(sha256sum ../../specs/09_interlock.toml | cut -c1-12)"
  echo "# NOT FOR CONSTRUCTION - unreviewed design. [SIM] behavioural models (see notes.md); nothing measured."
  echo "## SIM-D1 sheet 12 as a whole"; cat out/sim_d1.txt
  echo "## SIM-D1 (part) XFER timer alone: D-4 as ordered vs as drawn"; cat out/xfer_d4.txt
  echo "## SIM-D2 sheet 09 SW2a gate (D-1), every single fault"; cat out/sim_d2.txt
  echo "## SIM-D3 hold drive through the drawn translator"; cat out/sim_d3.txt
} > out/summary.txt
rm -rf out/cases out/d3cases out/xfer out/hold_fix_r4.cir out/d3.list
echo "done: out/summary.txt"
