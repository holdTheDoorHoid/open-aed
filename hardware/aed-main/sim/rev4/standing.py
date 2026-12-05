# NOT FOR CONSTRUCTION — unreviewed design. Calculated results only; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
# Standing load across HV_CAP_P-HV_RTN as drawn: reads every two-terminal resistor of hardware/aed-main/specs/*.toml,
# keeps those reachable from HV_CAP_P without passing GND/HV_RTN or a rail, and solves the node equations
# (stack devices, diodes and capacitors open). Python 3.11+ standard library. Run: python3 -I standing.py [-v]
import tomllib, glob, re, sys

import os
SPEC=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','specs')+os.sep
mult={'':1,'k':1e3,'K':1e3,'M':1e6,'G':1e9,'m':1e-3,'R':1}
def rval(v):
    m=re.match(r'\s*([0-9.]+)\s*([kKMGmR]?)',v)
    if not m: return None
    return float(m.group(1))*mult[m.group(2)]
parts=[]
for f in sorted(glob.glob(SPEC+'*.toml')):
    d=tomllib.load(open(f,'rb'))
    sheet=d['sheet']['name']
    for p in d.get('part',[]):
        if 'between' in p: nets=p['between']
        else:
            nets=[]
            for line in p.get('pins','').strip().splitlines():
                t=line.split()
                if len(t)>=3: nets.append(t[-1])
        parts.append((sheet,p['ref'],p['value'],p.get('lib_id',''),nets,p.get('description','')))
res=[(s,r,rval(v),n) for (s,r,v,l,n,desc) in parts if r.startswith('R') and len(n)==2 and rval(v)]
GROUNDS={'HV_RTN','GND'}
# component reachable from HV_CAP_P via resistors, not crossing grounds; treat any net named like a rail as ground too
rails={'3V3_SUP','3V3_MAIN','5V0_SYS','BRIDGE_3V3','BRIDGE_5V','VREF_M','VREF_S','3V3_AON'}
adj={}
for s,r,v,(a,b) in res:
    adj.setdefault(a,[]).append((b,v,s,r)); adj.setdefault(b,[]).append((a,v,s,r))
seen={'HV_CAP_P'}; st=['HV_CAP_P']
while st:
    n=st.pop()
    if n in GROUNDS or n in rails: continue
    for m,v,s,r in adj.get(n,[]):
        if m not in seen: seen.add(m); st.append(m)
nodes=[n for n in seen if n not in GROUNDS and n not in rails]
idx={n:i for i,n in enumerate(nodes)}
used=[(s,r,v,a,b) for s,r,v,(a,b) in res if (a in seen and b in seen) and (a in idx or b in idx)]
def solve(A,b):
    n=len(b); A=[r[:]+[b[i]] for i,r in enumerate(A)]
    for c in range(n):
        p=max(range(c,n),key=lambda r:abs(A[r][c])); A[c],A[p]=A[p],A[c]
        if abs(A[c][c])<1e-30: raise Exception('singular')
        for r in range(n):
            if r!=c and A[r][c]!=0:
                f=A[r][c]/A[c][c]
                for k in range(c,n+1): A[r][k]-=f*A[c][k]
    return [A[i][n]/A[i][i] for i in range(n)]
def req(exclude=set(),extra=[]):
    N=len(nodes); G=[[0.0]*N for _ in range(N)]
    for s,r,v,a,b in used+extra:
        if r in exclude: continue
        g=1/v
        for x,y in ((a,b),(b,a)):
            if x in idx:
                G[idx[x]][idx[x]]+=g
                if y in idx: G[idx[x]][idx[y]]-=g
    I=[0.0]*N; I[idx['HV_CAP_P']]=1
    V=solve(G,I)
    return V[idx['HV_CAP_P']]
R=req()
print('nodes',len(nodes),'resistors',len(used))
print('board standing load Mohm %.3f'%(R/1e6))
Rt=1/(1/R+1/10e6)
print('with cap 10M: %.3f Mohm, tau %.1f s'%(Rt/1e6,Rt*100e-6))
for V in (1150,1950,2000,2008.6,2070):
    print(V,'droop V/s %.2f'%(V/(Rt*100e-6)),'W %.3f'%(V*V/Rt), 'board W %.3f'%(V*V/R))
# contributions by sheet/group: remove each sheet's resistors
for sh in sorted(set(u[0] for u in used)):
    ex={u[1] for u in used if u[0]==sh}
    try: R2=req(ex)
    except Exception as e: R2=float('inf')
    print(sh,'count',len(ex),'without: %.2f Mohm'%(R2/1e6))
json=[(s,r,v,a,b) for s,r,v,a,b in used]
if '-v' in sys.argv:
    for u in sorted(json): print(u)
