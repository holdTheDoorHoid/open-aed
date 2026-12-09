# WP-D simulations for revision 0.5 (`sim/rev5-wpd`)

**NOT FOR CONSTRUCTION — unreviewed design.** Simulated with hand-built behavioural models (ngspice 42) and
calculated; nothing has been built or measured. Nothing here is safe or ready for use on a person or animal, and
nothing here is an instruction to build, power or test anything. Results: `out/summary.txt` (committed).
Run: `bash run.sh` (about 15–30 minutes). Change order: `capture-notes/rev5-changes.md` rows D5-1…D5-9; plain-language
results: `capture-notes/WP-D.md`, section "Revision 0.5".

## What each run is

| Run | Files | What it shows |
|---|---|---|
| SIM-D1 (rev 0.5) | `cases_k29.py`; `sim12.py`, `gen12.py`, `models.lib` copied from `../rev5-da` (the design authority's SIM-DA1, itself WP-D's rev 0.4 bench) | Sheet 12 **as drawn** in revision 0.5: every part generated from `specs/12_bridge_logic.toml` by its pin numbers (no appended rows, no probe parts). Lockout band at −20 / 27 / 70 °C; both idle detectors clearing at the 36 µs requirement and past it; single open/short faults of R1254, R1256, C1232, C1234 at −20 and 70 °C; the shorted low side at the phase-1 lead; the double faults "fast idle path dead + a low side shorted" at the phase-2 lead, diagonal (QLA short in the gap, `tsla`) and same side (QLB short in phase 1, `tslb`, new here) at all three corners |
| SIM-D2 (rev 0.5) | `gate09.py` (extended from `../rev4-wpd`) | Sheet 09's SW2a gate **and the new U944 readbacks** read from `specs/09_interlock.toml` (the script refuses to run if the drawn pins differ from its model), every single fault, voltage levels at three supply corners against the receivers' data-sheet thresholds (levels between VIL and VIH are reported UNDEFINED), and which readback check RB-1…RB-6 of HARDWARE_DESIGN v0.5 §B14.6 finds each fault. Three runs, all with R436/R437 at **47 kΩ as drawn by WP-B** on 04 unless stated: estimated leakage (1 µA at each readback node), data-sheet maximum leakage (U944 Ioff 10 µA + 1 µA STM32 [EST]; U943 + U944 input leakage 2 × 5 µA), and maximum leakage with the change order's 100 kΩ (shows why 47 kΩ: the 'blocking' level then falls 0.06–0.16 V below the STM32's VIH) |

## Corners and traps (as DA5 and rev 0.4)

- Temperature is set **after `reset`** and printed back (`TEMP_PROOF … vbas116_100uA=`: 0.88 / 0.83 / 0.77 V at
  −20 / 27 / 70 °C). The behavioural gates have no temperature term, so each corner also moves the lockout R and C by
  tolerance + TCR + life — **drawn thin film** R1254/R1256 ±0.31 % (DA5 used thick-film ±1.95 %, pessimistic), C0G
  ±2.2 % — and every Schmitt threshold to the data sheet's narrow (−20 °C row: VT+ 0.487, VT− 0.438 × VCC) or wide
  (70 °C row: 0.64 / 0.297 × VCC) corner (SCES351Y, 3.0 V row).
- No `==` in brace expressions; no `TBV1`. Results are read after the rail is ready (events from 10 ms; the sequence
  starts at 56 ms). Every line says whether the run reached its end time (`INCOMPLETE` otherwise).
- **ngspice 42 trap found here:** a same-side short that also extended the phase-1 path (high side A into the shorted
  QLB while A turns off) aborted the run with "breakpoint in the past" at the end of phase 1. That term only adds high
  side A's ≈ 1 µs turn-off, 39 µs before the idle paths arm, so the bench leaves it out (comment in `sim12.py`).
- A fault on R1254…C1234 is injected as: open = value × 10⁶ (R) or × 10⁻⁶ (C); R short = value × 10⁻⁶; C short =
  the RC node held at 0 V through 1 Ω (the BAS116 and the gate output driving it then carry the current, as they
  would on a board).

## What these runs do not show

Behavioural gates (fixed thresholds, no supply-dependent delay, no gate leakage in SIM-D1); an idealised bridge
current (30 A pulses, first-order switch lags) — so the double-fault cases give the **logic's** time to end the
fault, not the energy in the switch (that is WP-G's SIM-G1 / DA5 SIM-DA2 on sheet 13). SIM-D2 is a static level
evaluation, not a transient. The STM32's input leakage and the U944's off-state leakage with VCC powered are not
published as maxima (see the capture notes); R436/R437 (47 kΩ as WP-B drew them), R438 and the STM32 belong to sheet
04 (WP-B) and are modelled, not read from its spec.

The lockout band is also re-run with a 1 µs maximum time step (cases `T_*`): with the default 4 µs step the same
lockout scatters by about ±1.5 µs between otherwise identical runs.
