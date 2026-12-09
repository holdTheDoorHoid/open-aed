"""gate09.py - SIM-D2 (revision 0.5): the SW2a enable of sheet 09 AND its readbacks (U944, K-2) with every single fault.

WP-D revision 0.5 (9 December 2026): extended from ../rev4-wpd/gate09.py. Added: U944 SN74LVC2G06 (inverting, open
drain, Ioff) as drawn, the far-end loads on sheet 04 (R436/R437 47 k to 3V3_MAIN as drawn by WP-B (change order: 100 k), R438 100 k in series to PE12, the
STM32 inputs), the three readback levels at the reader against VIL/VIH = 0.3/0.7 x 3V3_MAIN, and for every single fault
which readback check of HARDWARE_DESIGN v0.5 §B14.6 (RB-1, RB-2, RB-4, RB-5, RB-6) finds it, or LATENT.
Readback levels (sources):
  U944 (SCES307K, Nov 2026): VIH 0.7 x VCC, VIL 0.3 x VCC at VCC 4.5-5.5 V; VOL <= 0.1 V at 100 uA; II <= +-5 uA;
    Ioff <= +-10 uA (VCC = 0); NO powered off-state output leakage is published -> taken as <= Ioff [EST]
  STM32U585 input: VIL 0.3 x VDD, VIH 0.7 x VDD (DS13086, as the change order; not re-read); input leakage <= 1 uA [EST]
  3V3_MAIN 3.135 / 3.300 / 3.465 V (change order CALC-B1); 5V0_SYS 4.75 / 4.90 / 5.25 V
  Off-state (Z) leakage at the reader node: 'est' 1 uA total [EST, DA5]; 'max' 10 uA (U944 Ioff) + 1 uA (STM32) [datasheet max]
Run: python3 -I gate09.py [max] [r100]   ('max': datasheet-maximum leakage; 'r100': R436/R437 at the change order's 100 k instead of WP-B's drawn 47 k)

Revision 0.4 header follows.

NOT FOR CONSTRUCTION — unreviewed design. Behavioural evaluation [SIM-B]; nothing has been built or measured.
SPDX-License-Identifier: CERN-OHL-S-2.0

Reads the drawn gate network from specs/09_interlock.toml (parts U939-U943, U902, R981-R987, R902, R949) and checks
that the pins are wired as this model assumes, then evaluates it with VOLTAGES, not just logic: every driver has an
output level, every input is judged against its datasheet thresholds at both supply corners, and a level that lands
between VIL and VIH is reported as UNDEFINED (counted as a failure).

Levels and thresholds (source):
  3V3_MAIN, 3V3_SUP 3.20 / 3.40 V; 5V0_SYS 4.90 / 5.25 V                     [EST: §B1.6 min 4.9 V; +5 % top]
  PERMIT_OK (TLV7031), LOWV_OK (sheet 07 comparator): VOH >= VCC - 0.4 V     [EST, as WP-D §3.6 '>= 2.8 V']
  CHILD_V_OK (TLV9031): VOH >= VCC - 0.175 V, VOL <= 0.175 V at 4 mA         (SNOSDA3H, as WP-C notes)
  DRY_RUN (STM32 GPIO): VOH >= VDD - 0.4 V                                    [EST: usual STM32 figure]
  SN74LV1T32 / 1T04 at VCC 4.5-5.0 V: VIH 2.03 V, VIL 0.8 V; at 5.5 V: 2.11 V (SCLS741D §6.5, -40...125 C);
    VOH >= VCC - 0.1 V at 20 uA, VOL <= 0.1 V
  SN74LVC1G11 at VCC 3.0-3.6 V: VIH 2.0 V, VIL 0.8 V (SCES487J); VOH >= VCC - 0.1 V at 100 uA
  SN74LVC1G17 at VCC 3.0 V: VT+ <= 0.640 x VCC, VT- >= 0.297 x VCC (SCES351Y)
  TPS22918 ON: VIH 1.0 V, VIL 0.5 V (SLVSD76C)
  MODE_CHILD_N: 10 k pull-up on 04 to 3V3_MAIN, switch to GND through R616 1 k on 06
"""
import os, sys, tomllib, itertools

HERE = os.path.dirname(os.path.abspath(__file__))
LEAK = (10e-6 + 1e-6) if 'max' in sys.argv[1:] else 1e-6     # off-state leakage at each readback node (A)
R_PU = 100e3 if 'r100' in sys.argv[1:] else 47e3            # R436 / R437 on 04: 47 k as drawn by WP-B (rev 0.5); 'r100' = the change order's 100 k
U944_II = 5e-6 if 'max' in sys.argv[1:] else 0.0               # U944 input leakage loading CHILD_OK / DRY_OK
U943_II = 5e-6 if 'max' in sys.argv[1:] else 0.0               # U943 input leakage (SCES487J, II <= +-5 uA)
SPEC = os.path.normpath(os.path.join(HERE, '../../specs/09_interlock.toml'))


def pins(spec, ref):
    d = tomllib.load(open(spec, 'rb'))
    for p in d['part']:
        if p['ref'] == ref:
            if 'pins' in p:
                out = {}
                for l in p['pins'].splitlines():
                    l = l.split('#')[0].strip()
                    if l:
                        f = l.split()
                        out[int(f[0])] = f[2]
                return p['value'], out
            return p['value'], {1: p['between'][0], 2: p['between'][1]}
    raise KeyError(ref)


# ---- check the drawn wiring against the model below (pin numbers from the datasheets)
EXPECT = {
    'U939': ('SN74LVC1G17DBVR', {2: 'MODE_CHILD_N', 4: 'MC_ADULT', 5: '3V3_MAIN', 3: 'GND'}),
    'U940': ('SN74LV1T32DBVR', {1: 'MC_ADULT', 2: 'CHILD_V_OK', 4: 'CHILD_OK', 5: '5V0_SYS', 3: 'GND'}),
    'U941': ('SN74LV1T04DBVR', {2: 'DRY_RUN', 4: 'DRY_N', 5: '5V0_SYS', 3: 'GND'}),
    'U942': ('SN74LV1T32DBVR', {1: 'DRY_N', 2: 'LOWV_OK', 4: 'DRY_OK', 5: '5V0_SYS', 3: 'GND'}),
    'U943': ('SN74LVC1G11DBVR', {1: 'PERMIT_OK', 3: 'CHILD_OK', 6: 'DRY_OK', 4: 'SW2A_EN', 5: '3V3_SUP', 2: 'GND'}),
    'U902': ('TPS22918DBVR', {3: 'SW2A_EN'}),
    'R981': ('100k', {1: 'CHILD_V_OK', 2: 'GND'}), 'R982': ('100k', {1: 'DRY_RUN', 2: 'GND'}),
    'R983': ('100k', {1: 'MC_ADULT', 2: '3V3_MAIN'}), 'R984': ('47k', {1: 'CHILD_OK', 2: 'GND'}),
    'R985': ('100k', {1: 'DRY_N', 2: '5V0_SYS'}), 'R986': ('47k', {1: 'DRY_OK', 2: 'GND'}),
    'R987': ('100k', {1: 'SW2A_EN', 2: 'GND'}), 'R902': ('100k', {1: 'PERMIT_OK', 2: 'GND'}),
    'R949': ('100k', {1: 'LOWV_OK', 2: 'GND'}),
    'U944': ('SN74LVC2G06DBVR', {1: 'CHILD_OK', 2: 'GND', 3: 'DRY_OK', 4: 'DRY_OK_RB_N', 5: '5V0_SYS', 6: 'CHILD_OK_RB_N'}),
}
wiring_ok = True
for ref, (v, exp) in EXPECT.items():
    gv, gp = pins(SPEC, ref)
    for k, net in exp.items():
        if gp.get(k) != net or gv != v:
            print(f'WIRING MISMATCH {ref}: pin {k} drawn {gp.get(k)} value {gv}, model expects {net} {v}')
            wiring_ok = False
print('RESULT wiring of U939-U944, U902 ON and R981-R987 matches the model:', 'yes' if wiring_ok else 'NO')
print(f'RESULT pull-ups R436/R437 {R_PU/1e3:.0f} k; leakage case: {"datasheet MAX" if "max" in sys.argv[1:] else "EST"}: off-state leakage at each readback node {LEAK*1e6:.0f} uA, '
      f'U944+U943 input leakage on CHILD_OK/DRY_OK {(U944_II+U943_II)*1e6:.0f} uA')

# ---- level model
R_DEF = {n: float(pins(SPEC, r)[0].rstrip('k')) * 1e3 for r, n in (('R984', 'CHILD_OK'), ('R986', 'DRY_OK'))}
LV1T_VIH = lambda vcc: 2.03 if vcc <= 5.0 else 2.11
LV1T_VIL = 0.8


class Undef(Exception):
    pass


def judge(v, vih, vil, what):
    if v >= vih:
        return 1
    if v <= vil:
        return 0
    raise Undef(f'{what} = {v:.2f} V between VIL {vil} and VIH {vih}')


def evaluate(sc, sup, fault, rb_only=False):
    """sc: scenario inputs (logic); sup: rail voltages; fault: (kind, target, value). Returns SW2a ON level 0/1."""
    m33, s33, v5 = sup['3V3_MAIN'], sup['3V3_SUP'], sup['5V0_SYS']
    if fault[0] == 'rail_off':
        if fault[1] == '3V3_MAIN':
            m33 = 0.0
        if fault[1] == '3V3_SUP':
            s33 = 0.0
        if fault[1] == '5V0_SYS':
            v5 = 0.0
    dead = fault[1] if fault[0] == 'dead' else None

    def stuck(net, v):
        if fault[0] == 'stuck' and fault[1] == net:
            return {'H': {'3V3': None}, 'L': 0.0}[fault[2]] if fault[2] == 'L' else 'H'
        if fault[0] == 'open' and fault[1] == net:
            return 'OPEN'
        return v

    rail_of = {'MC_ADULT': m33, 'CHILD_OK': v5, 'DRY_N': v5, 'DRY_OK': v5, 'SW2A_EN': s33,
               'PERMIT_OK': s33, 'LOWV_OK': m33, 'CHILD_V_OK': s33, 'DRY_RUN': s33, 'MODE_CHILD_N': m33}
    # pull resistors (value None = no pull on this sheet): to rail name or GND
    pull = {'CHILD_V_OK': 0.0, 'DRY_RUN': 0.0, 'PERMIT_OK': 0.0, 'LOWV_OK': 0.0, 'MC_ADULT': m33, 'CHILD_OK': 0.0,
            'DRY_N': v5, 'DRY_OK': 0.0, 'SW2A_EN': 0.0, 'MODE_CHILD_N': m33}
    if fault[0] == 'pull_open':
        pull[fault[1]] = None
    if fault[0] == 'pull_short':
        # the pull resistor shorted: the net is tied to the resistor's far end
        pass

    def net(name, driven):
        """driven: voltage from the driver, or None if the driver is dead / unpowered (high impedance)."""
        if fault[0] == 'pull_short' and fault[1] == name:
            return pull[name]
        if fault[0] == 'stuck' and fault[1] == name:
            return rail_of[name] if fault[2] == 'H' and rail_of[name] > 0 else (3.3 if fault[2] == 'H' else 0.0)
        if fault[0] == 'open' and fault[1] == name:
            driven = None
        if driven is None:
            p = pull.get(name)
            if p is None:
                raise Undef(f'{name} floating')
            if name in ('CHILD_OK', 'DRY_OK') and p == 0.0:
                return (U944_II + U943_II) * R_DEF[name]   # input leakage of U943 + U944 into the drawn default (R984/R986)
            return p
        return driven

    # external sources (each behind its own driver on its own rail)
    def src(name, logic, vcc, droop):
        if vcc <= 0.0:
            return None          # unpowered source: high impedance (or pulled low by its own sheet)
        return (vcc - droop) if logic else 0.1
    permit = net('PERMIT_OK', src('PERMIT_OK', sc['PERMIT_OK'], s33, 0.4))
    lowv = net('LOWV_OK', src('LOWV_OK', sc['LOWV_OK'], m33, 0.4))
    cvok = net('CHILD_V_OK', src('CHILD_V_OK', sc['CHILD_V_OK'], s33, 0.175))
    dry = net('DRY_RUN', src('DRY_RUN', sc['DRY_RUN'], s33, 0.4))
    # mode switch: pole to GND through R616 1 k against 10 k up
    mcn_drv = (m33 / 11.0) if sc['CHILD'] else m33
    mcn = net('MODE_CHILD_N', mcn_drv if m33 > 0 else None)
    # U939 Schmitt buffer on 3V3_MAIN
    if dead == 'U939' or m33 <= 0:
        mca = net('MC_ADULT', None)
    else:
        if mcn >= 0.640 * m33:
            l = 1
        elif mcn <= 0.297 * m33:
            l = 0
        else:
            raise Undef(f'MODE_CHILD_N {mcn:.2f} V in the Schmitt band')
        mca = net('MC_ADULT', m33 - 0.1 if l else 0.1)
    # U940, U941, U942 on 5V0_SYS (LV1T)
    if dead == 'U940' or v5 <= 0:
        cok = net('CHILD_OK', None if v5 > 0 else 0.0)
    else:
        a = judge(mca, LV1T_VIH(v5), LV1T_VIL, 'MC_ADULT')
        b = judge(cvok, LV1T_VIH(v5), LV1T_VIL, 'CHILD_V_OK')
        cok = net('CHILD_OK', v5 - 0.1 if (a or b) else 0.1)
    if dead == 'U941' or v5 <= 0:
        dn = net('DRY_N', None if v5 > 0 else 0.0)
    else:
        dn = net('DRY_N', 0.1 if judge(dry, LV1T_VIH(v5), LV1T_VIL, 'DRY_RUN') else v5 - 0.1)
    if dead == 'U942' or v5 <= 0:
        dok = net('DRY_OK', None if v5 > 0 else 0.0)
    else:
        a = judge(dn, LV1T_VIH(v5), LV1T_VIL, 'DRY_N')
        b = judge(lowv, LV1T_VIH(v5), LV1T_VIL, 'LOWV_OK')
        dok = net('DRY_OK', v5 - 0.1 if (a or b) else 0.1)
    # U943 LVC1G11 on 3V3_SUP
    undef_sw = None
    try:
        if dead == 'U943' or s33 <= 0:
            en = net('SW2A_EN', None)
        else:
            a = judge(permit, 2.0, 0.8, 'PERMIT_OK')
            b = judge(cok, 2.0, 0.8, 'CHILD_OK')
            c = judge(dok, 2.0, 0.8, 'DRY_OK')
            en = net('SW2A_EN', s33 - 0.1 if (a and b and c) else 0.1)
        sw = judge(en, 1.0, 0.5, 'U902 ON')
    except Undef as e:
        sw, en, undef_sw = 'U', None, e
    # ---- readbacks (rev 0.5): U944 on 5V0_SYS, open drain, pulled up on 04 to 3V3_MAIN
    rb = {}
    for rbnet, inp in (('CHILD_OK_RB_N', cok), ('DRY_OK_RB_N', dok)):
        if m33 <= 0:
            rb[rbnet] = 'R'                      # reader unpowered
            continue
        if fault[0] == 'stuck' and fault[1] == rbnet:
            v = m33 if fault[2] == 'H' else 0.0
        elif fault[0] == 'pull_open' and fault[1] == rbnet:
            v = None                             # R436/R437 open (sheet 04): node floats
        elif dead == 'U944' or v5 <= 0:
            v = m33 - LEAK * R_PU                # Ioff: high impedance
        else:
            l = judge(inp, 0.7 * v5, 0.3 * v5, f'U944 input from {rbnet[:-5]}')
            v = (m33 / R_PU) * 25.0 if l else m33 - LEAK * R_PU
        if v is None:
            rb[rbnet] = 'U'
        else:
            try:
                rb[rbnet] = judge(v, 0.7 * m33, 0.3 * m33, f'{rbnet} at the main')
            except Undef:
                rb[rbnet] = 'U'
    if m33 <= 0:
        rb['LOWV_OK'] = 'R'
    else:
        vl = lowv - (1e-6 * 100e3 if lowv > 0 else 0.0)  # R438 100 k series (unchanged), STM32 leakage 1 uA [EST]
        try:
            rb['LOWV_OK'] = judge(vl, 0.7 * m33, 0.3 * m33, 'LOWV_OK at PE12')
        except Undef:
            rb['LOWV_OK'] = 'U'
    if undef_sw is not None and not rb_only:
        raise undef_sw
    return sw, en, rb


SCEN = {
    # name: inputs, expected SW2a
    'A  adult rescue (cap ~1,950 V)': (dict(PERMIT_OK=1, CHILD=0, CHILD_V_OK=0, DRY_RUN=0, LOWV_OK=0), 1),
    'C  child rescue (cap ~1,151 V)': (dict(PERMIT_OK=1, CHILD=1, CHILD_V_OK=1, DRY_RUN=0, LOWV_OK=0), 1),
    'CX child, cap above ceiling':    (dict(PERMIT_OK=1, CHILD=1, CHILD_V_OK=0, DRY_RUN=0, LOWV_OK=0), 0),
    'T2 dry run, empty, adult':       (dict(PERMIT_OK=1, CHILD=0, CHILD_V_OK=1, DRY_RUN=1, LOWV_OK=1), 1),
    'T2c dry run, empty, child':      (dict(PERMIT_OK=1, CHILD=1, CHILD_V_OK=1, DRY_RUN=1, LOWV_OK=1), 1),
    'DX dry run, cap charged':        (dict(PERMIT_OK=1, CHILD=0, CHILD_V_OK=0, DRY_RUN=1, LOWV_OK=0), 0),
    'NP no permit':                   (dict(PERMIT_OK=0, CHILD=0, CHILD_V_OK=1, DRY_RUN=0, LOWV_OK=1), 0),
}
CORNERS = {'low rails': {'3V3_MAIN': 3.135, '3V3_SUP': 3.135, '5V0_SYS': 4.75},
           'high rails': {'3V3_MAIN': 3.465, '3V3_SUP': 3.465, '5V0_SYS': 5.25},
           'mixed (3V3 low, 5V high)': {'3V3_MAIN': 3.135, '3V3_SUP': 3.135, '5V0_SYS': 5.25}}

NETS_IN = ['PERMIT_OK', 'MODE_CHILD_N', 'CHILD_V_OK', 'DRY_RUN', 'LOWV_OK']
NETS_INT = ['MC_ADULT', 'CHILD_OK', 'DRY_N', 'DRY_OK', 'SW2A_EN']
FAULTS = [('none', '', '')]
for n in NETS_IN + NETS_INT:
    FAULTS += [('stuck', n, 'H'), ('stuck', n, 'L'), ('open', n, '')]
for g in ['U939', 'U940', 'U941', 'U942', 'U943', 'U944']:
    FAULTS.append(('dead', g, ''))
for n in ['CHILD_V_OK', 'DRY_RUN', 'MC_ADULT', 'CHILD_OK', 'DRY_N', 'DRY_OK', 'SW2A_EN']:
    FAULTS += [('pull_open', n, ''), ('pull_short', n, '')]
for n in ['CHILD_OK_RB_N', 'DRY_OK_RB_N']:      # U944 outputs (1Y, 2Y) and the far-end pull-ups R436/R437 (sheet 04)
    FAULTS += [('stuck', n, 'H'), ('stuck', n, 'L'), ('pull_open', n, '')]
for r in ['3V3_MAIN', '3V3_SUP', '5V0_SYS']:
    FAULTS.append(('rail_off', r, ''))


def classify(res):
    """res: {scenario: value or 'U'}. Returns (effect, found_by)."""
    bad = []
    ok = lambda k: res[k] == SCEN[k][1]
    a, c = ok('A  adult rescue (cap ~1,950 V)'), ok('C  child rescue (cap ~1,151 V)')
    if not a and not c:
        bad.append('BLOCKS ALL SHOCKS')
    elif not a:
        bad.append('BLOCKS ADULT SHOCKS')
    elif not c:
        bad.append('BLOCKS CHILD SHOCKS')
    if not ok('CX child, cap above ceiling'):
        bad.append('child gate ABSENT')
    if not ok('DX dry run, cap charged'):
        bad.append('dry-run gate ABSENT')
    if not ok('NP no permit'):
        bad.append('PERMIT BYPASSED')
    if not bad:
        bad.append('no effect')
    found = []
    if not ok('T2 dry run, empty, adult'):
        found.append('T-2 (switch-on)')
    elif not ok('T2c dry run, empty, child'):
        found.append('T-2 only with the switch in CHILD')
    return '; '.join(bad), found


# ---- readback checks of HARDWARE_DESIGN v0.5 §B14.6: (check, scenario inputs, {readback: expected 0/1})
#   readback logic: CHILD_OK_RB_N / DRY_OK_RB_N 0 = low = gate passes; LOWV_OK 1 = high = capacitor below ~57 V
RB = [
    ('RB-1', dict(PERMIT_OK=0, CHILD=0, CHILD_V_OK=1, DRY_RUN=0, LOWV_OK=1), {'CHILD_OK_RB_N': 0, 'DRY_OK_RB_N': 0, 'LOWV_OK': 1}),
    ('RB-1', dict(PERMIT_OK=0, CHILD=1, CHILD_V_OK=1, DRY_RUN=0, LOWV_OK=1), {'CHILD_OK_RB_N': 0, 'DRY_OK_RB_N': 0, 'LOWV_OK': 1}),
    ('RB-2', dict(PERMIT_OK=0, CHILD=0, CHILD_V_OK=1, DRY_RUN=0, LOWV_OK=0), {'LOWV_OK': 0}),
    ('RB-2', dict(PERMIT_OK=0, CHILD=0, CHILD_V_OK=1, DRY_RUN=0, LOWV_OK=1), {'LOWV_OK': 1}),
    ('RB-4', dict(PERMIT_OK=0, CHILD=0, CHILD_V_OK=1, DRY_RUN=0, LOWV_OK=0), {'DRY_OK_RB_N': 0}),
    ('RB-4', dict(PERMIT_OK=0, CHILD=0, CHILD_V_OK=1, DRY_RUN=1, LOWV_OK=0), {'DRY_OK_RB_N': 1}),
    ('RB-5', dict(PERMIT_OK=0, CHILD=0, CHILD_V_OK=0, DRY_RUN=0, LOWV_OK=0), {'CHILD_OK_RB_N': 0}),
    ('RB-6', dict(PERMIT_OK=0, CHILD=0, CHILD_V_OK=0, DRY_RUN=0, LOWV_OK=0), {'CHILD_OK_RB_N': 0, 'DRY_OK_RB_N': 0}),
    ('RB-6', dict(PERMIT_OK=0, CHILD=1, CHILD_V_OK=1, DRY_RUN=0, LOWV_OK=0), {'CHILD_OK_RB_N': 0, 'DRY_OK_RB_N': 0}),
]


def rb_found(sup, f):
    """Which RB checks see the fault (a reading differs, or is UNDEFINED = 'maybe')."""
    hit, maybe = [], []
    for chk, inp, exp in RB:
        try:
            _, _, rb = evaluate(inp, sup, f, rb_only=True)
        except Undef:
            maybe.append(chk)
            continue
        for k, e in exp.items():
            if rb[k] == 'U':
                maybe.append(chk)
            elif rb[k] == 'R':
                pass
            elif rb[k] != e:
                hit.append(chk)
    return sorted(set(hit)), sorted(set(maybe) - set(hit))


# Faults on nets that something else already reads (not a simulation result: from the contract / change order)
OTHER_CHECKS = {
    'PERMIT_OK': 'F-8 (b) (rail must stay down with request + no permit)',
    'SW2A_EN': 'F-8 (b) for stuck high (as a shorted SW2a)',
    'MODE_CHILD_N': 'firmware mode check D-60 (main reads MODE_CHILD_N and MODE_ADULT_N)',
    'CHILD_V_OK': 'weekly level check T-11 (supervisor reads CHILD_V_OK via R519)',
    'DRY_RUN': 'main and supervisor read DRY_RUN back (FW-11c, R435 / own pin)',
    'LOWV_OK': 'sheet 07 / existing LOWV_OK checks',
}


out = []
worst_margin = {}
for cname, sup in CORNERS.items():
    out.append(f'## supply corner: {cname} {sup}')
    for f in FAULTS:
        res = {}
        for sname, (inp, exp) in SCEN.items():
            try:
                v, en, _ = evaluate(inp, sup, f)
                res[sname] = v
            except Undef as e:
                res[sname] = 'U'
                out.append(f'   UNDEFINED LEVEL in {f} / {sname}: {e}')
        eff, found = classify(res)
        rbh, rbm = rb_found(sup, f)
        # 'T-2' = the existing switch-on real-permit dry run (T-1...T-5 steps, unchanged since rev 0.4)
        if rbh:
            found.insert(0, '+'.join(rbh))
        if rbm:
            found.append('UNDEFINED level at ' + '+'.join(rbm))
        if f[0] == 'rail_off' and f[1] == '3V3_MAIN':
            found.append('main controller unpowered: no readback, no request possible (U907)')
        if f[0] in ('stuck', 'open', 'pull_short') and f[1] in OTHER_CHECKS and eff != 'no effect':
            found.append('also: ' + OTHER_CHECKS[f[1]])
        if eff != 'no effect' and not found:
            found.append('LATENT (no self-test sees it)')
        tag = ' '.join(x for x in f if x)
        out.append(f'RESULT {cname:25s} fault={tag:28s} -> {eff:45s} found_by={",".join(found) or "-"} '
                   f'[{" ".join(str(res[k]) for k in SCEN)}]')
# level margins in the fault-free case at each corner
out.append('## level margins (fault-free), worst over scenarios: V above VIH or below VIL')
for cname, sup in CORNERS.items():
    m33, s33, v5 = sup['3V3_MAIN'], sup['3V3_SUP'], sup['5V0_SYS']
    rows = [
        ('CHILD_V_OK high into U940 (LV1T @5V)', s33 - 0.175 - LV1T_VIH(v5)),
        ('DRY_RUN high into U941', s33 - 0.4 - LV1T_VIH(v5)),
        ('LOWV_OK high into U942', m33 - 0.4 - LV1T_VIH(v5)),
        ('MC_ADULT high into U940', m33 - 0.1 - LV1T_VIH(v5)),
        ('3.3 V signals low (0.175 V) below LV1T VIL', LV1T_VIL - 0.175),
        ('PERMIT_OK high into U943 (LVC @3V3_SUP)', s33 - 0.4 - 2.0),
        ('CHILD_OK / DRY_OK high (5 V) into U943', v5 - 0.1 - 2.0),
        ('U943 high into U902 ON (VIH 1 V)', s33 - 0.1 - 1.0),
        ('MODE_CHILD_N low (1 k / 11 k) below U939 VT- min', 0.297 * m33 - m33 / 11),
        ('MODE_CHILD_N high above U939 VT+ max', m33 - 0.640 * m33),
        ('CHILD_OK/DRY_OK high above U944 VIH 0.7 x VCC', v5 - 0.1 - 0.7 * v5),
        ('CHILD_OK/DRY_OK default (dead driver) below U944 VIL', 0.3 * v5 - (U944_II + U943_II) * max(R_DEF.values())),
        ('CHILD_OK/DRY_OK default (dead driver) below U943 VIL', 0.8 - (U944_II + U943_II) * max(R_DEF.values())),
        ('readback low (passing) below STM32 VIL 0.3 x VDD', 0.3 * m33 - (m33 / R_PU) * 25.0),
        ('readback high (blocking / U944 off) above VIH 0.7 x VDD', (m33 - LEAK * R_PU) - 0.7 * m33),
        ('LOWV_OK high at PE12 through R438 above VIH', (m33 - 0.4 - 1e-6 * 100e3) - 0.7 * m33),
    ]
    for what, mg in rows:
        out.append(f'RESULT margin {cname:25s} {what:48s} {mg:+.2f} V')
print('\n'.join(out))
