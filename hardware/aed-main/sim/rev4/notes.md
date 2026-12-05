**NOT FOR CONSTRUCTION — unreviewed design. Simulated and calculated results; models as stated; nothing has been built or measured.**

# Revision 0.4 checking runs (design authority, 4–5 December 2026)

Written with AI assistance. ngspice 42 and Python 3 (standard library only). Every number here is **simulated**
with the hand-built models of `../rev3-wpg/wpg_common.inc` and `../bridge/` (no maker models) or **calculated**.
Nothing here is safe or ready for use on a person or animal, and nothing here is an instruction to build, power or
test anything.

Run: `bash run.sh` (about 5 minutes on 4 cores). Results: `out/summary.txt` (S-4), `out/bands.txt` (bands and energy).
`out/` holds the dated, hashed summaries quoted in `docs/HARDWARE_DESIGN.md` v0.4 (process rule RC-4: these two
summary files are committed; the per-case logs in `out/cases/` are not).

| File | What it does |
|---|---|
| `standing.py` | Reads every two-terminal resistor in `../../specs/*.toml`, keeps those connected to `HV_CAP_P` without passing through `GND`, `HV_RTN` or a rail, and solves the node equations. **As drawn (rev 0.3): 3.077 MΩ on the board, 2.353 MΩ with the capacitor's 10 MΩ, τ = 235 s, 8.29 V/s at 1,950 V, 8.50 V/s at 2,000 V, 1.72 W at 2,008.6 V.** This agrees with review finding S-8 (it found the same three strings the v0.3 text left out). |
| `bands.py` | Band ordering for adult and child, the at-plan and agreement windows, droop over the countdown, and the delivered energy across 25–175 Ω (it re-implements the firmware planner `aed-waveform` `planner.rs`/`model.rs` and plans at the nominal voltage, then delivers at the corners). Figures mirror `../../system-figures.toml` issue 1. |
| `s4_midphase_short.cir`, `run.sh` | Review finding S-4: a low-side switch that fails short **during** a shock. |

## Traps checked (the ones recorded in the Correction sections of `../charger-storage`, `../rev3`, `../rev3-wpf`)

- No `.option temp` is used: temperature enters only as the stated junction start `tc` of the behavioural switch
  model (`../bridge`), as in `../rev3-wpg`. Each result line prints the junction temperature at the event, which
  differs between the 55 °C and 70 °C runs (proof that the parameter reached the model).
- No result is read during start-up: the events happen 248–320 µs into each run, after QHA has been fully on for
  > 200 µs (gate 15.8 V in every case-A line).
- No `alterparam`/`foreach`: `run.sh` writes one netlist per case with the `.param` line edited, and the label in
  each result line is the edited parameter list.
- Failed operating points: `run.sh` greps every log for "transient op", "gmin stepping failed" and "source stepping
  failed" and would print a WARNING under the result; none appeared. A run that ends before 320 µs is reported
  INCOMPLETE; two runs stopped early with Gear integration and finished with the trapezoidal integrator (marked
  "[retried with trap]"); their figures agree with the neighbouring cases.
- One trap found here and avoided: a behavioural latch (`B` current source with a self-holding `tanh`/`u()` term
  into a 1 GΩ node) set itself at a time breakpoint with no input. Case B therefore finds the trip time in a
  first pass and removes the commands at that time plus the 125 ns trip-and-kill delay in a second pass.
- First pass of `run.sh` (not used): a shell variable leaked between cases and ran the 55 °C cases at 70 V.
  Fixed (`local`); every line in `out/summary.txt` carries its real `v0`.

## S-4 results [SIM]

**Case A — the reviewer's scenario.** QLB (or its driver) has failed short at some moment in phase 1. Nothing
changes until the planned end of phase 1, because QLB was meant to conduct anyway. At the planned end, G_LB falls,
QLB keeps conducting, and QHA has to interrupt the current flowing at that moment: the **phase-end** current, not
the peak. Firmware drops `CMD_HA` 10 µs after `CMD_LB` (F-4) and sheet 12's idle latch arms 9–20 µs after the
low sides are off; modelled as the carrier stopping 10 µs (and 20 µs) after the phase end. Capacitor at the
phase-end voltage of the design table (start 1,972 V = top of the rev-0.4 adult band, and 1,950 V).

| Patient | Phase-end voltage / current | E in QHA | Tj start → max (pessimistic / physical estimate) | QHA peak VDS |
|---|---|---|---|---|
| 25 Ω | 669 V / 22.8 A | 6.7 mJ (7.4 mJ with 20 µs) | 75.5 → **94.8 / 78.7 °C** | 678 V |
| 50 Ω | 1,029 V / 18.9 A | 7.4 mJ | 74.3 → **97.2 / 77.8 °C** | 1,036 V |
| 100 Ω | 1,136 V / 10.9 A | 3.6 mJ | 71.6 → 84.3 / 73.4 °C | 1,140 V |
| 175 Ω | 1,179 V / 6.6 A | 1.8 mJ | 70.7 → 77.7 / 71.6 °C | 1,183 V |
| 25 Ω, carrier-loss detector dead | as above | 14.0 mJ | 75.5 → 104 / 81 °C | 672 V |
| same cases from 55 °C | | 1.6–7.1 mJ | ≤ 81.7 °C pessimistic | |

(Start temperatures above 70 °C include the conduction heating of the phase itself.) **QHA interrupts the current
in every case, ≥ 53 K under 150 °C on the pessimistic estimate, from a 70 °C start.** The patient current is zero
within 10 µs of the carrier stop; the relay coil is switched off 0.89–1.63 ms later, so the relay opens cold. The
delivered dose is phase 1 plus ≈ 10 µs, monophasic, and the sequence ends with `BR_FAULT_N`. The reviewer's
"30–67 A at 1.0–1.6 kV" is the phase-1 **peak**; the current that has to be broken is the phase-end current
(the tilt is 41–63 %, aed-waveform DESIGN_TABLE).

**Case B — new, worse, found while setting up case A.** If instead a low-side switch fails short **while it is
blocking**, with the high side of the same leg fully on (QLA during phase 1 under QHA, or QLB during phase 2 under
QHB), the bus is shorted through R_S and L_S only. The idle paths are disarmed (the other low side is enabled),
so only the 80 A comparator acts; it trips within ≈ 15 ns (the output node's capacitance discharges through the
shunt), and the high-side kill removes the carrier 125 ns after the fault. But the high-side gate takes 4–4.5 µs to
fall, and during that time the current rises through L_S to **150–246 A**; QHA takes **0.57–1.57 J in the first
10 µs** at 1,200–1,972 V, far beyond 150 °C on **both** estimates (the model then leaves its range: it keeps
conducting at > 1,000 °C, which only says the device is destroyed). Result: QHA destroyed; the remaining stored
energy (≤ 190 J) then goes mostly into R_S (3.9 Ω) through the two shorted switches, not into the patient, whose
pads are both held at `LS_SRC` by the two low-side paths; the shock is truncated and the device is out of service.
This is a single fault with a bounded outcome for the patient (an under-dose, no extra energy) but not for the
device. Mitigation is not designed in revision 0.4 (open item O-23 in HARDWARE_DESIGN v0.4): a sub-0.5 µs gate pull-down in
each island driven by the kill signal, plus an R_S rated for a full-capacitor dump.

Confidence: medium for case A (the energies are small and both thermal estimates agree it is far from the limit);
low for case B beyond "destroyed" (the switch model has no saturation, short-circuit or turn-off rating, S-7).

## Band ordering and energy [CALC] (`out/bands.txt`, re-run 5 December 2026 for v0.4.1)

`bands.py` now **reads every input from `../../system-figures.toml` (issue 2)** — the as-drawn stop bands (WP-E),
latch and child-gate bands (WP-C), τ, sensors, timing and the reading lags — and recomputes every derived figure
the table holds (windows, firmware limits in true volts, energy bands), printing `MISMATCH` for any disagreement:
**0 mismatches** at issue 2. `standing.py` re-run on the merged specs: **3.574 MΩ on the board (116 resistors),
2.633 MΩ with the capacitor's bleed, τ 263 s** (`out/standing.txt`).

What changed from issue 1 (HARDWARE_DESIGN v0.4.1 §V4.3): the v0.4 ordering did not hold — the stop-miss reading of
2,040 V could act at a true 2,068 V, above the drawn latch's lowest trip (2,065.8 V), and the readings' lag while the
capacitor still rises had been ignored. With the adult stop-miss at 2,025 V and the firmware limits at 2,030 V
(adult) / 1,205 V (child) reading, and lags of 5 ms (main, a requirement) and 13.5 ms (supervisor, measured from the
AD7171 data), every protection's lowest action is above the normal charge's top and every firmware action's top is
below the next hardware protection: adult +7.1 V / +11.8 V / +4.1 V (supervisor limit vs latch), child +15.7 V /
+13.4 V / +4.3 V (supervisor limit vs child gate). Delivered energy across 25–175 Ω: −3.7…+4.5 % adult, −6.4…+7.4 %
child from the voltage chain; −7.2…+8.7 % and −9.4…+11.8 % with the capacitor's ±5 %; DS-7 (firmware-stopped child
charge at 1,152 V reading) −9.8…+12.8 %.

The new figures were also checked against the firmware in a scratch copy (not in the repository): `aed-figgen`
parses issue 2, the workspace compiles, and the tests run with the regenerated figures (result in the design
authority's report to the coordinator).

## Issue 3 of the figures (5 December 2026, after review 3)

`bands.py` now also counts the main's 3-reading confirmation (T-7), derives the child at-plan window from both the
hardware-stop path and the DS-7 path (T-8), adds the main's lag to DS-7's upper voltage (T-9), and reads τ's low end
with the stack leakage at 70 °C (T-10: 188 s). Results (`out/bands.txt`, 0 mismatches): adult window 1,951 ± 72 V,
child 1,141 ± 56 V; margins adult +6.2 V reading (3.2 V after the allowed 3 V noise) / +11.1 V stop-miss to latch /
+6.1 and +4.1 V firmware limits to latch; child +14.8 / +12.5 / +7.4 and +4.3 V; energy adult −4.0…+4.5 %
(−7.4…+8.7 % with C), child −6.6…+7.4 % (−9.6…+11.8 %), DS-7 −7.0…+8.8 % (−10.0…+13.3 %). `standing.py` unchanged:
3.574 MΩ, 116 resistors (`out/standing.txt`).

## What this does not settle

- The SiC switch's behaviour in case B (no published short-circuit or turn-off rating; O-1).
- Hot leakage of the depletion stacks (the τ band uses a 70 µA-per-stack interpolation) — to be measured.
- The planner re-implementation assumes the patient resistance is measured exactly; impedance-measurement error is
  not in the energy figures (it was not in D-23's figure either).
