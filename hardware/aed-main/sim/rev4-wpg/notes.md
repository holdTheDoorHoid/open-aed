**NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.**

# WP-G revision 0.4 check: sheet 13 as drawn (SIM-G1 … SIM-G4)

4–5 December 2026, ngspice 42, written with AI assistance by the WP-G capture engineer. These runs check sheet
`13_hv_bridge` **as drawn in `specs/13_hv_bridge.toml` (revision 0.4)** against the simulations the change order
`capture-notes/rev4-changes.md` lists for WP-G. Every number is **simulated** with hand-built models (no maker's
model was available), or calculated where marked. Nothing here is safe or ready for use on a person or animal, and
nothing here is an instruction to build or power anything.

Run: `bash run.sh` (`JOBS=6` default; `ONLY=<regex>`; `COLLECT_ONLY=1` re-collects). About 1.5 hours on 8 cores.
Result: `out/summary.txt` (dated, with the sha256 of every netlist and include; committed). Per-case files in
`out/cases/` are not committed.

## Files

| File | What it is |
|---|---|
| `wpg4_common.inc` | `hbridge4` = `../rev3-wpg` `hbridge3` with the rev-0.4 parts (MSC090SDA330B2 freewheel pair as model `dfwm`, R1370/R1371 100 MΩ, freewheel loop inductance `lfwx`); `fastpath4` = the fast idle path with its J-3 injection network; BAS116 model |
| `dfw_lo.lib`, `dfw_nom.lib`, `dfw_hi.lib`, `dfw_gc05.lib` | freewheel-diode models (see below) |
| `island_pd.inc` | the high-side island as drawn plus the **proposed** fast gate pull-down (SIM-G3; not drawn) |
| `g1_shorted_lowside.cir` | SIM-G1: `../rev3-wpg` S-1 from a 70 °C start |
| `g2_oc_turnoff.cir` | SIM-G2: `../rev3-wpg` S-2 with the new freewheel diodes |
| `g3_caseB_pulldown.cir`, `g3_normal_pulldown.cir`, `g3_dump.cir` | SIM-G3: S-4 case B with/without the proposed pull-down; false turn-off check in a normal phase; where the energy goes if nothing stops it |
| `g4_injection.cir`, `g4_false_trip.cir`, `g4b_replay.cir` | SIM-G4: injected levels at the corners and single faults; `../rev3-wpg` S-3/S-3b with the networks fitted |
| `g5_idle_clear.cir`, `run_g5.sh` | SIM-G5: idle detectors clearing after a phase end (integrator request WP-D P-2); run after `run.sh`, then `COLLECT_ONLY=1 bash run.sh` |

## Traps checked

- Temperature: the switch model takes its junction start as a parameter `tc`; every G1/G3 line prints the junction
  temperature at the start of the event (`Tj_start_proof`, `Tj_start`), 70 °C (or 72–77 °C after the phase's own
  conduction heating) where 70 °C was asked. `g4_injection.cir` sets `option temp` **after** `reset` and prints the
  forward voltage of an isolated BAS116 probe at 1 mA: 0.950 V at −20 °C, 0.907 V at 25 °C, 0.864 V at 70 °C — the
  corners reached the models.
- No `TBV1`; no `alterparam`; one netlist per case with the `.param` line edited, label = edited parameters.
- No result is read during start-up: G1/G2/G4b events are 200–300 µs into each run as in `../rev3-wpg`; G3 events
  at 200 µs after QHA has been on for ~120 µs.
- Operating-point fallbacks: `run.sh` greps every log. Four `g3_normal_pulldown` cases needed source stepping for the
  t = 0 operating point (gmin stepping failed, source stepping completed: a valid operating point with every switch
  off, 3 µs before any measurement); flagged as WARNING lines in `out/summary.txt`. No other fallback.
- Two batches were killed by the machine part-way (signal 15); the affected cases were re-run alone and their lines in
  `out/summary.txt` come from the complete re-runs (every line ends with `t_end` equal to the requested stop time).

## The MSC090SDA330B2 model (G-4) — what it rests on

Microchip's datasheet DS00004450A and product page refused automated access (HTTP 403, three routes, 4 Dec 2026).
The only maker figures available here are those quoted in the change order (3,300 V, IFSM 615 A at 8.3 ms, IFRM
258 A, IR ≤ 200 µA at 3,300 V/25 °C, TJ 175 °C, TO-247 MAX). The capacitance, forward curve and capacitive charge
are therefore **not** the maker's: the project's GC05MPS33J model (GeneSiC data) is scaled by die area, taken as
proportional to the current class (90 A vs 5 A), with a band k = 10 / 18 / 25 [EST]: CJO 4.4 / 7.9 / 10.9 nF,
RS 24 / 13 / 9.6 mΩ, Schottky with no stored charge (its "recovery charge" is capacitive: ≈ k × 32 nC from 0 to
1 kV [CALC from the model]). The freewheel loop inductance of the bigger package was swept (`lfwx` 20 / 60 / 150 nH).
**To replace with the maker's figures when the datasheet is read.**

## SIM-G1 — shorted low side from a 70 °C start (`g1_shorted_lowside.cir`)

Same cases as `../rev3-wpg` S-1 with the junction starting at 70 °C (S-7) and the rev-0.4 parts. Energy in QHA,
junction by both estimates (start 70 °C; rating 150 °C):

| Case | ith 2.54 A | 3.0 A | 3.5 A | 3.87 A (band top) |
|---|---|---|---|---|
| D 1,950 V 25 Ω / 175 Ω | 11.9 / 9.5 mJ, 110 / 75 °C | 14.6 / 10.9 mJ | 17.3 / 12.2 mJ | 19.5 / 12.9 mJ, 133 / 78 °C |
| S 1,950 V | 13.0 mJ, 114 / 76 °C | 15.7 mJ, 122 / 77 °C | 18.9 mJ, 132 / 78 °C | 21.4 mJ, 140 / 79 °C |
| D 2,200 V 25 Ω / 175 Ω | 14.1 / 11.3 mJ, 118 / 76 °C | 17.1 / 12.9 mJ | 20.7 / 14.7 mJ | 23.3 / 15.9 mJ, 145 / 80 °C |
| **S 2,200 V** | 15.1 mJ, 121 / 77 °C | 18.7 mJ, 133 / 78 °C | 22.4 mJ, 144 / 80 °C | **25.7 mJ, 154 / 81 °C** |

(upper = pessimistic / lower = physical estimate.) Sensitivities at S 2,200 V, 3.87 A: no shunt sense-loop
inductance 33.7 mJ, **177 / 84 °C**; 2N7002 Vth 2.5 V 28.1 mJ, 160 / 82 °C; kill path 100 ns 27.7 mJ, 160 / 82 °C;
all three together **39.9 mJ, 193 / 87 °C**; freewheel model k 10 / 25 / GC05: 25.7 mJ in every case (the diode does
not take part in this event); same case from 55 °C: 25.1 mJ, 138 / 66 °C (reproduces `../rev3-wpg`, 25.4 mJ 139 / 66).
Latent failures: fast path dead 50–102 mJ, **207–339 / 90–110 °C**; carrier-loss detector inert 36–48 mJ,
152–183 / 84–88 °C; both dead, same side: 10.6–12.3 J, destroyed.

**What rests on what.** The energies rest on the hand-built switch model (channel fitted to Fig 1-2/1-4 of
DS00005914A at ≤ 35 V; behaviour at kilovolts and below 10 µs not published). The **pessimistic** temperatures rest
on the datasheet Zθ (Fig 1-18, read down to 10 µs) **extrapolated** below 10 µs as √t — an assumption. The
**physical** temperatures rest on an **assumed** active area of 0.2 cm² (not published) and adiabatic heating. The
150 °C limit is the datasheet's. So: from 70 °C, every nominal case is under 150 °C on the physical estimate (≥ 69 K
margin) and on the pessimistic estimate except the band-top same-side 2,200 V case (154 °C); the stacked worst corner
reaches 193 °C pessimistic / 87 °C physical. **Whether the switch survives these cases depends on Microchip's
unpublished Zθ below 10 µs and active area; it is not shown here.**

## SIM-G2 — over-current turn-off with the MSC090SDA330B2 (`g2_oc_turnoff.cir`)

Phase 1 into a short at the board connector, capacitor 2,200 V, trip at the top of its band (86 A) unless stated,
film lead inductance 60 nH, junction start 70 °C.

| Case | Interrupted I | Peak VDS QLB | Margin to 3.3 kV |
|---|---|---|---|
| film fitted, cable 0.2 / 0.5 / 1 µH, k = 10 | 96.8–97.5 A | 2,504 / 2,564 / 2,606 V | ≥ 694 V |
| same, k = 18 (nominal) | 96.8–97.0 A | 2,490 / 2,536 / 2,596 V | ≥ 704 V |
| same, k = 25 | 96.6–97.1 A | 2,477 / 2,531 / 2,581 V | ≥ 719 V |
| k 25, cable 1 µH, freewheel loop 60 / 150 nH | 97.3 / 96.7 A | 2,632 / **2,746 V** | 554 V |
| k 25, cable 1 µH, board stray 200 nH | 98.4 A | 2,685 V | 615 V |
| k 18, cable 1 µH, pads short / trip 74 A / C1347 shorted | 100.7 / 85.3 / 96.6 A | 2,621 / 2,526 / 2,530 V | ≥ 679 V |
| **film string OPEN, cable 0.2 µH (the new limit)**, k 10 / 18 / 25 | 96.8–97.5 A | 2,679 / 2,658 / 2,644 V | ≥ 621 V |
| film open, 0.2 µH, k 25, freewheel loop 60 / 150 nH | 97.1 / 96.8 A | 2,691 / **2,801 V** | **499 V** |
| film open, 0.2 µH, k 25, board stray 200 nH | 98.4 A | 2,724 V | 576 V |
| film open, cable 0.5 / 1 µH (beyond the limit), k 18 | 96.9 A | 3,007 / **3,466 V** | 293 / **−166 V** |
| reference GC05MPS33J, film fitted 0.2 / 1 µH; film open 0.2 µH | 97.0–97.6 A | 2,557 / 2,651; 2,721 V | |

Answers. (1) The bigger diode does not raise the overshoot; it lowers it by 40–80 V against the old part (more
capacitance across L_S, same clamp). (2) **Peak switch voltage 2.48–2.75 kV with the film fitted and 2.64–2.80 kV
with the film open at the 0.2 µH cable limit — at least 499 V (15 %) under 3.3 kV**; the worst case is the film open
with 150 nH in the freewheel loop. Beyond the limit, with the film open, 1 µH still exceeds the rating (3.47 kV), as in
rev 0.3. (3) The freewheel pair sees up to 2.2 kV reverse (both outputs pulled low into a short) and 100 A forward,
inside 3,300 V × 2 and IFRM 258 A. (4) QLB's junction at the trip from 70 °C: 158–186 °C pessimistic (0.2 µs event;
physical estimate ≈ +14 K), unchanged by the diode; the same "no turn-off SOA published" caveat as rev 0.3.

## SIM-G3 — S-4 case B and a proposed island pull-down

### Case B as drawn (`g3_caseB_pulldown.cir`, pd = 0)

Reproduces `../rev4`: QHA takes **570 / 873 / 1,565 mJ in the first 10 µs** at 1,200 / 1,600 / 1,972 V, the gate
needs 3.3–3.6 µs to fall below 8 V and 7.4–7.7 µs below 2 V; the current reaches 145–252 A. Destroyed.

### Proposed fast pull-down (`island_pd.inc`, pd = 1) — NOT drawn

Parts per island (all floating on the island; no new inter-sheet net): an N-MOSFET (30 V, SOT-23, ≤ 60 mΩ, pulse
≥ 15 A — part to be identified; generic model) through **2.2 Ω** from HSx_G to HSx_KS; its gate driven by an
MMBT3904/MMBT3906 complementary follower from the **existing** detector node HSx_CLG (10 Ω, 10 kΩ to KS), supplied
from a **10 nF** reservoir charged from the gate through a BAT54. The existing carrier-loss detector (unchanged) is the
trigger; the existing fast current path (80 A comparator → sheet-12 latch → kill latch → carrier stop) starts it.

| Case (trip 13–17 ns after the fault, kill at 150 ns; 225 ns with slow logic) | VGS < 8 V after fault | E in QHA | I interrupted (freewheel peak) | VDS peak | Tj pessimistic / physical |
|---|---|---|---|---|---|
| 1,200 V, 50 Ω | 1.33 µs | 4.1 mJ | 66 A | 1,283 V | 119 / 75 °C |
| 1,600 V, 50 Ω | 1.28 µs | 9.5 mJ | 84 A | 1,684 V | 173 / 81 °C |
| 1,972 V, 50 Ω / 175 Ω | 1.27 / 1.29 µs | 19.7 / 10.2 mJ | 100 / 86 A | 2,051 / 2,084 V | 256 / 90; 181 / 77 °C |
| 1,972 V, slow logic (tdoc + tlog 200 ns) | 1.36 µs | 22.0 mJ | 105 A | 2,051 V | 274 / 91 °C |
| 1,972 V, 2N7002 Vth 2.5 V | 1.27 µs | 20.8 mJ | 100 A | 2,046 V | 262 / 90 °C |
| 1,972 V, from 55 °C | 1.27 µs | 18.7 mJ | 101 A | 2,054 V | 235 / 74 °C |
| 1,972 V, diode k 25, freewheel loop 150 nH | 1.46 µs | 24.8 mJ | **110 A** | 2,188 V | 296 / 92 °C |
| 1,972 V, pull-down 4.7 Ω instead of 2.2 Ω | 1.41 µs | 44.5 mJ | 102 A | 2,370 V | 372 / 103 °C |
| 1,972 / 1,200 V, faster detector (C1350 22 pF) | 1.03 / 1.10 µs | 14.7 / 3.1 mJ | 90 / 60 A | 2,056 / 1,279 V | 215 / 87; 109 / 75 °C |

**Answer: yes, in this model.** With realistic delays (trip 13–17 ns, 65 ns comparator + latch, 60–100 ns kill path,
≈ 1 µs for the existing detector to release, ≈ 0.25 µs for the pull-down) QHA's gate is below 8 V 1.3–1.5 µs after
the fault and the energy falls from **0.57–1.57 J to 4–25 mJ** (×60–80). What is left is a hard turn-off of the high
side at **60–110 A and up to 2.2 kV** — the same kind of event as the low side's over-current turn-off that rev 0.3
already accepts (85–100 A at 2.5–2.8 kV, S-2), and with the same open question: Microchip publishes no turn-off SOA
and no short-pulse Zθ, and 110 A in the worst sweep is just above the 107 A pulsed drain rating. The pessimistic
junction estimate (very short event, √t extrapolation) is 119–296 °C; the physical one 75–92 °C. The ≈ 1 µs detector
release (it must ride through the carrier's 0.19 µs dead time) dominates; a pull-down "under 0.5 µs" from the kill is
**not** reached with the detector as drawn (1.1–1.3 µs); halving C1350 gains ≈ 0.25 µs but halves the dead-time
margin (below).

### False turn-off in a normal phase (`g3_normal_pulldown.cir`)

Healthy bridge, lead + 300 µs phase 1 + end, 1,972 / 1,200 V, 25 / 175 Ω, with the pull-down fitted:

| Case | pull-down gate max while on (threshold ≥ 1.0 V) | detector node max | QHA turn-on to 15 V |
|---|---|---|---|
| nominal carrier, dead time 0.19 µs, all four loads | 0.03 V | 0.41 V | 75.2 µs |
| dead time 0.30 µs | 0.05 V | 0.45 V | 86.5 µs |
| low carrier (BRIDGE_5V 4.46 V) + 0.30 µs + pull-down Vth 1.0 V | 0.06 V | 0.46 V | 99.5 µs |
| same with C1350 22 pF | 0.33 V | 0.81 V | 99.5 µs |
| as drawn (no pull-down), nominal | 0.0002 V | 0.41 V | 75.2 µs (to 10 V 20.2 µs; 13.9 V at the 50 µs lead) |

No false turn-off in these cases, with ≥ 0.94 V of margin on the pull-down's gate with the detector as drawn (0.67 V
with C1350 22 pF — not recommended). **Not modelled:** the gate transformers' own behaviour when the drive stops or
when the island swings 2 kV in microseconds (made-to-order parts, no data), coupling into the island at layout level,
and the generic BJT/FET models. The slow last part of QHA's turn-on (15 V only at 75 µs) is the same without the pull-down: the gate is at 13.9 V
when the low side starts 50 µs later [SIM], against the ≤ 30 µs to 15 V of WP-G §6.2's calculation — recorded as a
finding (capture notes R4.6), not caused by the proposal (its 10 nF reservoir costs nothing visible here).

### Consequence if nothing stops it (`g3_dump.cir`)

After QHA is destroyed (taken as a 0.05 Ω short) with QLA shorted (0.05 Ω clean, 1 Ω damaged):

| Start | QLA short | QLB | Stored | R1301 | Peak I | QLA short | Patient | Pads | I < 3 A after |
|---|---|---|---|---|---|---|---|---|---|
| 1,972 V | 0.05 Ω | off (designed) | 194 J | **180 J** | 443 A | 2.3 J | < 1 nJ | 1 mV | 2.1 ms |
| 1,972 V | 1 Ω | off | 194 J | **147 J** | 367 A | 37.6 J | < 1 nJ | 18 mV | 2.5 ms |
| 1,972 V | 0.05 / 1 Ω | **on** (second fault) | 194 J | 180 / 147 J | 443 / 368 A | 2.3 / 36 J | 2.3 mJ / **0.72 J** | 22 / 360 V | 2.1 / 2.5 ms |
| 1,200 V | 0.05 / 1 Ω | off / on | 72 J | 67 / 54 J | 270 / 224 A | 0.9 / 14 J | ≤ 0.27 J | ≤ 219 V | 1.9 / 2.2 ms |

The design authority's statement "a truncated shock, no extra energy to the patient" **holds in the single fault**
(QLB is switched off by the kill, the pads then sit at the same potential: < 1 nJ to the patient). With QLB also
conducting (a second fault) and a resistive QLA short, the patient receives up to 0.72 J at up to 360 V — small
against a 150–200 J shock, but not zero. **R1301 does not survive on its rating:** it absorbs 147–180 J against the
drawn OY part's 80 J single-impulse figure (G-6 asks ≥ 200 J). If R1301 fails open first the dump stops and the
remaining energy is bled by the sheet-11 discharge paths; whether it opens cleanly or arcs at 2 kV is not known.
The relay carries only the patient-path current (≤ 7 A only in the double fault) and the current through the shunt
falls below 3 A 1.9–2.5 ms after the event, so the D-5 hold releases it well inside the coil cap: it opens cold.
L1301 sees up to 443 A (its requirement ≥ 450 A). The shunt takes 0.03–0.09 J.

## SIM-G4 — J-3 injection (`g4_injection.cir`, `g4_false_trip.cir`, `g4b_replay.cir`)

**Injected levels**, −20 / 25 / 70 °C × BAS116 VF low/high × BRIDGE_3V3 ±1.5 % with the gate's output resistance
and 1 % resistors (12 corners):

| Channel | Injected (min … max) | Trip band | Min / band top |
|---|---|---|---|
| OC, R1387 **390 Ω** | 0.235 … 0.382 V on OC_SNS (118–191 A equivalent) | 148–172 mV (74–86 A) | **1.37** (≥ 1.25 asked) |
| fast idle, R1388 **6.81 kΩ** | 19.3 … 30.0 mV above the pedestal (9.6–15.0 A) | 5.08–7.74 mV (2.54–3.87 A) | **2.49** (≥ 2 asked) |
| slow idle, R1389 10.0 kΩ | 0.646 … 1.017 V on IDLE_SNS (27–42 A) | ≈ 108–132 mV | **4.9** (≥ 2 asked) |

With the change order's values (R1387 820 Ω, R1388 10.0 kΩ) the minimum would be 0.13 V (< 0.148 V: no trip at all at
a cold corner) and ≈ 13 mV (< 2 × 7.74 mV) [CALC]: both re-valued (departures). The slow-idle input is now fed from
its own divider on INA_OUT (R1357 13.3 k / R1396 20.0 k, SIM-G5 fix), a 7.99 kΩ source, not the 1 kΩ the change
order assumed; 10.0 kΩ is ample. (All G4 runs use the drawn rev-0.4 topology, after the G5 fix.)

**Effect on the real signal path when not injecting** (TI_x low, diodes reverse-biased, leakage 80 nA in the masking
direction = the BAS116's 150 °C/75 V maximum): OC_SNS × 0.99995, IDF_IN −8 µV, IDLE_SNS −0.64…−0.74 mV of 132 mV
(≤ 0.6 %; the slow-idle trip moves from 4.96 to ≈ 4.99 A). Negligible.

**Single and double faults** (at −20 °C and 70 °C):

| Fault | In a rescue (not injecting) | When the test injects |
|---|---|---|
| one series diode shorted | no change (the other diode blocks) | larger injection (0.41–0.47 V OC; 30–33 mV; 0.98–1.11 V) — still a trip |
| injection resistor shorted | no change | 0.64–0.92 V OC, 0.61–0.89 V fast idle (amplifier saturates), 1.0–1.4 V slow — trip; gate current ≤ 25 mA |
| resistor + one diode shorted (double) | no change | stronger still — trip |
| **both diodes shorted (double)** | **OC_SNS × 0.814 → over-current trip raised to 98 A (band top 106 A); slow-idle trip × 1.66 (4.96 → 8.2 A); fast idle −0.5 mV (+0.23 A)** | trip |
| gate output stuck high, or TEST_MODE stuck high **and** BTI_x stuck high | — | that comparator trips at every sequence: every shock refused (visible) |
| TEST_MODE stuck high alone | no effect (BTI_x low) — but TEST_MODE high blocks a rescue elsewhere (sheet 09/12) | — |
| BTI_x stuck high alone (supervisor pin or R1390–R1392 short to a rail) | no effect (TEST_MODE low) | — |
| gate output stuck low / gate dead (Ioff) | no effect | the test sees no trip → test fails (visible) |
| R1393–R1395 open | no effect (the gate drives the node) | — |

No single fault of a new part can hide a real over-current or idle current; the masking direction needs both series
diodes of one channel shorted (double fault), and even then the OC trip moves only to 98 A nominal.

**No false trip with the networks fitted** (`g4_false_trip.cir` + replay; 1,950 / 2,200 V, 25 / 175 Ω, shunt
sense-loop 1 nH, charger running, BAS116 leakage 80 nA or 0, 70 °C switch start):

| Detector | Largest signal in the armed windows (lead W1 / gap W2 / after W3) | Trip at | Margin |
|---|---|---|---|
| fast idle (replay, tight tolerances) | equivalent ≤ 1.03 A (W1) | 2.54 A (band bottom) | **≥ 1.51 A** (rev 0.3: 1.67 A) |
| slow idle (IDLE_SNS) | ≤ 9.7 mV (W1); with the charger ≤ 12.1 mV | ≥ 108 mV | ≥ 96 mV |
| over-current (OC_SNS), whole run incl. phase 1 | 132 mV at 1,950 V 25 Ω; **149 mV at 2,200 V 25 Ω** | ≥ 148 mV | see note |

Leakage on or off changes nothing visible (0.15 A vs 0.15 A difference within the replay's resolution). The in-circuit
fast comparator model reads "trip" in the charger case (flag 1): a control run with the three networks removed does
the same, and the tight-tolerance replay of the same shunt waveform shows a 1.93 A margin, so it is the numerical
artefact described in `../rev3-wpg` S-3 (method note), not the networks. **Note (not caused by J-3):** at 2,200 V
(the top of the OVP band, unreachable unless the charger's own stops have failed) a normal 25 Ω phase 1 peaks at
74.4 A, at the bottom of the 74–86 A over-current band: the shock could be ended as an over-current. At the rev-0.4
adult stop (≤ 1,993.5 V) the peak is ≤ 67.4 A, ≥ 6.6 A under the band.

## SIM-G5 — do the idle detectors clear in time after a phase end? (`g5_idle_clear.cir`, `run_g5.sh`)

Integrator request (WP-D P-2): after the low side opens at the end of phase 1, `IDLE_ANY` must read "no current"
within about 9 µs, or sheet 12 ends phase 1 as a fault and phase 2 is never delivered. Method: the shunt waveform of
a full-bridge normal sequence (g4_false_trip, 1,950 V, 25 Ω and 175 Ω) replayed, scaled to phase-end currents of
6.5–78 A (and 120 A to force the INA240 into its rail), into the fast path (OPA838/TLV3501 macro, threshold at the
bottom of its band, the slowest to clear) and the slow path (INA240A1 model → divider → sheet 04's anti-alias
1 k + 4.7 nF on `I_SHOCK` → idle comparator at the lowest falling switching point, 105 mV).

INA240 figures (TI SBOS662C, Dec 2021, read): bandwidth 400 kHz typ, slew rate 2 V/µs typ, settling to 0.5 % 9.6 µs
typ, output swing to VS − 0.2 V max. **No minimum slew rate, no maximum settling time and no overload-recovery time
are published**: slew 2 / 1 / 0.5 V/µs and bandwidth 400 / 200 kHz were swept, and an assumed extra hold at the rail
`tor` 0 / 5 / 10 µs for an over-range input. **The INA240 does not saturate in a normal shock:** at 78 A its output is
3.14 V against ≥ 4.3 V of swing at BRIDGE_5V 4.5 V; it reaches its rail only above ≈ 107 A (a fault).

| Topology | Phase-end current | Fast idle clears | Slow idle clears | `IDLE_ANY` clears | Need |
|---|---|---|---|---|---|
| **as drawn in rev 0.3 (idle input on I_SHOCK)** | 6.5 / 12 / 23 / 45 / 78 A | 2.2 / 2.2 / 0.7 / 0.7 / 0.7 µs | **10.8 / 37 / 64 / 93 / 117 µs** | same as slow | ≤ 9 µs — **FAILS** |
| same, slowest INA240 assumption | 6.5–78 A | | 11.2–119 µs | | **FAILS** |
| same, 120 A (INA240 at its rail) | | 0.7 µs | 130 µs | | **FAILS** |
| **rev 0.4 as drawn (own divider on INA_OUT, 22 pF)**, nominal INA240 | 6.5 / 12 / 23 / 45 / 78 A | 2.2 / 2.2 / 0.7 / 0.7 / 0.7 µs | 2.5 / 2.8 / 1.6 / 2.0 / 2.7 µs | **1.6–2.8 µs** | ≤ 9 µs — met, ≥ 6.2 µs margin |
| same, SR 1 V/µs, 200 kHz | | | 2.2–4.4 µs | **≤ 4.4 µs** | met, ≥ 4.6 µs |
| same, SR 0.5 V/µs, 200 kHz | | | 2.6–7.0 µs | **≤ 7.0 µs** | met, 2.0 µs |
| same, fast idle at its band top, slow comparator at its highest | 23 A | 0.7 µs | 1.5 µs | 1.5 µs | met |
| same, 120 A (INA240 at its rail), extra rail hold 0 / 5 / 10 µs | 120 A | 0.7 µs | 3.3 / 8.3 / 13.3 µs | 3.3 / 8.3 / 13.3 µs | met only if the (unpublished) recovery adds ≤ 5.7 µs |

**Cause:** sheet 04's anti-alias capacitor C432 4.7 nF hangs on `I_SHOCK` through R423 1 kΩ; with the slow idle
comparator reading `I_SHOCK`, that capacitor has to discharge through ≈ 9 kΩ (τ = 42 µs) before the comparator can
release. The INA240 itself is fast enough. **Fix (drawn, sheet 13 only, no new inter-sheet net):** the idle
comparator gets its own divider straight from INA_OUT, R1357 1.00 k → **13.3 k** (now INA_OUT–IDLE_SNS), new
**R1396 20.0 k** (IDLE_SNS–GND), C1338 100 pF → **22 pF** (τ 0.18 µs). Same scale (24.0 mV/A at IDLE_SNS), same
threshold (4.96 A), same comparator. It cannot hide a real idle current: the signal is the same INA240 output at the
same ratio; R1396 open makes the detector more sensitive (2.98 A), R1357 open removes the slow path (latent, as an open
R1357 already did in rev 0.3: the BTI_IS injection enters at IDLE_SNS and would not see it — the fast path still
covers that case). **Residual dependence on unpublished figures:** with the fix, the 9 µs is met with ≥ 2 µs margin
for any INA240 slew rate down to 0.5 V/µs (4× under typical) in normal shocks, where the INA240 never saturates; only
after an over-range current (> 107 A, i.e. an over-current fault, which ends the sequence anyway) does the result
depend on its overload recovery, which TI does not publish.

## What this does not settle

- Everything that rests on Microchip data not read here: the MSC090SDA330B2's real capacitance, forward curve,
  pinout and lifecycle; the MSC080SMA330B4N's Zθ below 10 µs, active area, turn-off SOA and short-circuit
  behaviour (they decide SIM-G1's verdict and whether the proposed pull-down's 60–110 A hard turn-off is survivable).
- The INA240's minimum slew rate, maximum settling time and overload recovery (SIM-G5 sweeps them).
- The BAS116's forward voltage below 1 mA and over temperature (only the 25 °C maximum is published as a number;
  the band used here is an estimate).
- The gate transformers' behaviour when the drive stops (SIM-G3 timing and false turn-off margin).
- R1301's real single-pulse capability and its failure mode at 2 kV.
