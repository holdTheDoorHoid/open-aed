#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# Nothing here describes building or powering anything.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-D revision 0.5 simulations (change order capture-notes/rev5-changes.md, WP-D rows D5-1...D5-9).
#   SIM-D1  cases_k29.py (with sim12.py, gen12.py, models.lib copied from ../rev5-da): sheet 12 AS DRAWN (every part
#           generated from specs/12_bridge_logic.toml), lockout band at -20/27/70 C, idle detectors at and past the
#           36 us requirement, single faults of R1254/R1256/C1232/C1234, the shorted low side at the phase-1 lead and
#           the double faults at the phase-2 lead (diagonal and same side) and a 1 us-step check; 47 cases, JOBS (default 6)
#   SIM-D2  gate09.py: sheet 09 SW2a gate + U944 readbacks read from specs/09_interlock.toml, every single fault,
#           levels at three supply corners against the receivers' thresholds, which readback check finds each fault;
#           run three times: estimated leakage, datasheet-maximum leakage (47 k pull-ups on 04 as drawn by WP-B), and
#           maximum leakage with the change order's 100 k pull-ups
# Results: out/summary.txt (committed). Needs ngspice 42 and Python 3.11+ (stdlib only).
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out
command -v ngspice >/dev/null || { echo "ngspice not found" >&2; exit 1; }
python3 -I gate09.py > out/sim_d2.txt
python3 -I gate09.py max > out/sim_d2_max.txt
python3 -I gate09.py max r100 > out/sim_d2_max_r100.txt
JOBS=${JOBS:-6} python3 -I cases_k29.py > out/sim_d1.log 2>&1
{
  echo "# WP-D revision 0.5 simulation summary, run $(date -u +%F) on $(ngspice -v 2>/dev/null | grep -o 'ngspice-[0-9]*' | head -1)"
  echo "# specs/12 sha256 $(sha256sum ../../specs/12_bridge_logic.toml | cut -c1-12), specs/09 sha256 $(sha256sum ../../specs/09_interlock.toml | cut -c1-12)"
  echo "# NOT FOR CONSTRUCTION - unreviewed design. [SIM] behavioural models (see notes.md); nothing measured."
  echo "## SIM-D1 sheet 12 as drawn (K-29 lockouts)"; cat out/sim_d1.txt
  echo "## SIM-D2 sheet 09 SW2a gate and U944 readbacks, every single fault (estimated leakage, 47 k pull-ups on 04 as drawn by WP-B)"; cat out/sim_d2.txt
  echo "## SIM-D2 with datasheet-maximum leakage (47 k pull-ups on 04, as drawn)"; cat out/sim_d2_max.txt
  echo "## SIM-D2 with datasheet-maximum leakage and the change order's 100 k pull-ups (shows why 47 k)"; cat out/sim_d2_max_r100.txt
} > out/summary.txt
rm -rf out/cases out/sim_d1.log out/sim_d1.txt out/sim_d2.txt out/sim_d2_max.txt out/sim_d2_max_r100.txt out/sim_d1_partial.txt
echo "done: out/summary.txt"
