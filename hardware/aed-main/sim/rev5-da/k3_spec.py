"""k3_spec.py - sheet 12 as drawn (specs/12_bridge_logic.toml) plus the revision 0.5 K-3 change-order rows.

NOT FOR CONSTRUCTION — unreviewed design. Simulation input only; nothing here has been built or measured.
SPDX-License-Identifier: CERN-OHL-S-2.0

Design authority, revision 0.5 (9 December 2026), K-3 / review 3 T-3: the SLOW (INA240) idle path gets its own
arming delay of 40-62 us after the last low-side enable falls; the FAST path keeps LA_OFF10 . LB_OFF10 (11-18 us).

    LS_ON    = G_LA_I OR G_LB_I                       U1280 SN74LVC1G32
    LSO_RC   : LS_ON -> R6240 33.2 k 0.1 % || D1219 BAS116 (anode LS_ON) ; C6204 1.5 nF C0G to GND
    LS_OFF50 = NOT schmitt(LSO_RC)                    U1281 SN74LVC1G14   (high = both low sides off >= 40-62 us)
    IDLE_SEL = (IDLE_RAW AND LS_OFF50) OR IDLE_FST    U1282 SN74LVC1G0832 (A, B, C = pins 1, 3, 6; Y pin 4)
    IDLE_F   = IDLE_SEL AND LA_OFF10 AND LB_OFF10     U1246 as drawn, pin 1 moved from IDLE_ANY to IDLE_SEL
    defaults: R6241 100 k LS_ON-GND; R6242 100 k LS_OFF50-BRIDGE_3V3; R6243 100 k IDLE_SEL-BRIDGE_3V3
    decoupling C6205..C6207 100 nF

The text of the drawn sheet is copied unchanged except U1246 pin 1; the new rows are appended in the pin-table format
so that gen12.py wires them by pin number exactly as it wires the drawn parts. Variants (for single-part faults) drop
or replace a new part. Writes out/12_rev5_k3[_variant].toml and returns the path.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.normpath(os.path.join(HERE, '../../specs/12_bridge_logic.toml'))

GEN = 'generic thick-film chip resistor, 1 %, 100 ppm/K, 0.1 W'


def part(ref, lib, value, body):
    return f'\n[[part]]\nref = "{ref}"\ngroup = "faults"\nlib_id = "{lib}"\nvalue = "{value}"\n{body}\n'


NEW = {
    'U1280': part('U1280', '74xGxx:74LVC1G32', 'SN74LVC1G32DBVR', 'pins = """\n  1    ~          G_LA_I             # A\n'
                  '  2    ~          G_LB_I             # B\n  3    GND        GND                # GND\n'
                  '  4    ~          LS_ON              # Y\n  5    VCC        BRIDGE_3V3         # VCC\n"""'),
    'R6240': part('R6240', 'Device:R', '33.2k 0.1%', 'between = ["LS_ON", "LSO_RC"]'),
    'D1219': part('D1219', 'aed_logic:BAS116LT1G', 'BAS116LT1G', 'pins = """\n  1    A          LS_ON              # anode\n'
                  '  2    NC         NC                 # NC\n  3    K          LSO_RC             # cathode\n"""'),
    'C6204': part('C6204', 'Device:C', '1.5nF', 'between = ["LSO_RC", "GND"]'),
    'U1281': part('U1281', '74xGxx:74LVC1G14', 'SN74LVC1G14DBVR', 'pins = """\n  1    NC         NC                 # NC\n'
                  '  2    ~          LSO_RC             # A\n  3    GND        GND                # GND\n'
                  '  4    ~          LS_OFF50           # Y\n  5    VCC        BRIDGE_3V3         # VCC\n"""'),
    'U1282': part('U1282', '74xGxx:74LVC1G0832', 'SN74LVC1G0832DBVR', 'pins = """\n  1    ~          IDLE_RAW           # A\n'
                  '  2    GND        GND                # GND\n  3    ~          LS_OFF50           # B\n'
                  '  4    ~          IDLE_SEL           # Y\n  5    VCC        BRIDGE_3V3         # VCC\n'
                  '  6    ~          IDLE_FST           # C\n"""'),
    'R6241': part('R6241', 'Device:R', '100k', 'between = ["LS_ON", "GND"]'),
    'R6242': part('R6242', 'Device:R', '100k', 'between = ["LS_OFF50", "BRIDGE_3V3"]'),
    'R6243': part('R6243', 'Device:R', '100k', 'between = ["IDLE_SEL", "BRIDGE_3V3"]'),
    'C6205': part('C6205', 'Device:C', '100nF', 'between = ["BRIDGE_3V3", "GND"]'),
    'C6206': part('C6206', 'Device:C', '100nF', 'between = ["BRIDGE_3V3", "GND"]'),
    'C6207': part('C6207', 'Device:C', '100nF', 'between = ["BRIDGE_3V3", "GND"]'),
}


def build(variant=''):
    """variant: '' (as ordered), 'rev4' (sheet as drawn, no change), 'd_open' (D1219 absent),
    'd_short' (D1219 replaced by 1 mOhm), 'u1246_any' (new parts present but U1246 still on IDLE_ANY)."""
    txt = open(SRC).read()
    if variant == 'alt':
        # ALTERNATIVE (open item K-29, not the ordered change): no new parts; the two leg lockouts themselves are
        # lengthened, R1254 / R1256 10 k thick film -> 33.2 k 0.1 % thin film (same 1.5 nF C0G): both idle paths AND the
        # opposite high side's turn-on then wait 40-62 us after a low side opens
        import re
        for ref in ('R1254', 'R1256'):
            pat = re.compile(r'(ref = "%s"\n(?:.*\n){2})value = "10k"' % ref)
            txt, n = pat.subn(r'\1value = "33.2k 0.1%"', txt)
            assert n == 1, ref
        txt += '\n# ---- probe-only nodes (simulation only)\n'
        txt += ''.join(part('RPRB%d' % i, 'Device:R', '1G', 'between = ["%s", "GND"]' % n)
                       for i, n in enumerate(('LS_OFF50', 'LSO_RC', 'IDLE_SEL'), 1))
    elif variant != 'rev4':
        old = '  1    ~          IDLE_ANY           # A\n  2    GND        GND                # GND\n  3    ~          LA_OFF10'
        assert txt.count(old) == 1, 'U1246 pin 1 row not found exactly once: the drawn sheet changed (R16)'
        if variant != 'u1246_any':
            txt = txt.replace(old, old.replace('IDLE_ANY  ', 'IDLE_SEL  '))
        new = dict(NEW)
        if variant == 'd_open':
            new.pop('D1219')
        if variant == 'd_short':
            new['D1219'] = part('D1219', 'Device:R', '0.001', 'between = ["LS_ON", "LSO_RC"]')
        txt += '\n# ---- revision 0.5 K-3 rows (design authority change order rev5-changes.md WP-D), appended for simulation\n'
        txt += ''.join(new.values())
    else:
        # probe-only nodes so the same waveform list can be written (1 GOhm to GND: no effect on the drawn sheet)
        txt += '\n# ---- probe-only nodes for the rev-0.4 baseline (simulation only)\n'
        txt += ''.join(part('RPRB%d' % i, 'Device:R', '1G', 'between = ["%s", "GND"]' % n)
                       for i, n in enumerate(('LS_OFF50', 'LSO_RC', 'IDLE_SEL'), 1))
    path = os.path.join(HERE, 'out', '12_rev5_k3%s.toml' % (('_' + variant) if variant else ''))
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w').write(txt)
    return path


if __name__ == '__main__':
    for v in ('', 'rev4', 'd_open', 'd_short'):
        print(build(v))
