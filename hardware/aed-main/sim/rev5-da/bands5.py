# NOT FOR CONSTRUCTION — unreviewed design. Calculated results only; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
"""Band ordering, windows and delivered energy from the as-drawn figures. COPY of ../rev4/bands.py for revision 0.5 (design authority, 9 Dec 2026): adds the actuation latency of each controller (issue 4 keys sensors.main_actuation_latency, sensors.supervisor_actuation_latency) to the stop-miss and firmware over-voltage bands.

Design authority, 5 December 2026 (revision 0.4.1; issue 3 of the table after review 3: confirmation samples, DS-7 path in the child window, DS-7 lag, tau low end at 70 C). Every INPUT is read from ../../system-figures.toml; every
DERIVED figure that the table also holds (windows, firmware limits in true volts, energy bands) is recomputed
here and compared with the table: a line starting "MISMATCH" means the table and this arithmetic disagree.
Re-implements the firmware's planner (aed-waveform planner.rs / model.rs) to compute delivered energy.
Worst-case LINEAR sums throughout. [CALC]. Run: python3 -I bands.py > out/bands.txt (Python 3.11+, stdlib only).
"""
import math
import os
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(HERE, '..', '..', 'system-figures.toml'), 'rb') as fh:
    T = tomllib.load(fh)
F = lambda path: (lambda d: d)(eval('T' + ''.join("['%s']" % p for p in path.split('.'))))
mismatches = []


def check(label, value, path, field, tol):
    want = F(path).get(field)
    if want is None:
        mismatches.append('MISMATCH %s: table has no %s.%s (computed %.2f)' % (label, path, field, value))
    elif abs(want - value) > tol:
        mismatches.append('MISMATCH %s: table %s.%s = %.2f, computed %.2f' % (label, path, field, want, value))


C = F('capacitor.capacitance')
C_NOM, C_LO, C_HI = C['nom'] * 1e-6, C['min'] * 1e-6, C['max'] * 1e-6
TAU = F('standing_load.tau')
STP = F('timing.rescue.stop_to_pulse')
T_MIN, T_MAX = STP['min'] / 1000, STP['max'] / 1000
S = F('sensors')
PCT, ABS = S['main_error_pct']['max'] / 100, S['main_error_abs']['max']
ROUND = 1.0                                 # 1 V rounding of a reading (config.rs reasoning)
STALE = S['rounding_and_staleness']['max']  # rounding + 4 V staleness: used for the at-plan window as before
LAG_M = S['main_reading_lag']['max'] / 1000
LAG_S = S['supervisor_reading_lag']['max'] / 1000
# issue 3 (review 3, T-7): the main's fault checks act on N consecutive samples, which adds (N-1) sample periods
CONFIRM = (S['main_confirm_samples']['nom'] - 1) * S['main_sample_period']['nom'] / 1000
NOISE_M = S['main_reading_noise_allowed']['max']
# issue 4 (rev 0.5, K-27 / firmware R-1): time from the deciding reading to the charger delivering no more
ACT_M = S['main_actuation_latency']['max'] / 1000
ACT_S = S['supervisor_actuation_latency']['max'] / 1000
# issue 6 (review 4 U-7): the supervisor's reading noise allowance
NOISE_S = S['supervisor_reading_noise_allowed']['max'] if 'supervisor_reading_noise_allowed' in S else 0.0
RINT = 5.0


def planner(v, r, target):
    def e(p1):
        p2 = max(2000, min(6700, round(p1 * 2 / 3)))
        return deliver(v, r, p1 * 1e-6, p2 * 1e-6, C_NOM)
    lo, hi = 3000, 10000
    if e(lo) >= target:
        return lo
    if e(hi) <= target:
        return hi
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if e(mid) >= target:
            hi = mid
        else:
            lo = mid
    return lo if target - e(lo) <= e(hi) - target else hi


def deliver(v0, r, t1, t2, c):
    tau = c * (r + RINT)
    v2 = v0 * math.exp(-(t1 + t2) / tau)
    return 0.5 * c * (v0 * v0 - v2 * v2) * r / (r + RINT)


def energy_band(plan, target, v_lo, v_hi):
    vonly, allc = [0, 0], [0, 0]
    rows = []
    for r in range(25, 176, 5):
        p1 = planner(plan, r, target)
        p2 = max(2000, min(6700, round(p1 * 2 / 3)))
        for v in (v_lo, v_hi):
            ev = deliver(v, r, p1 * 1e-6, p2 * 1e-6, C_NOM) / target - 1
            vonly = [min(vonly[0], ev), max(vonly[1], ev)]
            for c in (C_LO, C_NOM, C_HI):
                ea = deliver(v, r, p1 * 1e-6, p2 * 1e-6, c) / target - 1
                allc = [min(allc[0], ea), max(allc[1], ea)]
        if r in (25, 30, 50, 100, 175):
            rows.append((r, p1, deliver(v_lo, r, p1 * 1e-6, p2 * 1e-6, C_NOM) / target - 1,
                         deliver(v_hi, r, p1 * 1e-6, p2 * 1e-6, C_NOM) / target - 1))
    return vonly, allc, rows


def true_band(reading):
    """True-voltage band at which one in-spec reading equals `reading` (no lag)."""
    return (reading - ABS) / (1 + PCT), (reading + ABS) / (1 - PCT)


def main():
    print('# bands.py [CALC] from system-figures.toml issue %d' % F('meta.issue')['nom'])
    print('== standing load: tau %.0f / %.0f / %.0f s' % (TAU['min'], TAU['nom'], TAU['max']))
    ladder = {}
    for mode, plan, target in (('adult', 1950, 150.0), ('child', 1150, 50.0)):
        stop = F('charger.stop.' + mode)
        hyst = F('charger.stop.hysteresis' + ('' if mode == 'adult' else '_child'))['nom']
        w = 'windows.' + mode
        rate_hi = F('charger.stop.rate_at_%s_stop' % mode)['max']
        v_lo = (stop['min'] - hyst) * math.exp(-T_MAX / TAU['min'])
        v_hi = stop['max'] * math.exp(-T_MIN / TAU['max'])
        v_nom = stop['nom'] * math.exp(-(T_MIN + 0.3) / TAU['nom'])
        r_lo = v_lo * (1 - PCT) - ABS - STALE
        r_hi = stop['max'] * (1 + PCT) + ABS + STALE
        if mode == 'child':
            # review 3, T-8: the child window must also hold DS-7's own path (pole B open, charge ended by the
            # main's reading at firmware_stop_reading; main reading high or low, the supervisor the other way)
            fw = F('windows.child.firmware_stop_reading')['nom']
            d_lo_stop, d_hi_stop = true_band(fw)
            d_hi_stop += LAG_M * rate_hi            # T-9: the firmware stops on a lagging reading
            r_lo = min(r_lo, d_lo_stop * math.exp(-T_MAX / TAU['min']) * (1 - PCT) - ABS - STALE)
            r_hi = max(r_hi, d_hi_stop * (1 + PCT) + ABS + STALE)
        centre, half = (r_lo + r_hi) / 2, (r_hi - r_lo) / 2
        top_reading = stop['max'] * (1 + PCT) + ABS + ROUND          # own, fresh reading
        print('\n== %s (plan %d V, %g J)' % (mode.upper(), plan, target))
        print('  hardware stop %.1f / %.1f / %.1f V true (max includes the tap-lag overshoot); hysteresis %.2f V'
              % (stop['min'], stop['nom'], stop['max'], hyst))
        print('  true voltage at the pulse: %.1f - %.1f V (nominal %.1f)' % (v_lo, v_hi, v_nom))
        print('  armed readings incl. %.0f V rounding/staleness: %.1f - %.1f V -> at-plan %.1f +- %.1f V'
              % (STALE, r_lo, r_hi, centre, half))
        print('  highest normal own reading (fresh, 1 V rounding): %.1f V' % top_reading)
        check(mode + ' pulse min', v_lo, w + '.pulse_start_true', 'min', 0.6)
        check(mode + ' pulse max', v_hi, w + '.pulse_start_true', 'max', 0.6)
        check(mode + ' at-plan centre', centre, w + '.at_plan_centre_reading', 'nom', 1.0)
        if F(w + '.at_plan_halfwidth_reading')['nom'] < half:
            mismatches.append('MISMATCH %s at-plan half-width in the table is below the computed %.1f V' % (mode, half))
        check(mode + ' highest normal reading', top_reading, w + '.highest_normal_reading', 'max', 0.6)
        vonly, allc, rows = energy_band(plan, target, v_lo, v_hi)
        for r, p1, elo, ehi in rows:
            print('   R %3d ohm: phase1 %5d us; at V_lo %+.1f %%, at V_hi %+.1f %%' % (r, p1, elo * 100, ehi * 100))
        print('  delivered energy 25-175 ohm, voltage chain only: %+.1f %% to %+.1f %%' % (vonly[0] * 100, vonly[1] * 100))
        print('  ... with capacitance %+.0f/%+.0f %%: %+.1f %% to %+.1f %%' % (
            (C_LO / C_NOM - 1) * 100, (C_HI / C_NOM - 1) * 100, allc[0] * 100, allc[1] * 100))
        check(mode + ' energy (all) min', allc[0] * 100, 'energy.%s_band' % mode, 'min', 0.1)
        check(mode + ' energy (all) max', allc[1] * 100, 'energy.%s_band' % mode, 'max', 0.1)
        check(mode + ' energy (V) min', vonly[0] * 100, 'energy.%s_band_voltage_only' % mode, 'min', 0.1)
        check(mode + ' energy (V) max', vonly[1] * 100, 'energy.%s_band_voltage_only' % mode, 'max', 0.1)
        if mode == 'child':
            fw = F('windows.child.firmware_stop_reading')['nom']
            lo, hi = true_band(fw)
            hi += LAG_M * F('charger.stop.rate_at_child_stop')['max']   # T-9
            d_lo = lo * math.exp(-T_MAX / TAU['min'])
            d_hi = hi * math.exp(-T_MIN / TAU['max'])
            vo, al, _ = energy_band(plan, target, d_lo, d_hi)
            print('  DS-7 (pole B open, firmware stops the child charge at %.0f V reading): pulse %.1f - %.1f V;'
                  ' energy %+.1f..%+.1f %% (voltage), %+.1f..%+.1f %% (with C)' % (fw, d_lo, d_hi, vo[0] * 100,
                                                                              vo[1] * 100, al[0] * 100, al[1] * 100))
            check('DS-7 energy min', al[0] * 100, 'energy.child_band_firmware_stop', 'min', 0.1)
            check('DS-7 energy max', al[1] * 100, 'energy.child_band_firmware_stop', 'max', 0.1)
        # protections, true volts; a reading-based limit acts late by lag x rate
        sm = F(w + '.stop_miss_reading')['nom']
        ov = F(w + '.overvoltage_limit_reading')['nom']
        sm_lo, sm_hi = true_band(sm)
        ov_lo, ov_hi = true_band(ov)
        # issue 4 (K-28): the supervisor has its own limit
        ovs = F(w + '.overvoltage_limit_reading_supervisor')['nom']
        ovs_lo, ovs_hi = true_band(ovs)
        lag_main = LAG_M + CONFIRM + ACT_M
        lag_sup = LAG_S + ACT_S
        rows = [('normal charge (hardware stop)', stop['min'], stop['max'], 'n/a'),
                ('stop-miss check, main, %.0f V reading (+ %.1f V lag + confirm)' % (sm, lag_main * rate_hi),
                 sm_lo, sm_hi + lag_main * rate_hi, '%.1f' % (sm - top_reading)),
                ('firmware OV limit, main, %.0f V reading (+ %.1f V lag + confirm)' % (ov, lag_main * rate_hi),
                 ov_lo, ov_hi + lag_main * rate_hi, '%.1f' % (ov - top_reading)),
                ('firmware OV limit, supervisor, %.0f V reading (+ %.1f V lag + action)' % (ovs, lag_sup * rate_hi),
                 ovs_lo, ovs_hi + NOISE_S + lag_sup * rate_hi, '%.1f' % (ovs - top_reading))]
        check(mode + ' FW limit true min', min(ov_lo, ovs_lo - NOISE_S), 'limits.firmware_ov_' + mode, 'min', 0.6)
        check(mode + ' FW limit true max', max(ov_hi + lag_main * rate_hi, ovs_hi + NOISE_S + lag_sup * rate_hi),
              'limits.firmware_ov_' + mode, 'max', 0.6)
        check(mode + ' stop-miss true max', sm_hi + lag_main * rate_hi, 'limits.stop_miss_' + mode, 'max', 0.6)
        print('  noise: stop-miss reading margin %.1f V against an allowed main-reading noise of %.1f V peak -> %.1f V left'
              % (sm - top_reading, NOISE_M, sm - top_reading - NOISE_M))
        if mode == 'child':
            g = F('limits.child_delivery_gate')
            rows.append(('child delivery gate CHILD_V_OK (blocks the permit)', g['min'], g['max'], ''))
        L2 = F('limits.ovp_latch')
        L3 = F('limits.primary_trip')
        rows += [('latching comparator L2', L2['min'], L2['max'], ''),
                 ('LT3751 primary trip L3 (%.0f V with overdrive)' % F('limits.primary_trip_overdrive')['max'],
                  L3['min'], L3['max'], ''),
                 ('capacitor rating / 1 s surge', F('capacitor.rated_continuous')['nom'], F('capacitor.surge_1s')['nom'], '')]
        ladder[mode] = rows
    print('\n== BAND ORDERING (true volts; "reading margin" = limit minus the highest normal own reading)')
    for mode, rows in ladder.items():
        print('  ' + mode.upper())
        for name, lo, hi, rm in rows:
            gap = '' if name.startswith('normal') else '  bottom - normal top %+.1f V' % (lo - rows[0][2])
            print('   %-66s %7.1f - %7.1f%s%s' % (name, lo, hi, gap, ('  reading margin ' + rm + ' V') if rm and rm != 'n/a' else ''))
        # strictness checks
        sm_top, ov_main_top, ov_sup_top = rows[1][2], rows[2][2], rows[3][2]
        nxt = rows[4][1]   # child gate (child) or L2 (adult)
        print('   stop-miss top %.1f V vs next protection %.1f V: %+.1f V' % (sm_top, nxt, nxt - sm_top))
        print('   firmware limit top (main %.1f / supervisor %.1f V) vs next %.1f V: %+.1f / %+.1f V'
              % (ov_main_top, ov_sup_top, nxt, nxt - ov_main_top, nxt - ov_sup_top))
        if mode == 'adult':
            print('   L2 top %.1f V vs 2,200 V rating: %+.1f V' % (rows[4][2], 2200 - rows[4][2]))
    print()
    for m in mismatches:
        print(m)
    print('mismatches: %d' % len(mismatches))


if __name__ == '__main__':
    main()
