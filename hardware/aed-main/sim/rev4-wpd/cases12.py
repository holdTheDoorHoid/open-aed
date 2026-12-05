"""cases12.py - SIM-D1 cases and their judgement (sheet 12 as a whole, revision 0.4).

NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
SPDX-License-Identifier: CERN-OHL-S-2.0

Usage: python3 -I cases12.py [substring ...]   (JOBS=n parallel ngspice runs, default 4)
Writes out/sim_d1.txt (all cases) or out/sim_d1_partial.txt (a selection).
"""
import datetime, hashlib, os, sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from sim12 import BASE, W, run, SPEC, OUT, CASES  # noqa: E402


def C(**kw):
    c = dict(BASE)
    c.update(kw)
    return c


T_HA, T_LB = BASE['tha'], BASE['tlb']
T_END2 = T_LB + BASE['t1'] + BASE['gap'] + BASE['t2']
# XFER timer corners: thin film 0.1 % + 25 ppm/K x 45 K + 0.1 % life = +-0.35 %; C0G +-2 % + 30 ppm/K x 45 K = +-2.2 %;
# TLV7031 offset +-8 mV, hysteresis 3-25 mV (SLVSE13J) - the bands of capture notes §3
LATE = dict(mult={'R1275': 1.0035, 'C1253': 1.022}, cmp={'U1239': (0.008, 0.025)})
EARLY = dict(mult={'R1275': 0.9965, 'C1253': 0.978}, cmp={'U1239': (-0.008, 0.003)})
CASES_D1 = {
    'N1_normal_10.0_6.7ms': C(),
    'N2_normal_3.0_2.0ms': C(t1=3.0e-3, t2=2.0e-3),
    'N3_slowidle_9us': C(dslow=9e-6),
    'N3_slowidle_12us': C(dslow=12e-6),
    'N3_slowidle_15us': C(dslow=15e-6),
    'N3_slowidle_20us': C(dslow=20e-6),
    'N3_slowidle_9us_schmitt_narrow': C(dslow=9e-6, ftp=0.487, ftm=0.438),
    'N4_schmitt_wide': C(ftp=0.64, ftm=0.297),
    'N4_schmitt_narrow': C(ftp=0.487, ftm=0.438),
    'N5_relay_slow_18.4ms': C(top=18.4e-3, tha=60.3e-3, tlb=60.4e-3),
    'T1_testmode': C(tm=1, trly_on=1.0, tbt_on=21e-3, tbt_off=60e-3, tha=40e-3, tlb=40.1e-3, t1=3e-3, t2=2e-3,
                     tstop=90e-3),
    'T2_testmode_relaycmd': C(tm=1, tbt_on=21e-3, tbt_off=60e-3, tha=40e-3, tlb=40.1e-3, t1=3e-3, t2=2e-3,
                              tstop=90e-3),
    'C1_phase1_cap_LB_stuck': C(lb_stuck=1),
    'C2_phase2_cap_LA_stuck': C(t1=3e-3, la_stuck=1),
    'C3_overall_cap_P1C_N_forced': C(lb_stuck=1, force={'P1C_N': 3.3}),
    'C4_frozen_toggling': C(toggle=1),
    'E1_LB_high_before_XFER': C(lb_pwl=[(0, 0), (45e-3, 0), (45e-3 + 1e-7, 3.3), (72e-3, 3.3), (72e-3 + 1e-7, 0)]),
    'E2_LB_early_then_new_edge': C(lb_pre=[(45e-3, 58.9e-3)], tlb=59.2e-3, t1=3e-3, t2=2e-3),
    'E3_LB_high_from_reset': C(lb_pwl=[(0, 0), (2e-3, 0), (2e-3 + 1e-7, 3.3), (72e-3, 3.3), (72e-3 + 1e-7, 0)]),
    'E4_LB_20us_after_HA': C(tlb=T_HA + 20e-6),
    'X1_leak0_late_70C': C(ilk=0.0, temp=70, **LATE),
    'X1_leak2u_late_70C': C(ilk=2e-6, temp=70, **LATE),
    'X1_leak5u_late_70C': C(ilk=5e-6, temp=70, **LATE),
    'X1_leak10u_late_70C': C(ilk=10e-6, temp=70, **LATE),
    'X1_leak0_early': C(ilk=0.0, **EARLY),
    # firmware: CMD_HA 14.0 ms after the last low sample of K_REST_N (design §F), CMD_LB 0.1 ms later
    'X2_bounce10us_vto1.0_early': C(vto=1.0, tb=46.8e-3, wb=10e-6, tha=60.81e-3, tlb=60.91e-3, **EARLY),
    'X2_bounce10us_vto2.3_early': C(vto=2.3, tb=46.8e-3, wb=10e-6, tha=60.81e-3, tlb=60.91e-3, **EARLY),
    'X2_bounce15us_vto2.3_early': C(vto=2.3, tb=46.8e-3, wb=15e-6, tha=60.815e-3, tlb=60.915e-3, **EARLY),
    'X2_bounce20us_vto2.3_early': C(vto=2.3, tb=46.8e-3, wb=20e-6, tha=60.82e-3, tlb=60.92e-3, **EARLY),
    'X2_bounce40us_vto2.3_early': C(vto=2.3, tb=46.8e-3, wb=40e-6, tha=60.84e-3, tlb=60.94e-3, **EARLY),
    'X2_bounce8us_vto2.3_early': C(vto=2.3, tb=46.8e-3, wb=8e-6, tha=60.808e-3, tlb=60.908e-3, **EARLY),
    'X2_bounce10us_vto2.3_leak10u_late': C(vto=2.3, tb=46.8e-3, wb=10e-6, ilk=10e-6, temp=70, tha=60.81e-3,
                                           tlb=60.91e-3, **LATE),
    'R1_idle_current_5ms_after_end': C(if_amp=10.0, if_t0=T_END2 + 2e-6, if_t1=T_END2 + 5e-3, trly_off=139e-3),
    'R2_idle_stuck_after_end': C(if_amp=10.0, if_t0=T_END2 + 2e-6, if_t1=1.0, trly_off=139e-3),
    'R3_literal_D5_normal': C(literal_d5=True),
    'F1_overcurrent_phase1': C(if_amp=100.0, if_t0=T_LB + 2e-3, if_t1=T_LB + 2.05e-3),
    'F2_shorted_low_side_B': C(short_lb=1),
    'F3_rail_collapse_phase1': C(t5drop=T_LB + 2e-3, v5drop=4.0),
    'F4_LSD_OK_low_phase1': C(lsd_drop=T_LB + 2e-3),
}


def ms(x):
    return 'none' if x is None else f'{x * 1e3:.3f}'


def delivered(w):
    """Time during which the bridge conducts into the pads in each phase: high side and the opposite low side enabled
    AND the patient relay transferred (K_REST_N high)."""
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


def us(a, b):
    return 'none' if a is None or b is None else f'{(a - b) * 1e6:.2f}'


def judge(name, c, w, log):
    r = []
    te1 = c['tlb'] + c['t1']
    tla = te1 + c['gap']
    te2 = tla + c['t2']
    rst, rdy = w.first('rst_n', 'r'), w.first('rdy', 'r')
    act = w.first('act', 'r', 10e-3)
    flt = w.first('flt', 'r', 10e-3)
    done = w.first('done', 'r', 10e-3)
    ken_r, ken_f = w.first('k_en', 'r'), w.first('k_en', 'f')
    kr_r = w.first('k_rest_n', 'r')
    xf_r = w.first('xfer', 'r')
    p1, p2 = delivered(w)
    brf = min(v for tt, v in zip(w.t, w.c['br_fault_n']) if tt > 30e-3)
    r.append(f'rail ready {ms(rdy - rst if rdy and rst else None)} ms after reset release; flip-flops (all set at '
             f't=0) at 20 ms: ACT {"low" if w.at("act", 20e-3) < 1.6 else "HIGH"}, '
             f'FLT {"low" if w.at("flt", 20e-3) < 1.6 else "HIGH"}, DONE {"low" if w.at("done", 20e-3) < 1.6 else "HIGH"}')
    r.append(f'start (ACT) {ms(act)} ms; FLT {ms(flt)}; DONE {ms(done)}; BR_FAULT_N '
             f'{"stayed high" if brf > 1.6 else "went LOW"}')
    r.append(f'delivered into the pads: phase 1 {p1 * 1e3:.3f} ms (commanded {c["t1"] * 1e3:.2f}), '
             f'phase 2 {p2 * 1e3:.3f} ms (commanded {c["t2"] * 1e3:.2f})')
    r.append(f'K_EN on {ms(ken_r)} off {ms(ken_f)}; contact left rest {ms(kr_r)}; XFER {ms(xf_r)} '
             f'= {ms(xf_r - kr_r if xf_r and kr_r else None)} ms after the contact left')
    ok = None
    if name.startswith(('N', 'X', 'E2')):
        ok = abs(p1 - c['t1']) < 0.05e-3 and abs(p2 - c['t2']) < 0.05e-3 and flt is None
        if name.startswith('E2'):
            ok = ok and act is not None and abs(act - c['tlb']) < 1e-5
        if name.startswith('X2'):
            tl = c['tb'] + c['wb']
            # did the bounce restart the timer? = XF_RC emptied (below half its value at the bounce) within 0.2 ms
            v0 = w.at('xf_rc', c['tb'])
            vmin = min(v for tt, v in zip(w.t, w.c['xf_rc']) if c['tb'] <= tt <= tl + 2e-4)
            restarted = vmin < 0.5 * v0
            x2 = w.first('xfer', 'r', tl)
            dx = x2 - tl if x2 else None
            if restarted:
                r.append(f'bounce {c["wb"] * 1e6:.0f} us at {ms(c["tb"])} ms restarted the timer (XF_RC {v0:.2f} -> '
                         f'{vmin:.3f} V): XFER rose {ms(dx)} ms after the last release (rule >= 10 ms)')
                ok = ok and dx is not None and dx >= 10e-3
            else:
                r.append(f'bounce {c["wb"] * 1e6:.0f} us at {ms(c["tb"])} ms did not restart the timer (XF_RC {v0:.2f} -> '
                         f'{vmin:.2f} V, below the 10 us filter): XFER {ms(xf_r - kr_r if xf_r and kr_r else None)} ms '
                         f'after the first release; the firmware sees the bounce on K_REST_N itself')
        if name.startswith('X1') and xf_r and kr_r:
            dx = xf_r - kr_r
            r.append(f'XFER delay {dx * 1e3:.3f} ms: >= 10 ms rule {"met" if dx >= 10e-3 else "NOT met"}; '
                     f'<= 14 ms firmware wait {"met" if dx <= 14e-3 else "NOT met"}')
            ok = ok and 10e-3 <= dx <= 14e-3
        if done and ken_f:
            sh = w.first('seq_hold', 'f', done)
            r.append(f'turn-off: DONE {us(done, te2)} us after CMD_LA fell; G_HB off {us(w.first("g_hb", "f", tla), done)} us '
                     f'after DONE; K_EN off DONE+{ms(ken_f - done)} ms; SEQ_HOLD off DONE+{ms(sh - done if sh else None)} ms')
        hb_r = w.first('g_hb', 'r', c['tlb'])
        lbf = w.first('g_lb', 'f', c['tlb'])
        la_r = w.first('g_la', 'r', c['tlb'])
        r.append(f'G_LB on {us(w.first("g_lb", "r", 10e-3), c["tlb"])} us after CMD_LB; G_LB off -> G_HB on '
                 f'{us(hb_r, lbf)} us; G_HB on -> G_LA on {us(la_r, hb_r)} us; P1D {us(w.first("p1d", "r", 10e-3), lbf)} us '
                 f'after G_LB off')
        r.append(f'peak sink current of U1238 through D1212 + R6237 {max(w.c["ixd"]) * 1e3:.1f} mA; through Q1201 + R6225 '
                 f'{max(w.c["iqd"]) * 1e3:.1f} mA')
    elif name.startswith('T'):
        ken_any = w.maxv('k_en') > 1.6
        g_lb, g_la = w.pulses('g_lb'), w.pulses('g_la')
        r.append(f'test sequence: G_LB {[(ms(a), ms(b)) for a, b in g_lb]}, G_LA {[(ms(a), ms(b)) for a, b in g_la]}; '
                 f'K_EN ever high: {ken_any}; BTOK {ms(w.first("btok", "r"))}; BTEST_EN {ms(w.first("btest_en", "r"))}')
        ok = (not ken_any) and len(g_lb) == 1 and len(g_la) == 1 and flt is None
    elif name.startswith('C'):
        lbp, lap = w.pulses('g_lb'), w.pulses('g_la')
        r.append(f'G_LB pulses {[(ms(a), ms(b)) for a, b in lbp]}; G_LA pulses {[(ms(a), ms(b)) for a, b in lap]}')
        if name.startswith('C1'):
            cut = lbp[0][1] - act if lbp and lbp[0][1] and act else None
            r.append(f'phase-1 cap acted {ms(cut)} ms after the start (band 10.75-11.92)')
            ok = cut is not None and 10.75e-3 <= cut <= 11.92e-3 and flt is not None
        elif name.startswith('C2'):
            cut = lap[0][1] - lap[0][0] if lap and lap[0][1] else None
            r.append(f'phase-2 cap acted {ms(cut)} ms after the phase-2 start (band 7.31-8.10)')
            ok = cut is not None and 7.31e-3 <= cut <= 8.10e-3 and flt is not None
        elif name.startswith('C3'):
            cut = lbp[0][1] - act if lbp and lbp[0][1] and act else None
            r.append(f'overall cap acted {ms(cut)} ms after the start (band 23.8-26.2)')
            ok = cut is not None and 23.8e-3 <= cut <= 26.2e-3
        else:
            ok = len(lbp) <= 1 and len(lap) <= 1 and all(b is not None for a, b in lbp + lap)
            ends = [b for a, b in lbp + lap if b]
            r.append(f'last low-side enable ends {ms(max(ends) - act if ends and act else None)} ms after the start')
        if flt:
            r.append(f'after FLT: G_HA off +{us(w.first("g_ha", "f", flt - 1e-6), flt)} us, K_EN off '
                     f'+{ms((w.first("k_en", "f", flt) or flt) - flt)} ms, SEQ_HOLD off '
                     f'+{ms((w.first("seq_hold", "f", flt) or flt) - flt)} ms, BR_FAULT_N low: {brf < 1.6}')
    elif name.startswith('E'):
        ok = act is None and w.maxv('g_lb') < 1.6
        r.append(f'G_LB ever enabled: {w.maxv("g_lb") > 1.6}; ACT ever set: {act is not None}')
    elif name.startswith('R'):
        if name.startswith('R1'):
            r.append(f'idle current until {ms(c["if_t1"])} ms; K_EN off {ms(ken_f)} = '
                     f'{us(ken_f, c["if_t1"])} us after the current stopped, {ms(ken_f - done if ken_f and done else None)} '
                     f'ms after DONE; HSK_N low at {ms(w.first("hsk_n", "f", 10e-3))}')
            ok = ken_f is not None and ken_f >= c['if_t1'] and ken_f - c['if_t1'] < 0.1e-3
        elif name.startswith('R2'):
            on = ken_f - ken_r if ken_f and ken_r else None
            r.append(f'coil on for {ms(on)} ms from the first K_EN (coil cap band 83.7-96.4)')
            ok = on is not None and 83.7e-3 <= on <= 96.4e-3
        else:
            r.append(f'K_EN dropped at {ms(ken_f)} ms (phase 1 started {ms(act)}); relay back at rest '
                     f'{ms(w.first("k_rest_n", "f", c["tlb"]))} ms')
            ok = p1 < c['t1'] - 0.5e-3 or p2 < c['t2'] - 0.5e-3   # PASS = the literal reading is shown to FAIL
    elif name.startswith('F'):
        tf = {'F1': c['if_t0'], 'F3': c['t5drop'], 'F4': c['lsd_drop']}.get(name[:2])
        if name.startswith('F2'):
            tf = w.first('g_ha', 'r')
        gha_f = w.first('g_ha', 'f', (tf or 0) - 1e-7)
        glb_f = w.first('g_lb', 'f', (tf or 0) - 1e-7)
        r.append(f'event {ms(tf)} ms: FLT +{us(flt, tf)} us, G_LB off +{us(glb_f, tf)} us, G_HA off +{us(gha_f, tf)} us, '
                 f'kill latch HSK_N low: {w.first("hsk_n", "f", 10e-3) is not None}')
        ok = flt is not None and w.maxv('g_lb', flt + 30e-6) < 1.6
    tproof = [l.strip() for l in open(log) if l.startswith('TEMP_PROOF')]
    tend = [l for l in open(log) if l.startswith('T_END')]
    complete = bool(tend) and float(tend[0].split()[1]) >= c['tstop'] * 0.999
    return ok, r, (tproof[0] if tproof else 'TEMP_PROOF missing'), complete


def main(jobs=4, only=None):
    os.makedirs(CASES, exist_ok=True)
    todo = {k: v for k, v in CASES_D1.items() if not only or any(o in k for o in only)}
    with ThreadPoolExecutor(jobs) as ex:
        results = list(ex.map(lambda kv: run(*kv), todo.items()))
    sha = hashlib.sha256(open(SPEC, 'rb').read()).hexdigest()[:12]
    src = b''.join(open(os.path.join(HERE, f), 'rb').read() for f in ('gen12.py', 'sim12.py', 'cases12.py', 'models.lib'))
    lines = [f'# SIM-D1 sheet 12 as a whole [SIM, behavioural gates], ngspice 42, run {datetime.date.today()}, '
             f'specs/12_bridge_logic.toml sha256 {sha}, sim sources sha256 {hashlib.sha256(src).hexdigest()[:12]}',
             '# NOT FOR CONSTRUCTION - unreviewed design. Simulated with hand-built behavioural models; nothing measured.']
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
        if 'transient op' in txt.lower() or 'gmin stepping' in txt.lower():
            lines.append('    WARNING: operating-point fallback reported')
        for x in r:
            lines.append('    ' + x)
        os.remove(data)
    return lines


if __name__ == '__main__':
    only = sys.argv[1:] or None
    lines = main(int(os.environ.get('JOBS', '4')), only)
    os.makedirs(OUT, exist_ok=True)
    fn = os.path.join(OUT, 'sim_d1.txt' if not only else 'sim_d1_partial.txt')
    open(fn, 'w').write('\n'.join(lines) + '\n')
    print('\n'.join(lines))
