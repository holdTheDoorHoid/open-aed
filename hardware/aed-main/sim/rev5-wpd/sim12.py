"""sim12.py (WP-D revision 0.5: copied from ../rev5-da; spec = specs/12_bridge_logic.toml AS DRAWN in rev 0.5; adds tslb, a QLB failing short at time tslb) - SIM-D1: sheet 12 (shock sequencer) simulated as a whole, as drawn (revision 0.4).

NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
SPDX-License-Identifier: CERN-OHL-S-2.0

The sheet itself comes from gen12.py (every part of specs/12_bridge_logic.toml, wired by its pin table). This file
adds the test bench (what the other sheets do to sheet 12), one netlist per case, runs ngspice 42 in parallel, and
judges every case from the waveforms. Bench models (all BEHAVIOURAL, values with sources):
  BRIDGE_5V    ideal source behind 0.3 ohm (the four switches of sheet 09), 2.5 ms ramp, 4.90 V (HARDWARE_DESIGN §B1.6
               minimum 5V0_SYS, as WP-D §3.4)
  sheet-13 load on BRIDGE_3V3: 55 mA (WP-D §3.4 budget)
  commands     the main controller's pins (3V3_MAIN, 3.3 V) behind 50 ohm; WIN_OPEN / TEST_MODE at 5 V behind 1 k
               (R966, R953 on sheet 09)
  bridge       current through the shunt = 30 A while a high side and the opposite low side are both on; switch
               turn-on/off as first-order lags (high side 1 us, low side 0.3 us) [EST]; the shunt is not in either
               freewheel loop (HARDWARE_DESIGN §B6.5), so its current stops when the low side opens
  detectors    fast idle (>= 3 A, 0.1 us, sheet 13 TLV3501 path), slow idle (>= 5 A, INA240 path, pure delay
               'dslow', default 3 us [EST], swept), over-current (>= 80 A, 0.1 us); push-pull on BRIDGE_3V3
  relay        aux contact leaves rest 'top' after K_EN rises (15.9 ms, system-figures relay_transfer nom), returns
               'trel' after K_EN falls (3 ms [EST]); optional bounce back to rest of width 'wb' at time 'tb';
               K_REST_N pull-up 100 k to 3.3 V (sheet 04)
  loads        100 k pull-downs on G_*, BTEST_EN, K_EN, SEQ_HOLD (sheets 13, 14, 09); 100 k pull-ups to 3.3 V on
               the open-drain status lines (04, 05)
Every flip-flop starts SET (s0 = 1): the power-on reset must clear them.
"""
import hashlib, os, subprocess, sys, datetime, math
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gen12  # noqa: E402

SPEC = os.path.normpath(os.path.join(HERE, '../../specs/12_bridge_logic.toml'))   # rev 0.5: sheet 12 AS DRAWN
OUT = os.path.join(HERE, 'out')
CASES = os.path.join(OUT, 'cases')

VECS = ['bridge_5v', 'bridge_3v3', 'rst_n', 'rdy', 'cmd_ha', 'cmd_lb', 'cmd_hb', 'cmd_la', 'relay_cmd', 'k_en',
        'k_rest_n', 'k_at_rest', 'xfer', 'xf_rc', 'kwin_n', 'kcap_n', 'act', 'p1d', 'done', 'flt', 'run_l', 'g_ha',
        'g_hb', 'g_la', 'g_lb', 'seq_hold', 'seq_act_m_n', 'seq_done_m_n', 'br_fault_n', 'hsk_n', 'p1c_n', 'p2c_n',
        'capc_n', 'holdcap_n', 'idle_any', 'start_ok', 'k_hold', 'k_was_rest', 'btest_en', 'btok', 'p2s', 'ibr',
        'ixd', 'iqd', 'win_open', 'test_mode', 'lb_off10', 'la_off10', 'lao_rc', 'lbo_rc', 'idle_f', 'idle_i_det_n',
        'idle_fast_n']

BASE = dict(t5on=1e-3, tstop=140e-3, twin_on=1e-3, twin_off=151e-3, tm=0, trly_on=21e-3, trly_off=100e-3,
            tha=55.9e-3, tlb=56.0e-3, t1=10.0e-3, gap=0.5e-3, t2=6.7e-3, lb_stuck=0, la_stuck=0,
            tbt_on=1.0, tbt_off=1.0, top=15.9e-3, trel=3e-3, tb=1.0, wb=10e-6, dslow=3e-6, ipk=30.0, dfast=0.0, tsla=1.0, tslb=1.0,
            if_t0=1.0, if_t1=1.0, if_amp=0.0, short_lb=0, t5drop=1.0, v5drop=4.9, lsd_drop=1.0,
            vto=1.7, kp=0.18, ilk=0.0, temp=27, toggle=0, tmax=4e-6)


def bench(c):
    """Test-bench netlist for case parameters c (dict)."""
    t = c
    # phase timing: commands from the main controller (firmware F-4 order)
    tha, tlb, t1, gap, t2 = t['tha'], t['tlb'], t['t1'], t['gap'], t['t2']
    te1 = tlb + t1          # end of phase 1: CMD_LB and CMD_HA fall, CMD_HB rises
    tla = te1 + gap         # CMD_LA rises
    te2 = tla + t2          # CMD_LA and CMD_HB fall
    e = 1e-7

    def pwl(points):
        pts, last = [], -1.0
        for a, b in sorted(points):
            if a > last:
                pts.append((a, b))
                last = a
        return 'PWL(' + ' '.join(f'{a:.9g} {b:.6g}' for a, b in pts) + ')'
    ha = [(0, 0), (tha, 0), (tha + e, 3.3), (te1, 3.3), (te1 + e, 0)]
    if t['toggle']:
        ha = [(0, 0), (tha, 0), (tha + e, 3.3)]
    lb = [(0, 0), (tlb, 0), (tlb + e, 3.3)] + ([] if t['lb_stuck'] else [(te1, 3.3), (te1 + e, 0)])
    for (a, b) in t.get('lb_pre', []):      # earlier CMD_LB pulses (edge-start cases)
        lb += [(a, 0), (a + e, 3.3), (b, 3.3), (b + e, 0)]
    if t['lb_stuck']:                         # main frozen in phase 1: CMD_HA and CMD_LB stay high, phase 2 never
        ha = [(0, 0), (tha, 0), (tha + e, 3.3)]
    hb = [(0, 0), (te1, 0), (te1 + e, 3.3)] + ([] if t['la_stuck'] else [(te2, 3.3), (te2 + e, 0)])
    la = [(0, 0), (tla, 0), (tla + e, 3.3)] + ([] if t['la_stuck'] else [(te2, 3.3), (te2 + e, 0)])
    if t['lb_stuck']:
        hb, la = [(0, 0)], [(0, 0)]
    if 'lb_pwl' in t:
        lb = t['lb_pwl']
    if 'ha_pwl' in t:
        ha = t['ha_pwl']
    if t['toggle']:
        # main frozen with its timer running: CMD_LB and CMD_LA toggle at 1 kHz, both high sides commanded on
        lb = [(0, 0)]
        la = [(0, 0)]
        hb = [(0, 0), (tlb + 0.3e-3, 0), (tlb + 0.3e-3 + e, 3.3)]   # frozen after the start with both high sides on
        k = 0
        tt = tlb
        while tt < t['tstop'] - 1e-3:
            lb += [(tt, 0), (tt + e, 3.3), (tt + 0.5e-3, 3.3), (tt + 0.5e-3 + e, 0)]
            la += [(tt + 0.25e-3, 0), (tt + 0.25e-3 + e, 3.3), (tt + 0.75e-3, 3.3), (tt + 0.75e-3 + e, 0)]
            tt += 1e-3
            k += 1
    rly = [(0, 0), (t['trly_on'], 0), (t['trly_on'] + e, 3.3), (t['trly_off'], 3.3), (t['trly_off'] + e, 0)]
    btc = [(0, 0), (t['tbt_on'], 0), (t['tbt_on'] + e, 3.3), (t['tbt_off'], 3.3), (t['tbt_off'] + e, 0)]
    win = [(0, 0), (t['twin_on'], 0), (t['twin_on'] + e, 4.9), (t['twin_off'], 4.9), (t['twin_off'] + e, 0)]
    tm = [(0, 0), (1e-3, 0), (1e-3 + e, 4.9 * t['tm'])]
    b5 = [(0, 0), (t['t5on'], 0), (t['t5on'] + 2.5e-3, 4.9), (t['t5drop'], 4.9), (t['t5drop'] + 20e-6, t['v5drop'])]
    bnc = [(0, 0), (t['tb'], 0), (t['tb'] + e, 1), (t['tb'] + t['wb'], 1), (t['tb'] + t['wb'] + e, 0)]
    ifo = [(0, 0), (t['if_t0'], 0), (t['if_t0'] + e, t['if_amp']), (t['if_t1'], t['if_amp']),
           (t['if_t1'] + e, 0)]
    lsd = [(0, 1), (t['lsd_drop'], 1), (t['lsd_drop'] + e, 0)]
    return f"""
.model bas116 D(IS=5e-12 N=1.9 RS=2 CJO=2p BV=85 EG=1.11 XTI=3)
.model ss14 D(IS=1e-5 N=1.3 RS=0.06 CJO=100p BV=40)
.model n7002k nmos(level=1 vto={t['vto']} kp={t['kp']} rd=0.3 rs=0.3 cgso=20p cgdo=4p lambda=0.02)
* temperature proof: BAS116 at 100 uA
Iprb 0 prb 100u
Dprb prb 0 bas116
* BRIDGE_5V from sheet 09 and the sheet-13 load on BRIDGE_3V3
V5 b5s 0 {pwl(b5)}
Rb5 b5s bridge_5v 0.3
Bload bridge_3v3 0 I = 0.055*min(max(v(bridge_3v3),0)/3.0, 1)
V33 v33 0 3.3
* commands (main controller pins, 3V3_MAIN) behind 50 ohm
Vha s_ha 0 {pwl(ha)}
Rha s_ha cmd_ha 50
Vhb s_hb 0 {pwl(hb)}
Rhb s_hb cmd_hb 50
Vla s_la 0 {pwl(la)}
Rla s_la cmd_la 50
Vlb s_lb 0 {pwl(lb)}
Rlb s_lb cmd_lb 50
Vrly s_rly 0 {pwl(rly)}
Rrly s_rly relay_cmd 50
Vbtc s_btc 0 {pwl(btc)}
Rbtc s_btc btest_cmd 50
* WIN_OPEN and TEST_MODE from sheet 09 (5V0_SYS logic) through R966 / R953 1 k
Vwin s_win 0 {pwl(win)}
Rwin s_win win_open 1k
Vtm s_tm 0 {pwl(tm)}
Rtm s_tm test_mode 1k
* bridge current model (A as volts on node ibr)
Bhsa hsa_i 0 V = 0.5+0.5*tanh((v(g_ha)-1.5)/0.05)
Rhsa hsa_i hsa 1k
Chsa hsa 0 1n
Bhsb hsb_i 0 V = 0.5+0.5*tanh((v(g_hb)-1.5)/0.05)
Rhsb hsb_i hsb 1k
Chsb hsb 0 1n
Blsa lsa_i 0 V = 0.5+0.5*tanh((v(g_la)-1.5)/0.05)
Rlsa lsa_i lsa 1k
Clsa lsa 0 300p
Blsb lsb_i 0 V = 0.5+0.5*tanh((v(g_lb)-1.5)/0.05)
Rlsb lsb_i lsb 1k
Clsb lsb 0 300p
Vif s_if 0 {pwl(ifo)}
* rev 0.5: 'tsla' = time at which QLA fails short (diagonal HB -> patient -> QLA conducts whenever HB is on)
* rev 0.5 WP-D: 'tslb' = time at which QLB fails short (same side as QHB: HB -> QLB conducts whenever HB is on). The
* phase-1 path HA -> patient -> QLB is not extended by the short (it would only add HA's ~1 us turn-off, 39 us before
* the idle paths arm; leaving it out also avoids an ngspice 42 'breakpoint in the past' abort seen with it)
Bibr ibr 0 V = {t['ipk']}*(v(hsa)*max(v(lsb),{t['short_lb']}) + v(hsb)*max(max(v(lsa), u(time-{t['tsla']})), u(time-{t['tslb']}))) + v(s_if)
* sheet-13 comparators (push-pull on BRIDGE_3V3)
Bfa fa_i 0 V = v(bridge_3v3)*(0.5-0.5*tanh((v(ibr)-3)/0.05))
Rfa fa_i fa 100
Cfa fa 0 1n
* rev 0.5: optional pure delay 'dfast' on the fast path (default 0: as rev 0.4)
Bfd fd_i 0 V = v(fa)/max(v(bridge_3v3),0.1)
Rfd1 fd_i fd_a 50
Tfd fd_a 0 fd_b 0 Z0=50 TD={max(t['dfast'],1e-9)}
Rfd2 fd_b 0 50
Bfo fo 0 V = v(bridge_3v3)*2*v(fd_b)
Rfa2 fo idle_fast_n 50
Boc oc_i 0 V = v(bridge_3v3)*(0.5-0.5*tanh((v(ibr)-80)/0.5))
Roc oc_i oc 100
Coc oc 0 1n
Roc2 oc oc_det_n 50
Bsl sl_i 0 V = 0.5+0.5*tanh((v(ibr)-5)/0.05)
Rsl1 sl_i sl_a 50
Tsl sl_a 0 sl_b 0 Z0=50 TD={t['dslow']}
Rsl2 sl_b 0 50
Bsl2 sl_o 0 V = v(bridge_3v3)*(1-2*v(sl_b))
Rsl3 sl_o idle_i_det_n 50
Vlsd s_lsd 0 {pwl(lsd)}
Blsd lsd_o 0 V = v(bridge_3v3)*v(s_lsd)
Rlsd lsd_o lsd_ok 50
* loads on 13 / 14 / 09 and pull-ups on 04 / 05
Rpd1 g_ha 0 100k
Rpd2 g_hb 0 100k
Rpd3 g_la 0 100k
Rpd4 g_lb 0 100k
Rpd5 btest_en 0 100k
Rpd6 k_en 0 100k
Rpd7 seq_hold 0 100k
Rpu1 seq_act_m_n v33 100k
Rpu2 seq_done_m_n v33 100k
Rpu3 seq_act_s_n v33 100k
Rpu4 seq_done_s_n v33 100k
Rpu5 br_fault_n v33 100k
* patient relay: aux contact (to GND at rest) with 100 k pull-up on 04
Bkl kl_i 0 V = 1+tanh((v(k_en)-1.5)/0.05)
Rkl1 kl_i kl_a 50
Tklo kl_a 0 kl_o 0 Z0=50 TD={t['top']}
Rkl2 kl_o 0 50
Rkl3 kl_i kl_b 50
Tklr kl_b 0 kl_r 0 Z0=50 TD={t['trel']}
Rkl4 kl_r 0 50
Vbn bnc 0 {pwl(bnc)}
Brest rest 0 V = 1 - v(kl_o)*v(kl_r)*(1-v(bnc))
Skr k_rest_n 0 rest 0 swk
.model swk SW(VT=0.5 VH=0.05 RON=1 ROFF=1e10)
Rkpu k_rest_n v33 100k
* probes
Bixd ixd 0 V = (v(xf_dn)-v(xf_src))/68
Biqd iqd 0 V = (v(xf_rc)-v(xf_dis))/10
"""


def opts_of(c):
    o = {'vto': c['vto'], 'ilk': c['ilk'], 'mult': c.get('mult', {}), 'cmp': c.get('cmp', {}),
         'force': c.get('force', {}), 'literal_d5': c.get('literal_d5', False), 's0': 1}
    if 'ftp' in c:
        o['ftp'], o['ftm'] = c['ftp'], c['ftm']
    return o


def write_case(name, c):
    sheet, nparts = gen12.generate(c.get('spec', SPEC), opts_of(c))
    path = os.path.join(CASES, name + '.cir')
    data = os.path.join(CASES, name + '.dat')
    vecs = ' '.join(v if v in ('ibr', 'ixd', 'iqd') else f'v({v})' for v in VECS)
    with open(path, 'w') as f:
        f.write(f"* SIM-D1 case {name} - sheet 12 as drawn ({nparts} parts from the pin table) + bench\n")
        f.write("* NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated.\n")
        f.write(f".include {os.path.join(HERE, 'models.lib')}\n")
        f.write(bench(c))
        f.write(sheet)
        f.write(f"""
.options method=gear reltol=1e-3 abstol=1e-9 vntol=1e-5 itl4=200
.control
set noaskquit
set wr_singlescale
set wr_vecnames
reset
option temp={c['temp']}
tran 1u {c['tstop']} 0 {c['tmax']} uic
meas tran vprb find v(prb) at=0.5m
echo "TEMP_PROOF temp_set={c['temp']} vbas116_100uA=$&vprb"
let tend = time[length(time)-1]
echo "T_END $&tend"
wrdata {data} {vecs}
.endc
.end
""")
    return path, data


def run(name, c):
    path, data = write_case(name, c)
    log = path + '.log'
    with open(log, 'w') as f:
        subprocess.run(['ngspice', '-b', path], stdout=f, stderr=subprocess.STDOUT, cwd=CASES)
    return name, c, log, data


def load(data):
    with open(data) as f:
        head = f.readline().split()
        cols = {h: i for i, h in enumerate(head)}
        rows = [list(map(float, l.split())) for l in f if l.strip()]
    return cols, rows


class W:
    """Waveforms of one case, with edge queries."""

    def __init__(self, data):
        cols, rows = load(data)
        self.t = [r[0] for r in rows]
        self.c = {}
        for k, i in cols.items():
            key = k.replace('v(', '').replace(')', '')
            self.c[key] = [r[i] for r in rows]

    def edges(self, net, thr=1.6, t0=0.0):
        v, t, out, prev = self.c[net], self.t, [], None
        for i in range(1, len(t)):
            if t[i] < t0:
                continue
            a, b = v[i - 1], v[i]
            if (a < thr) != (b < thr):
                tc = t[i - 1] + (thr - a) / (b - a) * (t[i] - t[i - 1]) if b != a else t[i]
                out.append((tc, 'r' if b > a else 'f'))
        return out

    def first(self, net, kind, t0=0.0, thr=1.6):
        for tc, k in self.edges(net, thr, t0):
            if k == kind:
                return tc
        return None

    def at(self, net, tq):
        t, v = self.t, self.c[net]
        lo, hi = 0, len(t) - 1
        while hi - lo > 1:
            m = (lo + hi) // 2
            if t[m] < tq:
                lo = m
            else:
                hi = m
        return v[hi]

    def maxv(self, net, t0=0, t1=1e9):
        return max(v for tt, v in zip(self.t, self.c[net]) if t0 <= tt <= t1)

    def pulses(self, net, thr=1.6):
        e, out, start = self.edges(net, thr), [], None
        for tc, k in e:
            if k == 'r':
                start = tc
            elif start is not None:
                out.append((start, tc))
                start = None
        if start is not None:
            out.append((start, None))
        return out
