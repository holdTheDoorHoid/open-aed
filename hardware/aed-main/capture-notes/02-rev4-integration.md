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
| Firmware tests (simulation only) | 542 | 578 | **601 passed, 0 failed, 5 ignored — run against figures issue 1**, before the v0.4.1 limits existed (review 3, T-1); with issue 3 regenerated in a scratch copy, see below |

A clean rule check says the sheets are wired together consistently. It does **not** say the circuit works. What
says more this time is that every package simulated its sheet as drawn, and sheet 12 was simulated as a whole.

## What changed, in plain language

- **The charger stops itself** at 1,955.8–1,990.9 V (adult) or 1,138.5–1,165.5 V (child), simulated clean and
  repeatable at every corner (WP-E). The firmware's simulated device now behaves the same way, and in that model a
  shock is delivered at every corner of every figure, in its energy band (firmware DS-1…DS-11, **run against figures issue 1**; the v0.4.1/issue-3 limits and FW-7 at 1,152 V are not yet in the firmware — the firmware is to implement them and re-run, review 3 T-1).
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

## Review 3 (5 December 2026)

The third independent review (`docs/reviews/2026-12-05-hardware-design-review-3.md`, verdict READY WITH CONDITIONS, 0
blockers, 4 majors) found no new error in the drawn circuit. Its majors T-2, T-3 and T-4 are rule-breaks in the
drawing, recorded in K-2, K-3 and K-1 with the next revision's resolution and listed in HARDWARE_DESIGN "Notes for
the qualified reviewer"; T-1 is the firmware being one figures issue behind (K-18, K-23); T-5 (stale figures in the
contract and sheet notes) was corrected in the documents and in the sheet-note text the same day (no part, value,
net or pin changed; build: 840 nets, 4,502 connections, 0 errors); T-7…T-10 are in `system-figures.toml` issue 3;
T-6 is decided in HARDWARE_DESIGN §V4.6 S-12; T-11 and N-1…N-4 are in K-8, K-20, K-21, K-22 and §V4.11.

## Problems still open after this round

Most serious first. Each says which package found it. "Latent" means nothing in the self-test sees it.

### Would destroy hardware, or could stop shocks unseen

| No. | Problem | From |
|---|---|---|
| K-1 | **A bottom output switch that fails short while blocking, with the top switch of the same side fully on, destroys that top switch** (0.57–1.57 J in 10 µs, simulated) and then the stored energy, **147–180 J, goes into the 3.9 Ω series resistor R1301, a part rated 80 J**. The patient gets a cut-short shock and no extra energy (< 1 nJ in the single fault); the device is out of service and R1301's failure at 2 kV (clean open or arc) is unknown. A fix was simulated (a fast gate emptier on each top-switch island: 4–25 mJ), but it leaves the top switch breaking 60–110 A at up to 2.2 kV, above its 107 A pulse rating, with no turn-off rating published; **not drawn**. Next revision: an R1301 part with a full-dump rating (≥ 200 J at 2,200 V in ≤ 2 ms) must be identified; the gate emptier stays a study until Microchip's data exists.  **Review 3 (T-4, Major):** listed as a known rule-break for the qualified engineer. **Required for the next revision:** R1301 (or a series pair) with a **published single-pulse rating ≥ 250 J at up to 2,200 V in ≤ 2 ms** (case B 147–180 J; at the latch's top, 2,140 V, ≈ 190 J reaches R_S [CALC: 229 J × 3.9/4.7]; 250 J leaves ≈ 30 %), normal duty 25 J per shock at 25 Ω, ≈ 10 shocks in 1,300 s, and a **stated failure mode: open circuit, withstanding ≥ 2.5 kV across the opened element without arcing**. The patient-side figure (< 1 nJ) is a model result (no short-circuit model of the switch). | WP-G (S-4 case B, O-23) |
| K-2 | **Two single faults on the new real-permit gate silently block shocks:** U939's output stuck low blocks every adult shock, U941's output stuck low blocks every rescue shock, and no self-test sees either (the switch-on test runs with an empty capacitor and `DRY_RUN` high). **Decision: adopted for the next revision** — open-drain readbacks `CHILD_OK_RB_N` and `DRY_OK_RB_N` to the main controller (one SN74LVC2G07, two main pins, budget 86 of 114), checked in standby, at switch-on and in the weekly charge. Listed in contract issue 5 as planned for issue 6, not drawn yet.  **Review 3 (T-2, Major):** extended: **`LOWV_OK` has no reader in either controller**, although it is now the only hardware guard of the real-permit self-test (S-6); its stuck-high failure is latent for life, and in the dry run the relay does move (HARDWARE_DESIGN §13 row 32 corrected). **Planned for the next revision:** three readbacks to the main — `CHILD_OK_RB_N`, `DRY_OK_RB_N` and `LOWV_OK` (through 100 kΩ, R7) — and checks: at switch-on with `DRY_RUN` low, `DRY_OK` must read high (finds U941 stuck low); in standby in ADULT, `CHILD_OK` high; in the weekly full charge in ADULT, `CHILD_OK` must stay high after `CHILD_V_OK` has fallen above ≈ 1,251 V (finds U939/U940), and `LOWV_OK` must read low above ≈ 57 V and high again when empty (finds it stuck); budget 87 of 114. | WP-D P-3 |
| K-3 | **The second half of every shock depends on a speed the current amplifier's maker does not publish.** Sheet 12 needs both idle detectors to clear within 9 µs of a phase end; as drawn they clear in 1.5–2.8 µs at the INA240's typical speed and ≤ 7.0 µs at a quarter of it. TI gives only typical slew rate, bandwidth and settling, and no overload recovery. If the real part is slower than a quarter of typical, phase 2 is lost in every shock. Settle with TI or a measurement; the fallback (lengthen the 11–18 µs re-arm point, which is also the leg lockout) is a design-authority decision.  **Review 3 (T-3, Major): the reviewer's fix is adopted for the next revision.** Arm the **slow** (INA240) idle path with its own delay of ≈ 40–60 µs after a low side opens (a second RC and Schmitt gate on sheet 12, `IDLE_F` = (fast · `LA_OFF10` · `LB_OFF10`) OR (slow · its 40–60 µs arming)); keep the 11–18 µs arming for the **fast** path, whose parts' recovery is published. **My view:** right — the slow path is a backup for faults the fast path also sees, so a later arming costs only in a double fault (fast path dead **and** a shorted switch), where SIM-G1 already gives 207–339 °C pessimistic at the present delay; the extra 30–50 µs makes that double fault worse, not a single fault. Cost: ≈ 4 parts on sheet 12, no new contract net (both detector nets already reach 12 separately); `K_HOLD` keeps using `IDLE_ANY`. Phase 2 then rests on the fast path only (cleared 0.7–2.2 µs, SIM-G5). To run: SIM-G1 with the new delay, and SIM-D1's N3 sweep at −20 and 70 °C (the drawn margin rests on a 27 °C run; the calculated lockout band is 9–20 µs). | WP-D P-2, WP-G P-0 |
| K-4 | **Whether a top switch survives a shorted bottom switch is still undecided.** From a 70 °C start the pessimistic estimate reaches 154 °C (rating 150 °C), 193 °C at a stacked corner; the physical estimate 74–87 °C. The over-current turn-off of a bottom switch: 158–186 °C pessimistic. Needs Microchip's thermal data below 10 µs. | WP-G SIM-G1, SIM-G2 (O-1) |
| K-5 | **The top switch turns on slower than specified in the circuit model:** 13.9 V at the 50 µs lead, 15 V only at 75 µs, against ≤ 40 µs. Phase 1 starts with a higher on-resistance than the heat estimates assumed. Needs the gate-transformer data. | WP-G P-9 |
| K-6 | **The second gate clamp on each discharge transistor (J-11) doubles a leakage never modelled before.** At ≤ 2 µA per clamp (70 °C, 3.5 V) nothing changes much; at 10 µA a stack that already has one failed transistor puts the full 1,700 V rating on another. The maker's hot leakage at 3.5 V is not published: requirement `Verify` on all 16 clamps. | WP-F problem 2 |
| K-7 | **Charge time against the 7 s target depends on a datasheet question:** 6.21 s worst if the LT3751's refresh clock does not act in charge mode (as its datasheet implies), 7.43 s if it does. Only ADI can say. | WP-E R4.8 (J-13) |

### Weaken a margin or a test

| No. | Problem | From |
|---|---|---|
| K-8 | **The charger's own voltage sense needs ≤ 4 fF of stray capacitance from the transformer's switching side** (the stop moves ≤ 0.8 V); from 14–20 fF the stop comparator chatters. A layout requirement nobody has met yet. Also: an open element of that resistor string puts ≈ 2 kV across one 1,000 V part until the capacitor is dumped.  **Review 3 (N-1):** add a numbered ground-offset limit beside the stray-capacitance rule: 1 mV between the bottom leg, `VREF_C` and the comparators' V− moves the stop 0.79 V; **≤ 1 mV during switching** (requirement for layout). | WP-E P9, P7 |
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
| K-16 | `LSD_OK` window: U1319 or U1320 output stuck high (the upper limit, or the whole monitor, lost); R1383 open, R1384 or C1352 shorted. Slow idle divider R1357 open (slow path dead; the fast path remains). Both injection diodes of one channel shorted (a double fault that moves the 80 A trip to ≈ 98 A). C813 open (latch filter lost, trip level unchanged). One of Q802/Q803 shorted. The child stop selector U1010 stuck high (the child position uses the adult stop; FW-3, the child gate and both firmware limits still prevent an overdose; T-10 in the child position would find it — firmware item). C1028 open (charger sense filter lost). D1301/D1302 open (the next over-current turn-off avalanches a switch). A shorted "held" sensor zener when hot. R1133 shorted (translator stress). The K-2 gate faults. The `DRY_RUN` gate failing to block (as revision 0.3). Five faults that leave `CHILD_V_OK` stuck "OK" are found only by the weekly T-11 (firmware not written yet).  **Added after review 3:** `LOWV_OK` stuck high (K-2); `MC_ADULT`, `CHILD_OK`, `DRY_N`, `DRY_OK` stuck in the "allow" direction (a gate absent); the high-side kill latch stuck clear (sheet 12 note); the "held" sensor lines' not-held level at 70 °C with the worst dark current, only 0.12 V above the readers' VIH (sheet 09 `held` note, unchanged since rev 0.3). | WP-G R4.5, WP-C R4.6, WP-E P4, WP-F R4.6, WP-D R4.6 |

### Firmware findings and firmware work not done

| No. | Item | From |
|---|---|---|
| K-17 | **The "do not touch the patient" reminder is lost when compressions fall entirely inside the charge**, because compression readings are thrown away while charging (D-67); the shock still follows correctly. This is the cost Q-58 describes, now seen in a scenario. Left for the owner's Q-58 answer. | firmware REV4 §7 |
| K-18 | **Firmware scenario findings:** DS-4 (a decision ≈ 10 s after the stop) is not reachable within the 12 s analysis limit — restated in HARDWARE_DESIGN §RC.3; DS-6 (20 shocks in 1,300 s) is not possible with 2-minute CPR periods (≈ 10), so the heat estimate of §V4.5 was ≈ 2× pessimistic; DS-7 gave −10.0 % with the child charge ended at the window centre — the firmware now ends it at 1,152 V reading (`windows.child.firmware_stop_reading`); DS-9's ordering finding resolved by the new limits (§V4.3).  **Review 3 (T-1) restatement:** the firmware does **not** yet end DS-7's charge at 1,152 V (it still uses the window centre, 1,139 V reading); the firmware is to implement `windows.child.firmware_stop_reading` and re-run DS-7 with its issue-3 band (−10.0…+13.3 %). | firmware REV4 §4 |
| K-19 | **Firmware not done:** FW-11(b) constants checksum at link-up, FW-11(c) the `DRY_RUN` line, FW-14 switch tests at 40–50 V, FW-15 the new T-6 (1,503 V), T-10 and T-11 steps, FW-16 the injection tests. The simulated device does not yet model `CHILD_V_OK`, `DRY_RUN`, the injections, the latch filter, the charger's refresh clock or the readings' lag. Until FW-15 exists, the five "stuck OK" child-gate faults and the over-voltage level drift are latent. | firmware REV4 §1, §3 |
| K-21 | **The adult stop-miss margin rests on two requirements nobody has shown** (review 3, T-7): the main's reading lag while charging ≤ 5 ms (sheet 07 fixes only its ≈ 1.5 ms tap filter; the ADS1220 data rate and filter latency are the firmware's choice and are not tied to its datasheet) and the main's reading noise while the charger switches ≤ 3 V peak. Decided now: the main's stop-miss and over-voltage checks act on **3 consecutive readings** (`system-figures.toml` issue 3); the 6.2 V reading margin leaves 3.2 V after the allowed noise. To do: the firmware names the ADS1220 rate and shows its latency; the noise is measured (low voltage first). | review 3 T-7 |
| K-22 | **Relay start window margin (review 3, T-11):** with the coil reservoir pre-charged the start comes ≈ 32.5 ms after `K_EN` against a 43.4 ms window (≈ 11 ms margin); with a cold reservoir it is refused. `docs/requirements/patient-relay.md` v0.3 now makes operate time ≤ 18.4 ms over life and temperature a hard requirement. | review 3 T-11 |
| K-23 | **The firmware's figures were one issue behind the documents** (review 3, T-1): the repeat of root cause RC-1 one level later. Proposed (firmware/CI, not done): run `aed-figgen --check` in CI on every change to the table; the figures-issue guard test exists and failed as intended. | review 3 T-1 |
| K-24 | **The low-voltage switch test cannot run at 40–50 V as designed** (§B14.3, FW-14). With the main reading low and the supervisor high by their allowed error, a charge to 45 V on the main's reading is up to 52.5 V true and the supervisor refuses. Only about 18–39 V true is achievable; the firmware now targets 31 V and a 50 mA "current present" threshold [SIM, firmware]. The design document and figures table still say 40–50 V. | firmware REV4_NOTES §000 finding 2 |
| K-25 | **The relay can open under load in a two-switch fault.** Firmware releases `RELAY_CMD` below 1 A (rule P-7), but the hardware coil hold needs 2.54–3.87 A, so a leftover current between those opens the relay under load. Also, in the simulator the coil hold ends when the sequence hold drops its rail, about 15 ms after the end, not at the 84–96 ms coil cap; the design should say which bound is meant. Kept as a failing, set-aside test [SIM, firmware]. | firmware REV4_NOTES §000 findings 3, 4 |
| K-26 | **The weekly over-voltage level test as specified cannot catch a shorted reset coupling.** The firmware now holds `OVP_RST` high from the re-hold through the trip, which catches it [SIM, firmware]; §B14.5 does not yet describe that step. The firmware also made eight choices the hardware documents do not settle (which controller drives and judges each test step, new link messages, test voltages and timings, weekly order); they are listed as C-1…C-8 in `firmware/REV4_NOTES.md` §000 for the design authority to confirm or change. The weekly run no longer times each discharge path at full energy. | firmware REV4_NOTES §000 |
| K-27 | **Figures the firmware still has to type in because the table lacks them:** a 2 ms actuation latency in the stop-miss bands (the all-low corner reaches 2,055.1 V true, 0.4 V over the stated band top; still about 10 V under the latch), the comparator thresholds at the three injection nodes, the sequence hold's off time, `I_SHOCK` noise and offset at 50–200 mA, the charger's rate at low voltage, the test-load tolerance. The over-current injection run cannot prove the shut-off latch; only the two lead runs do. | firmware REV4_NOTES §000 |

### Still unverified from makers (each a `Verify` field on the sheets)

| No. | Item | From |
|---|---|---|
| K-20 | MSC080SMA330B4N lifecycle (listings only); **MSC090SDA330B2 datasheet not opened** (pinout drawn 1 = K, 2 = A; capacitance, mass, footprint); GP02-40 not for new designs, no replacement with a published hot leakage (J-10); C1253 1 µF ±2 % C0G part not identified; TPS22917 production status and QOD resistance; TPS259850 insertion delay after each enable (start delay 14.7 or 28.4 ms) and PG pull-up at 5.0–5.1 V (TI recommends ≤ 5 V); SMBJ12A clamp figures (meets TI's rule by 0.1 V); HVCR2512 100 MΩ order code; TNPW and Yageo codes composed from schemes; C814 part; 2N7002K leakage units (µA read through a font substitution); SMF15CA hot leakage (K-6); TPS61089 at 515 kΩ (J-18); INA240 speed and recovery (K-3); MGJ2 envelope (distributor mirror, graph labels); AD7171 offset, gain and noise typical only; BAS116 forward voltage band; TLV9031 power-up state and input bias maximum; relay (no part exists, D-64); J-19 noise figure; J-23 battery protector minimum current.  **Review 3 (N-4): the MSC090SDA330B2 pinout must be checked against its datasheet before the drawings go to the qualified engineer** — a reversed freewheel diode on the 2 kV bus is a gross error, not a `Verify` detail. Also: the TPS22917's QOD resistance has no stated minimum (≈ 33 mA at the 150 Ω typical while SW5 holds the rail) — ask TI. | all packages |

## Process lesson

Written into HARDWARE_DESIGN v0.4.1 §RC.4 and contract issue 5 rules R12–R16: change orders must name each net's
drawn polarity and the receiver's input thresholds; packages simulate their sheet with every other sheet's load and
filter on its nets; single-part-open checks for every bounded timing; band-ordering arithmetic includes reading lag
and is checked by a script against the table; the change order is read against the sheets by a package before it
is issued.

## Revision 0.5 (9 December 2026, design authority) — ordered, not yet drawn

K-1, K-2, K-3 (by the K-29 form), K-9, K-20 (diode pinout, GP02-40, TPS22917), K-21, K-24, K-25, K-26 and K-27 are answered on paper in
`rev5-changes.md` (change order), HARDWARE_DESIGN v0.5 §V5, contract issue 6 and `system-figures.toml` issue 4; they
stay open in the drawing until the packages have drawn and simulated them. New items:

| No. | Problem | From |
|---|---|---|
| K-28 | **The supervisor's firmware over-voltage band reached the next protection** once its 18 ms of action (it can only release its hold) is counted: adult top 2,067.2 V against the latch's lowest 2,065.8 V; child top 1,239.3 V against the child gate's lowest 1,235.0 V [CALC `sim/rev5-da/bands5.py`]. **Resolved on paper (D-77):** the supervisor's own limits 2,025 / 1,200 V reading, tops 2,062.1 / 1,234.2 V, 3.7 / 0.8 V under the next protection (figures issue 4, FW5-12) | DA5 |
| K-29 | **The scoped K-3 change (separate slow-path arming, twelve new parts) made the double fault "fast idle path dead + a low side shorted at the phase-2 lead" much worse** (high side destroyed, up to ≈ 6 J extra to the patient [SIM DA5]). **Decided 9 Dec 2026 (integrator; D-75 provisional): lengthen the two existing leg lockouts instead** (R1254/R1256 33.2 kΩ 0.1 %, C1232/C1234 1.5 nF ±2 %, no new parts): lockout 39.2–62.3 µs [SIM], both idle paths ≤ 36 µs, the double faults as in rev 0.4 [SIM DA5]. Change order rev5-changes D5-5…D5-9; WP-D and WP-G simulate it as drawn | DA5 SIM-DA1, SIM-DA2 |
| K-30 | The other comparator families (TLV7031, TLV3012, LMV761, TLV3501) were not re-checked for withdrawn power-up statements like the TLV9031's | DA5 §V5.5 |
