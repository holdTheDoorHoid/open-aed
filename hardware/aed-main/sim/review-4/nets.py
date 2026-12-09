# Review 4 helper (NOT FOR CONSTRUCTION - unreviewed design): builds a cross-sheet net index from the pin tables
# in hardware/aed-main/specs/*.toml and prints parts or nets. Read-only; writes nothing.
# Usage: python3 nets.py <ref-or-net> ...
import glob
import os
import sys
import tomllib

D = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'specs')
parts = {}
net = {}
groups = {}
for f in sorted(glob.glob(D + '/*.toml')):
    s = os.path.basename(f)[:2]
    t = tomllib.load(open(f, 'rb'))
    for g in t.get('group', []):
        groups[(s, g['id'])] = g.get('note', '')
    for p in t.get('part', []):
        conns = []
        if 'between' in p:
            conns = [('1', '', p['between'][0]), ('2', '', p['between'][1])]
        else:
            for line in p.get('pins', '').splitlines():
                line = line.split('#')[0].strip()
                if not line:
                    continue
                w = line.split()
                if len(w) >= 3:
                    conns.append((w[0], w[1], w[2]))
        parts[p['ref']] = (s, p, conns)
        for pin, nm, n in conns:
            net.setdefault(n, []).append((p['ref'], pin, nm, s))

if __name__ == '__main__':
    for a in sys.argv[1:]:
        if a in parts:
            s, p, c = parts[a]
            print(f"== {a} sheet{s} {p.get('value')} | {p.get('mpn')}\n   {p.get('description', '')[:500]}")
            for x in c:
                print('  ', x)
        else:
            print(f"-- net {a}:")
            for x in net.get(a, []):
                print('  ', x, parts[x[0]][1].get('value'))
