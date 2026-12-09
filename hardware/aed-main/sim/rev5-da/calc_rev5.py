"""calc_rev5.py - the design authority's arithmetic for revision 0.5 (K-1, K-9, K-2, K-24, TLV9031 power-up).

NOT FOR CONSTRUCTION — unreviewed design. Calculated results only [CALC]; nothing has been built or measured.
SPDX-License-Identifier: CERN-OHL-S-2.0
Inputs: system-figures.toml issue 4 where a figure exists there; maker figures from research_notes/rev5-maker-data.md
(each named below). Run: python3 -I calc_rev5.py > out/calc.txt (Python 3.11+, stdlib only).
"""
import math
import os
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
T = tomllib.load(open(os.path.join(HERE, '..', '..', 'system-figures.toml'), 'rb'))
C_MIN, C_NOM, C_MAX = (T['capacitor']['capacitance'][k] * 1e-6 for k in ('min', 'nom', 'max'))
L2_MAX = T['limits']['ovp_latch']['max']


def hdr(s):
    print('\n== ' + s)


# ------------------------------------------------------------------ K-1 R1301
hdr('K-1: R1301 = 3 x Ohmite 251AS 12 ohm +-5 % in parallel (research §1: 400 J each, < 10 ms, 2,500 V, 190 A, 3.0 g body)')
R_EL, TOL = 12.0, 0.05
R_REST = (0.6, 0.8)           # rest of the dump path (capacitor ESR, L1301 DCR, failed switches, wiring) [EST, research §1]
E_RATED, V_RATED, I_RATED = 400.0, 2500.0, 190.0
for v0, label in ((2200.0, 'capacitor rating'), (L2_MAX, 'latch top (highest voltage the device can hold)')):
    e_cap = 0.5 * C_MAX * v0 ** 2
    worst = None
    for n_open in (0, 1):
        n = 3 - n_open
        lo = [R_EL * (1 - TOL)] + [R_EL * (1 + TOL)] * (n - 1)      # one low element takes the most
        g = [1 / r for r in lo]
        rs = 1 / sum(g)
        share = g[0] / sum(g)
        for rr in R_REST:
            frac = rs / (rs + rr)
            e_rs = e_cap * frac
            i_pk = v0 / (rs + rr)
            e_el = e_rs * share
            i_el = i_pk * share
            v_el = v0 * frac
            rise = e_el / (3.0 * 0.25 * 4.184)        # 3.0 g body, 0.25 cal/g/K (research §1, upper specific heat)
            if worst is None or e_el > worst[0]:
                worst = (e_el, i_el)
            print(f'  {v0:7.1f} V ({label}), C {C_MAX*1e6:.0f} uF, {n_open} element open, R_S {rs:.2f} ohm, rest '
                  f'{rr} ohm: {e_cap:.0f} J stored, {e_rs:.0f} J into R_S; hottest element {share*100:.1f} % = '
                  f'{e_el:.0f} J (rating {E_RATED:.0f} J, {e_el/E_RATED*100:.0f} %), peak {i_el:.0f} A (published '
                  f'{I_RATED:.0f} A), {v_el:.0f} V across it (rating {V_RATED:.0f} V), body rise about {rise:.0f} K '
                  f'(EST, 3.0 g, 1.0 cal/g/K would give a quarter)')
print('  NOTE: the 190 A figure is "presume energy approaching rated peak energy values", higher allowed at lower energy;'
      ' L1301 (30 uH) slows the rise, so the resistive peak above is an upper bound.')
# normal duty
for rp in (25.0, 175.0):
    v = 1950.0
    rint_old, rint_new = 4.9, 5.0
    i = v / (rp + rint_new)
    print(f'  normal shock into {rp:.0f} ohm: peak {i:.1f} A total, {i/3:.1f} A per element (equal share)')
e_shock_rs = 23.6 * 4.0 / 3.9
print(f'  energy per adult shock into R_S at 25 ohm: about {e_shock_rs:.1f} J (sheet 13 note: 23.6 J for 3.9 ohm); hottest '
      f'element {e_shock_rs*0.356:.1f} J; 10 shocks in 1,300 s = {10*e_shock_rs*0.356/1300*1000:.0f} mW average in the '
      f'hottest element (rating 3.5 W)')
# one element open: effect on the shock
hdr('K-1: one element open (R_S 6.0 ohm, 5.7-6.3) - effect on the shock, adult 1,950 V start, firmware model 5 ohm (D-23)')
r_int_ok = (4.7 + 0.1, 5.0 + 0.1)     # bridge internal resistance with R_S 4.0 instead of 3.9 [EST]
for rp in (25.0, 50.0, 100.0, 175.0):
    for ri in r_int_ok:
        ri_open = ri + 2.0
        f_ok = rp / (rp + ri)
        f_open = rp / (rp + ri_open)
        # the planner sets the phase lengths from the pre-shock impedance and a 5 ohm internal model; the pulse then
        # decays with a slightly longer tau: delivered fraction of a fixed-tilt pulse changes at first order by the
        # ratio of the patient share (the tilt is set by time, and the longer tau delivers slightly more total energy)
        tau_ok = (rp + ri) * C_NOM
        tau_open = (rp + ri_open) * C_NOM
        print(f'  R_p {rp:5.0f} ohm, R_int {ri:.1f} -> {ri_open:.1f} ohm: patient share {f_ok*100:.1f} -> '
              f'{f_open*100:.1f} % ({(f_open/f_ok-1)*100:+.1f} %); tau {tau_ok*1e3:.2f} -> {tau_open*1e3:.2f} ms; '
              f'peak current {1950/(rp+ri):.1f} -> {1950/(rp+ri_open):.1f} A')
print('  bound used in §V5.1: at most -6.3 % (25 ohm) to -1.1 % (175 ohm) on the patient share; the fixed-duration pulse'
      ' leaves slightly more charge (longer tau), so the delivered change is a little smaller than the share change.')
print('  Seen by the self-test? test load 200 ohm (168-232 ohm, issue 4): +2.0 ohm = +1.0 % on the test current, inside'
      ' the 168-232 ohm load tolerance and the 50 mA threshold: NO. Seen in a rescue? the main\'s I_SHOCK at the start of'
      ' phase 1 gives V/I = R_p + R_int; +2 ohm in 30 ohm is +6.7 %, smaller than the difference between the pads\''
      ' small-signal and high-current impedance [BK, not quantified here]: NOT reliably.')

# ------------------------------------------------------------------ K-9 R1327
hdr('K-9: R1327 1.2 k -> 1.0 k on the MGJ2 -5 V output (rated 40 mA; 10 % minimum load = 4.0 mA)')
for r, tol in ((1200.0, 0.01), (1000.0, 0.01)):
    v_lo, v_nom, v_hi = 5.0 * 0.96, 5.0, 5.0 * 1.25
    i_min = v_lo / (r * (1 + tol))
    p_nom = v_nom ** 2 / r
    p_max = v_hi ** 2 / (r * (1 - tol))
    print(f'  {r/1000:.1f} k: preload {v_nom/r*1e3:.2f} mA nominal, {i_min*1e3:.2f} mA at -4 % rail and +1 % resistor '
          f'(needs >= 4.0 mA without the drivers); dissipation {p_nom*1e3:.0f} mW nominal, {p_max*1e3:.0f} mW if the rail '
          f'ran at 1.25 x (0603 rating 100 mW at 70 C)')

# ------------------------------------------------------------------ K-2 readbacks
hdr('K-2: readbacks to the main controller (levels)')
vcc = (3.135, 3.3, 3.465)       # 3V3_MAIN +-5 % [EST, sheet 03 band not re-read]
print('  U944 SN74LVC2G06 (inverting, open drain) on 5V0_SYS (4.75-5.25 V): inputs CHILD_OK, DRY_OK from SN74LV1T32 on'
      ' the same rail: VOH >= VCC - 0.1 V at <= 1 uA load; LVC VIH = 0.7 x VCC = 3.33-3.68 V, VIL = 0.3 x VCC = 1.43-1.58 V'
      ' (SCES 2G06 data sheet, as the LVC family; R12 satisfied: same rail).')
for v in vcc:
    i_pu = v / 100e3
    vol = i_pu * 25 + 0.0
    print(f'  3V3_MAIN {v:.3f} V: pull-up 100 k -> {i_pu*1e6:.1f} uA; VOL of the 2G06 about {vol*1e3:.1f} mV (25 ohm '
          f'model) << STM32 VIL 0.3 x VDD = {0.3*v:.2f} V; high = {v:.2f} V - leakage x 100 k (<= 0.1 V at 1 uA) >> VIH '
          f'0.7 x VDD = {0.7*v:.2f} V')
print('  LOWV_OK (LMV761 push-pull on 3V3_MAIN, sheet 07) -> R438 100 k series -> PE12: input leakage <= 1 uA [EST] x'
      ' 100 k = 0.1 V; same rail, so the 100 k only keeps rule R7 (reader may be unpowered).')
print('  Pin budget: 84 used of 114 -> 87 (PE8, PE10, PE12, all "unused" in specs/04 today, no bootloader role).')

# ------------------------------------------------------------------ K-24
hdr('K-24: low-voltage bridge test')
t = T['bridge']
for v in (t['bridge_test_true']['min'], 31.0, t['bridge_test_true']['max']):
    for rl in (t['test_load']['min'], t['test_load']['nom'], t['test_load']['max']):
        i = v / (rl + 5.0)
        print(f'  {v:4.0f} V into {rl:.0f} + 5 ohm: {i*1e3:5.0f} mA, I_SHOCK {i*24.0:.2f} mV '
              f'({i*24.0e-3/(3.3/16384):.1f} counts of a 14-bit 3.3 V ADC); 50 mA threshold = {50/(i*1e3):.2f} x the current;'
              f' energy {0.5*C_NOM*v*v*1e3:.0f} mJ')
r = T['charger']['stop']['rate_low_voltage']
print(f'  overshoot of the bridge-test charge after the firmware drops CHG_RUN: <= 2 ms x {r["max"]:.0f} V/s = '
      f'{2e-3*r["max"]:.1f} V (bound) / {2e-3*r["nom"]:.1f} V (estimate) + one cycle 0.65 V: the firmware bleeds back '
      f'through its own path as C-5 describes')

# ------------------------------------------------------------------ TLV9031 power-up
hdr('TLV9031 power-up (SNOSDA3H rev H removed the power-on-reset feature): the windows in which an output is undefined')
print('  Every TLV9031 is a comparator, so once its supply is inside its operating range its output follows its inputs;'
      ' the undefined window is the supply ramp plus the power-on time (20-30 us typical, no maximum published) PLUS any'
      ' time during which its INPUTS are not yet in their final order (reference or filter still settling).')
# CHILD_V_OK: CVK_SNS = VCAPS_BUF through R820 10 k / C814 100 nF
tau = 10e3 * 100e-9
for vcap in (1300.0, 1600.0, 2000.0, 2140.0):
    vbuf = vcap / 1001.0
    vref = 2.5 * 0.5 * 1.0       # CVK_REF ~ VREF_S x 10k/(10k+10k) = 1.25 V (+hysteresis), sheet 08
    t_ok = tau * math.log(vbuf / (vbuf - vref)) if vbuf > vref else float('inf')
    print(f'  U805 CHILD_V_OK, 3V3_SUP rising with the capacitor at {vcap:.0f} V: CVK_SNS reaches CVK_REF '
          f'{t_ok*1e3:.2f} ms after the follower and VREF_S are up: CHILD_V_OK can read "OK" for about that long')
print('  OVP latch U803: OVP_REF rises with 9 k x 100 nF (0.9 ms); the 10 ms first-reset rule already covers it (sheet 08).')
print('  Charger stops U1008/U1009 on 5V0_SYS: VREF_C (REF3425, 4.7 uF) settles after the comparators; while VREF_C is low'
      ' the stops read "at the stop" (safe); CHG_G1 needs VTRANS good + >= 1 ms (sheet 10) and CHARGE_EN needs HOLD_OK'
      ' (both held sensors, >= ms after 5V0_SYS) before CHARGE can follow.')
