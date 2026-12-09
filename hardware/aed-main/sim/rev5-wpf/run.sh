#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-F revision 0.5 check of sheet 11 as drawn (F5-1: steering diodes D1127-D1132 GP02-40 -> Yangjie R4000):
#   r4000.lib         R4000 model (forward fit to the maker's Fig. 3; leakage per case)
#   f5_cases.py       SIM-F5 static sharing (template ../rev4-wpf/stack_static_f1.cir), 70 C, -20 C, 100 C [EST]
#   f5_discharge.py   sensitivity: emptying the capacitor with the R4000's higher forward drop (../rev3-wpf/discharge_wpf.cir)
# The hold level and the "held" sensor margins are not re-run: the steering diodes are not in those circuits
# (they connect only HV_x_GFn and HV_x_Gn, n = 2..4; the hold and sensors are on STKx_G) - see notes.md.
# Writes out/sim_f5.txt, out/f5_discharge.txt and out/summary.txt.
set -u
cd "$(dirname "$0")"
mkdir -p out
command -v ngspice >/dev/null || { echo "ngspice not found" >&2; exit 1; }
python3 -I f5_cases.py "${1:-6}" > out/sim_f5.txt 2>&1
python3 -I f5_discharge.py > out/f5_discharge.txt 2>&1
{
  echo "# WP-F rev 0.5 SIM-F5 results, $(ngspice -v 2>/dev/null | grep -o 'ngspice-[0-9]*' | head -1), run $(date -u +%F)"
  for f in r4000.lib f5_cases.py f5_discharge.py ../rev4-wpf/stack_static_f1.cir ../rev3-wpf/discharge_wpf.cir ../rev3-wpf/stack_drawn.inc; do
    echo "# $f sha256 $(sha256sum "$f" | cut -c1-12)"; done
  echo "# NOT FOR CONSTRUCTION — unreviewed design. [SIM] = ngspice with hand-built models (see notes.md)."
  echo "== static sharing at 2,200 V: device volts bottom..top, worst, rating margin"
  sed -E 's/^F1 (\S+).*device V bottom..top = ([^|]+)\|.*worst=(\S+ V) margin=(\S+) \(rating (\S+) V\).*temp (.+) \| op_fallback_lines=([0-9]+).*/\1 | \2| worst \3 margin \4 of \5 V | temp \6 | op fallbacks \7/' out/sim_f5.txt
  echo "== discharge with the R4000 forward drop at its table maximum (R4KMAX) against the GP02-40 model (GPL)"
  grep -E '^(DUMP|   \()' out/f5_discharge.txt
} > out/summary.txt
cat out/summary.txt
