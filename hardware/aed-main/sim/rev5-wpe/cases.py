# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# SIM-E5 driver: writes one copy of stop_powerup.cir per case (out/cases/<label>.cir, every parameter written
# literally), runs ngspice on each in parallel and prints the RESULT lines, flagging operating-point fallbacks and
# runs that stopped early. Run from this folder: python3 -I cases.py [jobs]
import os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
here = os.path.dirname(os.path.abspath(__file__))
os.chdir(here)
os.makedirs('out/cases', exist_ok=True)
jobs = int(sys.argv[1]) if len(sys.argv) > 1 else 6
tmpl = open('stop_powerup.cir').read()
cases = []
for tr, trn in (('1m', '1ms'), ('2.35m', '2.35ms_drawn_soft_start'), ('20m', '20ms')):
    tend = {'1m': 0.03, '2.35m': 0.03, '20m': 0.05}[tr]
    for mode, mn, volts in ((0, 'adult', (0, 1000, 2000)), (1, 'child', (0, 1000, 1200, 2000))):
        for v0 in volts:
            for init, inn in ((1, 'CHG_VS_unpowered_value'), (0, 'CHG_VS_from_0V')):
                if v0 == 0 and init == 0:
                    continue
                cases.append((f'{mn}_{v0}V_ramp{trn}_{inn}', f'mode={mode} v0={v0} init={init} tr={tr} tend={tend}', tend))
# sensitivity: power-on time 10 x the typical 30 us
for v0 in (1200, 2000):
    cases.append((f'child_{v0}V_ramp1ms_CHG_VS_from_0V_pon300us', f'mode=1 v0={v0} init=0 tr=1m tpon=300u tend=0.03', 0.03))
def run(case):
    label, params, tend = case
    f = f'out/cases/{label}.cir'
    s = tmpl.replace('CASE_PARAMS', f'.param {params}').replace('CASE_LABEL', label).replace('CASE_TEND', str(tend))
    open(f, 'w').write(s)
    r = subprocess.run(['ngspice', '-b', f], capture_output=True, text=True)
    log = r.stdout + r.stderr
    open(f + '.log', 'w').write(log)
    line = next((l for l in log.splitlines() if l.startswith('RESULT')), None)
    fb = len(re.findall(r'transient op|gmin stepping failed|source stepping failed|singular|timestep too small', log, re.I))
    if not line:
        return f'FAILED {label} (no result; see {f}.log)'
    m = re.search(r'ran to (\S+) s', line)
    if m and float(m.group(1)) < tend * 0.999:
        line += ' | RUN STOPPED EARLY - void'
    return f'{line} | op_fallback_lines={fb} [params: {params}]'
with ThreadPoolExecutor(jobs) as ex:
    for out in ex.map(run, cases):
        print(out, flush=True)
