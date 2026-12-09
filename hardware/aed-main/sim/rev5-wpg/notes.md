**NOT FOR CONSTRUCTION — unreviewed design. Simulated and calculated results; models as stated; nothing has been built or measured.**

# WP-G revision 0.5 check: sheet 13 as drawn (CALC-G1, SIM-G3, SIM-G6, SIM-G1 K-29 cases, R1327)

9 December 2026, ngspice 42, written with AI assistance by the WP-G capture engineer. These runs check sheet
`13_hv_bridge` **as drawn in `specs/13_hv_bridge.toml` (revision 0.5)** against the checks that
`capture-notes/rev5-changes.md` (WP-G table, CALC-G1, SIM-G3, SIM-G1/SIM-DA2) lists. Every number is simulated with
hand-built models [SIM] or calculated [CALC]; maker figures [SPEC] are named with their source. Nothing here is safe
or ready for use on a person or animal, and nothing here is an instruction to build or power anything.

Run: `bash run.sh` (`JOBS=6` default; `ONLY=<regex>`; `COLLECT_ONLY=1` re-collects), about 3 minutes on 8 cores.
Result: `out/summary.txt` (dated, sha256 of every netlist and include, the full `calc_g5.py` output, one RESULT line per
case; committed). Per-case files in `out/cases/` are not committed. `run.sh` reads the R_S element value from the
spec file and refuses to run if R1301, R1397 and R1398 differ; corners are their ±5 %.

## Update: the sheet is now drawn with FOUR 16 Ω elements (P5-1 follow-up, 9 December 2026)

After finding P5-1 below (one open element of three costs 7.1–8.1 % of the shock at 25 Ω), the integrator asked for
the four-element option. `run.sh` now reads the bank from the spec (every part whose `DocRef` starts "R_S"), runs the
**drawn four × 16 Ω bank** under the plain labels, and the **ordered three × 12 Ω bank under `x3_` labels** for
comparison; the netlists carry a fourth element R1399 (`r4`, 1e9 = not fitted). `calc_g5.py` prints both banks. The
`g1_arm5` cases now use R_S 4.0 / 3.8 / 5.33 Ω. The comparison table is in `capture-notes/WP-G.md` R5.10; in short:
one open costs **−5.1 to −5.8 % at 25 Ω** and −1.1 to −1.2 % at 175 Ω with four (−7.1 to −8.1 % / −1.5 to −1.8 % with
three); worst dump element **85.5 J / 132 A** with one open at 2,200 V (three: 126.7 J / 178 A). **The tables below
were written for the three-element bank and are kept as the record; in the current `out/summary.txt` their
three-element rows carry the `x3_` prefix.** 30 of 100 cases now finish only with the first solver retry (flagged on their lines);
no failure, no operating-point fallback.

## Files

| File | What it is |
|---|---|
| `calc_g5.py` | CALC-G1 (full dump into the bank, resistive bound, from the drawn values), per-shock energy per element, the R1327 / R1326 preloads, the freewheel-diode model capacitance against DS00004450C, the mass change. Also `--plan <R>` = the firmware planner's phase lengths (re-implemented as `sim/rev4/bands.py`) |
| `g3_dump5.cir` | SIM-G3: `../rev4-wpg/g3_dump.cir` (S-4 case B, no mitigation) with the bank as three separate resistors |
| `g6_shock.cir` | SIM-G6 (added): a normal biphasic adult shock through the power path with the bank, at the planner's phase lengths |
| `g1_arm5.cir` | `../rev5-da/g1_arm.cir` with R_S passed to `hbridge4` as `rs` (bank value) instead of its 3.9 Ω default |
| `run.sh` | case list and collection |

## Traps checked

- **ngspice vector names shadow node names.** A first version of `g3_dump5.cir` named its measured energies `e1`,
  `e2`, `e3` and powers `p1`, `p2`, `p3`, which are also node names in the netlist; the patient energy then read
  0.9 mJ instead of 6 pJ. Renamed (`ew*`, `pw*`); the result now matches `../rev4-wpg` to three digits (rev-0.4
  reference case: 179.917 J against 179.918 J there).
- Temperature: only `g1_arm5.cir` has a temperature-dependent model (junction start `tc` = 70 °C, printed back as
  `Tj_start_proof` = 70 C on every line). The dump and shock netlists are linear except the freewheel diodes.
- No result is read during start-up: the G1 events are 200–320 µs into each run as in `../rev4-wpg`; the shock
  netlist charges the capacitor from an ideal source for the operating point and disconnects it 30 µs before the
  first switch (a `uic` start with ideal switches stopped the solver at 10–40 ns; replaced).
- Operating-point fallbacks and solver retries: `run.sh` flags both. No operating-point fallback. 13 cases finished
  only with the first alternative solver setting (`method=gear reltol=2e-3 …`, marked `[solver: …]` on the line): all
  `g6_shock` cases with an open element or the single 3.9 Ω part, and `D_V1950_R175_fastDEAD_tarm0_oc_rs4.0`. The
  latter gives E_QHA 19.3 mJ against 22.5 mJ for the 3.8 Ω case with the default solver: read the 175 Ω diagonal
  energies as ±3 mJ.
- Every swept parameter is printed back on its RESULT line (R_S and each element, V0, C, rp).

## Results

### CALC-G1 (`calc_g5.py`): full dump, resistive bound, 105 µF, other path 0.6–0.8 Ω

| Start | Bank | Into the bank | Hottest element (of 400 J) | Peak, hottest (190 A) | Across the bank (2,500 V) |
|---|---|---|---|---|---|
| 2,200 V | all three (4.06 Ω, worst imbalance) | 212–221 J | 76–79 J | 161–168 A | ≤ 1,917 V (1,925 V with R_S at 4.20 Ω) |
| 2,200 V | one open (5.99 Ω) | 224–231 J | 118–121 J | 170–175 A | ≤ 2,000 V (2,009 V at 6.30 Ω) |
| 2,140 V (latch top) | all three | 201–209 J | 71–75 J | 157–164 A | ≤ 1,864 V |
| 2,140 V | one open | 212–219 J | 111–115 J | 166–171 A | ≤ 1,945 V |

Identical to DA5 `out/summary.txt` (the change order's figures). The hottest element is the lowest part (−5 %) with
the other two at +5 %: it takes 35.6 % (52.5 % with one open).

### SIM-G3 (`g3_dump5`): S-4 case B, the capacitor dumping through the bank

The simulated path is lower-resistance than CALC-G1 assumes (0.13 Ω ESR + 0.08 Ω coil + 0.05 Ω shorted QHA + the
QLA short 0.05 or 1 Ω + 2 mΩ shunt = 0.31–1.26 Ω), so the clean-short peaks are higher.

| Start | Bank | QLA short | Into the bank | Hottest element | Peak hottest | Peak total | Across bank | Patient |
|---|---|---|---|---|---|---|---|---|
| 1,972 V, 100 µF | 3.9 Ω OY (rev 0.4 reference) | 0.05 Ω | 179.9 J | 179.9 J (80 J rated) | 443 A | 443 A | 1,727 V | 6 pJ |
| 1,972 V, 100 µF | all three, nominal / imbalanced | 0.05 Ω | 180.3 / 180.4 J | 60.1 / 64.2 J | 144 / 152 A | 433 / 428 A | 1,737 V | 6 pJ |
| 1,972 V, 100 µF | all three | 1 Ω | 147.7–148.2 J | 49.2–52.8 J | 120–127 A | 356–360 A | 1,446 V | 2 nJ |
| 1,972 V, 100 µF | one open | 0.05 / 1 Ω | 184.7 / 160.5 J | 97.0 / 84.2 J | 159 / 139 A | 304 / 265 A | 1,817 V | < 2 nJ |
| 2,140 V, 105 µF | all three | 0.05 Ω | 222.9–223.1 J | 74.3–79.4 J | 157–166 A | 465–471 A | 1,889 V | 8 pJ |
| 2,140 V, 105 µF | all three | 1 Ω | 182.6–183.3 J | 60.9–65.2 J | 130–138 A | 387–391 A | 1,571 V | 2 nJ |
| 2,140 V, 105 µF | one open | 0.05 / 1 Ω | 228.4 / 198.4 J | **119.9** / 104.2 J | **173** / 151 A | 330 / 288 A | 1,974 V | < 2 nJ |
| 2,200 V, 105 µF | all three | 0.05 Ω | 235.6–235.8 J | 78.5–**83.9** J | 161–**170** A | 479–484 A | 1,942 V | 8 pJ |
| 2,200 V, 105 µF | all three | 1 Ω | 193.0–193.7 J | 64.3–68.9 J | 134–142 A | 398–402 A | 1,615 V | 2 nJ |
| 2,200 V, 105 µF | one open | 0.05 / 1 Ω | 241.3 / 209.7 J | **126.7** / 110.1 J | **178** / 156 A | 339 / 296 A | **2,030 V** | < 2 nJ |
| 1,972 / 2,140 / 2,200 V | imbalanced, QLB also conducting (second fault) | 1 Ω | 149 / 184 / 194 J | 53 / 65 / 69 J | 127–142 A | — | 1,451–1,621 V | **0.70 / 0.86 / 0.91 J** |

Current below 3 A 2.1–2.5 ms after the fault (as rev 0.4). Every element stays at or under 32 % of its 400 J
rating and under its 2,500 V rated peak; the hottest element's peak reaches **94 % of the published 190 A** with one
element already open and a clean short at 2,200 V (178 A), 90 % with all three (170 A). The maker ties the 190 A to
"energy approaching rated peak energy values" and allows more at lower energy; we are at 21–32 % of the energy. The
1,972 V bank energies (147.7–184.7 J) bracket rev 0.4's 147–180 J, as the change order expects. Element body rise
[EST, adiabatic, 3.0 g body, 0.23–0.25 cal/g·°C published ≈ 1.0 J/g·K]: ≈ 28 K (84 J), ≈ 42 K (127 J).

### SIM-G6 (`g6_shock`): normal adult shock with the bank (added check)

Planner phase lengths for 1,950 V, 150 J, 5 Ω model: **25 Ω 3,000 / 2,000 µs** (the planner's 3 ms floor), **175 Ω
9,011 / 6,007 µs**. Switches 0.15 Ω each [EST hot], capacitor 100 µF unless stated.

| Start | R_p | Bank | Patient | Into the bank | Hottest element | Peak per element (hottest) |
|---|---|---|---|---|---|---|
| 1,950 V | 25 Ω | 3.9 Ω OY (rev 0.4) | 155.7 J | 24.3 J | 24.3 J | 66.0 A |
| 1,950 V | 25 Ω | nominal / imbalanced | 155.1 / 154.8 J | 24.8 / 25.1 J | 8.3 / **8.9 J** | 21.9 / 23.3 A |
| 1,950 V | 25 Ω | one open (5.99 / 6.30 Ω) | 144.2 / 142.5 J | 34.5 / 35.9 J | 18.1 / 18.0 J | 32.4 / 30.6 A |
| 1,991 V | 25 Ω | imbalanced, 100 / 105 µF | 161.4 / 168.4 J | 26.2 / 27.3 J | 9.3 / **9.7 J** | 23.8 A |
| 1,991 V | 25 Ω | one open (5.99 / 6.30 Ω) | 150.3 / 148.6 J | 36.0 / 37.5 J | **18.9** / 18.7 J | **33.1** / 31.2 A |
| 1,950 V | 175 Ω | 3.9 Ω OY | 150.6 J | 3.4 J | 3.4 J | 14.8 A |
| 1,950 V | 175 Ω | nominal / imbalanced | 150.5 / 150.4 J | 3.4 / 3.5 J | 1.1 / 1.2 J | 4.9 / 5.2 A |
| 1,950 V | 175 Ω | one open (5.99 / 6.30 Ω) | 148.2 / 147.9 J | 5.1 / 5.3 J | 2.7 J | 7.6 / 7.2 A |

- **The bank changes the shock by −0.4 % (25 Ω) and −0.1 % (175 Ω) against the 3.9 Ω part** [SIM].
- **One element open: −7.1 % (5.99 Ω) to −8.1 % (6.30 Ω) at 25 Ω, −1.5 to −1.8 % at 175 Ω** [SIM, against the
  nominal bank], not the −6.3 % / −1.1 % of the change order (G5-4) and HARDWARE_DESIGN v0.5 §V5.1. The reason is
  arithmetic: the change order took the change in the patient's *share* (−6.3 %) and said the longer time constant
  makes the delivered change "a little smaller"; it makes it *larger*, because the planner's fixed phase lengths then
  leave more charge in the capacitor (at 25 Ω, 5 ms total: 1 − e^(−2T/τ) falls from 0.966 to 0.956, another −0.9 %),
  and the 6.3 Ω corner of the open bank adds a further −1 %. Hand check with the simulated path (R_int 4.61 → 6.91 Ω):
  −7.2 % share, −0.97 % truncation, −8.1 % total [CALC], matching the simulation.
- Per shock the hottest element takes ≤ 9.7 J (all three present; change order: ≤ 8.6 J at 1,950 V / 100 µF, here
  8.9 J) and ≤ 18.9 J with one open, against 400 J single pulse and 3.5 W continuous.

### SIM-G1 / SIM-DA2 (`g1_arm5`): K-29 double faults at the phase-2 lead, fast path dead, `tarm = 0`, 80 A comparator on

From a 70 °C junction start. "Pessimistic" and "physical" are the two junction estimates of `../rev4-wpg` (neither a
maker's figure). Patient energy includes the lead.

| Case | R_S 4.0 Ω (bank) | R_S 3.8 Ω | R_S 6.0 Ω (one open) | DA5 / rev 0.4 (3.9 Ω) |
|---|---|---|---|---|
| S (same side: QLB shorted in phase 1, QHB at the phase-2 lead), 1,950 V | 69.5 mJ, 263 / 98 °C, patient 0.04 µJ | 69.5 mJ, 263 / 98 °C | 67.5 mJ, 258 / 97 °C | 69.5 mJ, 263 / 98 °C |
| S, 2,200 V | **100.9 mJ, 336 / 109 °C**, 0.06 µJ | 102.0 mJ, 339 / 110 °C | 96.9 mJ, 327 / 108 °C | 102.5 mJ, 340 / 110 °C |
| D (diagonal: QLA shorted in the gap), 25 Ω, 1,950 V | 50.2 mJ, 207 / 90 °C, patient 7.3 mJ | 50.4 mJ | 49.5 mJ | 50.3 mJ |
| D, 25 Ω, 2,200 V | 64.4 mJ, 242 / 95 °C, patient 9.2 mJ | 64.9 mJ | 63.6 mJ | 65.0 mJ |
| D, 175 Ω, 1,950 V | 19.3 mJ (solver retry), 116 / 77 °C, patient 24 mJ | 22.5 mJ | 19.2 mJ | — |
| D, 175 Ω, 2,200 V | 24.7 mJ, 129 / 79 °C, patient 26 mJ | 24.8 mJ | 24.6 mJ | — |

Fault latch 6.0–6.5 µs after the carrier starts in every case (the slow path, as DA5). The bank changes the K-29
double-fault results by ≤ 1.6 % at 4.0 Ω and ≤ 5.5 % (lower) with one element open: R_S does not set these events,
the latch timing does. **The same-side case still puts the high side at 327–340 °C on the pessimistic estimate (rating
150 °C) and 97–110 °C on the physical one**: unchanged from rev 0.4/DA5, and still an unresolved question for
Microchip's short-pulse thermal data. Reference with the protection working (fast path at its 3.87 A band top), 2,200 V:
same side 25.6–25.7 mJ, 154 / 81 °C; diagonal 25 Ω 23.3 mJ, 145 / 80 °C (rev 0.4 G1: 25.7 mJ, 154 °C).

### R1327 and the MSC090SDA330B2 model (`calc_g5.py`)

- R1327 1.0 kΩ: −5 V preload 5.00 mA nominal, **4.75 mA** at −4 % rail and +1 % resistor (≥ 4.0 mA met without the
  drivers' current); 25 mW nominal, 39 mW at 1.25 × rail (0603 100 mW). R1326 unchanged (8.64 mA ≥ 8.0 mA).
- DS00004450C typical C_J (6,326 / 361 / 256 pF at 1 / 1,100 / 2,200 V) against `../rev4-wpg` models: `dfw_nom`
  −3 / −14 / −14 %; `dfw_lo` and `dfw_hi` bracket the maker's typicals at all three voltages. The rev 0.4 G2 turn-off
  sweep therefore covered the maker's capacitance. The forward curve is still the scaled model.

## Not done

- The per-element inductance and the element's resistance change with heating were not modelled (axial body, tens of
  nH, against 30 µH; type AS TCR 0 to −0.08 %/°C [SPEC], ≤ 3 % at a 40 K rise, inside the ±5 % corners).
- Nothing here can say how an element fails or whether an opened element holds 2.2 kV: no maker publishes either.
