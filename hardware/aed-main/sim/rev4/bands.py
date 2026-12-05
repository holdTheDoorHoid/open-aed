# NOT FOR CONSTRUCTION — unreviewed design. Calculated results only; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
"""Revision 0.4 band-ordering and delivered-energy arithmetic (design authority, 4 Dec 2026).

Pure arithmetic [CALC] from the figures in ../../system-figures.toml (issue 1). Re-implements the firmware's
BTE planner (aed-waveform: model.rs, planner.rs) so the delivered energy at the corners of the whole charge chain
can be computed without touching the firmware. Run: python3 -I bands.py > out/bands.txt
Python standard library only. Worst-case LINEAR sums throughout (every error at its limit, same direction).
"""
import math

# ---------------- inputs (each mirrors a system-figures.toml entry) ----------------
C_NOM, C_TOL = 100e-6, 0.05            # storage capacitor, docs/requirements/storage-capacitor.md
RINT = 5.0                              # waveform model internal resistance (D-23)
# charger stop divider (sheet 10): 14 x 2.87 MOhm TNPV1210 + bottom leg 2 x 102 kOhm in parallel (+ 2 FETs <= 6 ohm)
R_STR, R_B = 14 * 2.87e6, 102e3 / 2
VREF = 2.5                              # REF3425 (U1007), adult comparator compares the tap with VREF directly
HYST_OFF = 5.0 * 1e3 / (1e3 + 1.5e6) * (1 - VREF / 5.0)   # threshold lift while charging (output high), volts at the tap
ERR = dict(divider=0.0065, ref=0.0021, child_div=0.0030, vos=0.002)   # see system-figures.toml [charger.stop]
OVERSHOOT_A, OVERSHOOT_C = 1.5, 1.5     # tap-filter lag + last cycle, volts (true)
CHILD_RATIO = 69.8 / (49.9 + 69.8)      # child threshold = VREF x R1049/(R1048+R1049): 49.9k / 69.8k, rev 0.4 choice:
                                        # child stop centred ~1.5 % low so that the 25-35 ohm overshoot stays inside +-15 % (Q-62)
# timing from the final stop to the start of the pulse (countdown D-30 3 s; chest-seen extension 1 s; start 0.05-0.1 s)
T_MIN, T_MAX = 3.05, 4.10
# standing load (conductances, siemens): board as drawn 0.32499 uS (specs, standing.py) minus film balance change
G_BOARD = 0.32499e-6 - (1 / 20e6) + (1 / 200e6)
G_BLEED_NOM = 1 / 10e6                  # capacitor's internal 10 MOhm (D-65), +-5 % and <= 5 % drift
G_LEAK_HOT = 2 * 70e-6 / 1950           # two held stacks, IXTT2N170D2 hot leakage estimate at 60 C [EST]
G_SELF_HOT = C_NOM * (1 + C_TOL) / 10000.0  # capacitor element self-discharge tau >= 10,000 s at 60 C (new requirement)
SENS_PCT, SENS_ABS, STALE = 0.01, 7.0, 5.0   # D-28 sensor + 1 V rounding + 4 V stale (config.rs)

def tau_band():
    g_min = G_BOARD * 0.985 + G_BLEED_NOM / 1.10
    g_max = G_BOARD * 1.015 + G_BLEED_NOM / 0.90 + G_LEAK_HOT + G_SELF_HOT
    return C_NOM * (1 - C_TOL) / g_max, C_NOM / (G_BOARD + G_BLEED_NOM), C_NOM * (1 + C_TOL) / g_min, g_min, g_max

def stop_band(mode):
    ratio = 1 + R_STR / R_B
    v_th = VREF if mode == 'adult' else VREF * CHILD_RATIO
    nom = (v_th + HYST_OFF) * ratio
    e = ERR['divider'] + ERR['ref'] + (ERR['child_div'] if mode == 'child' else 0) + ERR['vos'] / v_th
    over = OVERSHOOT_A if mode == 'adult' else OVERSHOOT_C
    return nom, nom * (1 - e), nom * (1 + e) + over, e

def read_band(v_lo, v_hi, stale=True):
    s = STALE if stale else 0
    return v_lo * (1 - SENS_PCT) - SENS_ABS - s, v_hi * (1 + SENS_PCT) + SENS_ABS + s

def plan_phase1(v, r, target):
    def energy(p1):
        p2 = max(2000, min(6700, round(p1 * 2 / 3)))
        return deliver(v, r, p1 * 1e-6, p2 * 1e-6, C_NOM)
    lo, hi = 3000, 10000
    if energy(lo) >= target: return lo
    if energy(hi) <= target: return hi
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if energy(mid) >= target: hi = mid
        else: lo = mid
    return lo if target - energy(lo) <= energy(hi) - target else hi

def deliver(v0, r, t1, t2, c, rint=RINT):
    tau = c * (r + rint)
    v1 = v0 * math.exp(-t1 / tau); v2 = v1 * math.exp(-t2 / tau)
    return 0.5 * c * (v0 * v0 - v2 * v2) * r / (r + rint)

def main():
    tmin, tnom, tmax, gmin, gmax = tau_band()
    print('== standing load (true volts, siemens -> ohms)')
    print('  board after R1370/R1371 -> 100 MOhm: %.3f MOhm; with capacitor bleed %.3f MOhm' % (1/G_BOARD/1e6, 1/(G_BOARD+G_BLEED_NOM)/1e6))
    print('  tau nominal %.0f s, band %.0f-%.0f s (G %.3f-%.3f uS)' % (tnom, tmin, tmax, gmin*1e6, gmax*1e6))
    for v in (1150, 1950, 1975):
        print('  at %d V: droop %.2f V/s nominal (%.2f-%.2f), loss %.2f W nominal, %.2f W hot' % (
            v, v/tnom, v/tmax*1.0, v/tmin, v*v*(G_BOARD+G_BLEED_NOM), v*v*gmax))
    print('  as drawn (rev 0.3): 3.077 MOhm board, 2.353 MOhm total, tau 235 s, 8.29 V/s at 1,950 V, 1.72 W at 2,008.6 V')
    for mode, plan, target in (('adult', 1950, 150.0), ('child', 1150, 50.0)):
        nom, slo, shi, e = stop_band(mode)
        hyst = HYST_OFF * 2 * (1 + R_STR / R_B)  # full hysteresis width in true volts (approx.)
        v_start_lo = slo - hyst          # final top-up may find the comparator still tripped
        v_del_lo = v_start_lo * math.exp(-T_MAX / tmin)
        v_del_hi = shi * math.exp(-T_MIN / tmax)
        v_del_nom = nom * math.exp(-(T_MIN + 0.3) / tnom)
        chk_lo, chk_hi = v_del_lo, shi      # true range over which the at-plan check must pass
        r_lo, r_hi = read_band(chk_lo, chk_hi)
        centre = (r_lo + r_hi) / 2; half = (r_hi - r_lo) / 2
        print('\n== %s (plan %d V, %g J)' % (mode.upper(), plan, target))
        print('  stop: nominal %.1f V, band %.1f-%.1f V true (+-%.2f %% + overshoot)' % (nom, slo, shi, e*100))
        print('  hysteresis width %.1f V' % hyst)
        print('  true at pulse start: %.1f-%.1f V (nominal %.1f), %.2f %% / %.2f %% of plan' % (
            v_del_lo, v_del_hi, v_del_nom, (v_del_lo/plan-1)*100, (v_del_hi/plan-1)*100))
        print('  droop over the countdown: %.1f-%.1f V (%.2f-%.2f %% energy)' % (
            nom*(1-math.exp(-T_MIN/tmax)), nom*(1-math.exp(-T_MAX/tmin)), (1-math.exp(-2*T_MIN/tmax))*100, (1-math.exp(-2*T_MAX/tmin))*100))
        print('  readings over the armed period (each controller, incl. 5 V rounding/stale): %.1f-%.1f V' % (r_lo, r_hi))
        print('  -> at-plan check: centre %.0f V, half-width %.1f V (%.2f %% of plan)' % (centre, half, half/plan*100))
        print('  agreement window at %.0f V: 2 x (1 %% + 12 V) = %.1f V; in-spec difference 2 x (1 %% + 7 V) = %.1f V' % (
            shi, 2*(0.01*shi+12), 2*(0.01*shi+7)))
        print('  highest normal reading %.1f V' % r_hi)
        # energy
        worst_v = [0, 0]; worst_all = [0, 0]
        for r in range(25, 176, 5):
            p1 = plan_phase1(plan, r, target)
            p2 = max(2000, min(6700, round(p1 * 2 / 3)))
            for v in (v_del_lo, v_del_hi):
                ev = deliver(v, r, p1*1e-6, p2*1e-6, C_NOM) / target - 1
                worst_v = [min(worst_v[0], ev), max(worst_v[1], ev)]
                for c in (C_NOM*(1-C_TOL), C_NOM, C_NOM*(1+C_TOL)):
                    ea = deliver(v, r, p1*1e-6, p2*1e-6, c) / target - 1
                    worst_all = [min(worst_all[0], ea), max(worst_all[1], ea)]
            if r in (25, 30, 50, 100, 175):
                print('   R %3d ohm: phase1 %5d us; at V_lo %+.1f %%, at V_hi %+.1f %%; nominal %+.1f %%' % (
                    r, p1, (deliver(v_del_lo, r, p1*1e-6, p2*1e-6, C_NOM)/target-1)*100,
                    (deliver(v_del_hi, r, p1*1e-6, p2*1e-6, C_NOM)/target-1)*100,
                    (deliver(v_del_nom, r, p1*1e-6, p2*1e-6, C_NOM)/target-1)*100))
        print('  delivered-energy error 25-175 ohm, voltage chain only (C = 100 uF): %+.1f %% to %+.1f %%' % (worst_v[0]*100, worst_v[1]*100))
        print('  ... with capacitance +-%g %% as well:' % (C_TOL*100) + ' ' + '%+.1f %% to %+.1f %% (placeholder tolerance +-15 %%)' % (worst_all[0]*100, worst_all[1]*100))

def ordering():
    print('\n== BAND ORDERING (true capacitor volts unless marked "reading")')
    def fw(reading):  # true-voltage band of a firmware limit applied to one in-spec reading
        return (reading - SENS_ABS) / (1 + SENS_PCT), (reading + SENS_ABS) / (1 - SENS_PCT)
    tmin, tnom, tmax, *_ = tau_band()
    for mode, l1, extra in (('adult', 2070, None), ('child', 1215, (1236.0, 1264.0))):
        nom, slo, shi, e = stop_band(mode)
        rows = [('charger hardware stop', slo, shi)]
        a, b = fw(l1); rows.append(('firmware over-voltage limit, reading %d V (both controllers)' % l1, a, b))
        if extra: rows.append(('child delivery gate CHILD_V_OK (sheet 08, blocks the permit path)', *extra))
        rows += [('latching comparator L2 (sheet 08, OVP_TRIP), ratio 1:1,001.0', 2071.0, 2141.0),
                 ('charger-chip primary trip L3 (last resort; 2,409 V with overdrive)', 2116.0, 2316.0),
                 ('capacitor rating (continuous) / surge (1 s, 100 events)', 2200.0, 2420.0)]
        print('  ' + mode.upper())
        prev = None
        for name, lo, hi in rows:
            m = '' if prev is None else '  margin to the row above: %+.1f V' % (lo - prev)
            print('   %-72s %7.1f - %7.1f%s' % (name, lo, hi, m)); prev = hi

if __name__ == '__main__':
    main()
    ordering()
