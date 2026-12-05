**NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.**

# WP-F revision 0.4: sheet 11_hv_storage simulated as drawn (SIM-D3, SIM-F1, single faults)

4 December 2026, ngspice 42, written with AI assistance by the WP-F capture engineer. Every number here is
**simulated** with the hand-built models of `../charger-storage/models/datasheet_models.lib` and
`../rev3-wpf/models/wpf_models.lib` (datasheet limit values, not makers' models), or **calculated**
(`../rev4/standing.py`). Nothing here has been built or measured, nothing here is safe or ready for use on a person
or animal, and nothing here is an instruction to build, power or test anything.

**Results, what they mean, problems and departures are in `hardware/aed-main/capture-notes/WP-F.md`, section
"Revision 0.4".** This file says what the netlists do, how to run them and which traps were checked.
`out/summary.txt` is the committed, dated and hashed result file (RC-4); the per-case files in `out/cases/`,
`out/f1cases/` and the lists are working files.

Run: `bash run.sh [jobs]` (about 15 minutes on 4 cores).

**Before and after R990.** After the first round WP-D added R990 / R991 15 Ω in series at the translator outputs on
sheet 09. `hold_wpf.cir` now has that resistor as parameter `r990` (default 0). Every result file of `run.sh` except
`out/r990.txt` is **before R990** (r990 = 0; produced before the parameter existed, by the same netlist without the
extra node, which adds only 1 mΩ and 20 pF when r990 = 0). `run_r990.sh` (called by `run.sh`) writes
`out/r990.txt`: hold at −20 / 27 / 70 °C over 4.0–5.5 V, the cold lock-out scan 3.5–4.5 V, time to "held",
release in every mode, the worst W-4 / W-5 faults and the strong-corner current, all **after R990**. The summary
labels the two blocks.

| File | What it checks |
|---|---|
| `hold_wpf.cir` + `run_cases.sh` | Template: stack A's hold pump, release and both "held" sensors **as drawn in rev 0.4** (part list in its header), driven by a model of translator U937 (SN74LVC1T45, TI SCES515N §5.5 output limits). `run.sh` writes the case lists `out/hold.list`, `release.list`, `other.list`, `faults.list` |
| `held_margin_wpf.cir` | The "held" sensors' thresholds with MMSZ4688 at −20 / 27 / 70 °C (lowest and highest corners) |
| `stack_static_f1.cir` + `f1_cases.py` | SIM-F1: static sharing of stack A at 2,200 V with the GP02-40 leakage 0–50 µA, the rev-0.4 hold and **two clamps per gate**, plus the clamps' own leakage (never modelled before) |
| `summarise.py` | Writes `out/summary.txt` (key figures picked by the script, then every result line) |
| `brief.py` | Prints a one-line-per-case table of any hold result file (for reading, not used by `run.sh`) |
| `../rev4/standing.py` | Standing load across `HV_CAP_P`, copied to `out/standing.txt` |

## The translator model (SN74LVC1T45, sheet 09, drawn by WP-D)

Output limits from TI **SCES515N** (December 2003, revised June 2024) §5.5, over TA −40…85 °C: VOH ≥ 3.8 V at
IOH −32 mA with VCCB 4.5 V (so a pull-up of at most 21.9 Ω), VOL ≤ 0.55 V at 32 mA (pull-down ≤ 17.2 Ω); at VCCB
3.0 V, 2.4 V at −24 mA and 0.55 V at 24 mA (≤ 25 / 22.9 Ω). Absolute maximum continuous output current ±50 mA
(§5.1). "VCC isolation: the I/Os of both ports will enter a high-impedance state when either of the supplies are at
GND" (§7.3.6). The model is a source of (input state × VCCB) behind that resistance:
- **weak** corner: the datasheet limits above (4.0 V clock: 25 / 22.9 Ω; 4.75 and 5.5 V: 21.9 / 17.2 Ω);
- **strong** corner: 6 Ω both ways **[EST — a typical-strength output; SCES515N gives no typical figure]**;
- behaviour with VCCB between 0 and 1.65 V is not specified: the output follows VCCB until it is below 1.0 V [EST],
  then goes high-impedance.

Clock amplitude = VCCB = `5V0_SYS`: 4.0, 4.75, 5.5 V (the brief's range; §B1.6 requires ≥ 4.9 V in use).

## Corners

- Temperature −20, 27, 70 °C, set **after** `reset`; every line prints a BAT54 probe (0.388 / 0.323 / 0.263 V).
- **Aged**: pump capacitors at 70 %, sensor CTR 250 %, maximum zener (4.94 V), high LED drop; clock 4.0 V, weak driver.
- **Fresh**: capacitors 100 %, CTR 10,000 %, minimum zener (4.47 V), low LED drop; clock 5.5 V, strong driver
  (the strongest pump: slowest release).
- Pilot pinch-off 2.0 V (hardest to pinch off) for holding, 0.5 V (slowest release) for releasing; clock
  1.35 / 1.5 / 1.65 kHz (2 kHz and 40 % duty as stress cases).
- Hot opto dark current 20 µA; clamp leakage on the bottom gate 0.1 / 1 / 20 µA per clamp at −20 / 27 / 70 °C and
  500 pF per clamp **[EST bounds: the SMF15CA page could not be downloaded; WP-F §3.4 quotes IR ≤ 1 µA at 15 V, 25 °C]**.
- "Conducting" = bottom gate above the IXTT2N170D2's smallest cut-off at that temperature (−1.78 / −2.0 / −2.22 V).
  "Held" = both lines below 1.2 V. Timeline: power-up at 0, settled window 70–100 ms, 1 ms clock gap at 100 ms,
  event at ≈ 130 ms, end 230 ms.

## Ways of losing the hold (mode)

1 clock stopped low (firmware rule; also a controller reset) · 2 clock stopped high (controller frozen with its pin
high) · 3 `5V0_SYS` lost: falls linearly to 0 V in 1 ms or 20 ms [EST] while the controller keeps clocking — the
release time is counted from the **start** of the fall · 4 controller rail lost: translator high-impedance at once,
in a high or a low half-cycle · 5 over-voltage force opto lit · 6 `5V0_SYS` sags to 4.0 / 3.5 / 3.0 / 2.5 V and stays.
With `5V0_SYS` gone the HELD pull-ups (on 09, on `5V0_SYS`) are gone too, so "not held" is not measured in mode 3;
the interlock logic that reads them is unpowered as well.

## Traps checked

- Temperature after `reset`, probed on every line; no result read during start-up (window 70–100 ms; the slowest
  steady "held" is 21–33 ms).
- **New trap found here (ngspice 42):** in a B-source brace expression, `mode==3` and `mode==6` evaluate **false**
  when the parameter is 3 or 6 (`==1`, `==2`, `==4`, `==5` work; `{m==3}` with `.param m=3` gives 0, checked with a
  six-line netlist). A first run of this folder therefore ran every "5V0_SYS lost" case as "stopped low" and every
  sag case as a running clock. All comparisons are now `abs(mode-N)<0.5`, and every result line prints the mode,
  `5V0_SYS` at the end and the translator enable as proof. `../rev3-fix/hold_fix.cir` uses `mode==3` in its clock
  source, so its "supply removed during a high half-cycle" cases ran as "stopped low, then high-impedance after
  0.9 ms" (its switch uses `mode >= 3`, which works); its conclusions are not changed by this, but that line of its
  table is not what it says. Not edited (not this package's folder).
- No `alterparam` loops: every case is written out literally (`run_cases.sh`, `f1_cases.py`).
- Aborted transients are re-run once with Gear and marked `[gear]`; a case with no result line is printed FAILED.
  Every log is searched for operating-point fallbacks (`op_fallback_lines`, all 0). SIM-F1 solves each case as a
  DC sweep of the capacitor voltage from 0 V (continuation).
- Three release cases of one run were killed by the operating system ("Terminated", load average > 13 from other
  work on the machine); `run_cases.sh` now re-runs a case once if it produced no result.
