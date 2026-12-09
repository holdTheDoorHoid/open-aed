# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# SIM-C5 driver: writes one copy of cvk_powerup.cir per case (out/cases/<label>.cir, every parameter written
# literally), runs ngspice on each in parallel and prints the RESULT lines, flagging operating-point fallbacks.
# Run from this folder: python3 -I cases.py [jobs]
import os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
here = os.path.dirname(os.path.abspath(__file__))
os.chdir(here)
os.makedirs('out/cases', exist_ok=True)
jobs = int(sys.argv[1]) if len(sys.argv) > 1 else 6
tmpl = open('cvk_powerup.cir').read()
# HIGH corner = ceiling as high as the tolerances allow at 25 C (cvk_gate.cir part A "HIGH_corner" without TCs):
# CVK_REF high, tap low -> longest window. Ceiling there about 1,265 V.
HIGH = 'evr=0.00157 e821=-0.0015 e822=0.0015 vos=-0.002 es=0.0045'
cases = []
for vcap in (1270, 1300, 1600, 2000, 2140):
    for tr, trn in (('0.1m', '0.1ms'), ('5m', '5ms')):
        cases.append((f'nominal_{vcap}V_ramp{trn}', f'vcap={vcap} tr={tr}', 0.8))
        cases.append((f'HIGHcorner_{vcap}V_ramp{trn}', f'vcap={vcap} tr={tr} {HIGH}', 0.8))
# sensitivity: without the input clamp (C801 already at the tap voltage), as DA5 assumed
for vcap in (1300, 2140):
    cases.append((f'nominal_{vcap}V_ramp0.1ms_noclamp', f'vcap={vcap} tr=0.1m clamp=0', 0.8))
# sensitivity: a power-on time 10x the typical 30 us; a 1.6 V read threshold (as rev 0.4 SIM-C3)
for vcap in (1300, 2140):
    cases.append((f'nominal_{vcap}V_ramp0.1ms_pon300us', f'vcap={vcap} tr=0.1m tpon=300u', 0.8))
    cases.append((f'nominal_{vcap}V_ramp0.1ms_vth1.6', f'vcap={vcap} tr=0.1m', 1.6))
# margin sweep: capacitor a little above that unit's own ceiling (1,251.2 V nominal, 1,262.7 V HIGH corner, CALC)
for d in (2, 5, 10):
    cases.append((f'nominal_ceiling+{d}V_ramp0.1ms', f'vcap={1251.2 + d} tr=0.1m', 0.8))
    cases.append((f'HIGHcorner_ceiling+{d}V_ramp0.1ms', f'vcap={1262.7 + d} tr=0.1m {HIGH}', 0.8))
# control: capacitor just below the ceiling must read OK for good (no crossing after the forced period)
cases.append(('nominal_1200V_ramp0.1ms_control_below_ceiling', 'vcap=1200 tr=0.1m', 0.8))
def run(case):
    label, params, vth = case
    f = f'out/cases/{label}.cir'
    s = tmpl.replace('CASE_PARAMS', f'.param {params}').replace('CASE_LABEL', label).replace('CASE_VTH', str(vth))
    open(f, 'w').write(s)
    r = subprocess.run(['ngspice', '-b', f], capture_output=True, text=True)
    log = r.stdout + r.stderr
    open(f + '.log', 'w').write(log)
    line = next((l for l in log.splitlines() if l.startswith('RESULT')), None)
    fb = len(re.findall(r'transient op|gmin stepping failed|source stepping failed|singular|timestep too small', log, re.I))
    if not line:
        return f'FAILED {label} (no result; see {f}.log)'
    if 'lastok' in log and re.search(r'lastok.*(failed|out of interval)', log, re.I):
        line += ' | NOTE: no fall of CHILD_V_OK found (it never read "not OK")'
    return f'{line} | op_fallback_lines={fb} [params: {params}]'
with ThreadPoolExecutor(jobs) as ex:
    for out in ex.map(run, cases):
        print(out, flush=True)
