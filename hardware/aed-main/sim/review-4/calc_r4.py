# Review 4 arithmetic [CALC] (NOT FOR CONSTRUCTION - unreviewed design). Nothing built or measured.
# Every input is read from the pin tables / system-figures.toml or stated with its source below.
import math
import os
import tomllib

here = os.path.dirname(os.path.abspath(__file__))
fig = tomllib.load(open(os.path.join(here, '..', '..', 'system-figures.toml'), 'rb'))

print("== 1. Leg lockout LA_OFF10 / LB_OFF10 (sheet 12 R1254/R1256 33.2k, C1232/C1234 1.5nF)")
R, C = 33.2e3, 1.5e-9
r_tol = 0.001 + 25e-6 * 45 + 0.001          # 0.1 % + 25 ppm/K x 45 K + 0.1 % life (rev5-changes D5-5)
c_tol = 0.02 + 30e-6 * 45                    # +-2 % + 30 ppm/K x 45 K
tmin = R * (1 - r_tol) * C * (1 - c_tol)
tmax = R * (1 + r_tol) * C * (1 + c_tol)
vcc = 3.3
vtm_hi, vtm_lo = 0.438 * vcc, 0.297 * vcc     # VT- as fractions used by the design (SCES351Y, WP-D models)
print(f"   tau {tmin*1e6:.2f}-{tmax*1e6:.2f} us")
print(f"   no input leakage (as the design): {tmin*math.log(vcc/vtm_hi)*1e6:.1f}-{tmax*math.log(vcc/vtm_lo)*1e6:.1f} us")
for il in (1e-6, 5e-6):
    v = il * R
    # node: C dv/dt = (Vdrv - v)/R - I  ->  v(t) = -I R + Vdrv e^{-t/tau} (start from the driven steady state)
    short = tmin * math.log(vcc / (vtm_hi + v))     # leakage OUT of the node (sinking): crosses earlier
    long_ = tmax * math.log(vcc / (vtm_lo - v))     # leakage INTO the node (sourcing): crosses later
    print(f"   with +-{il*1e6:.0f} uA Schmitt input leakage (I*R = {v:.3f} V): {short*1e6:.1f}-{long_*1e6:.1f} us")
req = fig['timing']['sequencer']['idle_clear_requirement']['max']
print(f"   table idle_clear_requirement {req} us; table leg_lockout {fig['timing']['sequencer']['leg_lockout']}")
# alternative: same tau with a lower R
for Ra, Ca in ((10.5e3, 4.7e-9),):
    t1 = Ra * (1 - r_tol) * Ca * (1 - c_tol) * math.log(vcc / (vtm_hi + 5e-6 * Ra))
    t2 = Ra * (1 + r_tol) * Ca * (1 + c_tol) * math.log(vcc / (vtm_lo - 5e-6 * Ra))
    print(f"   alternative {Ra/1e3:.1f}k / {Ca*1e9:.1f}nF with +-5 uA: {t1*1e6:.1f}-{t2*1e6:.1f} us")

print("\n== 2. R_S bank, four 16 ohm +-5 % (R1301, R1397, R1398, R1399); full dump bound, R_rest -> 0")
Cc = fig['capacitor']['capacitance']['max'] * 1e-6
for V in (2200.0, fig['limits']['ovp_latch']['max']):
    E = 0.5 * Cc * V * V
    for n_open in (0, 1):
        lo, hi = 16 * 0.95, 16 * 1.05
        others = 3 - n_open
        g = 1 / lo + others / hi
        rb = 1 / g
        share = (1 / lo) / g
        for rest in (0.0, 0.6):
            eb = E * rb / (rb + rest)
            print(f"   {V:.0f} V, {n_open} open, rest {rest} ohm: stored {E:.1f} J, bank {rb:.2f} ohm, "
                  f"hottest {share*100:.1f} % = {eb*share:.1f} J, peak <= {V*rb/(rb+rest)/lo:.0f} A")
    print(f"   tau of the dump {4.0*Cc*1e3:.2f} ms (5 tau {5*4.0*Cc*1e3:.1f} ms against the <10 ms rating)")

print("\n== 3. Band order, adult and child [CALC from the table]")
s = fig['sensors']
lag = s['main_reading_lag']['max'] * 1e-3
act = s['main_actuation_latency']['max'] * 1e-3
slag = s['supervisor_reading_lag']['max'] * 1e-3
sact = s['supervisor_actuation_latency']['max'] * 1e-3
per = s['main_sample_period']['nom'] * 1e-3 * (s['main_confirm_samples']['nom'] - 1)
for mode, rate in (('adult', fig['charger']['stop']['rate_at_adult_stop']['max']),
                   ('child', fig['charger']['stop']['rate_at_child_stop']['max'])):
    w = fig['windows'][mode]
    true = lambda r: (r + 7.0) / 0.99
    sm = true(w['stop_miss_reading']['nom']) + rate * (lag + per + act)
    mo = true(w['overvoltage_limit_reading']['nom']) + rate * (lag + per + act)
    so = true(w['overvoltage_limit_reading_supervisor']['nom']) + rate * (slag + sact)
    so_noise = so + 3.0 / 0.99
    print(f"   {mode}: stop max {fig['charger']['stop'][mode]['max']}, stop-miss top {sm:.1f}, main OV top {mo:.1f}, "
          f"supervisor OV top {so:.1f} (+{3.0/0.99:.1f} if its reading had the main's 3 V noise allowance: {so_noise:.1f})")
print(f"   child gate min {fig['limits']['child_delivery_gate']['min']}, latch min {fig['limits']['ovp_latch']['min']}, "
      f"LT3751 primary trip {fig['limits']['primary_trip']}, rating {fig['capacitor']['rated_continuous']['nom']}")

print("\n== 4. Bridge-test charge peak (R5-F12) and floor (R5-F14)")
rmax = fig['charger']['stop']['rate_low_voltage']['max']
peak = (31 + 7) / 0.99 + rmax * (fig['sensors']['main_reading_lag_calc']['max'] * 1e-3 + act) + \
    fig['charger']['stop']['cycle_overshoot_low_voltage']['max']
print(f"   reading 31 V with the main reading LOW by its error, + 4.5 ms lag + 2 ms actuation at {rmax:.0f} V/s + last cycle:"
      f" true peak <= {peak:.1f} V (lowv_ok {fig['limits']['lowv_ok']})")
print(f"   energy at that peak with 105 uF: {0.5*105e-6*peak**2:.3f} J")
for noise in (0.0, 3.0):
    r = 24 - noise
    vtrue = (r - 7) / 1.01
    i = vtrue / (fig['bridge']['test_load']['max'] + 5.0) * 1e3 - 20
    print(f"   floor 24 V reading, noise {noise} V: true >= {vtrue:.2f} V, current - 20 mA offset >= {i:.1f} mA (threshold 50 mA)")

print("\n== 5. One CHG_VS string element shorted (14 x 2.87 Mohm): test stop and T-10 at the high reading corner")
top = 14 * 2.87e6
bot_t = 51.0e3 + 237e3
nom = fig['charger']['stop']['adult_test']['nom']
short = nom * (1 + (top - 2.87e6) / bot_t) / (1 + top / bot_t)
print(f"   adult test stop {nom} V -> {short:.1f} V true ({(short/nom-1)*100:.1f} %); band min "
      f"{fig['charger']['stop']['adult_test']['min']}; main reading high corner {short*1.01+7:.1f} V")
full = fig['charger']['stop']['adult']['nom'] * (1 + (top - 2.87e6) / 51.0e3) / (1 + top / 51.0e3)
w = fig['windows']['adult']
print(f"   full adult stop -> {full:.0f} V true; at-plan window {w['at_plan_centre_reading']['nom']-w['at_plan_halfwidth_reading']['nom']:.0f}-"
      f"{w['at_plan_centre_reading']['nom']+w['at_plan_halfwidth_reading']['nom']:.0f} V reading: highest reading {full*1.01+7:.0f} V")
