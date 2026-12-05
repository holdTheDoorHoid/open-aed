# NOT FOR CONSTRUCTION — unreviewed design. Calculated results; tolerances as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# bands4.py — revision 0.4 arithmetic for sheet 08 as drawn in specs/08_sense_sup.toml (WP-C C-1, C-2, C-3):
#   part 1  latching over-voltage comparator (OVP_TRIP): real trip band with the C-1 input filter values
#   part 2  OVP level test (C-2, as drawn with departure DEP-C2, and as ordered): healthy band of the reading
#   part 3  single-part faults of R805, R806, R808, R817, R818, C813, Q802, Q803: real and test trip levels
#   part 4  partial faults (leaks, value drift): does the test window catch every one that lifts the real trip
#           above the 2,200 V rating?  (worst case over the healthy tolerance corners)
#   part 5  child delivery gate CHILD_V_OK (U805): band -20..+70 C, hysteresis
# Python 3 standard library only. Every tolerance and its source is in the TOL table below and in
# ../../capture-notes/WP-C.md "Revision 0.4". Worst cases are linear sums over all corners (2^n), -20..+70 C
# (45 K either side of 25 C) and life.
import itertools
import math

N = 1001.0                       # supervisor string ratio as drawn (contract issue 4 §5.6, J-14)
K = 45.0                         # kelvin from 25 C to either end of -20..+70 C
OPEN, SHORT = 1e15, 1e-3

# ----------------------------------------------------------------------------- tolerances (fractions or volts)
RR = 0.001 + 25e-6 * K + 500e-6          # TNPW 0.1 %, 25 ppm/K, life 0.05 % ASSUMED (as sim/rev3-wpc)
RC1 = 0.01 + 100e-6 * K + 0.005          # CRCW 1 %, 100 ppm/K, life 0.5 % ASSUMED (R823, R824)
VR = 0.001 + 8e-6 * K + 500e-6 + 70e-6   # ADR3425 0.1 %, 8 ppm/K, 500 ppm life ASSUMED, 70 ppm hysteresis
STRING = 0.00675                         # supervisor string ratio: 0.2 % + 0.225 % temperature + 0.25 % life
VOS = 2e-3                               # TLV9031 -40..125 C (SNOSDA3H §5.7)
FOL = 0.07e-3                            # OPA388 Vos + IB x source (SBOS777D), rev-3 notes
# Healthy leakages and switch resistance [EST]
I_Q801 = (0.0, 10e-9)    # Q801 off at VDS <= 1.1 V, <= 70 C: BSS138 IDSS 100 nA max is at 30 V / 25 C (onsemi
                         # BSS138/D); 10 nA at 1 V hot is an ESTIMATE. Sensitivity to 100 nA printed separately.
I_PAIR = (0.0, 0.2e-6)   # Q802+Q803 off, OVP_REF (1.05 V) to GND, hot: change order C-2 estimate (<= 0.2 uA)
R_PAIR = (1.0, 28.0)     # Q802+Q803 on at VGS 3.2-3.4 V, 100 uA, -20..70 C: BSS138 RDS(on) <= 6.0 ohm at
                         # VGS 4.5 V / 25 C, x1.66 at 125 C (5.8/3.5 at 10 V); scaled by overdrive (4.5-1.5)/(3.2-1.5)
                         # -> <= 14 ohm each at 70 C [EST]; lower bound 0.5 ohm each [EST]
VOL = (0.0, 1e-3)        # TLV9031 output low into 100 k + 190.9 k [EST, rev-3]
V33 = (3.2, 3.4)         # 3V3_SUP as in rev 3 [EST]
# Supervisor reading at the test trip (the comparison is against its OWN reading, so string and VREF_S cancel):
#   calibration residual 0.05 % (parts study §7), AD7171 offset 200 uV (typ only, Rev. C Table 2) = 0.2 V,
#   noise 6.9 uV rms (typ) ~0.05 V, lag-correction residual 1.5 V [CALC below, EST]
READ_PCT, READ_ABS = 0.0005, 0.2 + 0.05 + 1.5


def ref_node(vs, r807, r808, r818, i_off, test):
    g = 1 / r807 + 1 / r808 + (1 / r818 if test else 0.0)
    return (vs / r807 - (0.0 if test else i_off)) / g


def vbuf_at_trip(ref, vos, vol, r805, r806, r817, rl_sense, rc_fin, i1):
    """VCAPS_BUF at which OVP_SENSE reaches OVP_REF + Vos with the output low (VOL). Returns +inf if it cannot."""
    s = ref + vos
    if r806 <= 1.0:                      # R806 short: OVP_SENSE is the output itself -> never trips from low
        return float("inf")
    i5 = (s - vol) / r806 + s / rl_sense + i1
    fin = s + i5 * r805
    i17 = i5 + fin / rc_fin
    return fin + i17 * r817


NOM = dict(vs=2.5, r807=21.5e3, r808=15.6e3, r818=22.6e3, r805=90.9e3, r806=100e3, r817=9.09e3,
           rl=OPEN, rc=OPEN, vos=0.0, vol=0.0, i1=0.0, ipair=0.0, rpair=4.0, string=0.0, read=0.0)


def real_trip(p):
    ref = ref_node(p["vs"], p["r807"], p["r808"], 0, p["ipair"], False)
    vb = vbuf_at_trip(ref, p["vos"], p["vol"], p["r805"], p["r806"], p["r817"], p["rl"], p["rc"], p["i1"])
    return (vb + p.get("fol", 0.0)) * N * (1 + p["string"])


def test_reading(p):
    """The supervisor's own reading (true volts it believes) when OVP_TRIP rises in the level test."""
    if p["r818"] >= OPEN / 10 or p["rpair"] >= OPEN / 10:
        rt = OPEN
    else:
        rt = p["r818"] + p["rpair"]
    ref = ref_node(p["vs"], p["r807"], p["r808"], rt, 0.0, True)
    vb = vbuf_at_trip(ref, p["vos"], p["vol"], p["r805"], p["r806"], p["r817"], p["rl"], p["rc"], p["i1"])
    # ratiometric ADC + factory calibration: VREF_S and the string ratio cancel; only the reading error remains
    return (vb + p.get("fol", 0.0)) / p["vs"] * 2.5 * N + p["read"]


def scaled(p, key, frac):
    q = dict(p)
    q[key] = p[key] * (1 + frac)
    return q


# healthy tolerance space: (key, kind, low, high); kind "rel" multiplies the nominal, "abs" sets the value
TOL = [("vs", "rel", -VR, VR), ("r807", "rel", -RR, RR), ("r808", "rel", -RR, RR), ("r818", "rel", -RR, RR),
       ("r805", "rel", -RR, RR), ("r806", "rel", -RR, RR), ("r817", "rel", -RR, RR),
       ("vos", "abs", -VOS, VOS), ("vol", "abs", *VOL), ("i1", "abs", *I_Q801), ("ipair", "abs", *I_PAIR),
       ("rpair", "abs", *R_PAIR), ("string", "abs", -STRING, STRING), ("fol", "abs", -FOL, FOL)]


def corner_params(base, combo, tol=TOL):
    p = dict(base)
    for (k, kind, lo, hi), side in zip(tol, combo):
        v = hi if side else lo
        p[k] = base[k] * (1 + v) if kind == "rel" else v
    return p


def corners(base, tol=TOL):
    for combo in itertools.product((0, 1), repeat=len(tol)):
        yield corner_params(base, combo, tol)


def read_err(v):
    return READ_PCT * v + READ_ABS


print("NOT FOR CONSTRUCTION — unreviewed design. [CALC] bands4.py, sheet 08 as drawn (rev 0.4).")
# ----------------------------------------------------------------------------------------------- part 1
print("\n== PART 1  OVP_TRIP real trip (true capacitor volts), C-1 values R817 9.09 k + R805 90.9 k, R806 100 k")
nom_real = real_trip(NOM)
print("RESULT P1 nominal real trip %.1f V (OVP_REF %.5f V, Rin %.2f k)" %
      (nom_real, ref_node(2.5, 21.5e3, 15.6e3, 0, 0, False), (90.9 + 9.09)))
vals = [real_trip(p) for p in corners(NOM)]
lo_r, hi_r = min(vals), max(vals)
print("RESULT P1 worst case %.1f - %.1f V (healthy Q801 leak 0-10 nA, Q802/Q803 off-leak 0-0.2 uA)" % (lo_r, hi_r))
t100 = [(k, kd, lo, hi) if k != "i1" else ("i1", "abs", 0.0, 100e-9) for k, kd, lo, hi in TOL]
print("RESULT P1 with 100 nA on OVP_SENSE (rev-3 sensitivity line): top %.1f V" %
      max(real_trip(p) for p in corners(NOM, t100)))
print("RESULT P1 margins: bottom above the top of the adult stop 1,993.5 V by %.1f V (= %.1f mV at OVP_SENSE); "
      "top below 2,200 V by %.1f V" % (lo_r - 1993.5, (lo_r - 1993.5) / N / 2 * 1e3, 2200 - hi_r))
print("RESULT P1 filter: tau = (R817 || (R805 + R806)) x C813 = %.1f us; lag at 350 V/s = %.3f V" %
      (1 / (1 / 9.09e3 + 1 / 190.9e3) * 10e-9 * 1e6, 350 * 1 / (1 / 9.09e3 + 1 / 190.9e3) * 10e-9))

# ----------------------------------------------------------------------------------------------- parts 2-4
TOP_OK = 2200.0


def fmt(v):
    if v == float("inf") or v > 3.3 * N:
        return "never"
    if v <= 1.0:
        return "always(0 V)"
    return "%.1f V" % v


def logspace(a, b, n):
    return [a * (b / a) ** (i / (n - 1)) for i in range(n)]


SWEEPS = [
    ("leak OVP_SENSE-GND (ohm)", "rl", logspace(2e5, 5e7, 90), True),
    ("leak OVP_FIN-GND (ohm)", "rc", logspace(2e4, 5e6, 90), True),
    ("R805 drifted up (x)", "r805", [1 + x / 1000 for x in range(1, 120)], False),
    ("R817 drifted up (x)", "r817", [1 + x / 200 for x in range(1, 240)], False),
    ("R806 drifted down (x)", "r806", [1 - x / 1000 for x in range(1, 120)], False),
    ("R808 drifted up (x)", "r808", [1 + x / 1000 for x in range(1, 120)], False),
    ("R807 drifted down (x)", "r807", [1 - x / 1000 for x in range(1, 120)], False),
]
# Part 4 search: real-only terms fixed at their real-raising side (VREF_S high, string high, no Q802/Q803 off-leak);
# every corner of the shared and test-only terms (2^11) is searched for each fault size; the reading error is
# taken adversarially (the firmware sees t +- read_err(t)).
FIXED = dict(vs=2.5 * (1 + VR), string=STRING, ipair=0.0)
TOL4 = [t for t in TOL if t[0] not in FIXED]


def analyse(label, r818, test_stop, window=None):
    """Parts 2-4 for one value of R818. test_stop: true volts at which the test charge stops by itself."""
    nom = dict(NOM, r818=r818)
    print("\n== PARTS 2-4  %s: R818 = %.4g ohm, test charge stops by itself at >= %.1f V" % (label, r818, test_stop))
    nt = test_reading(nom)
    print("RESULT P2 test trip, nominal parts (FET pair 4 ohm): %.1f V; FET pair 0 / 12 / 28 ohm: %.1f / %.1f / %.1f V"
          % (nt, test_reading(dict(nom, rpair=0.0)), test_reading(dict(nom, rpair=12.0)),
             test_reading(dict(nom, rpair=28.0))))
    tv = []
    for p in corners(nom):
        t = test_reading(p)
        tv += [t - read_err(t), t + read_err(t)]
    lo_t, hi_t = min(tv), max(tv)
    mid_t, half_t = (lo_t + hi_t) / 2, (hi_t - lo_t) / 2
    print("RESULT P2 healthy band of the supervisor's reading at the test trip %.1f - %.1f V (centre %.1f, half-width"
          " %.1f V = %.2f %%)" % (lo_t, hi_t, mid_t, half_t, half_t / mid_t * 100))
    for k, kd, lo, hi in TOL:
        if k in ("vs", "string"):
            continue
        x, y = dict(nom), dict(nom)
        x[k] = nom[k] * (1 + lo) if kd == "rel" else lo
        y[k] = nom[k] * (1 + hi) if kd == "rel" else hi
        print("TERM P2 %-7s %+6.2f %+6.2f V" % (k, test_reading(x) - nt, test_reading(y) - nt))
    print("TERM P2 reading +-(%.2f %% + %.2f V) = +-%.2f V" % (READ_PCT * 100, READ_ABS, read_err(nt)))
    if window is None:
        window = (round(mid_t, 1), round(half_t + 0.05, 1))
        print("RESULT P2 window = healthy band: %.1f +- %.1f V" % window)
    else:
        print("RESULT P2 given window %.1f +- %.1f V (%.1f - %.1f V): healthy band %s" %
              (window[0], window[1], window[0] - window[1], window[0] + window[1],
               "inside" if lo_t >= window[0] - window[1] and hi_t <= window[0] + window[1]
               else "NOT inside: healthy units could fail the test"))
    wc, wh = window
    r_lo, r_hi = 150 * 1950 / nt, 350 * 1950 / nt
    lag = 1.5 * 8e-3 + 149.8e3 * 10e-9   # AD7171 sinc3 group delay 1.5 conversions at 125 Hz + tap RC
    vpp = r_hi ** 2 / nt
    print("RESULT P2 charge rate at the test trip %.0f - %.0f V/s [CALC: 150-350 V/s at 1,950 V, ∝ 1/V]; reading lag "
          "%.1f ms (AD7171 sinc3 1.5 x 8 ms + tap RC 1.5 ms) -> UNCORRECTED the reading trails by %.1f - %.1f V; "
          "curvature %.0f V/s^2 -> a straight-line extrapolation over 21.5 ms errs by %.1f V, a constant-power (V^2) "
          "or quadratic fit < 1 V [CALC]" % (r_lo, r_hi, lag * 1e3, r_lo * lag, r_hi * lag, vpp,
                                             0.5 * vpp * 0.0215 ** 2))
    print("-- PART 3 single-part faults (other parts nominal). 'never' = no trip below a 3.3 V tap (3,303 V); "
          "'always' = trips at 0 V")

    def verdict(t):
        if t == float("inf") or t > 3.3 * N or t > test_stop:
            return "CAUGHT (no trip before the test charge stops)"
        if t <= 1.0:
            return "CAUGHT (trips at 0 V)"
        return "caught" if (t < wc - wh or t > wc + wh) else "NOT CAUGHT"

    faults = [("R805 open", dict(r805=OPEN)), ("R805 short", dict(r805=SHORT)),
              ("R806 open", dict(r806=OPEN)), ("R806 short", dict(r806=SHORT)),
              ("R808 open", dict(r808=OPEN)), ("R808 short", dict(r808=SHORT)),
              ("R817 open", dict(r817=OPEN)), ("R817 short", dict(r817=SHORT)),
              ("R818 open", dict(r818=OPEN)), ("R818 short", dict(r818=SHORT)),
              ("C813 open", dict()), ("C813 short", dict(rc=SHORT)),
              ("Q802 open (D-S)", dict(rpair=OPEN)), ("Q803 open (D-S)", dict(rpair=OPEN)),
              ("Q802 short (D-S)", dict(rpair=2.0)), ("Q803 short (D-S)", dict(rpair=2.0)),
              ("J-5 leak 1 MOhm OVP_SENSE-GND", dict(rl=1e6))]
    for name, f in faults:
        p = dict(nom, **f)
        if name == "R808 short":
            r = t = 0.0
        elif name == "R806 short":
            r = t = float("inf")
        else:
            r, t = real_trip(p), test_reading(p)
        danger = r == float("inf") or r > TOP_OK
        v = verdict(t)
        flag = "  <<< BLOCKER: real limit lost or above 2,200 V and the test passes" if (danger and
                                                                                       v == "NOT CAUGHT") else ""
        print("FAULT %-31s real %-12s test %-12s %s%s" % (name, fmt(r), fmt(t), v, flag))
    print("NOTE  R806 short: output tied to OVP_SENSE -> stuck at its power-up state: low = never trips (test never "
          "trips: caught); high = tripped for good (no charge possible: seen at once).")
    print("NOTE  Q802 gate-drain short: OVP_TS1 = OVP_TEST (driven low) -> R818 to GND in normal use -> real trip "
          "%.1f V (every adult charge trips: no adult shock, seen at the first charge); Q802 G-S, Q803 G-S, Q803 G-D "
          "shorts: Q802 cannot turn on -> test never trips: caught." % test_reading(dict(nom, rpair=0.0)))
    print("-- PART 4 partial faults: smallest size that lifts the real trip above 2,200 V at some healthy corner, "
          "and whether the reading can still pass the window there")
    all4 = [corner_params(dict(nom, **FIXED), cc, TOL4) for cc in itertools.product((0, 1), repeat=len(TOL4))]
    for name, key, seq, absolute in SWEEPS:
        first_danger, hidden = None, []
        for m in (sorted(seq, reverse=True) if absolute else seq):
            found_d = found_h = False
            for p0 in all4:
                p = dict(p0)
                p[key] = m if absolute else p0[key] * m
                if real_trip(p) <= TOP_OK:
                    continue
                found_d = True
                t = test_reading(p)
                if t <= test_stop and (t - read_err(t)) <= wc + wh and (t + read_err(t)) >= wc - wh:
                    found_h = True
                    break
            if found_d and first_danger is None:
                first_danger = m
            if found_h:
                hidden.append(m)
        fd = "%.4g" % first_danger if first_danger else "-"
        if hidden:
            print("RESULT P4 %-26s dangerous from %-9s HIDDEN for %.4g .. %.4g  <<< BLOCKER" %
                  (name, fd, min(hidden), max(hidden)))
        else:
            print("RESULT P4 %-26s dangerous from %-9s every dangerous size caught" % (name, fd))
    d = 2200.0 / hi_r - 1
    print("RESULT P4 a proportional fault of +%.2f %% takes the real band top (%.1f V) to 2,200 V; it moves the test "
          "reading by +%.1f V against a window half-width of %.1f V and a healthy half-width of %.1f V" %
          (d * 100, hi_r, d * nt, wh, half_t))


# AS DRAWN (departure DEP-C2): R818 22.6 kOhm, test trip ~1,503 V, run inside the weekly full-energy charge with the
# ADULT stop selected (charger stops by itself at >= 1,954.9 V, system-figures [charger.stop] adult)
analyse("AS DRAWN (DEP-C2)", 22.6e3, 1954.9)
# AS ORDERED (change order C-2): R818 1.50 kOhm, test trip ~300 V, separate charge with CHG_TEST high (test stop
# >= 345.4 V), window 302.5 +- 9 V (FW-15)
analyse("AS ORDERED (C-2), for comparison", 1.50e3, 345.4, (302.5, 9.0))
for r818 in (3.57e3, 8.25e3):
    analyse("intermediate alternative, NOT drawn", r818, 1954.9)

# ----------------------------------------------------------------------------------------------- part 5
print("\n== PART 5  CHILD_V_OK (U805), true capacitor volts. High = below the child ceiling.")
CN = dict(vs=2.5, r820=10.0e3, r821=10.0e3, r822=10.0e3, r823=4.99e6, r824=10.0e6, v33=3.3, vos=0.0,
          string=0.0, fol=0.0, vol=0.0)


def cvk_trip(p, rising=True):
    """Tap voltage x N at which the output changes. rising: output high -> low (capacitor rising)."""
    vout = p["v33"] if rising else p["vol"]
    ref = (p["vs"] / p["r821"] + vout / p["r823"]) / (1 / p["r821"] + 1 / p["r822"] + 1 / p["r823"])
    s = ref + p["vos"]
    # sense node: VCAPS_BUF via R820, 3V3_SUP via R824 (open-input default, departure DEP-C1)
    g = 1 / p["r820"] + 1 / p["r824"]
    vb = (s * g - p["v33"] / p["r824"]) * p["r820"]
    return (vb + p["fol"]) * N * (1 + p["string"])


CT = [("vs", "rel", -VR, VR), ("r820", "rel", -RR, RR), ("r821", "rel", -RR, RR), ("r822", "rel", -RR, RR),
      ("r823", "rel", -RC1, RC1), ("r824", "rel", -RC1, RC1), ("v33", "abs", *V33), ("vos", "abs", -VOS, VOS),
      ("string", "abs", -STRING, STRING), ("fol", "abs", -FOL, FOL), ("vol", "abs", 0.0, 1e-3)]
for rising, lab in ((True, "rising capacitor (OK -> not OK)"), (False, "falling capacitor (not OK -> OK)")):
    v = [cvk_trip(p, rising) for p in corners(CN, CT)]
    print("RESULT P5 %-34s nominal %.1f V, worst case %.1f - %.1f V" % (lab, cvk_trip(CN, rising), min(v), max(v)))
    if rising:
        cv_lo, cv_hi = min(v), max(v)
print("RESULT P5 hysteresis %.2f V; without R824 the rising trip would be %.1f V" %
      (cvk_trip(CN) - cvk_trip(CN, False), cvk_trip(dict(CN, r824=OPEN))))
print("RESULT P5 against 1,236-1,264 V: bottom %s, top %s" %
      ("fits" if cv_lo >= 1236 else "BELOW by %.1f V" % (1236 - cv_lo),
       "fits" if cv_hi <= 1264 else "ABOVE by %.1f V" % (cv_hi - 1264)))
print("RESULT P5 margin above the child stop top 1,167.7 V (+1.5 V overshoot): %.1f V; above the child firmware "
      "limit top 1,234.3 V: %.1f V" % (cv_lo - 1169.2, cv_lo - 1234.3))
for k, kd, lo, hi in CT:
    a, b = dict(CN), dict(CN)
    a[k] = CN[k] * (1 + lo) if kd == "rel" else lo
    b[k] = CN[k] * (1 + hi) if kd == "rel" else hi
    print("TERM P5 %-7s %+6.2f %+6.2f V" % (k, cvk_trip(a) - cvk_trip(CN), cvk_trip(b) - cvk_trip(CN)))
CT11 = [t for t in CT if t[0] not in ("vs", "string")]   # T-11 judges the supervisor's own reading: both cancel
t11 = []
for p in corners(CN, CT11):
    t = cvk_trip(p)
    t11 += [t - read_err(t), t + read_err(t)]
print("RESULT P5 T-11 (supervisor's own reading when CHILD_V_OK falls): healthy band %.1f - %.1f V (+-%.1f V); the "
      "ordered window 1,251 +- 26 V would pass a gate %.1f V higher than the worst healthy one" %
      (min(t11), max(t11), (max(t11) - min(t11)) / 2, 1251 + 26 - max(t11)))
print("RESULT P5 energy at the gate top: 0.5 x 100 uF x %.0f^2 = %.1f J (105 uF: %.1f J)" %
      (cv_hi, 0.5 * 100e-6 * cv_hi ** 2, 0.5 * 105e-6 * cv_hi ** 2))

