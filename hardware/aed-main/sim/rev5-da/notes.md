# Design authority checks for revision 0.5 (`sim/rev5-da`, DA5)

**NOT FOR CONSTRUCTION — unreviewed design.** Simulated with hand-built behavioural models (ngspice 42) and
calculated; nothing has been built or measured. Nothing here is safe or ready for use on a person or animal, and
nothing here is an instruction to build, power or test anything. Results: `out/summary.txt` (committed).
Run: `bash run.sh` (10–25 minutes). Design text: `docs/HARDWARE_DESIGN.md` v0.5 §V5; change order
`capture-notes/rev5-changes.md`.

## What each run is

| Run | Files | What it shows |
|---|---|---|
| SIM-DA1 | `k3_spec.py`, `k3_cases.py`; `sim12.py`, `gen12.py`, `models.lib` copied from `../rev4-wpd` (WP-D's SIM-D1) with three additions: an AND-OR gate model (SN74LVC1G0832), an optional fast-path delay `dfast`, and a "QLA fails short at time `tsla`" term in the bridge current | Sheet 12 **as drawn** (every part generated from `specs/12_bridge_logic.toml` by its pin numbers) **plus the K-3 change-order rows** (D5-5…D5-15), appended in the pin-table format so they are wired exactly as drawn parts are. `k3_spec.py` refuses to build if U1246's pin-1 row is not found exactly once (R16). Variants: the sheet as drawn in rev 0.4 (baseline), D1219 open or shorted, and the K-29 alternative (R1254/R1256 33.2 kΩ, no new parts) |
| SIM-DA2 | `g1_arm.cir`, `g1_run.sh` | `../rev4-wpg/g1_shorted_lowside.cir` (SIM-G1) unchanged except: the slow path may set the fault latch only `tarm` after the high-side carrier starts, and an optional 80 A over-current comparator (absent from the rev-0.4 netlist). Models the **phase-2 lead** by symmetry with the fast path dead (double fault) |
| CALC | `bands5.py` (copy of `../rev4/bands.py` + actuation latencies), `calc_rev5.py` | band ordering against `system-figures.toml` issue 4 (0 mismatches); R1301 bank, R1327, readback levels, low-voltage bridge test, TLV9031 power-up windows |

## Temperature and corners (traps of this project, all observed)

- The simulator temperature is set **after `reset`** in every SIM-DA1 netlist and printed back (`TEMP_PROOF
  temp_set=… vbas116_100uA=…`: the BAS116 forward voltage moves 0.88 / 0.83 / 0.77 V at −20 / 27 / 70 °C, proving the
  setting took effect). The behavioural gates have no temperature term, so each corner also moves every timing R and
  C by tolerance + TCR + life (thin film 0.1 % + 25 ppm/K: ±0.31 %; thick film 1 % + 100 ppm/K: ±1.95 %; C0G ±2.2 %)
  and the Schmitt thresholds to the data sheet's narrow (early: VT− 0.438 × VCC) or wide (late: 0.297 × VCC) corner,
  as WP-D's SIM-D1 did. SIM-DA2's junction start is the netlist parameter `tc` (70 °C, printed back as
  `Tj_start_proof`).
- No `==` inside brace expressions; the arming in `g1_arm.cir` uses `u(time-…)`. No `TBV1`.
- Results are read only after start-up (SIM-DA1 events from 56 ms, after the rail is ready at ≈ 23 ms; SIM-DA2 from
  195 µs).
- Every SIM-DA1 line prints whether the run reached its end time (`INCOMPLETE` otherwise). One case stops early
  (F2, `IDLE_SEL` stuck low with a shorted low side and nothing to stop the current): its verdict is read from the part
  that ran.

## Findings (details in HARDWARE_DESIGN v0.5 §V5.3, §V5.3a)

**Integrator decision, 9 Dec 2026:** the K-29 form (item 5) is what revision 0.5 orders (change order D5-5…D5-9);
items 1–4 describe the withdrawn scoped design and are kept as the reason. The K-29 same-side double fault is the
SIM-DA2 `tarm=0 oc=1` S cases (69.5 / 102.5 mJ, as rev 0.4). `bands5.py` also reads the supervisor's own over-voltage
limits (K-28, issue 4 `overvoltage_limit_reading_supervisor`). `collect.sh` rebuilds `out/summary.txt`.

1. As ordered, the slow path is armed **37.5–39.3 µs (−20 °C), 44–48 µs (27 °C), 58.7–61.3 µs (70 °C)** after a low
   side opens — about 5 % earlier than the RC formula (40.1–62.0 µs), as the model also gives for the drawn `LB_OFF10`.
   A slow detector clearing in 35 µs keeps phase 2 at every corner; 38 µs loses it at −20 °C. Requirement set at
   ≤ 35 µs.
2. Phase 2 now rests on the fast path: 9 µs keeps it at both corners, 12 µs loses it at −20 °C.
3. Every single fault of the new parts at worst returns the rev 0.4 arming, or leaves the slow path never armed
   (fast path remains), or refuses every start (seen), or — `IDLE_SEL` stuck low — removes the idle fault entirely
   (found by the weekly T-12 injections).
4. **Double fault, fast path dead + a low side shorted at the phase-2 lead:** the high side conducts into the short for
   33–41 µs instead of 3 µs (SIM-DA1 D1–D3); in the SIM-G1 netlist that is 263–658 mJ in the high side (destroyed) and
   1.6–6.1 J extra to a 25 Ω patient (SIM-DA2); the same-side case reaches only the 80 A comparator and the high side
   cannot turn off 185–198 A in the model.
5. The **K-29 alternative** (both leg lockouts lengthened to 39.2–62.3 µs [SIM], no new parts) delivers both phases
   with both detectors at 38 µs at −20 °C and ends the same double fault in 2.9 µs, as rev 0.4.

## What these runs do not show

Behavioural gates (no supply-dependent delays beyond the stated thresholds, no gate leakage); an idealised bridge
current in SIM-DA1 (30 A pulses); the switch model of SIM-G1 (hand-fitted, no short-circuit or saturation behaviour,
no published thermal data below 10 µs, so the junction temperatures are the two estimates of `../rev4-wpg/notes.md`).
The alternative's same-side double fault was not run in the SIM-G1 netlist. Nothing about layout, ground bounce or
the real INA240.

## After the redraw (9 Dec 2026, merge 3804fc2)

`r16_check.py` reads the change order against the sheets **before** drawing (it passed with 0 failures at 3f0238f).
Run on the drawn sheets it reports the drawn changes as failures (R1254/R1256 are 33.2 kΩ, R1301 is 16 Ω, R1397… exist):
that is expected, not a regression. `out/summary.txt` keeps the pre-draw result. The packages' as-drawn checks are in
`../rev5-wp*/out/summary.txt`; `calc_rev5.py`'s R1301 section describes the three-element bank first ordered (the drawn
bank is four × 16 Ω, WP-G R5.10). `bands5.py` still reads 0 mismatches against `system-figures.toml` issue 5.
