# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# SIM-F5 driver (rev5-changes F5-1): static voltage sharing of discharge stack A of sheet 11 AS DRAWN with the six
# gate-steering diodes changed from GP02-40 to Yangjie R4000. Template: ../rev4-wpf/stack_static_f1.cir (the rev 0.4
# as-drawn stack; sheet 11 changes nothing else in rev 0.5), with the steering diodes D1127-D1129 replaced by the
# R4K / R4KMAX models of r4000.lib (forward curve from the R4000 Fig. 3; leakage ilk per case).
# Writes out/f5cases/<label>.cir (every parameter literal), runs ngspice in parallel, prints the F1 lines with the
# worst device voltage, the rating margin, a temperature proof and operating-point fallbacks.
# Corners (as ../rev4-wpf/f1_cases.py): cold -20 C (cut-off x 0.89, device leakage 262 M, rating 1,666 V), hot 70 C
# (x 1.11, 17.7 M, 1,700 V). 100 C [EST, outside the -20..70 C range]: cut-off x 1.18 (Fig. 12 trend extended),
# device leakage 7.2 M (the -20..70 C trend, x 2 per 23 K, extended), rating 1,700 V (VDSX specified 25-150 C).
# Run from this folder: python3 -I f5_cases.py [jobs]
import os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
here = os.path.dirname(os.path.abspath(__file__))
os.chdir(here)
os.makedirs('out/f5cases', exist_ok=True)
jobs = int(sys.argv[1]) if len(sys.argv) > 1 else 6
src = os.path.join(here, '..', 'rev4-wpf', 'stack_static_f1.cir')
tmpl = open(src).read()
COLD = dict(tc=-20, p='tf=0.89 leakt=262meg', rating=1666)
HOT = dict(tc=70, p='tf=1.11 leakt=17.7meg', rating=1700)
T100 = dict(tc=100, p='tf=1.18 leakt=7.2meg', rating=1700)
faults = [('nofault', ''), ('Q2short', 'sh2=1'), ('Q3short', 'sh3=1'), ('Q4short', 'sh4=1')]
cases = []
def add(label, corner, params, model='R4K'):
    cases.append((label, corner, params, model))
# 1. identity check: the rev 0.4 GP02-40 (GPL) model at 50 uA hot must give the rev 0.4 figures (1,278 V Q2 short)
for fn, fp in faults:
    add(f'F5_hot_GPL_ilk50u_{fn}', HOT, f'ilk=50u itvs=0 nclamp=2 {fp}', 'GPL')
# 2. R4000 at 70 C: 50 uA = the maker's 100 C figure used as a 70 C bound (conservative); 6 uA = [EST] 70 C maximum
#    (50 uA scaled by the typical curve's 100 C -> 70 C ratio, ~1/8); 0.3 uA = typical (Fig. 4 interpolated)
for ilk in ('0.3u', '6u', '50u'):
    for fn, fp in faults:
        add(f'F5_hot_R4K_ilk{ilk}_{fn}', HOT, f'ilk={ilk} itvs=0 nclamp=2 {fp}')
# 3. R4000 forward at the table maximum (5 V at 0.2 A), 50 uA, hot
for fn, fp in faults:
    add(f'F5_hot_R4KMAX_ilk50u_{fn}', HOT, f'ilk=50u itvs=0 nclamp=2 {fp}', 'R4KMAX')
# 4. cold: 5 uA (the 25 C maximum at full voltage; colder is lower)
for fn, fp in faults:
    add(f'F5_cold_R4K_ilk5u_{fn}', COLD, f'ilk=5u itvs=0 nclamp=2 {fp}')
# 5. 100 C [EST device data]: 50 uA = the maker's figure at that temperature
for fn, fp in faults:
    add(f'F5_100C_R4K_ilk50u_{fn}', T100, f'ilk=50u itvs=0 nclamp=2 {fp}')
# 6. with the clamp-leakage requirement of rev 0.4 (2 uA per clamp, hot) on top of 50 uA
for fn, fp in faults[:2]:
    add(f'F5_hot_R4K_ilk50u_tvs2u_{fn}', HOT, f'ilk=50u itvs=2u nclamp=2 {fp}')
def run(case):
    label, c, params, model = case
    f = f'out/f5cases/{label}.cir'
    s = tmpl.replace('CASE_PARAMS', f'.param {c["p"]} {params}').replace('CASE_LABEL', label)
    s = s.replace('CASE_TEMP', str(c['tc'])).replace('CASE_VCAP', '2200')
    s = s.replace('.include ../', f'.include {here}/../')
    s = s.replace('.param vcap=2200', f'.include {here}/r4000.lib\n.param vcap=2200', 1)
    if model != 'GPL':
        s, n = re.subn(r'^(XD11(27|28|29) \S+ \S+) GPL ', rf'\1 {model} ', s, flags=re.M)
        assert n == 3, n
    open(f, 'w').write(s)
    r = subprocess.run(['ngspice', '-b', f], capture_output=True, text=True)
    log = r.stdout + r.stderr
    open(f + '.log', 'w').write(log)
    line = next((l for l in log.splitlines() if l.startswith('F1 ')), None)
    fb = len(re.findall(r'transient op|gmin stepping failed|source stepping failed|singular', log, re.I))
    if not line:
        return f'FAILED {label} (no result; see {f}.log)'
    m = re.search(r'device V bottom\.\.top = (\S+) (\S+) (\S+) (\S+)', line)
    v = [float(x) for x in m.groups()]
    w = max(v)
    probe = float(re.search(r'probe_BAT54=(\S+)', line).group(1))
    exp = 0.326 - 0.00136 * (c['tc'] - 25)
    tok = 'ok' if abs(probe - exp) < 0.01 else f'CHECK probe {probe:.3f} vs {exp:.3f}'
    return (f'{line} | worst={w:.0f} V margin={1 - w / c["rating"]:.2f} (rating {c["rating"]} V) | model {model} | '
            f'temp {tok} | op_fallback_lines={fb}  [params: {c["p"]} {params}]')
with ThreadPoolExecutor(jobs) as ex:
    for out in ex.map(run, cases):
        print(out, flush=True)
