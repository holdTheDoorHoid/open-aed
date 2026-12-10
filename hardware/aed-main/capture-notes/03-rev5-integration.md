# Integration notes: revision 0.5 capture of aed-main

**NOT FOR CONSTRUCTION — unreviewed design.** Drawn with AI assistance. Simulated figures come from hand-built part
models. Not reviewed by a qualified engineer, never built, never measured. Nothing here is safe or ready for use on a
person or animal, and nothing here is an instruction to build, power or test anything.

9 December 2026, design authority. Packages WP-B, WP-C, WP-D, WP-E, WP-F and WP-G drew revision 0.5 from the change
order `rev5-changes.md` (with the K-29 form of K-3 adopted by the integrator), contract issue 6 and
`system-figures.toml` issue 4, simulated or calculated their sheets as drawn (`sim/rev5-wpb` … `sim/rev5-wpg`), and
were merged on main as **3804fc2**. WP-A and WP-H had no rows. The documents were then brought into line with what was
drawn: `docs/HARDWARE_DESIGN.md` **v0.5.1**, `contract.md` **issue 7**, `system-figures.toml` **issue 5**, the
firmware list in `rev5-changes.md` (FW5-2, FW5-3, FW5-11 amended).

## Result of the merge

| Check | Revision 0.4 | Revision 0.5 |
|---|---|---|
| Sheets | 16 | 16 (eight redrawn: 04, 07–13) |
| Parts | 1,700 | **1,708** (+ U944, C974, R436–R438, R1397–R1399) |
| Nets | 840 | **843** |
| Pin connections matching the pin tables | 4,502 of 4,502 | **4,525 of 4,525** |
| KiCad rule check errors | 0 | **0** |
| Footprints still to be drawn | 24 | 24 + the 251AS bank (planned footprint) |
| Firmware | figures issue 3 | **FW5-1…FW5-12 done** in firmware batches 1–3 after this merge (685 passed, 0 failed, 7 ignored on the integrator's run of main); figures now issue 6 (v0.5.2) |

A clean rule check says the sheets are wired together consistently. It does **not** say the circuit works.

## What changed, in plain language

- **The resistor that can take the whole capacitor in one known fault** is now four bulk-ceramic resistors rated
  400 J each; the busiest takes about 64 J in the worst simulated dump (86 J if one has already broken) (WP-G).
- **The main controller now sees the two gates that pass the real shock permit and the "capacitor nearly empty"
  signal** (WP-B, WP-D). Every single fault that would block shocks is found by one of the new checks [SIM WP-D].
- **The pause between the two halves of the shock is 39–62 µs instead of 11–18** (two resistor values), so the second
  half no longer depends on the current amplifier's unpublished speed; both halves are delivered at −20, 27 and
  70 °C, and the double faults end in about 3 µs as before [SIM WP-D].
- **A comparator whose maker withdrew its power-up guarantee** was checked on both sheets that use it: harmless as
  drawn, but its wrong answer can last up to about 10 ms, not 3 (WP-C), and while the 5 V rail is off and the
  capacitor still charged its inputs see more than their absolute maximum (WP-E, new item K-32).

## Departures accepted at merge

| Package | Departure | Why | Carried into |
|---|---|---|---|
| WP-G R5.10 | R_S **four** Ohmite 251AS 16 Ω (R1399 added), not three 12 Ω | with three, one open element cost 7.1–8.1 % at 25 Ω [SIM], reaching the ±15 % edge; with four, 5.1–5.8 % | §V5.1, contract §2, figures `series_resistor*`, `rs_dump_element*`, FW5-11, D-73 |
| WP-B DEP-B5-1 | R436, R437 **47 kΩ**, not 100 kΩ | the SN74LVC2G06's only published off-state bound is Ioff ±10 µA; 100 kΩ left "blocking" up to 0.16 V under the STM32's VIH | §V5.2, contract issue 7, FW5-2 |
| WP-D DEP-R5-1 | R984, R986 **47 kΩ** | U943 + U944 input current up to 2 × 5 µA [SPEC]; on 100 kΩ a dead driver left 1.0 V, above U943's VIL | as above |
| WP-F W5-1 | R4000 drawn **DO-15** (its own outline), not the DO-41 footprint ordered | maker's outline; same pitch and pins; sharing unchanged (1,278 V worst) | §V5.10, contract issue 7 |
| WP-C DEP-C5-1 | U805 note gives the simulated window (≤ 10.4 ms), not the ordered 3.3 ms | the tap filter's recovery from the input clamp was left out of the order | §V5.5, figures `[timing.powerup]`, FW5-3 |
| WP-E DEP-E5-1 | the `stop` note states the protection as simulated (unpowered test ratio, LT3751 VCC lockout), not "VTRANS-good + 1 ms" and "VREF_C rises late" | those two statements do not hold on a slow ramp | §V5.5, K-33 |
| WP-F (SIM-F5) | static sharing re-run instead of the hold/held checks | the steering diodes are not in the hold or held circuits | — |

**Corrections to the design authority's own revision 0.5 text** (the RC.4 pattern again, smaller this time — every
one was caught by a package simulating its sheet as drawn): the R_S one-open energy loss had the sign of the
pulse-length effect wrong (−6.3 % stated, −7.1…−8.1 % simulated for three elements); the readback pull-ups and the
U944 input loading used a leakage figure (1 µA) that no maker publishes; the `CHILD_V_OK` power-up window left out a
filter (3.3 ms stated, 10.4 ms simulated); the charger's "VTRANS-good delay" was claimed as a power-up barrier it is
not; and four single-fault statements for the lockout parts were wrong (two said "latent", "held" should have been
"released"). All are corrected in v0.5.1. **Process change (14):** the design authority's change order states only
which figure a package must establish, never an expected value it has not itself simulated on the drawn netlist.

## Problems closed this round (on paper and in the drawing)

| No. | Closed by | What remains |
|---|---|---|
| K-1 | four 251AS 16 Ω drawn (64 J / 128 A worst, 400 J / 190 A rated [SIM]) | **failure mode and opened-element withstand not published (Q-64)**; one open element latent, −5.8 % at 25 Ω (kept open as K-1b) |
| K-2 | readbacks drawn, every shock-blocking single fault found by RB-1…RB-6 [SIM WP-D] | firmware FW5-2, FW5-4, FW5-5; child-gate-absent faults latent (K-37) |
| K-3 (K-29) | leg lockouts 39.0–62.3 µs drawn; both phases at all corners with both detectors at 36 µs [SIM] | margin 3–4 µs at −20 °C (K-35) |
| K-9 | R1327 1.0 kΩ drawn (4.75 mA ≥ 4.0 mA) | — |
| K-20 (part) | MSC090SDA330B2 pinout confirmed; GP02-40 → R4000 drawn; TPS22917 in production | R4000 leakage column not labelled "max"; the rest of K-20 |
| K-24, K-25, K-26 | decided in v0.5 (31 V test, relay rule, T-6) | firmware FW5-6, FW5-7, FW5-8; relay requirement updated (4 A) |
| K-27 | figures in the table (issues 4–5) | firmware FW5-1 |
| K-28 | supervisor's own limits 2,025 / 1,200 V reading (0 mismatches) | firmware FW5-12 |
| K-29 | adopted | — |

## Problems still open after this round

Most serious first within each group. K-4…K-8 and K-10…K-23 are carried unchanged from
`02-rev4-integration.md` (their text is not repeated); status changes are noted.

### Would destroy hardware, or could stop shocks unseen

| No. | Problem | From |
|---|---|---|
| K-1b | **R_S bank:** failure mode (open or arc), opened-element withstand at 2.2 kV, joule rating at 1.8–2.2 kV and peak current below rated energy are published by no maker; order code composed. One element open is latent (−5.1…−5.8 % at 25 Ω [SIM]). Q-64 | WP-G P5-1, P5-3 |
| K-4, K-5, K-6, K-7 | unchanged (switch survival below 10 µs, top-switch turn-on speed, gate-clamp leakage, LT3751 refresh clock). The K-29 same-side double fault stays 327–340 °C pessimistic / 108–110 °C physical, as rev 0.4 | 02, WP-G P5-4 |
| **K-32** | **U1008/U1009 (TLV9031) inputs above their 6 V absolute maximum** while 5V0_SYS is off and the capacitor holds more than ≈ 843 V: `CHG_VS` = Vcap / 140.5 (unpowered test ratio), 14.2 V at 2,000 V, from ≤ 55 µA, until the discharge paths empty the capacitor (1.3–1.6 s) [CALC]. Present since rev 0.4, recorded now. **Recommendation:** ask TI (Q-64 question 5); if TI cannot confirm, a low-leakage clamp diode `CHG_VS`–5V0_SYS — simulated pessimistic consequence: the LT3751 enabled above the stop for ≤ 0.07 ms with a 1 ms ramp (≤ 3 cycles, < 0.02 V), never with the drawn 2.35 ms soft start | WP-E E5-P1 |

### Weaken a margin or a test

| No. | Problem | From |
|---|---|---|
| **K-31** | **The ten older 100 kΩ open-drain pull-ups on sheet 04** (R408, R409, R431, R432 `HOLD_RB_*_N`; R433, R434 `CHG_STOP_*_N`; the `MODE_HW_RB_N` pull-up; R415, R416, R417 `SEQ_*_M_N`, `BR_FAULT_N`) read SN74LVC1G07/2G07 outputs with the same only-Ioff leakage bound: at 10 µA + 0.15 µA the "high" level can sit below VIH, i.e. a false "held / stop acted / done / fault" in the guarantee. Not drawn. **Recommendation:** move them to 47 kΩ in the next revision (the same arithmetic as R436/R437), and check the supervisor's own open-drain pull-ups on sheet 05 the same way | WP-B problem 2 |
| **K-35** | **The 36 µs idle-clear requirement has only ≈ 3–4 µs of margin at −20 °C** (38 µs passes, 40 µs loses phase 2; lockout 39.0–39.9 µs). Still 5 × the slowest simulated detector. Do not relax it; a longer lockout (e.g. 36.5 kΩ) would buy margin at the cost of ≈ 10 % more pause | WP-D 13.5 item 1 |
| **K-33** | **The VTRANS-good ≥ 1 ms delay is not a power-up barrier on a slow 5V0_SYS ramp** (`CHG_G1` can rise at ≈ 0.8 V of supply); harmless because of the LT3751's VCC lockout and the unpowered test ratio; the main's 10 ms wait now counts from 5V0_SYS good | WP-E E5-P2, E5-P3 |
| K-8, K-10…K-15 | unchanged | 02 |
| **K-36** | Device peak power in a full dump with one stack device already shorted rises 13 % (96 → 108 W) with the R4000's higher forward drop; energy per device unchanged | WP-F R5.5 item 2 |

### Latent single faults no self-test sees

| No. | Fault | From |
|---|---|---|
| **K-37** | **The child gate absent:** `MC_ADULT` stuck high or open, U939 dead, R983 shorted, `CHILD_OK` stuck high (v0.5 named only the last). Each matters only in the CHILD position above ≈ 1,251 V, which a child charge never reaches; U944 1Y stuck low alone (harmless; with a `CHILD_OK` fault, the double fault) | WP-D 13.4 |
| K-1b | R_S one element open (above) | WP-G |
| **K-34** | C1232/C1234 shorted: the lockout is released, D1206/D1207 clamp the low-side enable at ≈ 1.4 V (undefined for the UCC5350) and the LVC gate is overloaded (≈ 75 mA against ±50 mA). Seen (the phase cap ends the sequence as a fault), not latent; listed for the overstress. Topology unchanged since rev 0.3. Possible fix in a later revision: a series resistor between the gate output and each lockout diode | WP-D 13.5 item 2 |
| K-16 | as 02, less the K-2 gate faults (now found) and `LOWV_OK` stuck high (now found by RB-2/RB-4) | 02 |

### Firmware and figures

| No. | Item | From |
|---|---|---|
| K-17…K-19, K-21…K-23 | unchanged; K-21: the ADS1220 rate is named (≥ 1,000 SPS), its latency table still not re-opened | 02 |
| FW5 | **done** (batches 1–3); follow-ups K-38, K-42, K-44, K-47, K-48 below | `rev5-changes.md`, `firmware/REV5_NOTES.md` |

### Still unverified from makers

K-20 as before, plus: SN74LVC2G06 off-state leakage with the supply on (only Ioff); its pin-function table typo
(the pinout figure is used); TNPW060333K2BEEA, GRM1885C1H152GA01D, RC0603FR-0747KL and 251AS160JDS order codes
(composed); R4000 leakage column not labelled "max", no 70 °C figure; TLV9031 inputs above 6 V unpowered (K-32);
OPA388 input clamp when unpowered; K-30 (other comparator families' power-up statements: TLV3012 U1003, LMV761 U703,
TLV7031, TLV3501) still not re-checked.

## Review 4 (9 December 2026) and the v0.5.2 correction pass

The fourth independent review (`docs/reviews/2026-12-09-hardware-design-review-4.md`, verdict READY WITH CONDITIONS,
0 blockers, 0 majors, 7 minors U-1…U-7, notes N-1…N-5) found no circuit error needing a change now. Its conditions
are answered in HARDWARE_DESIGN **v0.5.2 §V5.12**, contract **issue 8**, `system-figures.toml` **issue 6** (figgen
re-run; `aed-types` builds; the figures guard test passes; `bands5.py` 0 mismatches). No spec or firmware code was
edited.

### New open items

| No. | Problem | Resolution / next step | From |
|---|---|---|---|
| K-38 | **Leg lockout with the LVC1G14 inputs' maximum leakage is 34.9–71.4 µs**, below the old 36 µs requirement; table restated, requirement now 33 µs (≈ 4.7 × the slowest simulated detector) | Next revision: R1254/R1256 10.5 kΩ 0.1 % + C1232/C1234 4.7 nF C0G ±2 % → 38.0–64.2 µs with leakage [CALC-R4]; then a 36 µs requirement again. **Firmware follow-up:** `aed-sim/tests/rev5_batch2.rs` asserts `leg_lockout` min = 39.0 µs (now 34.9 µs); re-run the `fw5_10_…` cases (R5-F16) with the new band | U-1 |
| K-39 | **T-10 does not find one shorted charger-string element at the high reading corner**; every shock is refused until the weekly full charge (≤ 7 days) finds it | Statements corrected; daily detection would need T-10 judged on both controllers' readings (needs K-21's noise figures). Firmware R5-F7's set-aside test stays set aside | U-2, R5-F7 |
| K-40 | **Weekly level test with the switch in CHILD** is unspecified | **Decided by owner 9 Dec 2026 (D-79, Q-65 option (b)):** defer, stay ready, prompt "set to adult", service needed 14 days after the weekly check was due; **firmware done** (5d0df3f, REV5_NOTES §R5-5, 10 tests) | U-3 |
| K-41 | Bridge-test charge peaks at ≈ 63 V (plant), ≤ 70.5 V bound, before the bleed-back | Statements corrected, key `bridge_test_charge_peak`; harmless (no permit, `LOWV_OK` low). Optional firmware: stop at 31 V − rate × lag | U-4, R5-F12, R5-10 |
| K-42 | **Bridge-test floor 24 V is not guaranteed with 3 V of noise on one sample** (38.5 mA < 50 mA) | New requirement `main_reading_noise_charger_off` ≤ 0.2 V, not established; if not met, **firmware averages its judging samples**. Consequence: false "not ready" only | U-5, R5-F14, R5-9 |
| K-43 | Supervisor's own limits with its noise counted: 1.7 V (adult) and **0.8 V (child)** to the next protection | Limits 2,024 / 1,197 V reading (D-77, provisional); `supervisor_reading_noise_allowed` 3 V not measured | U-7 |
| K-44 | R436 or R437 open leaves a readback floating (RB-5/RB-6 then cannot see a blocking gate); PE8/PE10/PE12 next to command pins 60/64/66 | **Firmware done 9 Dec (firmware §R5-4):** internal pull-up on PE8/PE10; in simulation either resistor open alone changes no check's result. **Still open (WP-B, next redraw):** with both pulls U944 sinks up to ≈ 150 µA when passing, above the 100 µA row its VOL ≤ 0.1 V is specified at — confirm the low level from the data sheet's higher-current rows; layout note for the adjacent pins (all three shorts are found) | N-1 |
| K-45 | One **shorted** R_S element shorts the whole bank (latent; bulk ceramic rarely fails short [BK]) | Added to §B14.5's hidden list | N-2 |
| K-46 | Idle paths blind 35–71 µs after each low side opens; a low side shorting at its own turn-off adds ≤ ≈ 0.6 J to the patient | Stated in §V5.3; accepted | N-3 |
| K-47 | The main infers "5V0_SYS good" from U944's first "passing" readback (≈ 1.65 V of supply) | Contract issue 8 wording matches the firmware; harmless as drawn (SIM-E5). Next revision: a 5V0_SYS power-good input to the main | N-4, R5-5 |
| K-48 | Typed firmware constants the table now holds (`OVP_FIRST_RESET_AFTER_MS`, `OVP_TEST_AFTER_RESET_MS`, `DRY_RUN_PULSE_MAX_MS`); figure requests still open: R5-2 (`rate_low_voltage` min), R5-4 (supervisor reading-settle time at power-up), R5-8 (`LOWV_OK` response time) | **Firmware done 9 Dec (§R5-4):** these and the plant's reset-coupling decay and 5V0 ramp now come from the table; the three requests stay open. Also recorded in §R5-4 (not a figure failure): at twice the allowed reading noise (6 V on both readings) the daily self-test refuses in 4–5 of 5 simulated runs; at the allowance, never | N-5, R5-2/4/8 |

### Status of every K item after review 4

| K | Status |
|---|---|
| K-1 / K-1b | energy requirement met (drawn); failure mode, opened-element withstand, joule rating at 2.2 kV not published — **open (Q-64)**; one element open latent (−5.1…−5.8 %); one element shorted latent (K-45) |
| K-2 | **closed** (drawn; firmware done) |
| K-3 | closed in substance; band restated (K-38) |
| K-4, K-6 | open (Microchip; SMF15CA hot leakage) |
| K-5, K-7 | open (gate-transformer data; ADI) |
| K-8 | open (layout); review 3's ground-offset limit still to be numbered |
| K-9 | **closed** |
| K-10…K-15 | open, unchanged |
| K-16 | open; adds R1327 open, R436/R437 open (K-44), the string short weekly (K-39) |
| K-17 | open (owner, Q-58) |
| K-18 | firmware findings restated in REV5_NOTES; open as listed there |
| K-19 | rev 0.4 firmware items done except as REV5_NOTES lists |
| K-20 | partly closed (diode pinout, R4000, TPS22917); rest open |
| K-21 | rate named (≥ 1,000 SPS); latency table and noise not shown — open (with K-42) |
| K-22 | closed on paper (relay requirement) |
| K-23 | **closed** (CI runs the figures check) |
| K-24 | decided; floor and peak restated (K-41, K-42) |
| K-25, K-26 | **closed** (decided; firmware FW5-7, FW5-8 done; relay requirement 4 A; 20 ms rule now a key) |
| K-27 | **closed** except R5-2, R5-4, R5-8 (K-48) |
| K-28 | closed; noise now counted (K-43) |
| K-29 | **closed** (adopted, drawn) |
| K-30 | open |
| K-31, K-32, K-33, K-34, K-36, K-37 | open as written above; K-34: size its series-resistor fix for K-38's larger capacitor |
| K-35 | **restated by K-38**: with maximum leakage the margin of the old 36 µs requirement was negative; now 33 µs |
| K-38…K-48 | new (above) |

### Sheet-note text to correct at the next redraw (not edited: specs are drawn by the packages)

- `specs/09_interlock.toml`, group `sw2a_gate` note and U944 description: "pull-ups R436/R437 100 k" → 47 kΩ.
- `specs/13_hv_bridge.toml`, idle-path note: "after both low sides have been off for 9 us" → 34.9–71.4 µs (with leakage).
- `capture-notes/WP-E.md` failure table: "one string element shorted … T-10" → found weekly at the high reading corner (K-39).
- `firmware/REV5_NOTES.md` §R5-1 item 5 (three 12 Ω, 6.3 %): mark historical.
