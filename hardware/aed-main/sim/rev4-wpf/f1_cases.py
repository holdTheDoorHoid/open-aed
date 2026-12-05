# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# SIM-F1 driver: writes one copy of stack_static_f1.cir per case (out/f1cases/<label>.cir, every parameter written
# literally: ../rev3-wpf notes pitfall 3), runs ngspice on each, and prints the F1 result lines with the case's
# parameters, a rating margin, and a flag for any operating-point fallback in that run's log.
# Run from this folder: python3 -I f1_cases.py [jobs]
import os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
here = os.path.dirname(os.path.abspath(__file__))
os.chdir(here)
os.makedirs('out/f1cases', exist_ok=True)
jobs = int(sys.argv[1]) if len(sys.argv) > 1 else 4
tmpl = open('stack_static_f1.cir').read()
COLD = dict(tc=-20, p='tf=0.89 leakt=262meg', rating=1666)
HOT = dict(tc=70, p='tf=1.11 leakt=17.7meg', rating=1700)
cases = []
def add(label, corner, params, vcap=2200):
    cases.append((label, corner, params, vcap))
faults = [('nofault', ''), ('Q2short', 'sh2=1'), ('Q3short', 'sh3=1'), ('Q4short', 'sh4=1')]
# 1. steering-diode leakage sweep, clamps without extra leakage (comparable with rev3-wpf R3.2)
for cn, c in (('cold', COLD), ('hot', HOT)):
    for ilk in ('0', '5u', '10u', '20u', '50u'):
        for fn, fp in faults:
            add(f'F1_{cn}_ilk{ilk}_{fn}', c, f'ilk={ilk} itvs=0 nclamp=2 {fp}')
# 2. clamp leakage (two clamps per gate, F-2) against one clamp, hot
for itvs in ('0.1u', '1u', '2u', '3u', '5u', '10u'):
    for nc in (1, 2):
        for ilk in ('5u', '50u'):
            for fn, fp in faults[:2]:
                add(f'F1_hot_tvs{itvs}_n{nc}_ilk{ilk}_{fn}', HOT, f'ilk={ilk} itvs={itvs} nclamp={nc} {fp}')
# 3. strongest rev-0.4 hold on the bottom gate
for fn, fp in faults:
    add(f'F1_hot_vhold10.6_ilk50u_{fn}', HOT, f'ilk=50u vhold=10.6 {fp}')
# 4. one steering diode at the full bound, the other two at 10 %
for k in (2, 3, 4):
    d = ' '.join(f'd{j}={1 if j == k else 0.1}' for j in (2, 3, 4))
    for fn, fp in faults[:2]:
        add(f'F1_hot_ilk50u_onlyD{k}_{fn}', HOT, f'ilk=50u {d} {fp}')
def run(case):
    label, c, params, vcap = case
    f = f'out/f1cases/{label}.cir'
    s = tmpl.replace('CASE_PARAMS', f'.param {c["p"]} {params}').replace('CASE_LABEL', label)
    s = s.replace('CASE_TEMP', str(c['tc'])).replace('CASE_VCAP', str(vcap))
    s = s.replace('.include ../', f'.include {here}/../')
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
    tok = 'ok' if abs(probe - exp) < 0.005 else 'TEMPERATURE NOT APPLIED - void'
    return (f'{line} | worst={w:.0f} V margin={1 - w / c["rating"]:.2f} (rating {c["rating"]} V) | temp {tok} | '
            f'op_fallback_lines={fb}  [params: {c["p"]} {params}]')
with ThreadPoolExecutor(jobs) as ex:
    for out in ex.map(run, cases):
        print(out, flush=True)
