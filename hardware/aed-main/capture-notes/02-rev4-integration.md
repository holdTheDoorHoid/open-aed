# Integration notes: revision 0.4 capture of aed-main

**NOT FOR CONSTRUCTION — unreviewed design.** Drawn with AI assistance. Simulated figures come from hand-built part
models. Not reviewed by a qualified engineer, never built, never measured. Nothing here is safe or ready for use on a
person or animal, and nothing here is an instruction to build, power or test anything.

5 December 2026, design authority. All eight work packages redrew their sheets from design revision 0.4, contract
issue 4 and the change order `rev4-changes.md`, simulated each sheet as drawn (`sim/rev4-wpa` … `sim/rev4-wpg`), and
were merged (commit ce98078). The firmware followed in the same round (`firmware/REV4_NOTES.md`). The documents
were then brought into line with what was drawn: `docs/HARDWARE_DESIGN.md` v0.4.1, `contract.md` issue 5,
`system-figures.toml` issue 2.

## Result of the merge

| Check | First capture | Revision 0.3 | Revision 0.4 |
|---|---|---|---|
| Sheets | 16 | 16 | 16 |
| Parts | 1,362 | 1,558 | **1,700** |
| Nets | 719 | 789 | **840** |
| Pin connections matching the pin tables | 3,669 | 4,150 of 4,150 | **4,502 of 4,502** |
| KiCad rule check errors | 0 | 0 | **0** |
| Warnings accepted | 0 | 23 (22 footprints, 1 unused pin) | **25** (24 footprints still to be drawn, 1 pin-to-pin) |
| Inter-sheet nets | 127 | 137 (132 on ≥ 2 sheets) | **146** (140 on ≥ 2 sheets; the 6 on one sheet are local rails) |
| Firmware tests (simulation only) | 542 | 578 | **601 passed, 0 failed, 5 ignored** |

A clean rule check says the sheets are wired together consistently. It does **not** say the circuit works. What
says more this time is that every package simulated its sheet as drawn, and sheet 12 was simulated as a whole.

## What changed, in plain language

- **The charger stops itself** at 1,955.8–1,990.9 V (adult) or 1,138.5–1,165.5 V (child), simulated clean and
  repeatable at every corner (WP-E). The firmware's simulated device now behaves the same way, and in that model a
  shock is delivered at every corner of every figure, in its energy band (firmware DS-1…DS-11).
- **The change order was wrong in four places that mattered**, and the packages caught them by simulating what they
  drew: the relay-hold logic would have dropped the relay at the start of every pulse (WP-D); two 3.3 V control lines
  went into gates that need 3.5 V (WP-D, WP-E); one open resistor could delay a discharge path's release to 64 ms
  (WP-F); the over-voltage level test at 300 V could not tell a healthy unit from a broken one (WP-C). All are drawn
  correctly now. Details: HARDWARE_DESIGN v0.4.1 §RC.4.
- **A fault present since revision 0.3 was found:** as drawn, every shock would have lost its second half, because
  a slow "current still flowing" detector on sheet 13 read a signal filtered on sheet 04 (WP-D, WP-G). Fixed on
  sheet 13 with no new wire.
- **The safety-limit ladder was re-checked from the drawn figures.** The order v0.4 claimed did not hold (the
  firmware found it, DS-9); two firmware limits move down so that it does (adult stop-miss 2,025 V, over-voltage
  limits 2,030 / 1,205 V reading; HARDWARE_DESIGN §V4.3).
- **The over-voltage level test now runs at about 1,503 V inside the weekly full charge** (WP-C).

## Departures accepted at merge

All are listed with their reasons in HARDWARE_DESIGN v0.4.1 §V4.12. In short: WP-B two `BR_FAULT_N` pins; WP-C
R818 22.6 kΩ (test at 1,503 V), R824, no default on the test-FET nodes; WP-D the OR-form relay hold `K_HOLD`, the
XFER bounce stretcher and R6237, LV1T gates at 5 V and U943 on 3V3_SUP, R983 to 3V3_MAIN, TPS22917 pins and CT to
VIN, R990/R991 15 Ω; WP-E SN74LV1T04, PG gating of the charger start, CHARGE edge filter R1061/C1040, the eFuse's
own parts, test stops ÷ 5.614; WP-F parallel resistors W-4/W-5 and the as-simulated figures; WP-G R1384 8.87 kΩ,
R1387 390 Ω, R1388 6.81 kΩ, decoupling, no default on the injection diode mid-nodes, the TO-247 MAX footprint, the
slow idle comparator's own divider (D-G7); WP-H sheet 16 drive taps kept.

## Problems still open after this round

Most serious first. Each says which package found it. "Latent" means nothing in the self-test sees it.

### Would destroy hardware, or could stop shocks unseen

| No. | Problem | From |
|---|---|---|
| K-1 | **A bottom output switch that fails short while blocking, with the top switch of the same side fully on, destroys that top switch** (0.57–1.57 J in 10 µs, simulated) and then the stored energy, **147–180 J, goes into the 3.9 Ω series resistor R1301, a part rated 80 J**. The patient gets a cut-short shock and no extra energy (< 1 nJ in the single fault); the device is out of service and R1301's failure at 2 kV (clean open or arc) is unknown. A fix was simulated (a fast gate emptier on each top-switch island: 4–25 mJ), but it leaves the top switch breaking 60–110 A at up to 2.2 kV, above its 107 A pulse rating, with no turn-off rating published; **not drawn**. Next revision: an R1301 part with a full-dump rating (≥ 200 J at 2,200 V in ≤ 2 ms) must be identified; the gate emptier stays a study until Microchip's data exists. | WP-G (S-4 case B, O-23) |
| K-2 | **Two single faults on the new real-permit gate silently block shocks:** U939's output stuck low blocks every adult shock, U941's output stuck low blocks every rescue shock, and no self-test sees either (the switch-on test runs with an empty capacitor and `DRY_RUN` high). **Decision: adopted for the next revision** — open-drain readbacks `CHILD_OK_RB_N` and `DRY_OK_RB_N` to the main controller (one SN74LVC2G07, two main pins, budget 86 of 114), checked in standby, at switch-on and in the weekly charge. Listed in contract issue 5 as planned for issue 6, not drawn yet. | WP-D P-3 |
| K-3 | **The second half of every shock depends on a speed the current amplifier's maker does not publish.** Sheet 12 needs both idle detectors to clear within 9 µs of a phase end; as drawn they clear in 1.5–2.8 µs at the INA240's typical speed and ≤ 7.0 µs at a quarter of it. TI gives only typical slew rate, bandwidth and settling, and no overload recovery. If the real part is slower than a quarter of typical, phase 2 is lost in every shock. Settle with TI or a measurement; the fallback (lengthen the 11–18 µs re-arm point, which is also the leg lockout) is a design-authority decision. | WP-D P-2, WP-G P-0 |
| K-4 | **Whether a top switch survives a shorted bottom switch is still undecided.** From a 70 °C start the pessimistic estimate reaches 154 °C (rating 150 °C), 193 °C at a stacked corner; the physical estimate 74–87 °C. The over-current turn-off of a bottom switch: 158–186 °C pessimistic. Needs Microchip's thermal data below 10 µs. | WP-G SIM-G1, SIM-G2 (O-1) |
| K-5 | **The top switch turns on slower than specified in the circuit model:** 13.9 V at the 50 µs lead, 15 V only at 75 µs, against ≤ 40 µs. Phase 1 starts with a higher on-resistance than the heat estimates assumed. Needs the gate-transformer data. | WP-G P-9 |
| K-6 | **The second gate clamp on each discharge transistor (J-11) doubles a leakage never modelled before.** At ≤ 2 µA per clamp (70 °C, 3.5 V) nothing changes much; at 10 µA a stack that already has one failed transistor puts the full 1,700 V rating on another. The maker's hot leakage at 3.5 V is not published: requirement `Verify` on all 16 clamps. | WP-F problem 2 |
| K-7 | **Charge time against the 7 s target depends on a datasheet question:** 6.21 s worst if the LT3751's refresh clock does not act in charge mode (as its datasheet implies), 7.43 s if it does. Only ADI can say. | WP-E R4.8 (J-13) |

### Weaken a margin or a test

| No. | Problem | From |
|---|---|---|
| K-8 | **The charger's own voltage sense needs ≤ 4 fF of stray capacitance from the transformer's switching side** (the stop moves ≤ 0.8 V); from 14–20 fF the stop comparator chatters. A layout requirement nobody has met yet. Also: an open element of that resistor string puts ≈ 2 kV across one 1,000 V part until the capacitor is dumped. | WP-E P9, P7 |
| K-9 | **The −5 V side of the bottom switches' gate supply meets the converter's 10 % minimum load only with the drivers' own current** (3.96 mA from R1327 against 4 mA). Below 5 % load the converter may rise to ≈ 1.25 × its nominal output. Recommended next revision: R1327 1.2 kΩ → 1.0 kΩ. | WP-G P-6 |
| K-10 | **The battery test load's hardware time limit is 124.0–239.7 ms against the 250 ms the contract allows** (−20 °C, all tolerances stacked); the capacitor's DC-bias loss was not modelled, and the load resistors' pulse rating at ≈ 10 J for 240 ms is beyond the maker's graph. | WP-A |
| K-11 | **The bridge-protection injection proves that each alarm trips, not where** (a threshold drifted up by less than the 1.4–5× injection ratio still passes). | WP-G P-8 |
| K-12 | **BSS138 off-state leakage at 1–2 V is not published**; it moves the daily charger test stops (+1 % per 0.1 µA) and lowers the real over-voltage trip (safe direction). | WP-E P3, WP-C R4.9 |
| K-13 | **Translator start-up current:** the first clock edges after a cold start can reach ≈ 112 mA for a few µs against the translator's ±50 mA rating (TI states no pulse figure); with R1133 shorted, up to 0.26 A (latent). | WP-D P-5, WP-F problem 3 |
| K-14 | **The over-voltage comparator's input node `OVP_SENSE` itself is unfiltered by design** (the filter is outside the latch loop); pick-up straight onto that 48 kΩ trace would still trip it: layout requirement. | WP-C R4.4 item 6 |
| K-15 | **The TPS22917 (window switch SW4) has a higher on-resistance**; the `BRIDGE_5V` under-voltage margin shrinks from ≈ 0.11 V to 0.09 V. The 150 ms window still starts on the ungated permit (harmless; costs a 50 ms re-arm). | WP-D P-6, P-9 |

### Latent single faults no self-test sees (each needs a second fault to matter unless stated)

| No. | Fault | From |
|---|---|---|
| K-16 | `LSD_OK` window: U1319 or U1320 output stuck high (the upper limit, or the whole monitor, lost); R1383 open, R1384 or C1352 shorted. Slow idle divider R1357 open (slow path dead; the fast path remains). Both injection diodes of one channel shorted (a double fault that moves the 80 A trip to ≈ 98 A). C813 open (latch filter lost, trip level unchanged). One of Q802/Q803 shorted. The child stop selector U1010 stuck high (the child position uses the adult stop; FW-3, the child gate and both firmware limits still prevent an overdose; T-10 in the child position would find it — firmware item). C1028 open (charger sense filter lost). D1301/D1302 open (the next over-current turn-off avalanches a switch). A shorted "held" sensor zener when hot. R1133 shorted (translator stress). The K-2 gate faults. The `DRY_RUN` gate failing to block (as revision 0.3). Five faults that leave `CHILD_V_OK` stuck "OK" are found only by the weekly T-11 (firmware not written yet). | WP-G R4.5, WP-C R4.6, WP-E P4, WP-F R4.6, WP-D R4.6 |

### Firmware findings and firmware work not done

| No. | Item | From |
|---|---|---|
| K-17 | **The "do not touch the patient" reminder is lost when compressions fall entirely inside the charge**, because compression readings are thrown away while charging (D-67); the shock still follows correctly. This is the cost Q-58 describes, now seen in a scenario. Left for the owner's Q-58 answer. | firmware REV4 §7 |
| K-18 | **Firmware scenario findings:** DS-4 (a decision ≈ 10 s after the stop) is not reachable within the 12 s analysis limit — restated in HARDWARE_DESIGN §RC.3; DS-6 (20 shocks in 1,300 s) is not possible with 2-minute CPR periods (≈ 10), so the heat estimate of §V4.5 was ≈ 2× pessimistic; DS-7 gave −10.0 % with the child charge ended at the window centre — the firmware now ends it at 1,152 V reading (`windows.child.firmware_stop_reading`); DS-9's ordering finding resolved by the new limits (§V4.3). | firmware REV4 §4 |
| K-19 | **Firmware not done:** FW-11(b) constants checksum at link-up, FW-11(c) the `DRY_RUN` line, FW-14 switch tests at 40–50 V, FW-15 the new T-6 (1,503 V), T-10 and T-11 steps, FW-16 the injection tests. The simulated device does not yet model `CHILD_V_OK`, `DRY_RUN`, the injections, the latch filter, the charger's refresh clock or the readings' lag. Until FW-15 exists, the five "stuck OK" child-gate faults and the over-voltage level drift are latent. | firmware REV4 §1, §3 |

### Still unverified from makers (each a `Verify` field on the sheets)

| No. | Item | From |
|---|---|---|
| K-20 | MSC080SMA330B4N lifecycle (listings only); **MSC090SDA330B2 datasheet not opened** (pinout drawn 1 = K, 2 = A; capacitance, mass, footprint); GP02-40 not for new designs, no replacement with a published hot leakage (J-10); C1253 1 µF ±2 % C0G part not identified; TPS22917 production status and QOD resistance; TPS259850 insertion delay after each enable (start delay 14.7 or 28.4 ms) and PG pull-up at 5.0–5.1 V (TI recommends ≤ 5 V); SMBJ12A clamp figures (meets TI's rule by 0.1 V); HVCR2512 100 MΩ order code; TNPW and Yageo codes composed from schemes; C814 part; 2N7002K leakage units (µA read through a font substitution); SMF15CA hot leakage (K-6); TPS61089 at 515 kΩ (J-18); INA240 speed and recovery (K-3); MGJ2 envelope (distributor mirror, graph labels); AD7171 offset, gain and noise typical only; BAS116 forward voltage band; TLV9031 power-up state and input bias maximum; relay (no part exists, D-64); J-19 noise figure; J-23 battery protector minimum current. | all packages |

## Process lesson

Written into HARDWARE_DESIGN v0.4.1 §RC.4 and contract issue 5 rules R12–R16: change orders must name each net's
drawn polarity and the receiver's input thresholds; packages simulate their sheet with every other sheet's load and
filter on its nets; single-part-open checks for every bounded timing; band-ordering arithmetic includes reading lag
and is checked by a script against the table; the change order is read against the sheets by a package before it
is issued.
