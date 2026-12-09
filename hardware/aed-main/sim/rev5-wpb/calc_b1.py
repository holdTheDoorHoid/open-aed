# NOT FOR CONSTRUCTION — unreviewed design. Calculated results only; nothing has been built or measured.
# Nothing here describes building or powering anything.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# CALC-B1 (rev5-changes.md, WP-B): logic levels of the three new main-controller inputs of design revision 0.5,
# with the parts read from sheet 04's pin table AS DRAWN (specs/04_main_mcu.toml) and the makers' maximum figures.
#
#   CHILD_OK_RB_N -> U401 pin 59 PE8,  pull-up R436 to 3V3_MAIN; driver U944 1Y (SN74LVC2G06, open drain, 09)
#   DRY_OK_RB_N   -> U401 pin 63 PE10, pull-up R437 to 3V3_MAIN; driver U944 2Y
#   LOWV_OK -> R438 (series) -> LOWV_OK_M -> U401 pin 65 PE12; driver U703 LMV761 push-pull on 3V3_MAIN (07)
#
# Maker figures used [SPEC]:
#   STM32U585 DS13086 Rev 10 (July 2024), Table 95 "I/O static characteristics":
#     VIL max 0.3 x VDDIO, VIH min 0.7 x VDDIO (1.08-3.6 V, the tested rows); by-design rows 0.38 x VDDIO and
#     0.5 x VDDIO + 0.2 V are printed for information only.
#     Ilkg max 150 nA for "all I/Os except FT_u, FT_c, FT_d, FT_o, FT_t, TT_xx" at VIN <= max(VDDxxx) (note 3:
#     specified by design, not tested in production). PE8 = FT_h, PE10 = FT_hav, PE12 = FT_ha (Table 27).
#   SN74LVC2G06 SCES307K (Aug 2001, revised Nov 2026), table 5.5:
#     VOL max 0.1 V at IOL = 100 uA, VCC 1.65-5.5 V, -40..125 C.
#     Ioff max +/-10 uA (VI or VO = 5.5 V, VCC = 0). The data sheet gives NO off-state (high-impedance) output
#     leakage for VCC > 0; Ioff is the only published bound on current into an output that is "off", so it is used
#     as the worst case for both "U944 powered, output high-Z" and "5V0_SYS off".
#   LMV761 SNOS998I (Oct 2015), 2.7 V table (limits at TJ = 25 C): output swing high >= V+ - 0.35 V at IL = 2 mA;
#     output swing low <= 250 mV at IL = -2 mA. No over-temperature swing limits are published.
#   Yageo RC0603FR-07 (thick film): 1 %, +/-100 ppm/K; taken over 45 K: 1 % + 0.45 % = 1.45 %.
#
# The pull-up value is read from the drawn spec. The change order's value (100 kOhm) is evaluated as well, so the
# reason for the departure (47 kOhm drawn) is shown by the same arithmetic.
import re
import sys
import tomllib
from pathlib import Path

SPEC = Path(__file__).resolve().parents[2] / "specs" / "04_main_mcu.toml"
spec = tomllib.loads(SPEC.read_text())
parts = {p["ref"]: p for p in spec["part"]}


def ohms(v: str) -> float:
    m = re.match(r"^\s*([0-9.]+)\s*([kKmM]?)", v)
    mult = {"": 1.0, "k": 1e3, "K": 1e3, "M": 1e6, "m": 1e6}[m.group(2)]
    return float(m.group(1)) * mult


def pin_net(part, pin_no):
    for line in part["pins"].splitlines():
        f = line.split("#")[0].split()
        if len(f) >= 3 and f[0] == str(pin_no):
            return f[1], f[2]
    return None


u401 = parts["U401"]
print("CALC-B1 (WP-B, design revision 0.5) - sheet 04 as drawn:", SPEC.name)
print("NOT FOR CONSTRUCTION - unreviewed design. [CALC] from maker maximum figures [SPEC] as listed in calc_b1.py.")
print()
for pin, want in ((59, "CHILD_OK_RB_N"), (63, "DRY_OK_RB_N"), (65, "LOWV_OK_M")):
    name, net = pin_net(u401, pin)
    print(f"  U401 pin {pin} {name} -> {net}  {'OK' if net == want else 'MISMATCH (want ' + want + ')'}")
for ref, a, b in (("R436", "CHILD_OK_RB_N", "3V3_MAIN"), ("R437", "DRY_OK_RB_N", "3V3_MAIN"),
                  ("R438", "LOWV_OK", "LOWV_OK_M")):
    p = parts[ref]
    ok = sorted(p["between"]) == sorted([a, b])
    print(f"  {ref} {p['value']:>5} {p['mpn']:<18} between {p['between']}  {'OK' if ok else 'MISMATCH'}")
print()

R_PU_DRAWN = ohms(parts["R436"]["value"])
assert ohms(parts["R437"]["value"]) == R_PU_DRAWN
R_SER = ohms(parts["R438"]["value"])
TOL = 0.01 + 100e-6 * 45  # 1.45 %

I_STM = 150e-9      # DS13086 Table 95, FT_xx (not FT_u/c/d/o/t), VIN <= VDD
I_OFF = 10e-6       # SCES307K Ioff (only published bound)
I_DA5 = 1e-6        # DA5 calc_rev5.py assumption, for comparison
VOL_MAX, IOL_ROW = 0.1, 100e-6
VDDS = (3.135, 3.300, 3.465)

fails = 0


def readback(rpu, label):
    global fails
    print(f"== CHILD_OK_RB_N / DRY_OK_RB_N with pull-up {rpu/1e3:.0f} kOhm ({label})")
    for vdd in VDDS:
        vil, vih = 0.3 * vdd, 0.7 * vdd
        vih_design = 0.5 * vdd + 0.2
        # low: U944 output on, sinks pull-up current (min resistance) + STM32 leakage
        iol = vdd / (rpu * (1 - TOL)) + I_STM
        low_ok = iol <= IOL_ROW
        vlow = VOL_MAX if low_ok else float("nan")
        # high: U944 output off; worst leakage out of the node = Ioff + STM32 Ilkg, through max resistance
        for ileak, src in ((I_OFF + I_STM, "Ioff 10 uA + Ilkg 0.15 uA [SPEC max]"),
                           (I_DA5 + I_STM, "1 uA (DA5 assumption) + 0.15 uA")):
            vhigh = vdd - ileak * rpu * (1 + TOL)
            okh = vhigh >= vih
            if src.startswith("Ioff") and not okh:
                fails += 1
            print(f"  VDD {vdd:.3f} V  high = {vhigh:.3f} V vs VIH {vih:.3f} V -> "
                  f"{'OK  margin ' + format(vhigh - vih, '.3f') + ' V' if okh else 'FAIL short by ' + format(vih - vhigh, '.3f') + ' V'}"
                  f"  (leakage {src}; by-design VIH {vih_design:.3f} V)")
        print(f"  VDD {vdd:.3f} V  low: IOL <= {iol*1e6:.1f} uA "
              f"{'<= 100 uA row -> VOL <= 0.100 V' if low_ok else '> 100 uA row: VOL not bounded by the 0.1 V row'}"
              f" vs VIL {vil:.3f} V -> {'OK  margin ' + format(vil - vlow, '.3f') + ' V' if low_ok else 'CHECK'}")
    print(f"  power while low (gate passes, 5V0_SYS up): {VDDS[2]**2/(rpu*(1-TOL))*1e3:.3f} mW per line max")
    print()


readback(100e3, "change order value")
fails_order = fails
fails = 0
readback(R_PU_DRAWN, "AS DRAWN")
fails_drawn = fails

print(f"== LOWV_OK -> R438 {R_SER/1e3:.0f} kOhm series -> LOWV_OK_M (PE12)")
# LMV761 load on LOWV_OK: R949 100k to GND (09), R707 1.62M hysteresis (07), U942/TM gate inputs (LV1T, <= 1 uA
# each), R438 + PE12 leakage: far below the 2 mA test load of the swing figures.
for vdd in VDDS:
    vih, vil = 0.7 * vdd, 0.3 * vdd
    iload = vdd / (100e3 * (1 - TOL)) + vdd / 1.62e6 + 2e-6 + I_STM
    voh = vdd - 0.35
    vin_h = voh - I_STM * R_SER * (1 + TOL)
    vin_l = 0.25 + I_STM * R_SER * (1 + TOL)
    okh, okl = vin_h >= vih, vin_l <= vil
    if not (okh and okl):
        fails_drawn += 1
    print(f"  VDD {vdd:.3f} V  load on U703 <= {iload*1e6:.1f} uA (<< 2 mA test load)")
    print(f"     high: VOH >= {voh:.3f} V, at PE12 >= {vin_h:.3f} V vs VIH {vih:.3f} V -> "
          f"{'OK margin ' + format(vin_h - vih, '.3f') + ' V' if okh else 'FAIL'}")
    print(f"     low:  VOL <= 0.250 V, at PE12 <= {vin_l:.3f} V vs VIL {vil:.3f} V -> "
          f"{'OK margin ' + format(vil - vin_l, '.3f') + ' V' if okl else 'FAIL'}")
print("  R7: R438 = 100 kOhm >= 100 kOhm (reader may be unpowered; here driver and reader share 3V3_MAIN).")
print("  The LMV761 swing limits are given at 25 C only (no over-temperature limits published): Verify.")
print()
print(f"RESULT: change-order pull-up 100 kOhm: {fails_order} level failure(s) at the makers' maximum leakage; "
      f"as drawn: {fails_drawn} failure(s).")
sys.exit(1 if fails_drawn else 0)
