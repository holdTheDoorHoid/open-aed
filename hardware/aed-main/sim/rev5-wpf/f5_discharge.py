# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# SIM-F5 part 2 (sensitivity, not ordered): does the R4000's higher forward drop (Fig. 3: 2.9 V at 10 mA against
# ~1.5 V for the GP02-40 model) change the emptying of the capacitor through a discharge path? The upper gates are
# pulled up from their taps THROUGH the steering diodes when the path is released.
# Re-runs ../rev3-wpf/discharge_wpf.cir (cases 1 one path nominal, 3 one path fastest hot 50 uA, 8 device 2 shorted)
# with ../rev3-wpf/stack_drawn.inc, once with the GP02-40 model (GPL, as in rev 0.3/0.4) and once with the R4000
# forward at its table maximum (R4KMAX, r4000.lib). Note: stack_drawn.inc is the rev-0.3 stack (one gate clamp per
# device); the second clamp of rev 0.4 does not take part in the forward path, so the comparison GPL vs R4K stands.
# Run from this folder: python3 -I f5_discharge.py
import os, re, subprocess
from concurrent.futures import ThreadPoolExecutor
here = os.path.dirname(os.path.abspath(__file__))
os.chdir(here)
os.makedirs('out/f5dump', exist_ok=True)
r3 = os.path.normpath(os.path.join(here, '..', 'rev3-wpf'))
cir = open(os.path.join(r3, 'discharge_wpf.cir')).read()
inc = open(os.path.join(r3, 'stack_drawn.inc')).read()
def run(model, case):
    tag = f'{model}_case{case}'
    s_inc = inc if model == 'GPL' else re.sub(r'^(XD11(27|28|29) \S+ \S+) GPL ', rf'\1 {model} ', inc, flags=re.M)
    if model != 'GPL':
        assert s_inc.count(f' {model} ') == 3
    open(f'out/f5dump/stack_{tag}.inc', 'w').write(s_inc)
    s = cir.replace('.include ../charger-storage/', f'.include {r3}/../charger-storage/')
    s = s.replace('.include models/wpf_models.lib', f'.include {r3}/models/wpf_models.lib\n.include {here}/r4000.lib')
    s = s.replace('.include stack_drawn.inc', f'.include {here}/out/f5dump/stack_{tag}.inc')
    s = re.sub(r'^foreach cs .*$', f'foreach cs {case}', s, flags=re.M)
    s = s.replace('echo "DUMP $nm', f'echo "DUMP {model} $nm').replace('echo "PULSE $nm', f'echo "PULSE {model} $nm')
    f = f'out/f5dump/{tag}.cir'
    open(f, 'w').write(s)
    r = subprocess.run(['ngspice', '-b', f], capture_output=True, text=True)
    log = r.stdout + r.stderr
    open(f + '.log', 'w').write(log)
    lines = [l for l in log.splitlines() if l.startswith(('DUMP', 'PULSE'))]
    fb = len(re.findall(r'transient op|gmin stepping failed|source stepping failed|singular|timestep too small', log, re.I))
    return '\n'.join(lines or [f'FAILED {tag}']) + f'\n   ({tag}: op/timestep warnings {fb})'
jobs = [(m, c) for c in (1, 3, 8) for m in ('GPL', 'R4KMAX')]
with ThreadPoolExecutor(6) as ex:
    for out in ex.map(lambda a: run(*a), jobs):
        print(out, flush=True)
