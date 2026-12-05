# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# Writes out/summary.txt from the result files of run.sh: date, git commit, a hash of every netlist and script in
# this folder, the key figures (worst cases picked by this script, with the case that gave each), then every result
# line. Run from this folder: python3 -I summarise.py
import datetime, glob, hashlib, os, re, subprocess
os.chdir(os.path.dirname(os.path.abspath(__file__)))
def sh(*a):
    try: return subprocess.run(a, capture_output=True, text=True).stdout.strip()
    except Exception: return '?'
h = hashlib.sha256()
for f in sorted(glob.glob('*.cir') + glob.glob('*.sh') + glob.glob('*.py') + ['../charger-storage/models/datasheet_models.lib', '../rev3-wpf/models/wpf_models.lib', '../../specs/11_hv_storage.toml']):
    h.update(f.encode()); h.update(open(f, 'rb').read())
print('NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.')
print(f'sim/rev4-wpf summary, written {datetime.datetime.now().isoformat(timespec="seconds")}, ngspice: {sh("ngspice", "-v").splitlines()[1] if sh("ngspice","-v") else "?"}')
print(f'git commit (worktree HEAD): {sh("git", "rev-parse", "--short", "HEAD")}; sha256 of netlists, scripts, models and specs/11_hv_storage.toml: {h.hexdigest()[:16]}')
def num(line, key):
    m = re.search(re.escape(key) + r'=(-?[0-9.e+-]+)', line)
    return float(m.group(1)) if m else None
def rows(n):
    p = f'out/{n}.txt'
    return open(p).read().splitlines() if os.path.exists(p) else []
void = [l for n in ('hold', 'release', 'other', 'faults') for l in rows(n) if re.search('ABORTED|FAILED|NOT APPLIED', l)]
print(f'void results: {len(void)}')
for l in void: print('  ', l[:200])
print('BEFORE R990 (translator straight into R1133; sheet 09 without R990/R991): the KEY lines below up to the AFTER block')
H = [l for l in rows('hold') if l.startswith('WPF H_') and 'cliff' not in l]
if H:
    w = max(H, key=lambda l: num(l, 'worst'))
    print(f'KEY hold, worst gate over the corners: {num(w, "worst"):.2f} V ({w.split("|")[0][4:].strip()})')
    t = max(H, key=lambda l: num(l, 'held_steady_after_ms'))
    print(f'KEY time to steady "held" from cold power-up, worst: {num(t, "held_steady_after_ms"):.1f} ms ({t.split("|")[0][4:].strip()})')
    g = max(H, key=lambda l: num(l, 'HELD_N max') or 0)
    hm = max(max(num(l, 's1'), num(l, 's2')) for l in H)
    print(f'KEY highest HELD_N while held: {hm:.2f} V; 1 ms gap: highest HELD_N {max(num(l, "1ms_gap: HELD_N max") for l in H):.2f} V')
    ip = max(H, key=lambda l: num(l, 'peak'))
    print(f'KEY translator output current: peak {num(ip, "peak")*1e3:.1f} mA ({ip.split("|")[0][4:].strip()}); highest average {max(num(l, "avg") for l in H)*1e3:.1f} mA')
R = [l for l in rows('release') if l.startswith('WPF')]
for key, pat in (('stopped LOW', 'm1_'), ('stopped HIGH', 'm2_'), ('5V0_SYS lost (from the start of its fall)', 'm3_'), ('controller rail lost', 'm4_')):
    sel = [l for l in R if pat in l]
    if sel:
        w = max(sel, key=lambda l: (num(l, 'conducting_ms') if num(l, 'conducting_ms') >= 0 else 1e9))
        nh = [num(l, 'not_held_ms') for l in sel]
        print(f'KEY release, {key}: conducting worst {num(w, "conducting_ms"):.1f} ms ({w.split("|")[0][4:].strip()}); "not held" worst {max(nh):.1f} ms; never released in {sum(1 for l in sel if num(l, "conducting_ms") < 0)} of {len(sel)}')
F = [l for l in rows('stack_static_f1') if l.startswith('F1 ')]
def fw(l): return float(re.search(r'worst=(\d+)', l).group(1))
for name, pat in (('steering-diode leakage 0-50 uA, clamps without extra leakage', r'F1_(cold|hot)_ilk'),
                  ('one device shorted, two clamps per gate, clamp leakage 1 uA each, hot', r'F1_hot_tvs1u_n2_.*short'),
                  ('one device shorted, two clamps per gate, clamp leakage 3 uA each, hot', r'F1_hot_tvs3u_n2_.*short'),
                  ('one device shorted, two clamps per gate, clamp leakage 10 uA each, hot', r'F1_hot_tvs10u_n2_.*short'),
                  ('one device shorted, ONE clamp per gate (rev 0.3), clamp leakage 10 uA, hot', r'F1_hot_tvs10u_n1_.*short')):
    sel = [l for l in F if re.search(pat, l)]
    if sel:
        w = max(sel, key=fw)
        print(f'KEY SIM-F1 {name}: worst device {fw(w):.0f} V ({w.split("|")[0][3:].strip()}; {re.search(r"margin=\S+", w).group(0)})')
K = [l for l in rows('r990') if l.startswith('WPF')]
if K:
    print('AFTER R990 = 15 ohm (sheet 09 R990/R991 in series; out/r990.txt):')
    KH = [l for l in K if l.startswith('WPF K_H_') and '2.0k' not in l and 'duty40' not in l]
    w = max(KH, key=lambda l: num(l, 'worst'))
    print(f'KEY-R990 hold, worst gate (clock 4.0-5.5 V, 1.35-1.65 kHz): {num(w, "worst"):.2f} V ({w.split("|")[0][4:].strip()})')
    for v in ('4.75V', '4.9V'):
        sel = [l for l in KH if f'_{v}_' in l]
        w = max(sel, key=lambda l: num(l, 'worst'))
        print(f'KEY-R990 hold at {v}: worst {num(w, "worst"):.2f} V ({w.split("|")[0][4:].strip()}); margin over 6.35 V {abs(num(w, "worst")) - 6.35:.2f} V')
    for l in K:
        if l.startswith('WPF K_L_cold'):
            print(f'KEY-R990 lock-out scan {l.split("|")[0][4:].strip()}: gate {num(l, "worst"):.2f} V, held after {num(l, "held_steady_after_ms"):.1f} ms')
    t = max(KH, key=lambda l: num(l, 'held_steady_after_ms'))
    print(f'KEY-R990 time to held from cold (1.35-1.65 kHz, 50 % duty): {num(t, "held_steady_after_ms"):.1f} ms ({t.split("|")[0][4:].strip()})')
    for key, pat in (('stopped LOW', 'm1_'), ('stopped HIGH', 'm2_'), ('5V0_SYS lost', 'm3_'), ('controller rail lost', 'm4_')):
        sel = [l for l in K if l.startswith('WPF K_R_') and pat in l]
        w = max(sel, key=lambda l: num(l, 'conducting_ms'))
        print(f'KEY-R990 release {key}: conducting worst {num(w, "conducting_ms"):.1f} ms ({w.split("|")[0][4:].strip()}); never released {sum(1 for l in sel if num(l, "conducting_ms") < 0)} of {len(sel)}')
    ip = max(K, key=lambda l: num(l, 'peak'))
    print(f'KEY-R990 translator peak current: {num(ip, "peak")*1e3:.1f} mA ({ip.split("|")[0][4:].strip()})')
for n, title in (('r990', 'AFTER R990 (15 ohm): hold, lock-out scan, release, worst W-4/W-5 faults, OVP force'), ('hold', 'BEFORE R990 - SIM-D3 hold'), ('release', 'BEFORE R990 - SIM-D3 release'), ('other', 'BEFORE R990 - OVP force, 5V0_SYS sag, F-2 clamps, R1133 option'), ('faults', 'BEFORE R990 - single faults of new / changed parts')):
    print(f'\n== {title} (out/{n}.txt)')
    for l in rows(n): print(l)
print('\n== held thresholds (out/held_margin.txt)')
for l in rows('held_margin'): print(l)
print('\n== SIM-F1 static sharing (out/stack_static_f1.txt)')
for l in rows('stack_static_f1'): print(l)
print('\n== standing load (out/standing.txt)')
for l in rows('standing'): print(l)
