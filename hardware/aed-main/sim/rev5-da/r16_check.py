"""r16_check.py - rule R16: read the revision 0.5 change order against the drawn pin tables.

NOT FOR CONSTRUCTION — unreviewed design. A consistency check of documents only; nothing built or measured.
SPDX-License-Identifier: CERN-OHL-S-2.0
Every reference the change order calls existing must exist on its sheet (with the value it quotes); every reference it
calls new must not exist yet; every net it names on a sheet must exist there (or be marked new); the three main pins
must be unused today. Run: python3 -I r16_check.py  (prints one line per check, then the number of failures).
"""
import os
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
SP = os.path.join(HERE, '..', '..', 'specs')
sheets = {f[:2]: tomllib.load(open(os.path.join(SP, f), 'rb')) for f in os.listdir(SP) if f.endswith('.toml')}
fails = 0


def parts(sh):
    return {p['ref']: p for p in sheets[sh]['part']}


def nets_of(p):
    if 'between' in p:
        return set(p['between'])
    out = set()
    for line in p.get('pins', '').splitlines():
        line = line.split('#')[0].split()
        if len(line) >= 3:
            out.add(line[2])
    return out


def sheet_nets(sh):
    n = set()
    for p in sheets[sh]['part']:
        n |= nets_of(p)
    return n


def ok(cond, msg):
    global fails
    print(('OK   ' if cond else 'FAIL ') + msg)
    fails += 0 if cond else 1


EXIST = {
    '04': {'R433': '100k', 'R435': None, 'U401': None},
    '07': {'U703': None},
    '08': {'U803': 'TLV9031DBVR', 'U805': 'TLV9031DBVR', 'R820': None, 'C814': None},
    '09': {'U939': 'SN74LVC1G17DBVR', 'U940': 'SN74LV1T32DBVR', 'U941': 'SN74LV1T04DBVR', 'U942': 'SN74LV1T32DBVR',
           'U943': 'SN74LVC1G11DBVR', 'R949': '100k', 'R981': '100k', 'R984': '100k', 'R986': '100k', 'R987': '100k'},
    '10': {'U1008': 'TLV9031DBVR', 'U1009': 'TLV9031DBVR', 'U1012': None, 'U1004': None, 'U1011': None},
    '11': {r: 'GP02-40' for r in ('D1127', 'D1128', 'D1129', 'D1130', 'D1131', 'D1132')},
    '12': {'U1246': 'SN74LVC1G11DBVR', 'U1224': 'SN74LVC1G14DBVR', 'D1206': 'BAS116LT1G', 'C1232': '1.5nF',
           'R1254': '10k', 'R1256': '10k', 'C1234': '1.5nF', 'D1207': 'BAS116LT1G', 'U1225': 'SN74LVC1G14DBVR',
           'R1255': '100k', 'R1257': '100k', 'R1286': '100k', 'U1269': 'SN74LVC1G32DBVR'},
    '13': {'R1301': '3.9R OY 2W', 'R1327': '1.2k', 'D1301': 'MSC090SDA330B2', 'D1302': 'MSC090SDA330B2'},
}
NEW = {'04': ['R436', 'R437', 'R438'], '09': ['U944', 'C974'],
       '13': ['R1397', 'R1398']}
NETS = {'09': ['CHILD_OK', 'DRY_OK', 'LOWV_OK', '5V0_SYS', 'MC_ADULT', 'DRY_N', 'DRY_RUN'],
        '12': ['G_LA_I', 'G_LB_I', 'IDLE_ANY', 'LA_OFF10', 'LB_OFF10', 'LAO_RC', 'LBO_RC', 'P1D', 'BRIDGE_3V3', 'IDLE_F'],
        '13': ['HV_CAP_P', 'HV_BUS_RS', 'LSD_0V', 'LSD_N5V'], '07': ['LOWV_OK'], '08': ['CVK_SNS', 'CVK_REF', 'CHILD_V_OK'],
        '10': ['SA_OK', 'SC_OK', 'CHG_G1', '5V0_SYS']}
NEW_NETS = {'04': ['CHILD_OK_RB_N', 'DRY_OK_RB_N', 'LOWV_OK_M'],
            '09': ['CHILD_OK_RB_N', 'DRY_OK_RB_N']}

for sh, refs in EXIST.items():
    P = parts(sh)
    for r, v in refs.items():
        ok(r in P, f'{sh} {r} exists')
        if r in P and v:
            ok(P[r].get('value', '').startswith(v), f'{sh} {r} value "{P[r].get("value")}" starts with "{v}"')
for sh, refs in NEW.items():
    P = parts(sh)
    for r in refs:
        ok(r not in P, f'{sh} {r} is free (new)')
for sh, ns in NETS.items():
    have = sheet_nets(sh)
    for n in ns:
        ok(n in have, f'{sh} net {n} exists')
for sh, ns in NEW_NETS.items():
    have = sheet_nets(sh)
    for n in ns:
        ok(n not in have, f'{sh} net {n} is new')
# U401 pins 59, 63, 65
pins = {}
for line in parts('04')['U401']['pins'].splitlines():
    f = line.split('#')[0].split()
    if len(f) >= 3 and f[0].isdigit():
        pins[int(f[0])] = (f[1], f[2])
for pin, name in ((59, 'PE8'), (63, 'PE10'), (65, 'PE12')):
    ok(pins.get(pin) == (name, 'NC'), f'04 U401 pin {pin} = {pins.get(pin)} (want {name} NC)')
used = sum(1 for n, net in pins.values() if n[:1] == 'P' and n[1] in 'ABCDEFGH' and net != 'NC')
print(f'INFO 04 U401 port pins with a net today: {used}')
# U1012 pinout family
u12 = {int(l.split()[0]): l.split()[2] for l in parts('10')['U1012']['pins'].splitlines() if l[:1].isdigit()}
ok(u12 == {1: 'SA_OK', 2: 'GND', 3: 'SC_OK', 4: 'CHG_STOP_C_N', 5: '5V0_SYS', 6: 'CHG_STOP_A_N'},
   '10 U1012 2G07 pinout 1A=1 GND=2 2A=3 2Y=4 VCC=5 1Y=6 (the pattern D5-1 copies)')
for r, nets in (('R1254', {'G_LA_I', 'LAO_RC'}), ('R1256', {'G_LB_I', 'LBO_RC'}), ('C1232', {'LAO_RC', 'GND'}),
                ('C1234', {'LBO_RC', 'GND'})):
    ok(set(parts('12')[r]['between']) == nets, f'12 {r} between {sorted(nets)} (K-29 rows D5-5..D5-7)')
ok(set(parts('13')['R1301']['between']) == {'HV_CAP_P', 'HV_BUS_RS'}, '13 R1301 between HV_CAP_P and HV_BUS_RS')
ok(set(parts('13')['R1327']['between']) == {'LSD_0V', 'LSD_N5V'}, '13 R1327 between LSD_0V and LSD_N5V')
ok(set(parts('09')['R949']['between']) == {'LOWV_OK', 'GND'}, '09 R949 is the LOWV_OK default to GND')
print(f'failures: {fails}')
