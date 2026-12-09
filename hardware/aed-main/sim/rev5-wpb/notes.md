# WP-B revision 0.5 checking calculation (CALC-B1)

**NOT FOR CONSTRUCTION — unreviewed design.** Calculated figures [CALC] from makers' figures [SPEC]; nothing here
was built, powered or measured.

`bash run.sh` runs `calc_b1.py`, which reads U401 pins 59/63/65 and R436/R437/R438 from
`specs/04_main_mcu.toml` as drawn and checks the logic levels at the controller pins at 3V3_MAIN = 3.135, 3.300 and
3.465 V. Output: `out/summary.txt`. No ngspice run: these are static levels against maker limits, and nothing on
the path is dynamic enough to need one (the lines are polled).

Maker figures (all maxima as printed):

| Figure | Value | Source |
|---|---|---|
| STM32U585 VIL / VIH (tested rows) | 0.3 × VDD / 0.7 × VDD | DS13086 Rev 10, Table 95 |
| STM32U585 input leakage, FT_h / FT_ha / FT_hav, VIN ≤ VDD | ≤ 150 nA (by design, not tested) | DS13086 Rev 10, Table 95 |
| SN74LVC2G06 VOL | ≤ 0.1 V at IOL = 100 µA, 1.65–5.5 V, −40…125 °C | SCES307K (rev. Nov 2026), §5.5 |
| SN74LVC2G06 off-output leakage | **only Ioff ±10 µA (VCC = 0, VO = 5.5 V) is published**; no powered high-impedance figure | SCES307K §5.5 |
| LMV761 output swing | high ≥ V+ − 0.35 V at 2 mA; low ≤ 250 mV at 2 mA (25 °C limits, 2.7 V table) | SNOS998I, §6.6 |
| Yageo RC0603FR-07 | 1 % + 100 ppm/K × 45 K = 1.45 % | Yageo RC series data sheet |

Result: with the change order's 100 kΩ pull-ups the high level ("blocking") misses VIH by 89 mV at 3.135 V and
40 mV at 3.300 V when the U944 leakage is taken at its only published bound (10 µA). With 47 kΩ (as drawn) every
corner passes with ≥ 0.46 V margin, and the low-state current (≤ 75 µA) stays inside the 100 µA VOL row. The
`LOWV_OK_M` reading passes with ≥ 0.57 V margin. Caveat: the LMV761 swing limits are 25 °C limits from the 2.7 V
table, applied at 3.1–3.5 V and over temperature; the load is ≤ 40 µA against a 2 mA test load, so the margin is
large, but no over-temperature figure is published.
