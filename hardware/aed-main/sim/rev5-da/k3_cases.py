"""k3_cases.py - SIM-DA1: sheet 12 as a whole with the revision 0.5 K-3 change (slow idle path armed 40-62 us).

NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
SPDX-License-Identifier: CERN-OHL-S-2.0

Design authority, 9 December 2026. Uses sim12.py / gen12.py / models.lib copied from ../rev4-wpd (WP-D's SIM-D1 bench,
behavioural gates, every part generated from the pin table) on the sheet built by k3_spec.py. Judged per case:
  - both phases delivered as commanded, no fault (normal and corner cases);
  - when the slow and the fast idle paths are armed after phase 1 (LS_OFF50 and LB_OFF10 rising after G_LB falls);
  - fault cases: whether and when the fault latch acts.
Temperature: the behavioural gates have no temperature term; each corner moves every timing R and C of the arming
RCs by its tolerance + TCR + life (as WP-D's LATE / EARLY), the Schmitt thresholds to the datasheet's wide or narrow
corner (SCES351Y, 3.0 V row, as WP-D), and sets the simulator temperature after `reset` (printed back as TEMP_PROOF).
Usage: JOBS=n python3 -I k3_cases.py [substring ...]  -> out/sim_da1.txt
"""
import datetime, hashlib, os, sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import k3_spec  # noqa: E402
from sim12 import BASE, W, run, OUT, CASES  # noqa: E402

SPEC = {v: k3_spec.build(v) for v in ('', 'rev4', 'd_open', 'd_short', 'alt')}


def C(**kw):
    c = dict(BASE)
    c['spec'] = SPEC['']
    c.update(kw)
    return c


# corners of the two arming RCs. Thick film 1 % 100 ppm/K (R1254/R1256 as drawn): 1 % + 0.45 % (45 K) + 0.5 % life;
# thin film 0.1 % 25 ppm/K (R6240): 0.1 + 0.11 + 0.1 %; C0G (C1232/C1234/C6204): 2 % + 30 ppm/K x 45 K = 2.2 %.
EARLY = dict(temp=-20, ftp=0.487, ftm=0.438,
             mult={'R6240': 0.9969, 'C6204': 0.978, 'R1254': 0.9805, 'R1256': 0.9805, 'C1232': 0.978, 'C1234': 0.978})
LATE = dict(temp=70, ftp=0.64, ftm=0.297,
            mult={'R6240': 1.0031, 'C6204': 1.022, 'R1254': 1.0195, 'R1256': 1.0195, 'C1232': 1.022, 'C1234': 1.022})
T_END2 = BASE['tlb'] + BASE['t1'] + BASE['gap'] + BASE['t2']
FAST_DEAD = {'IDLE_FAST_N': 3.3}         # fast idle comparator stuck at 'no current'
TSLA = BASE['tlb'] + BASE['t1'] + 5e-6   # QLA fails short 5 us after phase 1 ends (before HB turns on)

CASES_K3 = {
    # baseline: the sheet as drawn in rev 0.4 reproduces WP-D's edge (12 us passes, 15 us loses phase 2)
    'B1_rev4_dslow12': C(spec=SPEC['rev4'], dslow=12e-6),
    'B2_rev4_dslow15': C(spec=SPEC['rev4'], dslow=15e-6),
    # as ordered, 27 C nominal parts: sweep of the slow detector's clear time
    'N1_k3_nominal': C(),
    'N2_k3_3.0_2.0ms': C(t1=3.0e-3, t2=2.0e-3),
    'N3_k3_dslow15': C(dslow=15e-6),
    'N3_k3_dslow30': C(dslow=30e-6),
    'N3_k3_dslow38': C(dslow=38e-6),
    'N3_k3_dslow45': C(dslow=45e-6),
    'N3_k3_dslow55': C(dslow=55e-6),
    # corners at -20 C and 70 C
    'K0_early_m20C_dslow35': C(dslow=35e-6, **EARLY),
    'K1_early_m20C_dslow38': C(dslow=38e-6, **EARLY),
    'K2_early_m20C_dslow42': C(dslow=42e-6, **EARLY),
    'K3_late_70C_dslow3': C(**LATE),
    'K4_late_70C_dslow38': C(dslow=38e-6, **LATE),
    # phase 2 now rests on the FAST path only: its clear time against LB_OFF10 at both corners
    'P1_early_m20C_dfast9': C(dfast=9e-6, **EARLY),
    'P2_late_70C_dfast9': C(dfast=9e-6, **LATE),
    'P3_early_m20C_dfast12': C(dfast=12e-6, **EARLY),
    # single faults of the new parts (slow detector at 20 us = slower than rev 0.4 tolerates, faster than the new arm)
    'S1_R6240_open_dslow20': C(dslow=20e-6, mult={'R6240': 1e6}),
    'S2_R6240_short_dslow20': C(dslow=20e-6, mult={'R6240': 1e-6}),
    'S3_C6204_open_dslow20': C(dslow=20e-6, mult={'C6204': 1e-6}),
    'S4_C6204_short_dslow20': C(dslow=20e-6, force={'LSO_RC': 0.0}),
    'S5_D1219_open_dslow20': C(spec=SPEC['d_open'], dslow=20e-6),
    'S6_D1219_short_dslow20': C(spec=SPEC['d_short'], dslow=20e-6),
    'S7_LS_OFF50_stuck_high_dslow20': C(dslow=20e-6, force={'LS_OFF50': 3.3}),
    'S8_LS_OFF50_stuck_low_dslow20': C(dslow=20e-6, force={'LS_OFF50': 0.0}),
    'S9_LS_ON_stuck_low_dslow20': C(dslow=20e-6, force={'LS_ON': 0.0}),
    'S10_LS_ON_stuck_high_dslow20': C(dslow=20e-6, force={'LS_ON': 3.3}),
    'S11_IDLE_SEL_stuck_high': C(force={'IDLE_SEL': 3.3}),
    'F1_shorted_LB_at_lead': C(short_lb=1),
    'F2_IDLE_SEL_stuck_low_shorted_LB': C(short_lb=1, force={'IDLE_SEL': 0.0}),
    # the double fault the change makes worse: fast path dead AND QLA failing short in the gap (HB then conducts
    # through the patient as soon as it turns on; only the slow path can end it). rev 0.4 vs rev 0.5.
    'D1_rev4_fastdead_QLA_short_in_gap': C(spec=SPEC['rev4'], force=FAST_DEAD, tsla=TSLA),
    'D2_k3_fastdead_QLA_short_in_gap': C(force=FAST_DEAD, tsla=TSLA),
    'D3_k3_late_fastdead_QLA_short_in_gap': C(force=FAST_DEAD, tsla=TSLA, **LATE),
    # unchanged behaviour elsewhere
    # ALTERNATIVE (K-29): lengthen the two leg lockouts instead (both paths and the opposite high side wait 40-62 us)
    'A1_alt_nominal': C(spec=SPEC['alt']),
    'A2_alt_early_m20C_dslow38_dfast38': C(spec=SPEC['alt'], dslow=38e-6, dfast=38e-6, **EARLY),
    'A3_alt_late_70C': C(spec=SPEC['alt'], **LATE),
    'A4_alt_shorted_LB_at_lead': C(spec=SPEC['alt'], short_lb=1),
    'D4_alt_fastdead_QLA_short_in_gap': C(spec=SPEC['alt'], force=FAST_DEAD, tsla=TSLA),
    'D5_alt_late_fastdead_QLA_short_in_gap': C(spec=SPEC['alt'], force=FAST_DEAD, tsla=TSLA, **LATE),
    'R1_idle_current_5ms_after_end': C(if_amp=10.0, if_t0=T_END2 + 2e-6, if_t1=T_END2 + 5e-3, trly_off=139e-3),
    'T1_testmode': C(tm=1, trly_on=1.0, tbt_on=21e-3, tbt_off=60e-3, tha=40e-3, tlb=40.1e-3, t1=3e-3, t2=2e-3,
                     tstop=90e-3),
    'C1_phase1_cap_LB_stuck': C(lb_stuck=1),
}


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


def judge(name, c, w, log):
    r = []
    p1, p2 = delivered(w)
    act = w.first('act', 'r', 10e-3)
    flt = w.first('flt', 'r', 10e-3)
    done = w.first('done', 'r', 10e-3)
    lbf = w.first('g_lb', 'f', c['tlb'])
    laf = w.first('g_la', 'f', c['tlb'])
    r.append(f'start {ms(act)} ms; FLT {ms(flt)}; DONE {ms(done)}; delivered phase 1 {p1 * 1e3:.3f} ms '
             f'(commanded {c["t1"] * 1e3:.2f}), phase 2 {p2 * 1e3:.3f} ms (commanded {c["t2"] * 1e3:.2f})')
    if lbf:
        a10 = w.first('lb_off10', 'r', lbf)
        a50 = w.first('ls_off50', 'r', lbf) if 'ls_off50' in w.c else None
        hb = w.first('g_hb', 'r', lbf)
        r.append(f'after phase 1 (G_LB fell {ms(lbf)} ms): fast path armed (LB_OFF10) +{us(a10, lbf)} us, slow path '
                 f'armed (LS_OFF50) +{us(a50, lbf)} us, G_HB on +{us(hb, lbf)} us')
    if laf:
        a10 = w.first('la_off10', 'r', laf)
        a50 = w.first('ls_off50', 'r', laf) if 'ls_off50' in w.c else None
        r.append(f'after phase 2 (G_LA fell {ms(laf)} ms): LA_OFF10 +{us(a10, laf)} us, LS_OFF50 +{us(a50, laf)} us')
    normal = flt is None and abs(p1 - c['t1']) < 0.05e-3 and abs(p2 - c['t2']) < 0.05e-3
    ok = normal
    expect = 'both phases, no fault'
    if name.startswith(('B2', 'P3', 'K2')):
        expect, ok = 'phase 2 lost (shows the edge)', (flt is not None and p2 < 1e-4)
    if name.startswith(('N3_k3_dslow55', 'N3_k3_dslow45', 'K1_')):
        expect, ok = 'phase 2 lost (slower than the arming)', (flt is not None and p2 < 1e-4)
    if name.startswith(('S2', 'S3', 'S4', 'S6', 'S7', 'S9')):
        expect = 'reverts to rev 0.4 arming: phase 2 lost with a 20 us slow detector (latent; needs a slow INA240 too)'
        ok = flt is not None and p2 < 1e-4
    if name.startswith('S11'):
        hsel = w.first('flt', 'r', 1e-3)
        expect, ok = 'fault latch at rail-up, no sequence starts (seen by every self-test)', act is None or flt is not None
        r.append(f'FLT first set {ms(hsel)} ms; ACT {ms(act)}; G_LB ever on: {w.maxv("g_lb") > 1.6}')
    if name.startswith(('F1', 'F2', 'A4')):
        tf = w.first('g_ha', 'r', 10e-3)
        hk = w.first('hsk_n', 'f', 10e-3)
        r.append(f'high side on {ms(tf)} ms into a shorted QLB: FLT +{us(flt, tf)} us, kill latch +{us(hk, tf)} us')
        if name.startswith(('F1', 'A4')):
            expect, ok = 'fault latch within 1 us of current', flt is not None and flt - tf < 2e-6
        else:
            expect, ok = 'no idle fault (latent; T-12 finds it)', flt is None
    if name.startswith('D'):
        hb = w.first('g_hb', 'r', c['tlb'])
        hbf = w.first('g_hb', 'f', hb) if hb else None
        hk = w.first('hsk_n', 'f', 10e-3)
        r.append(f'QLA short from {ms(c["tsla"])} ms; G_HB on {ms(hb)} ms, FLT +{us(flt, hb)} us, kill latch '
                 f'+{us(hk, hb)} us, G_HB off +{us(hbf, hb)} us = high side conducting into the short for '
                 f'{us(hbf, hb)} us (bench: slow detector {c["dslow"] * 1e6:.0f} us)')
        expect, ok = 'fault latch ends it (time reported)', flt is not None
    if name.startswith('R1'):
        kf = w.first('k_en', 'f', done or 0)
        r.append(f'coil off {us(kf, c["if_t1"])} us after the idle current stopped')
        expect, ok = 'coil held until the current stops', kf is not None and kf >= c['if_t1'] and kf - c['if_t1'] < 1e-4
    if name.startswith('T1'):
        expect, ok = 'test sequence, relay never energised', w.maxv('k_en') < 1.6 and flt is None
    if name.startswith('C1'):
        lbp = w.pulses('g_lb')
        cut = lbp[0][1] - act if lbp and lbp[0][1] and act else None
        r.append(f'phase-1 cap acted {ms(cut)} ms after the start (band 10.75-11.92)')
        expect, ok = 'phase-1 cap', cut is not None and 10.75e-3 <= cut <= 11.92e-3 and flt is not None
    r.append(f'expected: {expect}')
    tproof = [l.strip() for l in open(log) if l.startswith('TEMP_PROOF')]
    tend = [l for l in open(log) if l.startswith('T_END')]
    complete = bool(tend) and float(tend[0].split()[1]) >= c['tstop'] * 0.999
    return ok, r, (tproof[0] if tproof else 'TEMP_PROOF missing'), complete


def main(jobs, only):
    os.makedirs(CASES, exist_ok=True)
    todo = {k: v for k, v in CASES_K3.items() if not only or any(o in k for o in only)}
    with ThreadPoolExecutor(jobs) as ex:
        results = list(ex.map(lambda kv: run(*kv), todo.items()))
    sha = hashlib.sha256(open(SPEC[''], 'rb').read()).hexdigest()[:12]
    src = b''.join(open(os.path.join(HERE, f), 'rb').read()
                   for f in ('gen12.py', 'sim12.py', 'k3_spec.py', 'k3_cases.py', 'models.lib'))
    lines = [f'# SIM-DA1 sheet 12 + K-3 rows [SIM, behavioural gates], ngspice 42, run {datetime.date.today()}, '
             f'built spec sha256 {sha}, sim sources sha256 {hashlib.sha256(src).hexdigest()[:12]}',
             '# NOT FOR CONSTRUCTION - unreviewed design. Simulated with hand-built behavioural models; nothing measured.']
    for name, c, log, data in results:
        txt = open(log).read()
        if not os.path.exists(data):
            lines.append(f'FAILED {name}: no data (see {log})')
            continue
        w = W(data)
        ok, r, tp, complete = judge(name, c, w, log)
        params = {k: v for k, v in c.items() if BASE.get(k) != v and k != 'spec'}
        sp = os.path.basename(c['spec'])
        lines.append(f'RESULT {name}: {"PASS" if ok else "FAIL"}{"" if complete else " INCOMPLETE (run stopped early)"}'
                     f'  {tp}  sheet={sp}  params={params}')
        if 'gmin stepping' in txt.lower() or 'timestep too small' in txt.lower():
            lines.append('    WARNING: convergence trouble reported in the log')
        for x in r:
            lines.append('    ' + x)
        os.remove(data)
    return lines


if __name__ == '__main__':
    only = sys.argv[1:] or None
    lines = main(int(os.environ.get('JOBS', '6')), only)
    fn = os.path.join(OUT, 'sim_da1.txt' if not only else 'sim_da1_partial.txt')
    open(fn, 'w').write('\n'.join(lines) + '\n')
    print('\n'.join(lines))
