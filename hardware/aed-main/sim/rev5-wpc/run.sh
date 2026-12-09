#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-C revision 0.5 check of sheet 08 as drawn (a few seconds):
#   cvk_powerup.cir  SIM-C5 template: CHILD_V_OK while 3V3_SUP rises with the capacitor above the child ceiling
#   cases.py         writes and runs the cases (out/cases/), prints one RESULT line each
# Writes out/sim_c5.txt and out/summary.txt (dated, with the sha256 of every input).
set -u
cd "$(dirname "$0")"
mkdir -p out
command -v ngspice >/dev/null || { echo "ngspice not found" >&2; exit 1; }
python3 -I cases.py "${1:-6}" > out/sim_c5.txt 2>&1
{
  echo "# WP-C rev 0.5 SIM-C5 results, $(ngspice -v 2>/dev/null | grep -o 'ngspice-[0-9]*' | head -1), run $(date -u +%F)"
  for f in cvk_powerup.cir cases.py; do echo "# $f sha256 $(sha256sum "$f" | cut -c1-12)"; done
  echo "# NOT FOR CONSTRUCTION — unreviewed design. [SIM] = ngspice with hand-built models (see notes.md)."
  echo "# Columns: case | time CHILD_V_OK last read OK after 3V3_SUP passed 1.65 V | after 3V3_SUP up (3.135 V)"
  python3 -I - <<'EOF'
import re
for l in open('out/sim_c5.txt'):
    if not l.startswith('RESULT'):
        print('!! ' + l.rstrip()); continue
    lab = l.split('|')[0].replace('RESULT SIM-C5 ', '').strip()
    a = re.search(r'= (\S+) s after 3V3_SUP passed', l); b = re.search(r'= (\S+) s after 3V3_SUP up', l)
    fb = re.search(r'op_fallback_lines=(\d+)', l).group(1)
    tp = re.search(r'temp=(\S+)', l).group(1)
    if a and b and a.group(1) and b.group(1):
        print(f'{lab:52s} | {float(a.group(1))*1e3:6.2f} ms | {float(b.group(1))*1e3:6.2f} ms | T={tp} C | op fallbacks {fb}')
    else:
        print(f'{lab:52s} | never fell (reads OK throughout, as it should below the ceiling) | T={tp} C | op fallbacks {fb}')
EOF
} > out/summary.txt
cat out/summary.txt
