# NOT FOR CONSTRUCTION — unreviewed design. Calculated results only; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
"""WP-G revision 0.5 arithmetic on sheet 13 AS DRAWN (CALC-G1, the R1327 preload, the planner's phase lengths).

Reads the drawn values from ../../specs/13_hv_bridge.toml (R1301, R1397, R1398, R1326, R1327) and the capacitance
from ../../system-figures.toml, so a change on the sheet shows up here. Worst-case LINEAR arithmetic [CALC]; the
resistive peaks are upper bounds (L1301 30 uH slows the rise; the SPICE runs in this folder include it).
Maker figures used [SPEC]: Ohmite 100 & 200 Series rev 6/21-1, type AS 251: 400 J single pulse (< 10 ms), 2,500 V
rated peak, 190 A "approaching rated energy", 3.5 W, 3.0 g body (research_notes/rev5-maker-data.md §1).
Murata KDC_MGJ2_F01: 10 % minimum load (MGJ2D052005SC: -5 V at 40 mA -> 4.0 mA).
Run: python3 -I calc_g5.py   (Python 3.11+, stdlib only). Also: python3 -I calc_g5.py --plan <R> prints "p1 p2" (us).
"""
import math
import os
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(HERE, '..', '..', 'specs', '13_hv_bridge.toml'), 'rb') as fh:
    SPEC = tomllib.load(fh)
with open(os.path.join(HERE, '..', '..', 'system-figures.toml'), 'rb') as fh:
    FIG = tomllib.load(fh)
PARTS = {p['ref']: p for p in SPEC['part']}


def ohms(ref):
    v = PARTS[ref]['value'].split()[0]
    mult = 1.0
    if v.endswith('R'):
        v = v[:-1]
    elif v.endswith('k'):
        v, mult = v[:-1], 1e3
    return float(v.replace('R', '.')) * mult


C_NOM = FIG['capacitor']['capacitance']['nom'] * 1e-6
C_MAX = FIG['capacitor']['capacitance']['max'] * 1e-6
RINT = 5.0  # planner's model figure (D-23), as aed-waveform and sim/rev4/bands.py


def deliver(v0, r, t1, t2, c, rint=RINT):
    tau = c * (r + rint)
    v2 = v0 * math.exp(-(t1 + t2) / tau)
    return 0.5 * c * (v0 * v0 - v2 * v2) * r / (r + rint)


def planner(v, r, target=150.0):
    """aed-waveform planner as re-implemented in sim/rev4/bands.py: phase 1 in us, phase 2 = 2/3 clamped 2-6.7 ms."""
    def p2of(p1):
        return max(2000, min(6700, round(p1 * 2 / 3)))

    def e(p1):
        return deliver(v, r, p1 * 1e-6, p2of(p1) * 1e-6, C_NOM)
    lo, hi = 3000, 10000
    if e(lo) >= target:
        return lo, p2of(lo)
    if e(hi) <= target:
        return hi, p2of(hi)
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if e(mid) >= target:
            hi = mid
        else:
            lo = mid
    p1 = lo if target - e(lo) <= e(hi) - target else hi
    return p1, p2of(p1)


def par(*rs):
    g = sum(1.0 / r for r in rs if r is not None)
    return 1.0 / g


def bank_calc(bank, tag):
    """CALC-G1 and per-shock arithmetic for a bank of equal +-5 % elements."""
    tol = 0.05  # J = +-5 % (description, maker scheme)
    n = len(bank)
    rn = par(*bank)
    rlo = par(*[b * (1 - tol) for b in bank])
    rhi = par(*[b * (1 + tol) for b in bank])
    r1n = par(*bank[:-1])
    print('\n######## %s: %d x %.1f ohm' % (tag, n, bank[0]))
    print('   all %d: %.2f ohm nominal, %.2f-%.2f ohm; one open: %.2f ohm nominal, %.2f-%.2f ohm'
          % (n, rn, rlo, rhi, r1n, r1n * (1 - tol), r1n * (1 + tol)))
    print('== CALC-G1: full dump (S-4 case B) into the bank, resistive bound, C %.0f uF' % (C_MAX * 1e6))
    print('   hottest element = lowest part (-5 %) with the others at +5 %; rest of path 0.6-0.8 ohm (cap ESR, L1301,'
          ' shorted switches, shunt)')
    worst = {}
    for v0, what in ((2200.0, 'capacitor rating'), (2140.0, 'latch top')):
        for nopen in (0, 1):
            elems = [bank[0] * (1 - tol)] + [b * (1 + tol) for b in bank[1:n - nopen]]
            rs = par(*elems)
            share = (1 / elems[0]) / (1 / rs)
            for rest in (0.6, 0.8):
                es = 0.5 * C_MAX * v0 * v0
                erb = es * rs / (rs + rest)
                ipk = v0 / (rs + rest)
                vrs = v0 * rs / (rs + rest)
                eh = erb * share
                ih = ipk * share
                key = (v0, nopen)
                w = worst.setdefault(key, [0, 0, 0])
                worst[key] = [max(w[0], eh), max(w[1], ih), max(w[2], vrs)]
                print('   %6.1f V (%s), %d open, R_S %.2f, rest %.1f: stored %.0f J, bank %.0f J, hottest %.1f %% = '
                      '%.0f J (400 J: %.0f %%), peak %.0f A (190 A), %.0f V across (2,500 V)'
                      % (v0, what, nopen, rs, rest, es, erb, share * 100, eh, eh / 4, ih, vrs))
        r1h = r1n * (1 + tol)
        print('   %6.1f V: highest voltage across the bank (R_S %.2f, rest 0.6): %.0f V; one open (%.2f ohm): %.0f V'
              % (v0, rhi, v0 * rhi / (rhi + 0.6), r1h, v0 * r1h / (r1h + 0.6)))
    for (v0, nopen), (eh, ih, vrs) in sorted(worst.items()):
        print('   WORST %6.1f V, %d open: hottest element <= %.0f J, <= %.0f A, <= %.0f V' % (v0, nopen, eh, ih, vrs))
    print('== per adult shock (planner 150 J at 1,950 V, D-23 model 5 ohm; C 100 uF)')
    share = (1 / (bank[0] * (1 - tol))) / (1 / par(*([bank[0] * (1 - tol)] + [b * (1 + tol) for b in bank[1:]])))
    for r in (25.0, 175.0):
        p1, p2 = planner(1950.0, r)
        ed = deliver(1950.0, r, p1 * 1e-6, p2 * 1e-6, C_NOM)
        erb = ed * rn / r
        print('   %3.0f ohm: phase 1 %d us, phase 2 %d us; patient %.1f J; bank about %.1f J; hottest element %.1f J; '
              'peak %.1f A total, %.1f A per element (equal share)'
              % (r, p1, p2, ed, erb, erb * share, 1950 / (r + RINT), 1950 / (r + RINT) / n))
        # one element open, fixed phase lengths: R_int = 5 - rn + r_open (nominal and +5 % corner)
        for ro in (r1n, r1n * (1 + tol)):
            e1 = deliver(1950.0, r, p1 * 1e-6, p2 * 1e-6, C_NOM, RINT - rn + ro)
            print('        one open (R_S %.2f ohm): patient %.1f J = %+.1f %% (fixed phase lengths, share and '
                  'truncation)' % (ro, e1, (e1 / ed - 1) * 100))
    print('   10 shocks in 1,300 s at 25 ohm: hottest element %.0f mW average (3.5 W rated)' %
          (10 * 150 * rn / 25 * share / 1300 * 1000))


def main():
    if len(sys.argv) == 3 and sys.argv[1] == '--plan':
        print('%d %d' % planner(1950.0, float(sys.argv[2])))
        return
    refs = [r for r in ('R1301', 'R1397', 'R1398', 'R1399') if r in PARTS and 'R_S' in PARTS[r]['fields']['DocRef']]
    drawn = [ohms(r) for r in refs]
    assert len(set(drawn)) == 1, drawn
    print('# calc_g5.py [CALC] WP-G revision 0.5, sheet 13 as drawn (specs/13_hv_bridge.toml)')
    print('# NOT FOR CONSTRUCTION - unreviewed design. Arithmetic on published figures; nothing built or measured.')
    print('== drawn R_S bank: %s = %d x %.1f ohm +-5 %% (type AS 251, 400 J, 2,500 V, 190 A each)'
          % (', '.join(refs), len(drawn), drawn[0]))
    bank_calc(drawn, 'DRAWN')
    alt = [16.0] * 4 if len(drawn) == 3 else [12.0] * 3
    bank_calc(alt, 'ALTERNATIVE (P5-1 comparison, not drawn)')

    print('\n== R1327 preload (K-9, G5-5): MGJ2D052005SC -5 V output, 40 mA rated, 10 % minimum = 4.0 mA')
    for ref, vnom, imin in (('R1327', 5.0, 4.0), ('R1326', 20.0, 8.0)):
        r = ohms(ref)
        inom = vnom / r * 1e3
        ilo = vnom * 0.96 / (r * 1.01) * 1e3
        pnom = vnom ** 2 / r * 1e3
        phi = (vnom * 1.25) ** 2 / r * 1e3
        print('   %s %.2f k on %.0f V: %.2f mA nominal, %.2f mA at -4 %% rail and +1 %% resistor (needs >= %.1f mA: %s);'
              ' %.0f mW nominal, %.0f mW at 1.25 x rail (footprint %s)'
              % (ref, r / 1e3, vnom, inom, ilo, imin, 'met' if ilo >= imin else 'NOT met', pnom, phi,
                 PARTS[ref]['footprint'].split(':')[1]))
    print('   (drivers\' output-side supply current adds to both; not counted. The 1.25 x rail is the runaway the preload'
          ' exists to prevent: with the preload fitted the rail stays inside the +4 % envelope)')

    print('\n== MSC090SDA330B2 (G5-6): the simulation models of ../rev4-wpg against DS00004450C typical C_J (f = 1 MHz)')
    import re
    for lib in ('dfw_lo', 'dfw_nom', 'dfw_hi'):
        with open(os.path.join(HERE, '..', 'rev4-wpg', lib + '.lib')) as fh:
            m = re.search(r'cjo=([0-9.]+)n vj=([0-9.]+) m=([0-9.]+)', fh.read())
        cjo, vj, mm = float(m.group(1)) * 1e-9, float(m.group(2)), float(m.group(3))
        cells = []
        for v, typ in ((1.0, 6326e-12), (1100.0, 361e-12), (2200.0, 256e-12)):
            c = cjo / (1 + v / vj) ** mm
            cells.append('%5.0f V: %5.0f pF (typ %4.0f, %+.0f %%)' % (v, c * 1e12, typ * 1e12, (c / typ - 1) * 100))
        print('   %-8s %s' % (lib, '; '.join(cells)))
    print('   dfw_lo and dfw_hi bracket the maker\'s typical C_J at all three voltages; dfw_nom is 3-14 % low. The forward'
          ' curve and RS are still the scaled model, not the maker\'s.')

    print('\n== mass (R_S)')
    print('   removed OY39GKE: mass not published; body 19.0 x 7.0 mm (OW/OX/OY sheet) -> about 1.5-2 g [EST,'
          ' ceramic composition about 2.2 g/cm3 x 0.73 cm3]')
    for n, tag in ((len(drawn), 'DRAWN'), (len(alt), 'alternative')):
        print('   %s bank: %d x 3.0 g body [SPEC, typical, excludes caps/leads/coating] = %.1f g; with leads and coating'
              ' about %d x 3.5-4 g = %.1f-%.1f g [EST]; added against the OY: about +%.1f to +%.1f g [EST]'
              % (tag, n, 3.0 * n, n, 3.5 * n, 4.0 * n, 3.5 * n - 2.0, 4.0 * n - 1.5))


if __name__ == '__main__':
    main()
