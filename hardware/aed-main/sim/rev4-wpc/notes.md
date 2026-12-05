**NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.**

# WP-C revision 0.4 checks: sheet 08 as drawn (SIM-C1, SIM-C2, SIM-C3)

5 December 2026, ngspice 42 and Python 3, written with AI assistance. Every number is **simulated** [SIM] with
hand-built models (behavioural comparators and follower, the BSS138 fit from
`../charger-storage/models/datasheet_models.lib`) or **calculated** [CALC] in `bands4.py`. Nothing here is safe or
ready for use on a person or animal, and nothing here is an instruction to build or power anything.

Run: `bash run.sh` (about 2 minutes). Results: `out/summary.txt` (dated, with a hash of every input), full
calculation output `out/bands4.txt`, logs `out/*.log`. Discussion, fault tables and departures:
`../../capture-notes/WP-C.md`, section "Revision 0.4".

## In plain language

1. **The over-voltage trip with its new filter** still trips at the calculated level (2,104 V simulated, band
   2,066–2,140 V calculated), still latches with the capacitor back at 0 V, and still clears only on a reset
   *pulse*. A reset wire stuck "on" does not stop the self-test from tripping it.
2. **The filter ignores short disturbances.** With the capacitor at the very top of a normal adult charge and the
   trip at the very bottom of its band (the smallest gap the design allows, 72 mV at the amplifier output), a
   50 mV × 50 µs blip does not trip it, nor does 100 mV × 50 µs or 160 mV × 50 µs. Without the filter
   (revision 0.3) a 100 mV blip of only 2 µs tripped it. Longer or larger disturbances still trip it (180 mV ×
   50 µs, 100 mV × 150 µs): that is the intended behaviour for anything that looks like a real over-voltage.
3. **The self-test of the trip level, as the change order wrote it, would not work.** At about 300 V the
   comparator's own offset and the test switches' resistance alone spread a healthy unit's result over
   290–314 V, wider than the 293.5–311.5 V window, and a slow leak that pushes the real trip above the capacitor's
   2,200 V rating could still pass in an unlucky unit. Run at about 1,500 V instead (one resistor value, R818
   22.6 kΩ, and the test moved into the weekly full-energy charge), every such fault fails the test. That is what
   is drawn (departure DEP-C2); the arithmetic for both is in `bands4.py`.
4. **The child delivery gate** switches at 1,251 V nominally, 1,235–1,268 V at the worst corners from −20 to
   +70 °C (simulated corners agree within 0.2 V). Most single faults make it say "not OK" (no child shock, seen at
   switch-on); five make it stick at "OK" and are found only by the weekly check T-11.

## `bands4.py` — calculation

Linear worst case of every tolerance at once (2^14 corners), −20…+70 °C and life; tolerances and sources in the
script header. Parts: (1) real trip band; (2)–(4) level test as drawn (R818 22.6 kΩ), as ordered (1.50 kΩ) and two
intermediate values, each with single faults and a search over partial faults (leaks, value drift) for any that
lifts the real trip above 2,200 V at some healthy corner while the test reading still passes; (5) CHILD_V_OK band
and the T-11 reading band.

| Item | As drawn | As ordered (C-2) |
|---|---|---|
| Real trip band | 2,065.8–2,140.0 V | same |
| Test trip, nominal | 1,503.2 V | 300.2 V |
| Healthy reading band (incl. ±(0.05 % + 1.75 V) reading error) | 1,486.2–1,520.8 V (±1.15 %) | 290.4–313.6 V (±3.8 %): **outside 302.5 ± 9 V** |
| Partial faults hidden while the real trip exceeds 2,200 V | **none found** | OVP_SENSE leak 0.74–1.65 MΩ; OVP_FIN leak 0.12–0.29 MΩ; R805 +6…+12 %; R817 ×1.6…2.2; R806 −5…−12 %; R808 +5…+12 %; R807 −5.5…−7 % |
| J-5 leak (1 MΩ on OVP_SENSE) | real 2,209.6 V, test 1,578.4 V: caught | real 2,209.6 V, test 315.2 V: the leak multiplies the result by 1.05, so it is missed in a unit whose healthy result lies between about 292 and 298.5 V (healthy span about 292–312 V before reading error) |

## `ovp_latch4.cir` — SIM-C1 part 1

Powers up untripped (ideal comparator), cleared by the switch-on reset; trips at VCAPS_BUF 2.1018 V = **2,103.9 V**;
latched at 0 V (OVP_SENSE 1.61 V against OVP_REF 1.051 V); cleared by an OVP_RST edge; with OVP_RST held high the
level test still trips (reading **1,502.9 V**) and stays latched after OVP_TEST falls.

## `ovp_pulse4.cir` — SIM-C1 part 2

Capacitor at 1,993.5 V, comparator offset set so the trip is at the band bottom (2,065.8 V): margin 72.2 mV at
VCAPS_BUF, 35.9 mV at OVP_SENSE (printed). Disturbance added at VCAPS_BUF (after the tap filter).

| Disturbance at VCAPS_BUF | As drawn | Rev 0.3 (no filter) |
|---|---|---|
| 50 mV × 50 µs | no trip (peak OVP_SENSE 1.007 V) | no trip (1.022 V) |
| 100 mV × 50 µs (= 50 mV at OVP_SENSE) | no trip (1.018 V) | **trips** |
| 100 mV × 2 µs | — | **trips** |
| 120 / 140 / 160 mV × 50 µs | no trip | — |
| 180 / 200 / 250 mV × 50 µs | trips | — |
| 100 mV × 100 µs / 150 µs / 200 µs / 300 µs | no trip / trips / trips / trips | — |
| 1 V × 5 µs / 10 µs | no trip / trips | — |
| 3.3 V × 2 µs | trips | — |

Roughly: anything above about 6 V·µs beyond the margin trips it (72 mV × 87 µs).

## `ovp_level4.cir` — SIM-C2

Generated by `gen_level4.py`. 29 cases; each runs a real ramp, a reset, then the level test, then checks the latch
and reset. Selected results (capacitor volts; "—" = no trip on a ramp to 2,302 V):

| Case | Real trip | Test reading | Verdict (window 1,503.5 ± 17.4 V; test stops at ≥ 1,954.9 V) |
|---|---|---|---|
| healthy | 2,104.2 | 1,503.2 | pass |
| FETs +14 Ω each | 2,104.2 | 1,503.8 | pass |
| FET pair off-leak 0.2 / 0.5 / 1 µA | 2,100.6 / 2,095.1 / 2,086.0 | 1,500.5 / 1,496.7 / 1,490.1 | pass (leak only lowers the real trip; the test shift is a model artefact, the FETs are on in the test) |
| J-5 leak 1 MΩ | 2,209.5 | 1,578.3 | **caught** |
| leak 1.65 MΩ OVP_SENSE / 288 kΩ OVP_FIN | 2,167.9 / 2,167.5 | 1,548.6 / 1,548.3 | caught |
| R805 open / short | — / 1,148.2 | — / 820.1 | caught |
| R806 open / short | 1,052.7 / — | 751.9 / — | caught |
| R808 open / short | — / tripped at 0 V | — / — | caught / tripped for good (no charge, seen) |
| R817 open / short | — / 2,008.3 | — / 1,434.6 | caught |
| R818 open / short | 2,104.2 / 2,104.2 | 2,104.2 / — (trips at once) | caught |
| C813 open / short | 2,104.0 / — | 1,502.9 / — | latent (filter lost) / caught |
| Q802 or Q803 open | 2,104.2 | 2,104.2 | caught |
| Q802 or Q803 short | 2,104.2 | 1,503.2 / 1,503.0 | latent, harmless |
| Q802 + Q803 short (two faults) | 1,503.0 | 1,503.1 | every adult charge trips (seen) |
| ordered R818 1.50 k: healthy / J-5 / 1.65 MΩ / FETs +14 Ω | 2,104.2 / 2,209.5 / 2,167.9 / 2,104.2 | 300.2 / 315.3 / 309.3 / 305.1 | — |

## `cvk_gate.cir` — SIM-C3

Temperature printed back from the netlist (`temper`) in every line. Falling edge of CHILD_V_OK (capacitor rising):

| | −20 °C | 25 °C | 70 °C |
|---|---|---|---|
| nominal | 1,251.3 | 1,251.3 | 1,251.3 |
| low corner | 1,235.2 | 1,239.8 | 1,235.2 |
| high corner | 1,267.5 | 1,262.8 | 1,267.5 |

Hysteresis 3.4–3.5 V. Fault directions at 25 °C (CHILD_V_OK at 500 V / 2,000 V): low/low (safe) for R820 open,
R821 open, R822 short, R824 short, VREF_S lost, follower output open, U805 unpowered; high/low (no effect) for
R820 short, R823 open, R824 open, C814 open, C814 leak 1 MΩ (trip +12 V); **high/high (stuck OK)** for R821 short,
R822 open, R823 short, C814 short, follower output stuck at GND.

Limits of the models: comparators ideal apart from the offset parameter (no propagation delay beyond 50 Ω × 20 pF,
no power-up behaviour); followers ideal; the AD7171 is not modelled (the "reading" is VCAPS_BUF × 1,001, i.e.
assumed lag-corrected — the lag itself is calculated in `bands4.py`); BSS138 level-1 fit (RDS(on) ≈ 1.7 Ω at 3.3 V;
hot worst case added as a series resistor); the band corners in `cvk_gate.cir` take every term at its extreme at once.
