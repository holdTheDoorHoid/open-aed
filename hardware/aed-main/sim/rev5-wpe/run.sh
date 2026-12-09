#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-E revision 0.5 check of sheet 10 as drawn (about 1-2 minutes with 8 jobs):
#   stop_powerup.cir  SIM-E5 template: the charger's own stop, VTRANS-good delay, CHARGE and the readbacks while
#                     5V0_SYS rises with the capacitor already charged
#   cases.py          writes and runs the cases (out/cases/), prints one RESULT line each
# Writes out/sim_e5.txt and out/summary.txt (dated, with the sha256 of every input).
set -u
cd "$(dirname "$0")"
mkdir -p out
command -v ngspice >/dev/null || { echo "ngspice not found" >&2; exit 1; }
python3 -I cases.py "${1:-6}" > out/sim_e5.txt 2>&1
{
  echo "# WP-E rev 0.5 SIM-E5 results, $(ngspice -v 2>/dev/null | grep -o 'ngspice-[0-9]*' | head -1), run $(date -u +%F)"
  for f in stop_powerup.cir cases.py; do echo "# $f sha256 $(sha256sum "$f" | cut -c1-12)"; done
  echo "# NOT FOR CONSTRUCTION — unreviewed design. [SIM] = ngspice with hand-built models (see notes.md). Times in ms from t = 0"
  echo "# (5V0_SYS ramp starts at 0.1 ms). G1 = CHG_G1 first high; CH03 = CHARGE first > 0.3 V (- = never);"
  echo "# EN>stop = time the LT3751 was enabled (CHARGE > 0.9 V, VCC > UVLO2) with the capacitor above the selected stop;"
  echo "# RB_A / RB_C = time CHG_STOP_A_N / _C_N read 'not stopped' with the capacitor above that stop; Vpk = capacitor peak."
  python3 -I - <<'EOF'
import re
def g(p, l):
    m = re.search(p, l)
    return m.group(1) if m and m.group(1) else None
def ms(x):
    return '-' if x is None or float(x) < 0 else f'{float(x)*1e3:.2f}'
for l in open('out/sim_e5.txt'):
    if not l.startswith('RESULT'):
        print('!! ' + l.rstrip()); continue
    lab = l.split('|')[0].replace('RESULT SIM-E5 ', '').strip()
    print(f"{lab:62s} G1 {ms(g(r'CHG_G1 first high at (\S+) s', l)):>6} | CH03 {ms(g(r'0.3 V at (\S+) s', l)):>6} | "
          f"EN>stop {ms(g(r'selected stop for (\S+) s', l)):>5} | RB_A {ms(g(r'1,955.8 V for (\S+) s', l)):>5} | "
          f"RB_C {ms(g(r'1,138.5 V for (\S+) s', l)):>5} | Vpk {float(g(r'capacitor peak (\S+) V', l)):7.1f} | "
          f"T={g(r'T=(\S+) C', l)} | fb {g(r'op_fallback_lines=(\d+)', l)}{' VOID' if 'void' in l else ''}")
EOF
} > out/summary.txt
cat out/summary.txt
