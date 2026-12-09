# sim/rev5-wpf — SIM-F5: the R4000 steering diodes on sheet 11 (as drawn)

**NOT FOR CONSTRUCTION — unreviewed design.** Simulated results [SIM] with hand-built models (ngspice 42); nothing
has been built or measured. Nothing here is safe or ready for use on a person or animal.

**Change (`capture-notes/rev5-changes.md` F5-1).** D1127–D1132 (gate-steering diodes of the upper devices, stacks A
and B) GP02-40 (Vishay, not for new designs) → Yangjie R4000 (4 kV, 0.2 A, DO-41, same footprint and pins).

**Maker data** (R4000 Rev 2.0, 23-Jan-15, LCSC copy, read 9 Dec 2026; `r4000.lib` header): IRM1 5 µA at VRRM 25 °C;
IRM2 50 µA at TA 100 °C, VR = VRRM (column headed "VALUE", not "max"); VF 5 V at 0.2 A. **No 70 °C figure.** Fig. 4
(typical reverse current against % of VRRM) has curves at 25, 100 and 125 °C only: ≈ 0.01–0.04 µA at 25 °C, ≈ 1.8–4 µA
at 100 °C, ≈ 9–28 µA at 125 °C. Interpolated (log-linear in temperature) to 70 °C: ≈ 0.25 µA typical at 10–30 % of
VRRM, ≈ 0.6 µA at full voltage [EST]. Scaling the 100 °C maximum by the same 100 → 70 °C ratio (≈ 1/6–1/8): ≈ 6–8 µA
maximum at 70 °C [EST]. In the circuit a steering diode sees a few volts of reverse bias in normal use and, in the
worst single fault (Q1102 shorted), blocks the difference between its tap (≈ 550 V) and its gate (≈ 1,260 V), about
710 V ≈ 18 % of VRRM [SIM, from the node voltages of that case]; Fig. 4 puts the leakage there at roughly half the
full-voltage value, so the full-voltage figures are bounds.

**Where the leakage acts.** The steering diodes connect only `HV_x_GFn` → `HV_x_Gn` (n = 2…4, the upper gates). The
hold pump, the bottom gate `STKx_G` and the two "held" sensors per stack are not connected to them (checked against
`specs/11_hv_storage.toml`), and the rev 0.4 hold / held-margin netlists (`../rev4-wpf/hold_wpf.cir`,
`held_margin_wpf.cir`) do not contain them. So the hold level and the held-sensor margins cannot change with F5-1 and
were not re-run: the rev 0.4 results (R4.3, R4.12 in the WP-F notes) stand. The leakage matters only for static
sharing (SIM-F1), which was re-run.

**Runs.**
- `f5_cases.py` — static sharing at 2,200 V on `../rev4-wpf/stack_static_f1.cir` (the rev 0.4 as-drawn stack, sheet 11
  otherwise unchanged in rev 0.5) with D1127–D1129 replaced by the R4000 model. Corners as rev 0.4: −20 °C (cut-off
  × 0.89, 1,666 V rating), 70 °C (× 1.11, 1,700 V); plus 100 °C [EST device data: cut-off × 1.18, device leakage
  7.2 MΩ, the −20…70 °C trends extended; outside the design's −20…+70 °C range].
- `f5_discharge.py` — emptying the capacitor through one path (`../rev3-wpf/discharge_wpf.cir`, cases 1, 3, 8) with the
  GP02-40 model and with the R4000 forward drop at its table maximum, because the upper gates are pulled up from the
  taps through these diodes when a path is released.

**Results** (`out/summary.txt`; no operating-point fallback; temperature proof "ok" in every run):

| Case (2,200 V) | worst device | margin |
|---|---|---|
| GP02-40 model, 50 µA, 70 °C, Q1102 shorted (identity check against rev 0.4) | 1,278 V | 0.25 (rev 0.4: 1,278 V) |
| R4000, **50 µA at 70 °C** (maker's 100 °C figure used as a 70 °C bound), Q1102 / Q1103 / Q1104 shorted | **1,278** / 1,024 / 836 V | 0.25 / 0.40 / 0.51 |
| R4000, 6 µA at 70 °C [EST maximum] | 1,174 / 919 / 819 V | 0.31 |
| R4000, 0.3 µA at 70 °C [EST typical] | 1,161 / 893 / 792 V | 0.32 |
| R4000 forward at the table maximum (5 V at 0.2 A), 50 µA | identical to the typical forward model | — |
| R4000, 5 µA at −20 °C | 1,171 / 920 / 823 V (rating 1,666 V) | 0.30 |
| R4000, 50 µA at 100 °C [EST device data] | 1,278 / 1,017 / 827 V | 0.25 |
| R4000, 50 µA + 2 µA per gate clamp (rev 0.4 clamp requirement), 70 °C | 1,310 V | 0.23 (rev 0.4: 1,310 V) |
| no fault, every case | 553–584 V | ≥ 0.66 |

Discharge (one path, 2,200 V): time to 60 V 1.629 s (nominal) / 1.318 s (fastest) with either diode model; peak
current, dump-resistor energy and bottom-device energy unchanged (< 0.1 %). Worst device peak power 62.7 → 63.9 W
(nominal), 72.4 → 73.7 W (fastest), 95.8 → 108.0 W with device 2 shorted (+13 %; energy per device unchanged). The
"release edge max Vds" of 552 V in the R4KMAX fastest case is the held value at t = 0.200 s, which falls inside the
measurement window in that run's time grid (the GPL run's first point after 0.200 s came later): a read-out artefact,
not a slower release (the dump times are identical).

**Conclusion.** With the maker's own 50 µA applied at 70 °C the sheet's worst single-fault stress is exactly the
rev 0.4 figure (1,278 V of 1,700 V); at the estimated real 70 °C leakage it is ≈ 100 V lower. The hold, release and
"held" margins are unaffected by construction.
