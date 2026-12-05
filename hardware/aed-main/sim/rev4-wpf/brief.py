# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# Prints a short table of hold_wpf result files (one line per case). Run: python3 -I brief.py out/<name>.txt ...
import re, sys
def g(l, k):
    m = re.search(re.escape(k) + r'=(-?[0-9.e+-]+)', l)
    return m.group(1)[:6] if m else '?'
for f in sys.argv[1:]:
    for l in open(f):
        lab = l.split('|')[0][4:].strip()
        print(f"{lab:44s} mode={g(l, 'mode')} hold={g(l, 'worst')} held_ms={g(l, 'held_steady_after_ms')} "
              f"HELD_N={g(l, 's1')}/{g(l, 's2')} gap={g(l, '1ms_gap: HELD_N max')} Ipk={g(l, 'peak')} "
              f"cond_ms={g(l, 'conducting_ms')} notheld_ms={g(l, 'not_held_ms')} gate_end={g(l, 'gate_at_end')}")
