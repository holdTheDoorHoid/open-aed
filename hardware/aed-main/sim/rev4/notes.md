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

## Band ordering and energy [CALC] (`out/bands.txt`)

See `docs/HARDWARE_DESIGN.md` v0.4 §V4.3–V4.4 for the table and its reading. In short: every protective layer's
lowest edge sits ≥ 28 V (child) / ≥ 49 V (adult) above the highest normal true voltage; delivered energy across
25–175 Ω is −3.8…+4.8 % (adult) and −6.7…+7.8 % (child, with the child stop centred low, Q-61) from the voltage
chain alone, and −7.3…+9.0 % / −9.7…+12.2 % with the capacitor's ±5 % tolerance as well.

## What this does not settle

- The SiC switch's behaviour in case B (no published short-circuit or turn-off rating; O-1).
- Hot leakage of the depletion stacks (the τ band uses a 70 µA-per-stack interpolation) — to be measured.
- The planner re-implementation assumes the patient resistance is measured exactly; impedance-measurement error is
  not in the energy figures (it was not in D-23's figure either).
