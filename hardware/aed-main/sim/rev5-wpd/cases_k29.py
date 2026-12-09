"""cases_k29.py - WP-D SIM-DA1 re-run: sheet 12 AS DRAWN in revision 0.5 (K-3 by the K-29 form: both leg lockouts
lengthened, R1254/R1256 33.2 k 0.1 % thin film, C1232/C1234 1.5 nF C0G +-2 %).

NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
SPDX-License-Identifier: CERN-OHL-S-2.0

WP-D, revision 0.5 (9 December 2026). Bench, models and netlist generator copied from ../rev5-da (the design
authority's SIM-DA1, itself WP-D's rev 0.4 SIM-D1): every part of specs/12_bridge_logic.toml is generated from its pin
table by gen12.py, so the run is the sheet exactly as drawn (no appended rows, no probe parts). Additions here: 'tslb'
(QLB fails short at a given time: the same-side double fault at the phase-2 lead).

Corners (as DA5 / rev 0.4 WP-D, but with the DRAWN resistor): the behavioural gates have no temperature term, so each
corner moves the lockout R and C by tolerance + TCR + life and the Schmitt thresholds to the data sheet's narrow or wide
corner (SCES351Y 3.0 V row: VT+ 0.487 / 0.64, VT- 0.438 / 0.297 x VCC), and sets the simulator temperature after
`reset` (printed back as TEMP_PROOF, BAS116 forward voltage).
  R1254/R1256 thin film 0.1 % + 25 ppm/K x 45 K + 0.1 % life = +-0.31 %   (DA5 used thick film +-1.95 %: pessimistic)
  C1232/C1234 C0G +-2 % + 30 ppm/K x 45 K = +-2.2 %
Usage: JOBS=n python3 -I cases_k29.py [substring ...]  -> out/sim_d1.txt
"""
import datetime, hashlib, os, sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from sim12 import BASE, SPEC, W, run, OUT, CASES  # noqa: E402


def C(**kw):
    c = dict(BASE)
    c.update(kw)
    return c


EARLY = dict(temp=-20, ftp=0.487, ftm=0.438, mult={'R1254': 0.9969, 'R1256': 0.9969, 'C1232': 0.978, 'C1234': 0.978})
LATE = dict(temp=70, ftp=0.64, ftm=0.297, mult={'R1254': 1.0031, 'R1256': 1.0031, 'C1232': 1.022, 'C1234': 1.022})
NOM = dict(temp=27)
CORNER = {'m20C': EARLY, '27C': NOM, '70C': LATE}
FAST_DEAD = {'IDLE_FAST_N': 3.3}                    # fast idle comparator stuck at 'no current'
TSLA = BASE['tlb'] + BASE['t1'] + 5e-6               # QLA fails short 5 us after phase 1 ends (in the gap)
TSLB = BASE['tlb'] + 5.00037e-3                       # QLB fails short in the middle of phase 1 (off-grid instant)
REQ = 36e-6                                          # idle_clear_requirement (contract issue 6)


def corner(name, extra_mult=None, **kw):
    base = dict(CORNER[name])
    m = dict(base.get('mult', {}))
    m.update(extra_mult or {})
    base['mult'] = m
    base.update(kw)
    return C(**base)


CASES_K29 = {}
# 1. lockout band and both phases, default detectors (3 us slow, 0 fast)
for k in CORNER:
    CASES_K29[f'L_{k}_band'] = corner(k)
# 2. both detectors clearing at the requirement (36 us) and just past it, at each corner
for k, past in (('m20C', (38e-6, 40e-6, 42e-6)), ('27C', (40e-6, 45e-6, 48e-6)), ('70C', (45e-6, 60e-6, 64e-6))):
    CASES_K29[f'Q_{k}_both36'] = corner(k, dslow=REQ, dfast=REQ)
    for d in past:
        CASES_K29[f'Q_{k}_both{d * 1e6:.0f}'] = corner(k, dslow=d, dfast=d)
# one detector alone just past the requirement at the cold corner (the other at its default)
CASES_K29['Q_m20C_slow40_only'] = corner('m20C', dslow=40e-6)
CASES_K29['Q_m20C_fast40_only'] = corner('m20C', dfast=40e-6)
# 3. single faults of the four timing parts, at the cold and hot corners
for k in ('m20C', '70C'):
    for ref, leg in (('R1254', 'A'), ('R1256', 'B')):
        CASES_K29[f'F_{k}_{ref}_open'] = corner(k, {ref: 1e6})
        CASES_K29[f'F_{k}_{ref}_short'] = corner(k, {ref: 1e-6})
    for ref, node in (('C1232', 'LAO_RC'), ('C1234', 'LBO_RC')):
        CASES_K29[f'F_{k}_{ref}_open'] = corner(k, {ref: 1e-6})
        CASES_K29[f'F_{k}_{ref}_short'] = corner(k, force={node: 0.0})
# 4. shorted low side at the phase-1 lead (single fault, unchanged) and the double faults at the phase-2 lead
CASES_K29['S1_27C_shorted_LB_at_lead'] = corner('27C', short_lb=1)
for k in CORNER:
    CASES_K29[f'D_{k}_fastdead_QLA_short_in_gap'] = corner(k, force=FAST_DEAD, tsla=TSLA)       # diagonal
    CASES_K29[f'S_{k}_fastdead_QLB_short_in_phase1'] = corner(k, force=FAST_DEAD, tslb=TSLB)    # same side
CASES_K29['S0_27C_QLB_short_in_phase1_fast_alive'] = corner('27C', tslb=TSLB)
# 5. timestep check: the 4 us maximum step scatters the lockout by about +-1.5 us between otherwise identical runs;
#    the band and the cold-corner edge are re-run with a 1 us maximum step
for k in CORNER:
    CASES_K29[f'T_{k}_band_fine'] = corner(k, tmax=1e-6)
for d in (36e-6, 38e-6, 40e-6):
    CASES_K29[f'T_m20C_both{d * 1e6:.0f}_fine'] = corner('m20C', dslow=d, dfast=d, tmax=1e-6)


def us(a, b):
    return 'none' if a is None or b is None else f'{(a - b) * 1e6:.2f}'


def ms(x):
    return 'none' if x is None else f'{x * 1e3:.3f}'


def delivered(w):
    t, ha, lb, hb, la, kr = w.t, w.c['g_ha'], w.c['g_lb'], w.c['g_hb'], w.c['g_la'], w.c['k_rest_n']
    p1 = p2 = 0.0
    for i in range(1, len(t)):
        dt = t[i] - t[i - 1]
        if kr[i] > 1.6:
            if ha[i] > 1.6 and lb[i] > 1.6:
                p1 += dt
            if hb[i] > 1.6 and la[i] > 1.6:
                p2 += dt
    return p1, p2


def overlap(w, hi, lo, t0):
    """time a high-side enable and the SAME-leg low-side enable are both above 1.6 V (shoot-through command)."""
    t, a, b = w.t, w.c[hi], w.c[lo]
    s = 0.0
    for i in range(1, len(t)):
        if t[i] >= t0 and a[i] > 1.6 and b[i] > 1.6:
            s += t[i] - t[i - 1]
    return s


def judge(name, c, w, log):
    r = []
    p1, p2 = delivered(w)
    act = w.first('act', 'r', 10e-3)
    flt = w.first('flt', 'r', 10e-3)
    done = w.first('done', 'r', 10e-3)
    lbf = w.first('g_lb', 'f', c['tlb'])
    laf = w.first('g_la', 'f', c['tlb'])
    r.append(f'start {ms(act)} ms; FLT {ms(flt)}; DONE {ms(done)}; delivered phase 1 {p1 * 1e3:.3f} ms '
             f'(commanded {c["t1"] * 1e3:.2f}), phase 2 {p2 * 1e3:.3f} ms (commanded {c["t2"] * 1e3:.2f}); '
             f'detectors clear in slow {c["dslow"] * 1e6:.0f} us, fast {c["dfast"] * 1e6:.0f} us')
    if lbf:
        a10 = w.first('lb_off10', 'r', lbf)
        hb = w.first('g_hb', 'r', lbf)
        p1d = w.first('p1d', 'r', lbf)
        r.append(f'after phase 1 (G_LB fell {ms(lbf)} ms): LB_OFF10 (lockout released, both idle paths armed) '
                 f'+{us(a10, lbf)} us, G_HB on +{us(hb, lbf)} us, P1D +{us(p1d, lbf)} us')
    if laf:
        a10 = w.first('la_off10', 'r', laf)
        r.append(f'after phase 2 (G_LA fell {ms(laf)} ms): LA_OFF10 +{us(a10, laf)} us, DONE +{us(done, laf)} us')
    sh_a = overlap(w, 'g_ha', 'g_la', 10e-3)
    sh_b = overlap(w, 'g_hb', 'g_lb', 10e-3)
    if sh_a or sh_b:
        r.append(f'SAME-LEG ENABLE OVERLAP: G_HA.G_LA {sh_a * 1e6:.2f} us, G_HB.G_LB {sh_b * 1e6:.2f} us')
    normal = flt is None and abs(p1 - c['t1']) < 0.05e-3 and abs(p2 - c['t2']) < 0.05e-3
    ok, expect = normal, 'both phases, no fault'
    if name.startswith(('Q_', 'T_m20C_both')) and not name.endswith(('36', '36_fine')):
        expect, ok = 'edge report (past the 36 us requirement): result recorded, no pass/fail', True
        r.append(f'EDGE: {"both phases delivered" if normal else "phase 2 lost" if p2 < 1e-4 else "other"}')
    if name.startswith('F_'):
        expect, ok = 'single fault: effect and whether a self-test sees it (see notes)', True
        eff = ('normal' if normal else 'phase 2 lost' if p1 > c['t1'] - 0.05e-3 and p2 < 1e-4 else
               'phase 1 lost' if p1 < 1e-4 else f'other (p1 {p1 * 1e3:.3f} ms, p2 {p2 * 1e3:.3f} ms)')
        r.append(f'EFFECT: {eff}; sequence ends {"as a FAULT (BR_FAULT)" if flt else "with DONE" if done else "without DONE or FLT"}'
                 f'; G_LA_I max {w.maxv("g_la", c["tlb"]):.2f} V, G_LB max {w.maxv("g_lb", c["tlb"] - 1e-4):.2f} V')
    if name.startswith('S1'):
        tf = w.first('g_ha', 'r', 10e-3)
        r.append(f'high side on {ms(tf)} ms into a shorted QLB: FLT +{us(flt, tf)} us')
        expect, ok = 'fault latch within 1 us of current', flt is not None and tf is not None and flt - tf < 2e-6
    if name.startswith(('D_', 'S_', 'S0')):
        hb = w.first('g_hb', 'r', c['tlb'])
        hbf = w.first('g_hb', 'f', hb) if hb else None
        hk = w.first('hsk_n', 'f', 10e-3)
        t_sh = c['tsla'] if name.startswith('D_') else c['tslb']
        r.append(f'switch short from {ms(t_sh)} ms; G_HB on {ms(hb)} ms ({us(hb, lbf)} us after G_LB fell), FLT '
                 f'+{us(flt, hb)} us, kill latch +{us(hk, hb)} us, G_HB off +{us(hbf, hb)} us = high side '
                 f'conducting into the short for {us(hbf, hb)} us (bench: slow detector {c["dslow"] * 1e6:.0f} us)')
        expect, ok = 'fault latch ends it within a few us of the high side turning on', \
            flt is not None and hb is not None and hbf is not None and hbf - hb < 6e-6
    r.append(f'expected: {expect}')
    tproof = [l.strip() for l in open(log) if l.startswith('TEMP_PROOF')]
    tend = [l for l in open(log) if l.startswith('T_END')]
    complete = bool(tend) and float(tend[0].split()[1]) >= c['tstop'] * 0.999
    return ok, r, (tproof[0] if tproof else 'TEMP_PROOF missing'), complete


def drawn_values():
    import tomllib
    d = tomllib.load(open(SPEC, 'rb'))
    out = []
    for p in d['part']:
        if p['ref'] in ('R1254', 'R1256', 'C1232', 'C1234', 'R1255', 'R1257', 'D1206', 'D1207', 'U1224', 'U1225'):
            where = p.get('between') or ' '.join(l.split()[2] for l in p.get('pins', '').splitlines()
                                                  if l.strip() and not l.strip().startswith('#'))
            out.append(f"{p['ref']}={p['value']} [{where}]")
    return '; '.join(out)


def main(jobs, only):
    os.makedirs(CASES, exist_ok=True)
    todo = {k: v for k, v in CASES_K29.items() if not only or any(o in k for o in only)}
    with ThreadPoolExecutor(jobs) as ex:
        results = list(ex.map(lambda kv: run(*kv), todo.items()))
    sha = hashlib.sha256(open(SPEC, 'rb').read()).hexdigest()[:12]
    src = b''.join(open(os.path.join(HERE, f), 'rb').read()
                   for f in ('gen12.py', 'sim12.py', 'cases_k29.py', 'models.lib'))
    lines = [f'# SIM-D1 (rev 0.5) sheet 12 AS DRAWN [SIM, behavioural gates], ngspice 42, run {datetime.date.today()}, '
             f'specs/12 sha256 {sha}, sim sources sha256 {hashlib.sha256(src).hexdigest()[:12]}',
             '# NOT FOR CONSTRUCTION - unreviewed design. Simulated with hand-built behavioural models; nothing measured.',
             '# drawn lockout parts: ' + drawn_values()]
    for name, c, log, data in results:
        txt = open(log).read()
        if not os.path.exists(data):
            lines.append(f'FAILED {name}: no data (see {log})')
            continue
        w = W(data)
        ok, r, tp, complete = judge(name, c, w, log)
        params = {k: v for k, v in c.items() if BASE.get(k) != v}
        lines.append(f'RESULT {name}: {"PASS" if ok else "FAIL"}{"" if complete else " INCOMPLETE (run stopped early)"}'
                     f'  {tp}  params={params}')
        if 'gmin stepping' in txt.lower() or 'timestep too small' in txt.lower():
            lines.append('    WARNING: convergence trouble reported in the log')
        for x in r:
            lines.append('    ' + x)
        os.remove(data)
    return lines


if __name__ == '__main__':
    only = sys.argv[1:] or None
    lines = main(int(os.environ.get('JOBS', '6')), only)
    fn = os.path.join(OUT, 'sim_d1.txt' if not only else 'sim_d1_partial.txt')
    open(fn, 'w').write('\n'.join(lines) + '\n')
    print('\n'.join(lines))
