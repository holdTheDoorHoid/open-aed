# NOT FOR CONSTRUCTION — unreviewed design. Calculated results only; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
"""WP-E revision 0.4: the charger's own stop bands recomputed from the parts AS DRAWN on sheet 10.

Every input below is the value in specs/10_hv_charger.toml (rev 0.4) or a datasheet figure named beside it.
Worst-case LINEAR sums (every error at its limit, same direction), ambient -20..+60 C, parts up to +70 C,
reference temperature 25 C (so |dT| <= 45 K), over life. [CALC] unless marked [EST].
Run: python3 -I bands_wpe.py > out/bands_wpe.txt     (Python standard library only)
"""

# ---------------- sheet 10 as drawn (rev 0.4) ----------------
R_STRING = 14 * 2.87e6          # R1027..R1040 TNPV1210 2.87 Mohm 0.1 % 25 ppm/K
R_BOT = 102e3 / 2               # R1041 || R1044 TNPW0603 102 kohm 0.1 % 25 ppm/K
R_TEST = 237e3                  # R1045 TNPW0603 237 kohm 0.1 % 25 ppm/K (shorted by Q1003 || Q1004 in normal use)
R_FET_MAX = 6.0 * 1.5           # one BSS138 conducting, RDS(on) <= 6 ohm at VGS 4.5 V (onsemi BSS138), x1.5 hot [EST]
R_FET_MIN = 0.0
C_TAP = 10e-9                   # C1028 10 nF C0G +-5 %
VREF = 2.5                      # U1007 REF3425 VREF_C
R1050, R1051 = 1.00e3, 1.50e6   # adult hysteresis (IN+ = THA)
R1048, R1049, R1054 = 4.99e3, 6.98e3, 4.32e6   # child divider and hysteresis (IN+ = THC)
VOH_NOM, VOH_LO, VOH_HI = 5.0, 4.9, 5.1        # 5V0_SYS (HARDWARE_DESIGN §B1.6 >= 4.9 V; 5.1 V top [EST]); TLV9031 push-pull, uA load

# ---------------- error terms (fractions) ----------------
DIV = dict(initial=0.002,        # string +0.1 % vs bottom -0.1 % (TNPV/TNPW 0.1 %)
           tcr=2 * 25e-6 * 45,   # 25 ppm/K each, opposite directions, 45 K
           life=0.002,           # [EST] thin film, 0.1 % per element over life, opposite directions
           vcr=14e-6,            # [EST] 0.1 ppm/V x 140 V per element (TNPV VCR not read)
           selfheat=25e-6)       # [EST] 7 mW per 1210 element, ~1 K rise x 25 ppm/K
REF = dict(initial=0.0005,       # SBAS804G: +-0.05 % at 25 C
           temp=6e-6 * 165,      # 6 ppm/K max, box method over -40..125 C: the whole box as the bound (conservative)
           life=100e-6,          # [EST] 25 + 10 ppm typ over 2,000 h at 35 C, extrapolated over life
           hyst=30e-6,           # thermal hysteresis 30 ppm typ (cycle 1)
           load_line=10e-6)      # 30 ppm/mA x 0.21 mA + 15 ppm/V x 0.2 V
CHILD_DIV = dict(initial=0.002, tcr=2 * 25e-6 * 45, life=0.001)   # R1048/R1049 0.1 % 25 ppm/K; life [EST]
VOS = 2e-3                       # TLV9031 +-2 mV over -40..125 C (SNOSDA3H 5.7)
IB = 1e-9                        # TLV9031 IB 5 pA typ, no max given: 1 nA hot assumed [EST], into the tap source impedance
CYCLE_E_MAX = 0.5 * 8.25e-6 * 22.9 ** 2   # one switching cycle (Lpri +10 %, Ipk 112 mV / 4.95 mohm) delivered after CHARGE falls
C_MIN = 95e-6
RATE_ADULT = (150.0, 350.0)      # V/s at the adult stop (system-figures [charger.stop] rate_full_charge; SIM-E2: 173-304 V/s)

def k_normal(rb_extra=0.0, rbot=R_BOT, rstr=R_STRING):
    return 1 + rstr / (rbot + rb_extra)

def k_test(rb_extra=0.0, rtest=R_TEST, rbot=R_BOT, rstr=R_STRING, i_leak=0.0, v_tap=2.5):
    # test mode: bottom leg = Rbot + R1045 (FETs off). FET leakage i_leak from CHG_VSB to GND (parallel to R1045):
    # equivalent to R1045 lowered to V_vsb / (V_vsb / R1045 + i_leak).
    v_vsb = v_tap * rtest / (rbot + rtest)
    r_eff = v_vsb / (v_vsb / rtest + i_leak) if i_leak > 0 else rtest
    return 1 + rstr / (rbot + r_eff)

def thresholds():
    # adult: THA = (VREF*R1051 + VOUT*R1050)/(R1050+R1051); child: Thevenin of R1048/R1049 with R1054 from SC_OK
    tha = lambda vo: (VREF * R1051 + vo * R1050) / (R1050 + R1051)
    rth = R1048 * R1049 / (R1048 + R1049); vth0 = VREF * R1049 / (R1048 + R1049)
    thc = lambda vo: (vth0 * R1054 + vo * rth) / (R1054 + rth)
    return tha, thc, rth, vth0

def main():
    tha, thc, rth, vth0 = thresholds()
    k = k_normal()
    tau = (R_STRING * R_BOT / (R_STRING + R_BOT)) * C_TAP
    e_div = sum(DIV.values()); e_ref = sum(REF.values()); e_cd = sum(CHILD_DIV.values()) * (1 - vth0 / VREF)
    print('== Sheet 10 as drawn: charger stop (rev 0.4)')
    print('  ratio k = 1 + %.2f Mohm / %.1f kohm = %.3f; tap source %.2f kohm; tap filter tau %.3f ms (C1028 10 nF)' % (
        R_STRING / 1e6, R_BOT / 1e3, k, R_STRING * R_BOT / (R_STRING + R_BOT) / 1e3, tau * 1e3))
    print('  divider error %.3f %% (initial %.2f, TCR %.3f, life %.2f [EST], VCR %.4f [EST], self-heat %.4f [EST])' % (
        e_div * 100, DIV['initial'] * 100, DIV['tcr'] * 100, DIV['life'] * 100, DIV['vcr'] * 100, DIV['selfheat'] * 100))
    print('  reference error %.3f %% (initial 0.05, box 6 ppm/K x 165 K %.3f, life %.3f [EST], hysteresis 0.003, load/line 0.001)' % (
        e_ref * 100, REF['temp'] * 100, REF['life'] * 100))
    print('  child divider ratio %.5f, its error %.3f %% of the threshold' % (vth0 / VREF, e_cd * 100))
    out = {}
    for mode, th, extra in (('adult', tha, 0.0), ('child', thc, e_cd)):
        vt_run = th(VOH_NOM); vt_rel = th(0.0)
        lift_lo = th(VOH_LO) - th(0.0); lift_hi = th(VOH_HI) - th(0.0)
        nom = vt_run * k; rel = vt_rel * k
        e = e_div + e_ref + extra + VOS / vt_run + IB * R_STRING * R_BOT / (R_STRING + R_BOT) / vt_run
        e_lift = max(abs(th(VOH_LO) - vt_run), abs(th(VOH_HI) - vt_run)) / vt_run
        e_tot = e + e_lift
        fet = R_FET_MAX / R_BOT * (k - 1) / k          # FET resistance in series with the bottom leg lowers the stop
        lo = nom * (1 - e_tot - fet)
        rate = tuple(r * 1950.0 / (nom if mode == 'adult' else nom) for r in RATE_ADULT)
        rate = (RATE_ADULT[0] * 1950.0 / nom, RATE_ADULT[1] * 1950.0 / nom)
        lag = (rate[0] * tau * 0.95, rate[1] * tau * 1.05)
        cyc = CYCLE_E_MAX / (C_MIN * nom * (1 - e_tot))
        hi = nom * (1 + e_tot) + lag[1] + cyc
        lo_o = lo + lag[0]                                # lag only raises the stop
        out[mode] = (nom, lo_o, hi, rel, e_tot)
        print('\n== %s stop' % mode.upper())
        print('  threshold while charging %.5f V, after the stop %.5f V (hysteresis %.3f mV at the tap)' % (
            vt_run, vt_rel, (vt_run - vt_rel) * 1e3))
        print('  stop nominal %.2f V, restart (re-arm) nominal %.2f V: hysteresis %.2f V true' % (nom, rel, nom - rel))
        print('  error budget: divider %.3f + reference %.3f + child divider %.3f + Vos %.3f + IB %.4f + 5V0_SYS on the hysteresis %.4f = %.3f %%' % (
            e_div * 100, e_ref * 100, extra * 100, VOS / vt_run * 100, IB * 50.9e3 / vt_run * 100, e_lift * 100, e_tot * 100))
        print('  FET resistance (one BSS138 hot, %.0f ohm) in the bottom leg: -%.3f %%' % (R_FET_MAX, fet * 100))
        print('  charge rate at the stop %.0f-%.0f V/s -> tap lag %.3f-%.3f V; one switching cycle after CHARGE falls <= %.3f V' % (
            rate[0], rate[1], lag[0], lag[1], cyc))
        print('  STOP BAND %.1f - %.1f V true (nominal %.1f V)' % (lo_o, hi, nom))
    # test mode
    print('\n== CHG_TEST (both FETs off): ratio k_test = %.3f, scale k/k_test = %.4f' % (k_test(), k / k_test()))
    tau_t = (R_STRING * (R_BOT + R_TEST) / (R_STRING + R_BOT + R_TEST)) * C_TAP
    for mode, th, extra in (('adult', tha, 0.0), ('child', thc, e_cd)):
        vt = th(VOH_NOM); kt = k_test()
        nom = vt * kt
        e = e_div + e_ref + extra + VOS / vt + 0.002  # + R1045 0.1 % and its TCR mismatch vs the bottom leg [CALC: 0.1 % + 25 ppm x 45 K x2 x (237/288)]
        v = nom
        # charge rate at the test stop [SIM-E2, reading A, all corners]: 667-971 V/s at 351.5 V, 866-1,193 V/s at 205 V
        rate = (667.0, 971.0) if mode == 'adult' else (866.0, 1193.0)
        lag = (rate[0] * tau_t * 0.95, rate[1] * tau_t * 1.05)
        print('  %s test stop nominal %.1f V; band %.1f - %.1f V before tap lag; tap tau %.2f ms -> lag %.1f-%.1f V at %d-%d V/s' % (
            mode, nom, nom * (1 - e), nom * (1 + e), tau_t * 1e3, lag[0], lag[1], rate[0], rate[1]))
        print('     with lag: %.1f - %.1f V (FW-15 window to be set from the measured rate)' % (nom * (1 - e) + lag[0], nom * (1 + e) + lag[1]))
        for il in (0.05e-6, 0.2e-6, 1e-6):
            print('     FET off-state leakage %.2f uA (two FETs together): test stop %.1f V (%+.1f %%)' % (
                il * 1e6, vt * k_test(i_leak=il, v_tap=vt), (k_test(i_leak=il, v_tap=vt) / kt - 1) * 100))
    # noise allowance
    print('\n== Switching noise on the tap: chatter-free condition')
    for mode, th in (('adult', tha), ('child', thc)):
        h = th(VOH_NOM) - th(0.0)
        print('  %s: hysteresis at the tap %.2f mV (%.2f V true). Coupled noise peak above the mean must stay below this or the' % (
            mode, h * 1e3, h * k))
        print('     comparator re-arms at once after the stop and the charger bursts (it still stops, about one hysteresis lower).')
        for swing in (2400.0,):
            cmax = h * C_TAP / swing
            print('     stray capacitance from a %.0f V switching node (HV_SEC) straight onto CHG_VS: chatter limit %.1f fF;' % (swing, cmax * 1e15))
            print('     for <= 1 mV (<= %.2f V true early stop) %.1f fF' % (1e-3 * k, 1e-3 * C_TAP / swing * 1e15))
    # faults
    print('\n== Single faults: resulting stop (true V), normal ratio unless stated')
    tA, tC = tha(VOH_NOM), thc(VOH_NOM)
    rows = [
        ('nominal', k_normal()),
        ('one string element shorted (13 x 2.87 M)', k_normal(rstr=13 * 2.87e6)),
        ('one bottom resistor open (102 k)', k_normal(rbot=102e3)),
        ('one bottom resistor shorted / C1028 shorted / any string element open', None),
    ]
    for name, kk in rows:
        if kk is None:
            print('  %-70s adult: never stops   child: never stops' % name)
        else:
            print('  %-70s adult %7.1f   child %7.1f' % (name, tA * kk, tC * kk))
    print('  %-70s adult %7.1f   child %7.1f' % ('CHG_TEST stuck high / both FETs open / U1013 out low', tA * k_test(), tC * k_test()))
    print('  %-70s adult %7.1f   child %7.1f' % ('R1045 open + CHG_TEST high (FET leakage 0.1 uA)', tA * k_test(i_leak=0.1e-6, rtest=1e12), tC * k_test(i_leak=0.1e-6, rtest=1e12)))
    vr_hi = 5.0
    print('  %-70s adult %7.1f   child %7.1f' % ('reference fails HIGH to 5V0_SYS (5.0 V)', vr_hi * (1 + 0) * k, vr_hi * vth0 / VREF * k))
    print('  %-70s adult %7.1f   child %7.1f' % ('reference -5 %% (drifted low)', tA * 0.95 * k, tC * 0.95 * k))
    print('  %-70s adult %7.1f   child %7.1f' % ('R1048 shorted or R1049 open (THC = VREF_C)', tA * k, VREF * k))
    return out

if __name__ == '__main__':
    main()
