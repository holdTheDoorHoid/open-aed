"""peek.py - judge the SIM-D1 cases whose data files already exist (while cases12.py is still running).
NOT FOR CONSTRUCTION — unreviewed design. Helper only; the committed results come from cases12.py / run.sh."""
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cases12, sim12  # noqa: E402
for n, c in cases12.CASES_D1.items():
    d = os.path.join(sim12.CASES, n + '.dat')
    log = os.path.join(sim12.CASES, n + '.cir.log')
    if os.path.exists(d) and os.path.exists(log) and 'T_END' in open(log).read():
        ok, r, tp, cpl = cases12.judge(n, c, sim12.W(d), log)
        print(n, 'PASS' if ok else 'FAIL', '' if cpl else 'INCOMPLETE', tp)
        for x in r:
            print('    ' + x)
