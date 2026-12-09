# Capture notes — WP-C ui+sense (sheets 06_ui, 07_sense_main, 08_sense_sup)

> **NOT FOR CONSTRUCTION — unreviewed design.** These notes and the sheets they describe were drawn with AI
> assistance and have not been reviewed by a qualified high-voltage or medical-device engineer. Nothing here tells
> anyone to build, power or probe anything (CLAUDE.md rule 2, SAFETY.md §2a). Nothing here is safe or ready for use
> on a person or animal. Arithmetic is on paper **[CALC]**; the revision 0.3 and 0.4 sections also cite simulations
> **[SIM]** with hand-built models. Nothing was measured.

Captured 27 November 2026 against contract issue 2 and `docs/HARDWARE_DESIGN.md` v0.2. Source of truth: the pin
tables `hardware/aed-main/specs/06_ui.toml`, `07_sense_main.toml`, `08_sense_sup.toml` and the symbol source
`hardware/lib/src/aed_uisense.toml`. Every number below gives its source; "[UNVERIFIED]" means looked for and not
confirmed.

## Revision 0.5 (contract issue 6, change order `rev5-changes.md` WP-C C5-1…C5-3)

> **NOT FOR CONSTRUCTION — unreviewed design.** Simulated figures [SIM] come from hand-built models (ngspice 42,
> `hardware/aed-main/sim/rev5-wpc/`); nothing was built or measured. Nothing here is safe or ready for use on a person
> or animal, and nothing here is an instruction to build, power or test anything.

Applied 9 December 2026 against `docs/HARDWARE_DESIGN.md` v0.5 (§V5.2, §V5.5), `contract.md` issue 6 and
`system-figures.toml` issue 4. Where this section disagrees with older sections, this section wins. No part, value or
net changed on sheets 07 or 08: notes and `Verify` fields only.

### R5.1 In plain language

- **Texas Instruments withdrew a promise about one of our chips.** The comparator that says "the capacitor is below
  the child limit" (U805, signal `CHILD_V_OK`) used to have a guaranteed state while its power comes on. The maker's
  newest data sheet (November 2025) deleted that. So for a short time after the supervisor's power comes on, the
  signal could say "below the child limit" when the capacitor is in fact above it.
- **I simulated how long that time can be: up to about 6 ms at 1,300 V, 2 ms at full charge, and up to about 10 ms
  when the capacitor is within 2 V of the limit.** That is longer than the change order expected (3.3 ms), because a
  second filter in front of the comparator also has to recover when the power comes on; the change order had counted
  only one of the two.
- **It still does not matter for safety as drawn**, for the reasons the change order gives: a child shock needs the
  delivery switch closed for at least 32.6 ms in a row, the signal settles long before that, and the supervisor's
  firmware gives no permission for the first 10 ms after its power comes on. Near the limit the difference in energy
  is negligible.
- **One thing the firmware must know:** its new switch-on cross-check of `CHILD_V_OK` (FW5-3) can see the old answer
  for up to about 10.4 ms when the capacitor is within a couple of volts of the limit. If the check is made at
  exactly 10 ms it could report a false fault on a healthy unit. Making the check at 11 ms or later (or allowing for
  it near 1,268 V) removes that.
- **Sheet 07:** a note only. The "capacitor nearly empty" signal `LOWV_OK` is now also read by the main controller;
  the extra load is negligible.

### R5.2 Read-through of the rows against the sheets (RC.4 process change 10)

All three rows can be drawn as written (notes and fields only; every part named exists: U703 on 07; U803, U805, R820,
C814, group `cvk`, group `ovp` on 08). One row's **figure** is not as the circuit behaves: C5-2's "≤ 3.3 ms at
1,300 V, 0.9 ms at 2,140 V" counts only R820/C814; the drawn sheet also has the tap filter R801/C801 recovering from
the unpowered OPA388 input clamp (DEP-C5-1 below). The note was written with the simulated figures instead.

### R5.3 Changes applied

| Row | Sheet | Drawn | Status |
|---|---|---|---|
| C5-1 | 07 | group `lowv` note: `LOWV_OK` also read by the main (04 PE12 through R438 100 k series), + ≤ 1 µA on the push-pull output against the 33 µA R949 already draws; a stuck-high `LOWV_OK` is now seen by the readback checks (§B14.6); header, `source`, `date` | done |
| C5-2 | 08 | U805 `DocRef` and `Verify` (TLV9031 rev H, no power-on reset; SIM-C5 window; why harmless); group `cvk` note: power-up paragraph with SIM-C5 results and the FW5-3 timing remark | done, with the simulated figures (DEP-C5-1) |
| C5-3 | 08 | group `ovp` note: reference "HARDWARE_DESIGN v0.5 §V5.5" added to the power-up line; U803 `DocRef`/`Verify` also name §V5.5 and the 10 ms rule | done |
| — | 08 | header comment, `source`, `date` | done |

### R5.4 SIM-C5 results [SIM `sim/rev5-wpc/cvk_powerup.cir`, `cases.py`; `out/summary.txt`]

Sheet 08 `cvk` group as drawn; 3V3_SUP ramped 0 → 3.3 V in 0.1 ms and 5 ms; U805 output forced high (to the rail)
below 1.65 V and for 30 µs after (also 300 µs); VREF_S up at once (pessimistic); C814 empty; the supervisor tap held at
one diode drop by the unpowered OPA388 until 3V3_SUP rises (the sheet's own R801 note assumes this clamp); read
threshold 0.8 V (also 1.6 V). Time = how long after 3V3_SUP is up (3.135 V) `CHILD_V_OK` last reads "OK"; the fast ramp
is the worst. No operating-point fallback in any of 33 runs; 25 °C printed back.

| Capacitor | nominal parts | HIGH corner (ceiling 1,262.7 V [CALC]) |
|---|---|---|
| 2 V above that unit's own ceiling | 10.4 ms | 10.4 ms |
| 10 V above | 8.0 ms | 8.0 ms |
| 1,270 V | 7.0 ms | 8.5 ms |
| 1,300 V | 5.6 ms | 6.0 ms |
| 1,600 V | 2.9 ms | 3.0 ms |
| 2,000 V | 2.1 ms | 2.1 ms |
| 2,140 V (top of the OVP band) | 1.9 ms | 2.0 ms |
| 1,300 / 2,140 V, no input clamp (the change order's assumption) | 3.2 / 0.8 ms (agrees with DA5's 3.3 / 0.9 ms [CALC]) | — |
| 1,200 V (below the ceiling: control) | reads OK throughout (correct) | — |

With the slow (5 ms) ramp the window is shorter (1.1–3.9 ms after "up" at 1,270–1,300 V; none at ≥ 1,600 V). The
power-on time (30 vs 300 µs) and the read threshold (0.8 vs 1.6 V) change nothing: the inputs set the window, not
the comparator. Close to the ceiling the window grows without limit (CVK_SNS approaches CVK_REF exponentially); the
extra energy there is < 1 %.

### R5.5 Problems found (most serious first)

1. **The power-up window is about twice the change order's figure** (C5-2: "≤ 3.3 ms at 1,300 V"). As drawn: ≤ 6.0 ms
   at 1,300 V, ≤ 2.0 ms at 2,140 V, ≤ 10.4 ms within 2 V of the unit's own ceiling [SIM]. Cause: the tap filter
   R801/C801 (1.5 ms) recovers from the input clamp before R820/C814 (1 ms) can follow. The safety argument still
   holds (start needs ≥ 32.6 ms of SW2a; no permit for 10 ms), so no part change. HARDWARE_DESIGN v0.5 §V5.5's table
   quotes the 3.3 / 0.9 ms figures and should be updated by the design authority.
2. **FW5-3's cross-check timing (for the firmware).** "Before the first permit, check `CHILD_V_OK` against the
   supervisor's own reading (high below 1,235 V, low above 1,268 V)" may see a stale "OK" up to 10.4 ms after 3V3_SUP is
   up when the capacitor is within ≈ 2 V of 1,268 V on a unit whose ceiling is at the top of its band. Done at
   exactly 10 ms it could flag a healthy unit. Proposal: make that comparison ≥ 15 ms after 3V3_SUP is up (or require
   a reading more than 10 V from 1,268 V before judging "low"). Not a hazard: the wrong direction only produces a
   false fault.
3. **TLV3012 / LMV761 / OPA388 on these sheets** were not re-checked for a similar data-sheet withdrawal (K-30, open,
   not in my rows). U703 (LMV761, sheet 07) is the only other comparator on my sheets.

### R5.6 Departures from the change order

| # | Row | Departure | Why |
|---|---|---|---|
| DEP-C5-1 | C5-2 | The U805 `Verify` and `cvk` note give the **simulated** window (≤ 6.0 ms at 1,300 V, ≤ 2.0 ms at 2,140 V, up to 10.4 ms within 2 V of the ceiling, after 3V3_SUP is up) instead of the ordered "≤ 3.3 ms at 1,300 V, 0.9 ms at 2,140 V" | the ordered figure leaves out the tap filter's recovery from the input clamp (R5.5 item 1). The rest of the ordered wording (power-on time, no maximum, why harmless, FW5-3) is kept |

### R5.7 Figures to change in system-figures.toml

| Key | Old | New | Source |
|---|---|---|---|
| (new, suggested) `timing.supervisor.child_v_ok_powerup_window` | — | **max 10.4 ms** after 3V3_SUP is up (capacitor ≥ 2 V above the unit's own ceiling; 6.0 ms at 1,300 V, 2.0 ms at 2,140 V) | SIM-C5 `sim/rev5-wpc/out/summary.txt` |

If the table holds FW5-3's wait as a figure, its minimum for the `CHILD_V_OK` comparison should be ≥ 15 ms (R5.5 item 2);
the 10 ms first-reset rule for `OVP_RST` (`ovp_first_reset_delay`) is unaffected.

### R5.8 Unverified items

- TLV9031 output during power-up: not specified (SNOSDA3H rev H, read 9 Dec 2026 from ti.com: the revision history says
  "Deleted Power-on Reset (POR) feature throughout"; P_ON 20 µs / 30 µs typical only).
- OPA388 input clamp to its supply when unpowered (assumed, as the R801 note already does); its forward drop sets the
  starting point of C801 (0.56 V in the model). Without the clamp the window is shorter (3.2 / 0.8 ms).
- ADR3425 start-up time (modelled as instant: pessimistic).
- Readers' logic-high threshold (0.8 V assumed, pessimistic; 1.6 V gives the same result).
- STM32 input leakage on PE12 (≤ 1 µA [EST], from DA5) for C5-1.

### R5.9 Temporary rule-check acceptances

None. `bash tools/build.sh`: 0 ERC errors, 0 unaccepted warnings, netlist round trip matches (sheets 07: 31 parts, 08:
42 parts, unchanged). `tools/xcheck.py`: nothing new for 07/08.

## Revision 0.4 (contract issue 4, change order `rev4-changes.md` WP-C C-1…C-6)

Applied 5 December 2026 against `docs/HARDWARE_DESIGN.md` v0.4, `contract.md` issue 4 and `system-figures.toml`
issue 1. Where this section disagrees with the revision 0.3 section or sections 1–9 below, this section wins.
Checks: `hardware/aed-main/sim/rev4-wpc/` — `bands4.py` [CALC], `ovp_latch4.cir`, `ovp_pulse4.cir`
(SIM-C1), `ovp_level4.cir` (SIM-C2), `cvk_gate.cir` (SIM-C3) [SIM, ngspice 42, hand-built models]; results in
`out/summary.txt`, plain-language summary in `notes.md` there. Sheet 06 is unchanged.

### R4.1 In plain language

- **The hardware over-voltage trip now ignores short electrical noise.** A small filter (87 millionths of a
  second) sits in front of the trip but outside the part that makes it "stick", so a real over-voltage still trips
  and latches at once, while a short blip no longer ends a rescue. Simulated at the worst combination (capacitor at
  the top of a normal adult charge, trip at the bottom of its range): a blip of 50 mV for 50 µs, or even 160 mV for
  50 µs, is ignored; without the filter a 100 mV blip of 2 µs tripped it. The trip itself sits at 2,104 V
  (2,066–2,140 V worst case), still below the capacitor's 2,200 V rating.
- **The weekly self-test now checks *where* the trip is, not only that it trips.** During the test a switch lowers
  the trip point, and the supervisor compares the voltage at which it fires with its own measurement. The change
  order asked for this at about 300 V. I found that at 300 V the test cannot tell a healthy unit from one with a
  slow leak that has pushed the real trip above 2,200 V: the comparator's own small offset already fills the test's
  tolerance. **I drew it at about 1,500 V instead** (one resistor value changed), to be run inside the weekly
  full-energy charge. There, every leak or drift that could push the real trip above 2,200 V is caught in the
  calculation. This needs a matching change in the firmware's test step (below).
- **New: the child delivery gate.** A second comparator on the supervisor's measurement says "below the child
  ceiling" up to 1,251 V (1,235–1,268 V worst case). In the child position the shock path cannot be enabled
  without it (sheet 09). Most failures of its parts make it say "not OK" (no child shock, seen at switch-on); five
  make it stick at "OK" and are found only by the weekly check. I added one high-value resistor (10 MΩ) so that a
  broken input resistor gives "not OK" rather than an unknown answer.
- **Sheet 07** has no circuit change, only two notes.

### R4.2 Changes applied (designators)

| Item | Sheet | Drawn | Status |
|---|---|---|---|
| C-1 | 08 | **R805** 100 k → **90.9 k** 0.1 % (TNPW060390K9BEEA), now `OVP_FIN`–`OVP_SENSE`; new **R817** 9.09 k 0.1 % (TNPW06039K09BEEA) `VCAPS_BUF`–`OVP_FIN`; new **C813** 10 nF C0G (C0603C103J5GACTU) `OVP_FIN`–GND | done |
| C-2 | 08 | **R812, D801 deleted** (and local net `OVP_TI`); new **R818** `OVP_REF`–`OVP_TS1`, **Q802** BSS138 (D `OVP_TS1`, S `OVP_TS2`, G `OVP_TEST`), **Q803** BSS138 (D `OVP_TS2`, S GND, G `OVP_TEST`); R813 kept | done, **R818 = 22.6 kΩ** 0.1 % (TNPW060322K6BEEA) instead of 1.50 kΩ: **DEP-C2** |
| C-3 | 08 | new **U805** TLV9031DBVR (IN+ `CVK_REF`, IN− `CVK_SNS`, OUT `CHILD_V_OK`); **R820** 10.0 k 0.1 % `VCAPS_BUF`–`CVK_SNS`; **C814** 100 nF C0G `CVK_SNS`–GND (Murata GRM21B5C1H104JA01L, 0805, `Verify`); **R821** 10.0 k `VREF_S`–`CVK_REF`; **R822** 10.0 k `CVK_REF`–GND; **R823** 4.99 M `CHILD_V_OK`–`CVK_REF`; **C815** 100 nF supply | done, plus **R824** 10 MΩ `CVK_SNS`–3V3_SUP: **DEP-C1** |
| C-4 | 08 | sheet notes: OVP 2,104 V nominal with 1:1,001.0, band, filter; new `OVP_TEST` meaning; `CHILD_V_OK`; stale "1:1,002" and "12 × 3.32 MΩ" texts corrected | done (OVP nominal is 2,104 V, not 2,105 V: R7 below) |
| C-5 | 07 | sheet notes: `LOWV_OK` also gates the real permit in a dry run | done |
| C-6 | 07 | note: main string stays HVCR2512 (owner question 4) | done |

New references on 08: R817, R818, R820–R824, C813–C815, Q802, Q803, U805 (R814–R816, R819 unused). New local nets:
`OVP_FIN`, `OVP_TS1`, `OVP_TS2`, `CVK_SNS`, `CVK_REF`; new global `CHILD_V_OK`.

### R4.3 Simulation and calculation results (one line each)

- **SIM-C1 latch** [SIM `ovp_latch4.cir`]: powers up untripped, cleared by the switch-on reset; trips at
  **2,103.9 V**; latched at 0 V (OVP_SENSE 1.61 V vs OVP_REF 1.051 V); cleared by an `OVP_RST` edge; with `OVP_RST`
  held high the level test still trips (1,502.9 V) and stays latched after `OVP_TEST` falls.
- **SIM-C1 pulses** [SIM `ovp_pulse4.cir`, smallest margin: capacitor 1,993.5 V, trip 2,065.8 V, 72.2 mV at
  VCAPS_BUF]: **50 mV × 50 µs: no trip; 100 mV × 50 µs (= 50 mV at OVP_SENSE): no trip** (rev 0.3 without filter:
  trips, even at 2 µs); largest rejected 160 mV × 50 µs, 100 mV × 100 µs, 1 V × 5 µs.
- **Real band** [CALC `bands4.py` part 1]: **2,065.8–2,140.0 V** (2,149 V top with 100 nA on OVP_SENSE);
  margin above the adult stop top 72.3 V (36.1 mV at OVP_SENSE); 60.1 V below 2,200 V.
- **SIM-C2 level test** [SIM `ovp_level4.cir` + CALC parts 2–4]: as drawn, test trip **1,503.2 V**, healthy
  reading band **1,486.2–1,520.8 V**; every single open/short of the listed parts either fails the test or leaves
  the real trip unchanged (table R4.5); no partial leak or drift that lifts the real trip above 2,200 V passes.
  As ordered (1.50 kΩ): healthy band 290.4–313.6 V, **not inside 302.5 ± 9 V**, and partial faults hidden (R4.4).
  FET off-leakage 0.2 / 0.5 / 1 µA lowers the real trip to 2,100.6 / 2,095.1 / 2,086.0 V (safe direction).
- **SIM-C3 child gate** [SIM `cvk_gate.cir`, CALC part 5]: falls at **1,251.3 V** nominal (−20, 25, 70 °C);
  worst corners **1,235.2–1,267.5 V** [SIM] / **1,235.0–1,267.6 V** [CALC]; hysteresis 3.3–3.5 V; fault
  directions in table R4.6.

### R4.4 Problems found (most serious first)

1. **BLOCKER in the change order as written (C-2 / FW-15 T-6), resolved on this sheet by DEP-C2, needs the
   firmware and documents to follow.** With R818 = 1.50 kΩ and the test at ≈ 300 V judged at 302.5 ± 9 V
   [CALC `bands4.py`, "AS ORDERED"]:
   - healthy units span **290.4–313.6 V** (comparator offset ±4.0 V, FET resistance +0…+4.8 V hot [EST], reading
     ±1.9 V, divider ±1.5 V): some healthy units would fail the weekly test;
   - faults that **raise the real trip above 2,200 V** at some healthy corner **and still pass** (searched over
     every corner): leak OVP_SENSE–GND **0.74–1.65 MΩ** (J-5's own fault class); leak OVP_FIN–GND (C813 leakage)
     **0.12–0.29 MΩ**; R805 +6…+12 %; R817 × 1.6…2.2; R806 −5…−12 %; **R808 +5…+12 %** (in the test R808 is
     shunted by R818, so the test hardly sees it); R807 −5.5…−7 %. Even the J-5 leak (1 MΩ, +5 %) is missed in a
     unit whose healthy result lies between about 292 and 298.5 V. Cause: a +2.8 % shift that takes the band top
     to 2,200 V moves a 300 V test by only 8.4 V, less than the healthy spread.
   - Every single **open or short** of R805, R806, R808, R817, R818, C813, Q802, Q803 *is* caught or harmless in
     both versions (table R4.5); the blocker is the partial faults.

   **Drawn instead (DEP-C2): R818 = 22.6 kΩ, test trip ≈ 1,503 V**, window 1,503.5 ± 17.4 V (healthy ±1.15 %).
   No partial fault in the search passes while lifting the real trip above 2,200 V; J-5 reads 1,578 V (+75 V).
   Intermediate values were checked: 3.57 kΩ (≈ 600 V) still hides leaks; 8.25 kΩ (≈ 1,000 V) still hides an
   R808 rise of 5.7–12 %. Consequences for other owners (not edited here):
   - **Firmware FW-15 T-6** becomes: during the weekly full-energy charge, with the **adult** stop selected and
     `CHG_TEST` **low**, raise `OVP_TEST` before charging; `OVP_TRIP` must rise when the supervisor's own
     lag-corrected reading is 1,503.5 ± 17.4 V (CHILD_V_OK's T-11 check at 1,251 V comes first in the same charge);
     then `OVP_TEST` low → still latched; capacitor dumped by the forced paths; `OVP_RST` edge when empty → clear.
     The separate low-voltage T-6 charge is no longer needed. A trip during this charge dumps ≈ 113 J through the
     discharge stacks (the same path as any over-voltage dump).
   - **Contract issue 4 §5.4** `OVP_TEST` row and §0 table ("trips at ≈ 302 V") and **HARDWARE_DESIGN §B14.5 T-6**
     need the new level and procedure; `system-figures` `ovp_test_trip` (below).
   - An `OVP_TEST` stuck high now stops every adult charge at ≈ 1,503 V (no adult shock, seen at the first
     charge; child charges, which stop at ≤ 1,168 V, are unaffected) instead of at ≈ 300 V.
2. **Reading lag must be corrected by the firmware in T-6 (and T-11).** The AD7171's sinc3 filter delays the
   reading by 1.5 conversions (12 ms at 125 Hz, AD7171 Rev. C "Filter, Data Rate, and Settling Time") plus the tap
   filter 1.5 ms. At 1,503 V the charge rises at 195–454 V/s [CALC, ∝ 1/V from 150–350 V/s at 1,950 V], so the raw
   reading trails by 2.6–6.1 V (at 300 V it would have been 13–31 V). The ±17.4 V window assumes the firmware
   times the `OVP_TRIP` edge and corrects with a constant-power or quadratic fit (residual ≤ 1.5 V allowed).
3. **Child gate band slightly outside the ordered 1,236–1,264 V**: 1,235.0–1,267.6 V [CALC], 1,235.2–1,267.5 V
   [SIM]. Cause: I used the same supervisor-string term as the OVP band (±0.675 %: 0.2 % + 0.225 % temperature +
   0.25 % life) where the change order used 0.51 %. Effects: the bottom is only 0.7 V above the top of the child
   firmware limit (1,234.3 V) — harmless ordering; the top allows 80.3 J at 100 µF (84.4 J at 105 µF) instead of
   79.9 J. Not changed; figure update below.
4. **Five single faults leave `CHILD_V_OK` stuck high (gate absent)**: R821 short, R822 open, R823 short (stuck
   in its power-up state), C814 short, U805 output stuck high; plus U804 follower output stuck at GND (which also
   blinds the OVP trip and the supervisor's reading, so the reading comparison finds it at the first charge). Each
   is found only by the weekly **T-11**. The gate is a second line (the firmware child limit 1,215 V in both
   controllers and both at-plan checks remain), so each of these is a latent fault needing a second one.
   **T-11's window 1,251 ± 26 V is wider than needed**: the healthy reading band is 1,243.4–1,259.1 V (string and
   reference cancel); a window of 1,251 ± 8 V would catch a gate up to 18 V higher than the ordered window allows.
   Proposed for FW-15 (not a figure I own).
5. **Switch-on reset timing.** A reset pulse 1 ms after 3V3_SUP comes up, with the capacitor charged, re-tripped
   in simulation because `OVP_REF` (9 k × 100 nF) was still rising. Firmware must send the switch-on `OVP_RST`
   edge ≥ 10 ms after 3V3_SUP is up (sheet note added). Also: the reset lasts only as long as the `OVP_RST` pulse
   when the pulse is shorter than 8–14 ms (its falling edge turns Q801 off): the ≥ 1 ms pulse is enough (simulated).
6. **OVP_SENSE itself is not filtered** (the filter is on OVP_FIN by design, so the latch stays clean). Pick-up
   directly onto the 48 kΩ OVP_SENSE trace still trips it: a layout requirement (short, guarded trace) is in the
   sheet note.
7. **The real band bottom is 5 V lower than rev 0.3** (2,065.8 V, not 2,071 V) because the Q802/Q803 off-state
   leakage estimate (≤ 0.2 µA hot, change order) pulls `OVP_REF` down; with the ratio 1:1,001.0 the nominal is
   2,104.4 V (the change order's 2,105 V and "77.5 V margin" become 72.3 V). Both are the safe direction. The
   BSS138 leakage at ≈ 1 V and 70 °C is not published (`Verify`).
8. **Latent, harmless alone:** C813 open (the filter is lost; the trip level is unchanged, so T-6 cannot see it);
   one of Q802/Q803 shorted (the other still blocks; both shorted is two faults and stops every adult charge).
9. **`system-figures.toml` `ovp_test_trip` cites "R807 + R816 221 kΩ"**, a circuit that is in neither the change
   order nor the sheet; superseded by the figure below.

### R4.5 OVP: every single open/short of the parts around the comparator [CALC `bands4.py` part 3; SIM `ovp_level4.cir`]

"Real" = where the over-voltage trip now acts (true volts); "test" = the supervisor's reading at the test trip. The
test fails if the reading is outside the window or if the test charge ends (adult stop ≥ 1,954.9 V; as ordered,
CHG_TEST stop ≥ 345.4 V) before a trip. "—" = no trip below 3,303 V (never). Values from the calculation; the
simulation agrees within 0.4 V on every row.

| Fault | Real trip | Test (as drawn) | Caught? (window 1,486–1,521 V) | Test (as ordered) | Caught? (293.5–311.5 V) | Real > 2,200 V and not caught? |
|---|---|---|---|---|---|---|
| none | 2,104.4 | 1,503.2 | — | 300.2 | — | — |
| R805 open | — (no trip) | — | yes (no trip) | — | yes | no |
| R805 short | 1,147.9 | 820.0 | yes | 163.7 | yes | no (lower: every adult charge trips) |
| R806 open | 1,052.3 | 751.6 | yes | 150.1 | yes | no (lower; does not latch) |
| R806 short | — (output tied to input: stuck at power-up state) | — | yes | — | yes | no |
| R808 open | — | — (stops at 1,955 V first; 2,565 V) | yes | 327.2 | yes | no |
| R808 short | trips at 0 V, cannot be reset | at once | yes (seen at once) | at once | yes | no |
| R817 open | — | — | yes | — | yes | no |
| R817 short | 2,008.8 | 1,434.9 | yes | 286.5 | yes | no (lower) |
| R818 open | 2,104.4 | — (2,104 V > stop) | yes | — | yes | no |
| R818 short | 2,104.4 | at once | yes | at once | yes | no |
| C813 open | 2,104.4 | 1,503.2 | no (latent: filter lost) | 300.2 | no | no (trip unchanged) |
| C813 short | — | — | yes | — | yes | no |
| Q802 or Q803 open | 2,104.4 | — (2,104 V > stop) | yes | — | yes | no |
| Q802 or Q803 short (D–S) | 2,104.4 | 1,503.2 | no (latent) | 299.8 | no | no (trip unchanged) |
| Q802 gate–drain short | 1,503 (R818 on the driven-low `OVP_TEST`) | — | seen at the first adult charge | 299.5 | seen at once | no (lower) |
| Q802 G–S, Q803 G–S or G–D short | 2,104.4 | — (Q802 cannot turn on) | yes | — | yes | no |
| J-5 leak 1 MΩ (partial) | 2,209.6 | 1,578.4 | yes | 315.2 | **only in some units** (R4.4) | as ordered: yes in some units |

No single open or short raises the real trip above 2,200 V without being caught. The partial-fault search is in
R4.4 item 1.

### R4.6 `CHILD_V_OK`: fail direction of every single fault [SIM `cvk_gate.cir` part B, 25 °C]

High = "capacitor below the child ceiling" (the permit may close in CHILD). Want: high at 500 V, low at 2,000 V.

| Fault | At 500 V | At 2,000 V | Direction | Found by |
|---|---|---|---|---|
| R820 open | low | low | not OK (safe) — **because of R824 (DEP-C1)**; without it the input floats | switch-on (must read high with the capacitor empty) |
| R820 short | high | low | no effect (no filter) | — |
| R821 open | low | low | not OK (safe) | switch-on |
| R821 short | high | **high** | **stuck OK** (ceiling 2,502 V) | T-11 weekly |
| R822 open | high | **high** | **stuck OK** | T-11 |
| R822 short | low | low | not OK (safe) | switch-on |
| R823 open | high | low | no hysteresis (no effect on the level) | — |
| R823 short | high | **high** | **stuck in its power-up state** (high here) | T-11 |
| R824 open | high | low | trip +2 V | — |
| R824 short | low | low | not OK (safe) | switch-on |
| C814 open | high | low | no filter | — |
| C814 short | high | **high** | **stuck OK** | T-11 |
| C814 leak 1 MΩ (partial) | high | low | ceiling +12 V | T-11 (window) |
| VREF_S lost | low | low | not OK (safe; OVP also trips) | switch-on |
| U805 unpowered / dead low | low | low | not OK (safe) | switch-on |
| U805 output stuck high | high | **high** | **stuck OK** (by reasoning) | T-11 |
| U804 output open (dead) | low | low | not OK (R802 pulls VCAPS_BUF up) | switch-on |
| U804 output stuck at GND | high | **high** | **stuck OK**; also OVP never trips and the supervisor reads 0 | reading comparison at the first charge; T-11 |

### R4.7 Departures from the change order

| # | Departure | Why |
|---|---|---|
| **DEP-C2** | **R818 22.6 kΩ (test trip ≈ 1,503 V) instead of 1.50 kΩ (≈ 300 V)**; the test belongs in the weekly full-energy charge with the adult stop, not in a separate `CHG_TEST` charge; window 1,503.5 ± 17.4 V instead of 302.5 ± 9 V | the ordered test cannot hold healthy units inside its window and misses partial faults that push the real trip above 2,200 V (R4.4 item 1). Everything else of C-2 (two series FETs, R813, removal of R812/D801) is as ordered |
| **DEP-C1** | **R824 10 MΩ** `CVK_SNS`–3V3_SUP added (not in C-3) | contract R10 / the change order's own rule "every new internal node gets a default resistor to its blocking state": without it an open R820 leaves `CVK_SNS` floating on C814, and `CHILD_V_OK` could read "OK" at any voltage. It shifts the trip by −2.0 V, which centres the rising trip at 1,251 V (the change order's 1,251 V ignored the +2 V of hysteresis) |
| DEP-C3 | No default resistor on `OVP_TS1`, `OVP_TS2` | a resistor from either node to GND would bypass one of the two series switches, so one shorted FET would then lower the real threshold — the thing the two-FET arrangement exists to prevent. Both nodes are held by R818 / the FETs; their state is set by the gates (R813 default) |
| — | OVP nominal **2,104 V**, not 2,105 V | ratio 1:1,001.0 × 2 × 1.05121 V × 1.9999/2 = 2,104.4 V (the change order rounded) |
| — | Filter τ **87 µs**, not "≈ 83 µs" | the Thevenin resistance at OVP_FIN is R817 ∥ (R805 + R806) = 8.68 kΩ (the comparator input carries no current) |
| — | C814 part number chosen (Murata GRM21B5C1H104JA01L, 0805) | the change order gave none; I did not confirm a 0603 C0G 100 nF part, so an 0805 one is drawn (`Verify`) |

### R4.8 Figures to change in `system-figures.toml` (not edited here, for the integrator)

| Key | Old | New | Source |
|---|---|---|---|
| `[limits] ovp_latch` | min 2,071.0, nom 2,105.0, max 2,141.0 | **min 2,065.8, nom 2,104.4, max 2,140.0** | `sim/rev4-wpc/bands4.py` part 1 (sheet 08 rev 0.4 as drawn, incl. Q802/Q803 off-leak ≤ 0.2 µA EST); SIM 2,103.9 V nominal |
| `[limits] ovp_test_trip` (a reading) | min 295.5, nom 302.5, max 309.5; source "R807 + R816 221 kΩ" | **min 1,486.2, nom 1,503.5, max 1,520.8** (supervisor's own lag-corrected reading); source: R818 22.6 kΩ through Q802/Q803, DEP-C2 | `bands4.py` "AS DRAWN" part 2 |
| `[limits] child_delivery_gate` | min 1,236.0, nom 1,250.0, max 1,264.0 | **min 1,235.0, nom 1,251.3, max 1,267.6** (rising capacitor; release 3.3 V lower) | `bands4.py` part 5; SIM 1,235.2–1,267.5 V (`cvk_gate.cir`) |
| (new) `[limits] child_delivery_gate_t11_reading` | — | **min 1,243.4, nom 1,251.3, max 1,259.1** | `bands4.py` part 5 (T-11, own reading) |
| (new) `[limits] ovp_filter_tau` | — | **nom 87 us** | R817 ∥ (R805 + R806) × C813 |

The contract issue 4 text "input filtered (≈ 85 µs)" is consistent within rounding; "trips at ≈ 302 V" (§0, §5.4
`OVP_TEST`) needs DEP-C2's 1,503 V.

### R4.9 Unverified items (`Verify` fields on the parts)

- BSS138 (Q802, Q803): RDS(on) at VGS 3.2–3.4 V (onsemi BSS138/D specifies only 4.5 V and 10 V: ≤ 6.0 Ω /
  ≤ 3.5 Ω at 25 °C, ≤ 5.8 Ω at 10 V/125 °C; read 5 Dec 2026); ≤ 14 Ω each hot assumed. Off-state leakage at
  VDS ≈ 1 V, 70 °C (datasheet: ≤ 100 nA at 30 V/25 °C, ≤ 5 µA at 50 V/125 °C); ≤ 0.2 µA for the pair assumed.
- TNPW0603 ordering codes for 90.9 k, 9.09 k, 22.6 k, 10.0 k (E192 values; codes composed, not looked up).
- C814 Murata GRM21B5C1H104JA01L: part and datasheet URL not opened.
- AD7171 offset (±200 µV), full-scale error (±0.015 %), noise and gain drift are **typical only** (Rev. C Table 2,
  read 5 Dec 2026 from a third-party copy); the sinc3 settling (3 conversions, 24 ms) is stated there.
- TLV9031 output state during power-up (no power-on reset in SNOSDA3H rev. H) — U803 and U805.
- Healthy Q801 leakage on OVP_SENSE ≤ 10 nA at ≤ 1.1 V, 70 °C [EST].
- Supervisor string ±0.675 % over temperature and life (0.25 % life drift assumed, as in revision 0.3).
- The charge rate near 1,500 V (195–454 V/s) is scaled from `rate_full_charge` assuming constant power [CALC].

### R4.10 Temporary rule-check acceptances

None added. `bash tools/build.sh` reports 0 errors and no unaccepted warnings for sheets 07 and 08 (sheet 08: 42
parts). `tools/xcheck.py` lists `CHILD_V_OK` as a single-sheet net until WP-B (05) and WP-D (09) draw their ends;
that is expected and needs no acceptance. The generator's integration unit test failed twice on the shared cache
directory (another agent building at the same time: "Schematic file does not exist", "Failed to load schematic");
it passed when run again alone (3 tests OK), and the sheet build (`python3 -m tools.schgen.build`) passed with exit code 0.

## Revision 0.3 (contract issue 3, change order `rev3-changes.md` WP-C C-1…C-7)

Applied 27 November 2026 against `docs/HARDWARE_DESIGN.md` v0.3 and `contract.md` issue 3. Sections 1–9 below
describe the issue-2 capture; where they disagree with this section (notably §1 and §3.4 on the over-voltage
comparator, and contract issue C-3), this section wins. Checks: `hardware/aed-main/sim/rev3-wpc/` —
`ovp_band.py` (calculation) and `ovp_latch.cir` (ngspice, hand-built models; **simulated**, nothing measured).

### R3.1 In plain language

- **The main measurement now notices a broken wire.** A very large resistor (1,000 MΩ) gently pulls the main
  controller's capacitor-voltage input up toward its 2.5 V reference. If the wire from the high-voltage board
  breaks, the reading climbs within about a quarter of a second and the "capacitor is below 60 V" signal drops,
  so the low-voltage self-test is refused. With the wire intact it adds a fixed error of well under one volt,
  which the factory calibration removes.
- **The hardware over-voltage trip now latches and sits lower.** It trips at about 2,107 V (worst case
  2,071–2,141 V over −20 to +70 °C), which is above any normal charge (top 2,008.6 V) and below the
  capacitor's 2,200 V rating. Once tripped it stays tripped, holding both discharge paths open until the
  capacitor is empty, until the supervisor sends a reset *pulse* (a reset wire stuck "on" cannot keep it
  disarmed) or its supply is lost.
- **The supervisor can test it every day.** A test wire pushes a fake "over-voltage" into the measurement while
  the capacitor is empty; the trip must fire, stay latched after the test wire is released, and clear on a reset.
- **One change from the change order.** The change order fed that fake signal in *after* the resistor that
  carries the real signal to the trip circuit. If that resistor broke open, the real trip would be dead but the
  daily test would still pass. I feed the test in one step earlier (at the input of the measurement amplifier),
  so the test now goes through the same path as a real over-voltage. Simulated both ways; see R3.5.
- **One weakness I could not close inside these sheets:** a partly-failed reset transistor (or dirt on the board)
  that leaks a little current away from the trip input raises the trip point without making the daily test fail.
  The firmware over-voltage limit still covers it, but it is a hidden fault. The design authority should decide
  how to test for it (R3.6, problem P-2).

### R3.2 Changes applied (designators)

| # | Sheet | Done | Notes |
|---|---|---|---|
| C-1 | 07 | **R718** 1 GΩ 1 %, 1206, Vishay CRHV1206AF1G00FKE5, `VREF_M` → `VCAPM_IN` | as ordered |
| C-2 | 08 | **R805** 36.5 k → **100 k** 0.1 % (TNPW0603100KBEEA); **R806** 100 k unchanged; **R807** 9.09 k → **21.5 k** 0.1 % (TNPW060321K5BEEA); **R808** 15.6 k unchanged | as ordered |
| C-3 | 08 | **C812** 100 nF X7R (`OVP_RST`–`OVP_RG`), **R809** 100 k (`OVP_RG`–GND), **Q801** BSS138 (G `OVP_RG`, S GND, D `OVP_RSD`), **R810** 1 k (`OVP_RSD`–`OVP_SENSE`), **R811** 100 k (`OVP_RST`–GND) | as ordered |
| C-4 | 08 | **R813** 100 k (`OVP_TEST`–GND); **R812 4.7 k** (`OVP_TEST`–`OVP_TI`); **D801** BAS116LT1G (A `OVP_TI`, K **`VCAPS_IN`**) | **departure**: injection node `VCAPS_IN` instead of `OVP_SENSE`, R812 4.7 k instead of 22 k (R3.5) |
| C-5 | 08 | sheet comment, group notes and part descriptions rewritten: release only by an `OVP_RST` edge or `3V3_SUP` loss; the 2,160 V / "releases near 1,000 V" text removed | |
| C-6 | 06 | nothing to change: sheet 06 has used only `3V3_AON`, `5V0_SYS` and `GND` since its issue-2 capture; contract §4 already lists 06 off `3V3_MAIN` | |
| C-7 | 07 | no change (HVCR2512 string stays; owner question 4) | |

New global nets on 08: `OVP_RST`, `OVP_TEST` (contract §5.4 names, active high, default resistors R811, R813).
New local nets: `OVP_RG`, `OVP_RSD`, `OVP_TI`. Part counts: 06 44, 07 31 (+1), 08 31 (+8). D801 uses WP-D's
symbol `aed_logic:BAS116LT1G` (library rule: defined once; not duplicated in `aed_uisense`). Symbol library
`aed_uisense.toml` unchanged (Q801 is the stock `Transistor_FET:BSS138`, pins 1 G / 2 S / 3 D as onsemi CASE 318).

### R3.3 Arithmetic

**R718 (07).** Open tap: C701 10 nF charges from VREF_M through 1 GΩ, τ = 10 s; `LOWV_OK` falls at 54.7 mV
(§3.3): t = 10 s × ln(2.5 / (2.5 − 0.0547)) = **0.22 s** [CALC] (LR §5.2 simulated 0.16–0.37 s over the
comparator band). Intact wire: 2.5 nA × (R701 100 k + 50.3 k tap source on 11) = **+0.38 mV = +0.38 V** of
reading at 0 V, +0.08 V at 1,950 V [CALC]; LR §5.2's simulation gives +0.22 / −0.07 V with its own bias-current
assumption — both are a fixed offset/gain term removed by calibration. Voltage across R718 ≤ 2.5 V (rating
1,500 V); TCR 100 ppm/K × 45 K changes the offset by < 0.002 V. Failures: R718 open = issue-2 behaviour (open tap
not detected; latent); R718 short = reading 2,500 V, refused (detected).

**Over-voltage threshold (08).** OVP_REF = 2.5 V × 15.6 k / (21.5 k + 15.6 k) = **1.05121 V**. Output low
before the trip, Rin = Rf: trip at VCAPS_BUF = 2 × 1.05121 = 2.10243 V → × 1,002.0 = **2,106.6 V** nominal.
Latched: with `OVP_TRIP` = VOH, OVP_SENSE = (VCAPS_BUF + VOH)/2 ≥ VOH/2 = 1.6 V > 1.05 V for any tap ≥ 0 V; VOH
need only exceed 2 × 1.0512 + 2 mV = 2.105 V.

**Trip band, worst case, −20…+70 °C** (`ovp_band.py`; every term at its limit at once; 200,000-sample uniform Monte
Carlo alongside):

| Term | Assumption and source | Effect on trip |
|---|---|---:|
| ADR3425 | 0.1 % initial + 8 ppm/K × 45 K + life 500 ppm **assumed** (30 ppm/1000 h at 50 °C stated) + 70 ppm hysteresis (Rev. B, issue-2 notes) | ±4.1 V |
| R807, R808 | TNPW 0.1 % + 25 ppm/K × 45 K + 0.05 % life **assumed**, each independent | ±3.2 V each |
| R805, R806 | same | ±2.8 V each |
| TLV9031 Vos | ±2 mV, −40…125 °C (SNOSDA3H §5.7) | ±4.0 V |
| TLV9031 VOL feeding R806 | ≤ 1 mV at ≤ 20 µA [EST from 175 mV at 4 mA] | −1.0 V |
| Leakage on OVP_SENSE | Q801 off-state ≤ 100 nA [EST; datasheet: 100 nA at 30 V, 25 °C] + TLV9031 IB 5 pA typ | 0 … +10.0 V |
| Follower | OPA388 Vos + IB × source (issue-2 §4) | ±0.1 V |
| Supervisor string ratio | 0.2 % + 0.225 % temperature + 0.25 % life (CS Q4) | ±14.2 V |
| **Band** | without / with the 100 nA leakage estimate | **2,071.5 – 2,141.1 V / 2,071.5 – 2,151.3 V** |
| Monte Carlo (with leakage) | 0.1 % … 99.9 % | 2,085 – 2,137 V |

Checks against the design (§B4.4): bottom **62.9 V above** the top of a normal adult charge (2,008.6 V) — no
hardware layer stops a normal charge; top **58.9 V below** the 2,200 V rating (48.7 V with the leakage estimate)
— confirmed. The change order's 2,073–2,142 V agrees within 2 V. Note the band **overlaps** the firmware limit L1
(2,043–2,098 V): on some units the latch, not the firmware, acts first (harmless: both dump; a latched trip then
needs an `OVP_RST`). Sheet-08 parts alone: trip at VCAPS_BUF 2.0815–2.1326 V.

**Reset.** Gate pulse 3.3 V decaying with 100 k × 100 nF = 10 ms; Q801 on for 10 ms × ln(3.3 / VGS(th)) =
7.9–14 ms (VGS(th) 0.8–1.5 V at 1 mA, BSS138/D Rev. 7); OVP_SENSE during reset = 3.22 V × 1 k / 101 k = 32 mV
< 1.05 V. A stuck-high line: gate below 0.8 V after 14 ms, so it cannot hold the latch clear. Falling edge:
gate ≈ −3.3 V (VGS ±20 V).

**Test (as drawn).** OVP_TEST high: VCAPS_IN = (V_OH − VF) × 149.8 k / 154.5 k. With 3V3_SUP 3.2–3.4 V
[UNVERIFIED, WP-A] and VF 0.45–0.70 V at 15–20 µA [EST]: **2.42–2.86 V**; even at the datasheet's VF ceiling
(0.90 V, which is specified at 1 mA) and 3.2 V: 2.23 V — above the sheet-08 band top 2.133 V. Rise time
(4.7 k ∥ 149.8 k) × 10 nF = 46 µs (T-6 wants ≤ 1 ms). Test low: D801 reverse-biased by ≤ 2.2 V; leakage
≤ 5 nA (25 °C, 75 V) × 150 k = 0.75 mV = **0.75 V** of supervisor reading; at the 150 °C ceiling (80 nA) 12 V,
which would still leave the supervisor chain inside D-28 at 1,950 V (13.0 + 12 = 25 V of 26.5 V) [CALC].

### R3.4 Datasheets consulted

| Part | Document | Opened? |
|---|---|---|
| BAS116LT1G (D801) | onsemi BAS116LT1/D **Rev. 14, Oct 2026**: pin 1 anode, 3 cathode, 2 NC (CASE 318 style 8); VR 75 V; IR ≤ 5 nA (75 V, 25 °C), ≤ 80 nA (150 °C); VF ≤ 0.90 V at 1 mA | yes, onsemi.com |
| BSS138 (Q801) | onsemi BSS138/D **Rev. 7, Apr 2024**: pins 1 G, 2 S, 3 D; VGS(th) 0.8–1.5 V (1 mA), −2 mV/K; VGSS ±20 V; IDSS ≤ 0.5 µA (50 V), ≤ 100 nA (30 V), ≤ 5 µA (50 V, 125 °C) | yes, onsemi.com |
| CRHV1206 (R718) | Vishay CRHV, document 68002, **revision 12-Nov-2024** (the change order cites 18-Apr-17): 1206 1,500 V; 2 M–1 G at 1–20 %; TCR 100 ppm/K "reference only"; global ordering-code key | yes, vishay.com |
| TLV9031 (U803) | TI SNOSDA3H, **Nov 2025**: Vos ±2 mV (−40…125 °C), IB 5 pA typ, **no internal hysteresis**, VOL/VOH ≤ 175 mV at 4 mA; **rev. H deleted the power-on-reset feature** | yes, ti.com |
| ADR3425, OPA388, TNPW, CRCW, KEMET X7R | as issue-2 notes (§2) | not re-opened |
| 3V3_SUP tolerance, MCXA153 VOH | — | **unverified** |

### R3.5 Part-failure table (latch, reset, test; one failure at a time)

"Detected by T-6" means the self-test step of design §B14.5 fails. Simulated cases (`ovp_latch.cir`) are marked
[SIM]; the rest [CALC]. "Change order" = injection at OVP_SENSE through 22 k.

| Part, failure | What it does (as drawn) | Hides a trip / holds the limit off? | Change order arrangement |
|---|---|---|---|
| R805 open | real tap cannot reach the comparator | limit lost, **detected by T-6** (injection now passes through R805) [SIM] | **hidden**: test trips and latches, real trip never [SIM] |
| R805 short | node follows the buffer: trips at ≈ 1,054 V, cannot latch | no; every charge dumped, T-6 "held" step fails | same |
| R806 open | no latch; trips at ≈ 1,054 V | no (fail-safe, detected) | same |
| R806 short | output low holds OVP_SENSE low | limit lost, detected by T-6 | same |
| R807 open / R808 short / C810 short | OVP_REF ≈ 0: trips at any charge | no (fail-safe) | same |
| R807 short / R808 open | OVP_REF 2.5 V: trip at tap 5 V, never | limit lost, detected by T-6 (test reaches ≤ 2.86 V) | same (test reaches 1.88 V) |
| U803 output stuck low / high | no trip / permanent trip | low: detected by T-6; high: fail-safe | same |
| U804 or R801/C801 fault | reading wrong | detected by main-vs-supervisor comparison (issue 2) | same |
| Q801 drain–source short | OVP_SENSE held at ≈ 0 | limit lost, **detected by T-6** [SIM] | same |
| **Q801 partial leak (e.g. 1 MΩ D–S), or board contamination on OVP_SENSE** | trip raised by 1.05 V × 100 k / R_leak: 1 MΩ → **2,211 V** [SIM] | **hidden: T-6 passes** [SIM]; anything above ≈ 100 kΩ passes the "held" step | **same, hidden** [SIM] |
| Q801 gate–source short, R809 short, R810 open, C812 open | reset impossible | no; latch stays set → no charge, detected by T-6 reset step [SIM C812 open] | same |
| Q801 gate–drain short | diode-connected FET + 101 k on OVP_SENSE: trip ≥ 3.1 V tap | limit lost; detected by T-6 (test reaches ≤ 2.86 V) [CALC] | **may pass T-6** (strong injection, hold step marginal) |
| C812 short or R809 open | reset becomes level-sensitive | latent (needs a stuck-high `OVP_RST` too); **detected only if T-6 holds `OVP_RST` high ≥ 50 ms before raising `OVP_TEST`** [SIM C812 short] | same |
| R811 open | `OVP_RST` floats while the supervisor pin is high-impedance | latent; a stray edge only resets (re-trips if still over-voltage) | same |
| D801 short | VCAPS_IN loaded by 4.7 k: reading ≈ 3 % of true, no real trip | limit lost, **detected at once** by main-vs-supervisor comparison [SIM] | detected by T-6 "held" step when `OVP_TEST` is driven low [SIM] |
| D801 open, R812 open, R813 short | no injection | no; T-6 fails (false alarm, safe) | same |
| R812 short | stronger injection | latent, harmless | same |
| R813 open | `OVP_TEST` floats when the supervisor pin is high-impedance | spurious trip at worst (fail-safe) | same |
| D801 reverse leakage grown | supervisor reading error | detected by comparison if large | trip raised (leak on OVP_SENSE), hidden |

Result: as drawn, **no single open or short** in the latch/reset/test arrangement hides a trip or holds the
limit off undetected. A **resistive partial failure** to GND on OVP_SENSE (P-2) is not caught by T-6 in either
arrangement.

### R3.6 Problems with the change order (for the design authority)

- **P-1 (C-4 test node).** Injecting at OVP_SENSE leaves R805 open hidden (and, less likely, Q801 gate–drain
  short) [SIM]. Implemented the closest correct circuit inside sheet 08: inject at `VCAPS_IN` through 4.7 k + D801.
  Net names and levels of `OVP_TEST` unchanged (high = inject a trip). Documents to update: contract §5.4
  `OVP_TEST` row ("through a BAS116 and 22 kΩ" into `OVP_SENSE`), design §B14.5 T-6. **Firmware consequences:**
  during T-6 the supervisor's own reading goes to full scale, so T-6 must suspend the main-vs-supervisor
  comparison and the supervisor's firmware over-voltage response (holds are forced anyway); the reading also
  proves the injection reached the chain.
- **P-2 (hidden partial leak, both arrangements).** A leak R from OVP_SENSE to GND raises the trip by
  1.05 V × 100 k / R and passes T-6 for R ≳ 100 kΩ (up to ≈ +1,000 V); 1 MΩ → 2,211 V [SIM]. Covered only by
  L1 firmware (≤ 2,098 V) and L3 (≤ 2,316 V). Options: a quantitative test that ramps the injection while the
  supervisor ADC reads it (needs a controlled ramp, e.g. a slow RC on the injection) and checks the trip level; a
  second, independent comparator; or accept as a latent two-layer fault. Within-spec Q801 leakage is also the
  largest unverified term in the band (+10 V per 100 nA).
- **P-3 (T-6 order).** Propose: raise `OVP_RST` and hold it ≥ 50 ms, then raise `OVP_TEST` with `OVP_RST` still
  high (must trip), lower `OVP_TEST` (must stay latched), lower then pulse `OVP_RST` (must clear). This proves
  the reset is edge-only (catches C812 short / R809 open) [SIM].
- **P-4 (power-up).** TLV9031 SNOSDA3H rev. H deleted the power-on reset; the latch may power up set (safe
  direction). Firmware should pulse `OVP_RST` at switch-on once both readings are < 50 V.
- **P-5 (diode drop).** The change order's 0.6 V for the BAS116 is not a datasheet figure (only ≤ 0.90 V at
  1 mA is); the margins above use both.
- **P-6 (string ratio).** Sheet 11 now draws the supervisor string as 20 × 1.99 MΩ + 2 × 79.6 kΩ = 1:1,001.0
  (WP-F departure note) while contract §5.6 and this sheet use 1:1,002.0; at 1:1,001.0 the nominal trip is
  2,104.5 V (−2 V). Not changed here; integrator to settle the constant.
- **P-7 (noise).** OVP_SENSE is a 50 kΩ node with no filter capacitor; a fast disturbance can now latch (a
  nuisance trip empties the capacitor and needs a reset — no shock until then). Not changed; worth a layout and
  immunity review, and possibly a small capacitor (it would slow T-6 and the reset only microseconds).

### R3.7 Still needs simulation or measurement

- TLV9031 with the maker's model: output during 3V3_SUP ramp; behaviour on a slow ramp at the trip point.
- Q801 off-state leakage at VDS 1–3 V, −20…+70 °C (sets +0…10 V or more of the band).
- BAS116 VF at 15–20 µA and IR at 2 V over temperature; MCXA153 output high level; 3V3_SUP tolerance.
- The P-2 partial-leak case with a real test procedure; ESD/noise immunity of OVP_SENSE (P-7).
- R718 offset with real bias currents (LR +0.22 V vs hand +0.38 V).
- Build check: `bash tools/build.sh` BUILD OK (724 nets, 3,688 pin connections round-trip); `tools/xcheck.py`
  lists `OVP_RST` and `OVP_TEST` as single-sheet nets — expected until WP-B draws them on sheet 05.

## 1. What is on each sheet (plain language)

**06_ui — user interface.** The small reflective "memory" display (Sharp LS013B7DH05) runs from the always-on
supply, so whatever it last showed ("READY" or "NOT READY") stays visible when the device is off; a 1-per-second
tick from the always-on clock keeps the liquid crystal healthy. The main controller can blank it through a tiny
always-on inverter; if the main controller is off, the inverter's input is pulled low and the display stays **on**.
A digital audio amplifier (MAX98357A) drives a 28 mm speaker for voice prompts and the compression beat; it runs
from the 5 V supply and is off by default. The cancel button is two separate sealed switches under one cap: one
wire goes only to the main controller, the other only to the supervisor; they share nothing but ground. The
adult/child slide switch has two poles: one tells the main controller the position, the other — closed only in
CHILD — feeds 5 V to the charger's child voltage ceiling, so any broken wire or a switch caught between positions
leaves the higher (adult) ceiling in place, as decision D-60 requires. The power button goes to the always-on wake
logic. Every switch line has an ESD clamp and a small resistor–capacitor filter.

**07_sense_main — the main controller's capacitor-voltage measurement.** The scaled-down capacitor voltage from
the high-voltage board (1/998.5 of the real voltage) comes in through a 100 kΩ resistor, is buffered by a precision
amplifier and measured by a 24-bit converter (TI ADS1220) against a 2.5 V reference (TI REF3425). The same
converter reads the two bridge outputs (to find a shorted switch or a stuck test relay) and the capacitor's own
temperature sensor. A precision comparator produces `LOWV_OK`, which is high only while the capacitor is below
about 55 V; the interlock uses it to allow the low-voltage self-test (D-61). Everything on this sheet runs from the
main controller's supply.

**08_sense_sup — the supervisor's independent measurement and the hardware over-voltage trip.** A second,
different chain — different resistor string (on sheet 11), different converter maker (Analog Devices AD7171),
different reference maker (Analog Devices ADR3425), a different amplifier family and a different comparator — on
the supervisor's own supply. Its comparator raises `OVP_TRIP` at about 2,160 V; that lights the optocouplers on
sheet 11 which force both discharge paths on, and it keeps them on until the capacitor has fallen to about
1,000 V. No part, supply, reference or clock is shared with sheet 07.

## 2. Parts list (WP-C)

Datasheets were read on 27 November 2026. analog.com, st.com, microchip.com, mouser.com and ckswitches.com refused
or timed out for automated access from this machine; the copy actually read is named.

| Ref | Part | Maker | Datasheet (URL as in the pin table) — copy actually read |
|---|---|---|---|
| U601 | LS013B7DH05 memory LCD (footprint: Hirose FH12-10S-0.5SH 10-way FPC) | Sharp | Sharp spec LD-26912A (10 Sep 2014), read at https://cdn.eicom.ru/media/PDF/6421265.pdf |
| U602 | MAX98357AETE+T | Analog Devices (Maxim) | https://www.analog.com/media/en/technical-documentation/data-sheets/MAX98357A-MAX98357B.pdf — read copy 19-6779 Rev 13 (7/19) at https://www.makerguides.com/wp-content/uploads/2026/01/Datasheet_MAX98357A.pdf |
| U603 | SN74AUP1G04DBVR | TI | https://www.ti.com/lit/ds/symlink/sn74aup1g04.pdf (SCES571K) |
| LS601 | AS02808MR-R 28 mm 8 Ω speaker | PUI Audio | https://api.puiaudio.com/filename/AS02808MR-R.pdf (rev D, 17 Jul 2025) |
| SW601, SW602, SW603 | KSC643J LFS sealed tactile, gold, J-lead | C&K | https://www.ckswitches.com/media/1972/ksc6.pdf — read "KSC Series Sealed Tact Switch" at mm.digikey.com (silver column only legible) |
| SW604 | JS202011JCQN DPDT slide | C&K | https://www.ckswitches.com/media/1422/js.pdf — read 29 Jun 2016 JS sheet at cdn.hackaday.io |
| D601–D605 | TPD1E10B06DPYR | TI | https://www.ti.com/lit/ds/symlink/tpd1e10b06.pdf (SLLSEB1G) |
| U701 | ADS1220IPWR | TI | https://www.ti.com/lit/ds/symlink/ads1220.pdf (SBAS501D, May 2026) |
| U702 | REF3425IDBVR | TI | https://www.ti.com/lit/pdf/SBAS804 (SBAS804G, Apr 2026) |
| U703 | LMV761MF/NOPB | TI | https://www.ti.com/lit/ds/symlink/lmv761.pdf (SNOS998I) |
| U704 | OPA333AIDBVR | TI | https://www.ti.com/lit/ds/symlink/opa333.pdf (SBOS351E) |
| U801 | AD7171BCPZ-REEL7 | Analog Devices | https://www.analog.com/media/en/technical-documentation/data-sheets/AD7171.pdf — read Rev. C at https://cdn.eicom.ru/media/PDF/448041.pdf |
| U802 | ADR3425ARJZ-R7 | Analog Devices | ADR3412/…/ADR3450 data sheet — read **Rev. B** at https://nonprod.docs.rs-online.com/1656/0900766b812d4deb.pdf (later revisions not checked) |
| U803 | TLV9031DBVR | TI | https://www.ti.com/lit/ds/symlink/tlv9031.pdf (SNOSDA3H, Nov 2025) |
| U804 | OPA388IDBVR | TI | https://www.ti.com/lit/ds/symlink/opa388.pdf (SBOS777D) |
| R, C | 0.1 % thin film (Panasonic ERA-3AE on 07, Vishay TNPW on 08), 1 % thick film (Yageo RC0603 on 06/07, Vishay CRCW on 08), C0G/X7R ceramics (Murata on 06/07, KEMET on 08) | — | maker series pages as in the pin tables; values only, not individually re-read |

Totals: **97 parts** (06: 44, 07: 30, 08: 23); **67 distinct nets** (per sheet 06: 35, 07: 21, 08: 13, GND
counted on each): **30 inter-sheet signals** (15 + 10 + 5), 7 rails (GND, 3V3_AON, 5V0_SYS, 3V3_MAIN, VREF_M,
3V3_SUP, VREF_S) and 30 local nets; **263 pin connections**, all matched by the netlist round trip. Custom symbols:
8 (`aed_uisense`).

## 3. Arithmetic for every chosen value

All [CALC]; the script that produced the bands is reproduced in the formulas below.

### 3.1 Divider ratios (strings on sheet 11, contract §8)
- Main: 40.3 kΩ / (40.2 MΩ + 40.3 kΩ) = **1/998.5**; tap source resistance 40.26 kΩ + 10 kΩ clamp resistor = 50.3 kΩ.
- Supervisor: 39.8 kΩ / (39.84 MΩ + 39.8 kΩ) = **1/1,002.0**; source 49.8 kΩ.

### 3.2 Input networks
- R701, R801 = 100 kΩ (rule R7). Worst unpowered injection: 3.6 V clamp / 110 kΩ = 33 µA (OPA333 limit ±1 mA;
  OPA388 ±10 mA). R × C = 100 k × 10 nF = 1 ms (−3 dB 159 Hz); lag at 205 V/s charging slope ≈ 0.2–0.3 V.
- R702, R802 = 1 MΩ to the chain's own rail at each follower output: an open follower output reads full scale.
- ADC filters: R703 1 k + C703 10 nF (10 µs); R803 1 k + C803 10 nF. AD7171 input current 400 nA/V → 0.78 mV at
  1.95 V across R803: proportional to the input (a gain term, removed by calibration); drift 5 µV over 45 K.
- OUT taps: 100 kΩ + 10 nF (1 ms). ADS1220 bypass-mode input current (typical curves only) ≈ 20 nA → 2 mV → 2 V of
  output-node voltage: irrelevant to "near 0 V" vs "capacitor voltage".
- NTC: 10.0 kΩ 0.1 % from VREF_M; AIN3 = 2.5 V × R_NTC/(R_NTC + 10 k): 2.18 V at −20 °C (≈ 68 kΩ), 1.25 V at
  25 °C, 0.42 V at 70 °C (≈ 2 kΩ). R711 1 k + C708 100 nF.

### 3.3 LOWV_OK (07)
- Threshold node: VREF_M × 1.00 k / (46.4 k + 1.00 k) = 52.74 mV; Thevenin 978.9 Ω; hysteresis R707 1.62 MΩ.
- Output high (OK): trips to "not OK" at tap = (52.74 mV × 1.62 M + 3.3 V × 978.9) / (1.62 M + 978.9) = 54.70 mV =
  **54.6 V**. Output low: returns to OK at 52.71 mV = **52.6 V**. Hysteresis 2.0 V.
- Band (worst case of: LMV761 Vos ±1 mV over temperature; follower Vos + bias 0.16 mV; resistors 0.1 % + 25 ppm/K ×
  45 K; REF3425 0.1 %; 3V3_MAIN ±6 %; main string ratio **uncalibrated ±1.5 %**): **50.4 V – 57.0 V**.
  Requirement (D-61, §B14): OK only below 60 V → **fits, 3 V margin**. The supervisor refuses a test permit above
  50 V reading on its own chain, so the two limits sit next to each other (see doubt 3).

### 3.4 OVP_TRIP (08)
- IN− = 2.5 V × 15.6 k / 24.69 k = 1.5796 V. IN+ = tap via R805 36.5 k, feedback R806 100 k from the output.
- Trip (output low): tap = 1.5796 × (1 + 0.365) = 2.1561 V = **2,160 V**. Release (output high, VOH ≈ 3.15 V):
  2.1561 − 3.15 × 0.365 = 1.006 V = **≈ 1,008 V**.
- Band, all terms (TLV9031 Vos ±2 mV over temperature; ADR3425 ±0.1 % + 8 ppm/K × 45 K + 30 ppm + 70 ppm
  hysteresis; resistors 0.1 % + 25 ppm/K × 45 K; follower 0.07 mV; supervisor string ±0.2 % tolerance, ±0.225 %
  temperature, ±0.25 % life): **2,132 – 2,189 V**. With the design table's own assumption set (no string
  temperature/life terms): 2,142 – 2,179 V. Design §B4.4 table: 2,138 – 2,182 V.
- Checks: bottom 2,132 V is 123 V above the top of the firmware at-plan window (2,008.6 V) → never stops a normal
  charge; top 2,189 V is **11 V below the 2,200 V rating** (design said 18 V). Release 919 – 1,098 V (depends on
  VOH, i.e. 3V3_SUP and the LED load on 11).

### 3.5 User interface
- I²S series 4.7 kΩ (contract): 4.7 k × 3 pF = 14 ns ≪ 325 ns BCLK period.
- SD_MODE: 3.3 V × R_PD/(R_PD + 634 k), R_PD = 92–108 kΩ internal → 0.38–0.50 V (GPIO 3.0–3.4 V), between B0
  (0.355 V max) and B1 (0.65 V min) → mono mix. Injection with 5V0_SYS off ≤ 5 µA.
- Gain +6 dB (GAIN_SLOT to VDD): 0 dBFS → 2.1 + 6 = 8.1 dBV = 2.54 V rms → 0.81 W into 8 Ω (0.95 W at −15 %
  impedance): inside the speaker's 1.0 W rating. SPL = 80 ± 3 dB (1 m, 1 W, PUI) + 10·log(0.81) = **79 ± 3 dB at
  1 m**. 85 dB at 1 m would need 10^(5/10) = 3.2 W.
- Cancel: (10 k + 1 k) × 100 nF = 1.1 ms release, 1 k × 100 nF = 0.1 ms press. Power button: 101 k × 10 nF =
  1 ms. Mode lines: 11 k × 10 nF = 0.1 ms.
- MODE_CHILD_HW: 5.0 V × 100 k/(100 k + 1 k) = 4.95 V; a shorted wire draws 5 mA through R622.
- DISP: 3.3 V / 220 Ω = 15 mA peak into 0.1 µF; τ = 22 µs.

## 4. Error budgets against D-28 (1 % + 7 V)

Allowance: at 1,950 V = 26.5 V (1.36 %); at 1,150 V = 18.5 V (1.61 %). Worst-case linear sums over −20 to +70 °C
(45 K from 25 °C) and life; both chains assume a two-point factory calibration of the whole chain (residual 0.05 %).

**Main chain (07): HVCR2512 string + OPA333 + ADS1220 + REF3425**

| Term | Assumption and source | Error |
|---|---|---:|
| Ratio residual after calibration | parts study §7 | 0.050 % |
| String temperature mismatch | HVCR ±100 ppm/K (Stackpole family page, **page only**) vs bottom leg 25 ppm/K → 125 ppm/K × 45 K | 0.563 % |
| Voltage coefficient | HVCR < 2 ppm/V (page only) × 195 V per resistor | 0.039 % |
| String life drift | **not found** for HVCR; 0.3 % assumed (parts study) | 0.300 % |
| Board leakage | 100 GΩ across 40.2 MΩ | 0.040 % |
| ADS1220 gain drift + INL | 4 ppm/K × 45 K + 15 ppmFSR (SBAS501D) | 0.019 % |
| REF3425 | 6 ppm/K × 45 K + 35 ppm long-term + 30 ppm hysteresis (SBAS804G) | 0.034 % |
| Tap clamp leakage (sheet 11) | **≤ 10 nA required** × 40.3 kΩ | 0.40 V |
| OPA333 bias × source | 1 nA assumed over temperature × 150 kΩ | 0.15 V |
| OPA333 offset + drift; ADS1220 offset drift + input current × 1 k; quantisation | SBOS351E, SBAS501D | 0.05 V |
| **Total** | | **1.04 % + 0.61 V** |
| at 1,950 V | | **21.0 V vs 26.5 V — fits (5.5 V margin)** |
| at 1,150 V | | **12.6 V vs 18.5 V — fits (5.9 V margin)** |

**Supervisor chain (08): TNPV1206-class string + OPA388 + AD7171 + ADR3425**

| Term | Assumption and source | Error |
|---|---|---:|
| Ratio residual after calibration | parts study §7 | 0.050 % |
| String temperature mismatch | thin film 25 + 25 ppm/K × 45 K [BK for TNPV] | 0.225 % |
| Voltage coefficient | ≤ 1 ppm/V assumed [UNVERIFIED] × 163 V | 0.016 % |
| String life drift | 0.25 % assumed | 0.250 % |
| Board leakage | 100 GΩ across 39.8 MΩ | 0.040 % |
| AD7171 gain drift | 0.07 LSB/K × 45 K at 1.95 V (Rev. C, typical only) | 0.012 % |
| ADR3425 | 8 ppm/K × 45 K + 30 ppm + 70 ppm hysteresis (Rev. B) | 0.046 % |
| Tap clamp leakage (sheet 11) | ≤ 10 nA × 39.8 kΩ | 0.40 V |
| OPA388 IB × source | 0.4 nA (0–85 °C max) × 150 kΩ | 0.06 V |
| OPA388 offset; AD7171 offset drift + INL; input-current drift × 1 k; quantisation ±½ LSB (76 mV) | SBOS777D, AD7171 Rev. C | 0.10 V |
| **Total** | | **0.64 % + 0.55 V** |
| at 1,950 V | | **13.0 V vs 26.5 V — fits (13.5 V margin)** |
| at 1,150 V | | **7.9 V vs 18.5 V — fits (10.6 V margin)** |

Compared with the design's figures (main 0.92 % + 1 V, supervisor 0.51 % + 1 V): the main chain is **worse**
because HVCR's published TCR (±100 ppm/K) is larger than the 50 ppm/K mismatch the design assumed; it still fits,
but only if the HVCR life drift is ≤ ≈ 0.6 % — a number nobody has found yet. AD7171 gain/offset figures are
typical-only in its data sheet; the factory calibration absorbs the initial values, but their drift is not
guaranteed.

## 5. Unverified pins, ratings and assumptions

**Pins**
- SW604 C&K JS202011JCQN: commons = pins 2 and 5, CHILD throws = pins 1 and 4 on the same slider side — taken
  from the JS DPDT circuit diagram (2016 sheet, through-hole drawing); **not confirmed for the SMT JCQN pad
  numbering** in the stock footprint. Break-before-make not stated.
- SW601–SW603 KSC6: two terminals per contact side; the stock footprint pads are 1,1,2,2. Contact-pair grouping
  against the C&K drawing not read (ckswitches.com refused access).
- U601 LS013B7DH05: pin table read from Sharp LD-26912A; **FPC contact side / connector orientation not checked**;
  the symbol's MP pin is the connector's mounting pads, not a display terminal.
- U602 MAX98357A: read from a third-party-hosted copy of Rev 13.
- U802 ADR3425: read from Rev. B (2010-era) copy; current revision not checked.
- U801 AD7171: stock KiCad symbol matches Rev. C Table 6 (names SCK/~PDRST = datasheet SCLK/PDRST); its default
  footprint (Microchip DFN-10 EP 1.55 × 2.48 mm) not checked against ADI CP-10-9.
- TPD1E10B06 DPY on a generic 0402 land; MAX98357A TQFN land not checked against Maxim's pattern.
- All custom symbols carry `PinoutVerified = NO …` until a person checks them.

**Ratings and assumptions**
- HVCR TCR ±100 ppm/K and VCR < 2 ppm/V from distributor pages (page only); HVCR life drift not found.
- TNPV VCR ≤ 1 ppm/V and 25 ppm/K: background knowledge.
- OPA333 bias current over temperature: only typical (150 pA) is given; 1 nA assumed.
- ADS1220 input current with PGA bypassed: typical curves only; 20 nA assumed.
- AD7171 offset, gain, INL: typical only.
- LMV761: TI's page says "a newer version of this product is available" — lifecycle to be checked.
- SN74AUP1G04 output current ±20 mA: not re-read.
- KSC6 gold version: −40…+125 °C and low-current suitability from a search extract only; silver column read
  (minimum 1 mA).
- JS202011JCQN: silver contacts, 0.3 A / 6 V; contact reliability at 50–330 µA not stated; **not sealed**.
- AS02808MR-R: no ingress rating; operating −20…+60 °C (device service range to +70 °C).
- NTC_CAP_M: assumed returned to GND on sheet 11.
- Sheet 11 tap clamps: leakage ≤ 10 nA at 2.3 V, 70 °C assumed in both budgets.

## 6. Departures from the design specification, and why

| # | Departure | Why |
|---|---|---|
| D-C1 | **Speaker loudness target not met**: ≈ 79 ± 3 dB at 1 m vs 85 dB(A) (parts study §8). No 28 mm part found that gets there within its rating and the MAX98357A's 1.4 W/8 Ω | Physics of a 28 mm speaker at ≤ 1 W; needs a bigger or more sensitive speaker (owner/enclosure decision) |
| D-C2 | A **zero-drift follower added on the main chain** (U704 OPA333); the design lists none for sheet 07 | R7 needs ≥ 100 kΩ in series; the ADS1220's bypass-mode input current is not guaranteed, so 100 kΩ straight into it could cost several volts |
| D-C3 | Supervisor "zero-drift buffer" = **TI OPA388**, not an Analog Devices part | ADA4528-1 preferred for maker diversity but its data sheet could not be retrieved; OPA388 is a different family from the main's OPA333 |
| D-C4 | `LOWV_OK` nominal threshold **54.6 V** (not 60 V) | So that the whole worst-case band (50.4–57.0 V) is below 60 V |
| D-C5 | OVP **release ≈ 1,000 V** (wide hysteresis) | A non-latching comparator otherwise stops the forced dump 1–2 % below the trip and re-arms at the top of the range; see contract issue C-5 |
| D-C6 | OVP band **2,132–2,189 V** vs the design's 2,138–2,182 V | String temperature and life terms included; still inside both limits |
| D-C7 | 1 kΩ series on LCD SCLK/SI/SCS; 220 Ω between inverter and DISP | Panel input high must not exceed its own VDD; AUP output current into Sharp's recommended 0.1 µF |
| D-C8 | 1 kΩ series on the mode switch's pole B | A shorted MODE_CHILD_HW wire must not load 5V0_SYS |
| D-C9 | Follower outputs pulled up (1 MΩ) to their rails | A failed follower reads over-voltage/not-low-voltage rather than "safe" (R11 spirit) |

## 7. Contract issues

- **C-1 Tap ratios.** §5.6 says `VCAP_M_TAP` 1:998 and `VCAP_S_TAP` 1:1,000; the §8 resistor values give
  **1:998.5** and **1:1,002.0**. Proposed change: write the exact ratios in §5.6 (firmware calibration constants).
- **C-2 Tap clamp leakage (sheet 11) can swamp both budgets.** A 3.6 V zener at 2.2 V can leak microamperes
  [BK]; 1 µA × 40 kΩ = 40 mV = **40 V** of error, more than the whole allowance, and strongly temperature
  dependent. Proposed change to §8 (sheet 11): "tap clamp leakage ≤ 10 nA at 2.3 V and 70 °C" (WP-F to choose a
  low-leakage clamp). Both budgets here assume 10 nA (0.4 V).
- **C-3 R11: an open `VCAP_M_TAP` reads "below 60 V".** If the tap wire is open or unsoldered, the follower input is
  pulled to 0 V through the 10 nF/100 kΩ and `LOWV_OK` goes high at any capacitor voltage. Mitigation already in
  the design: the supervisor refuses a test permit above 50 V on its own chain, and the main reading disagrees with
  the supervisor's (fault 32 class). I did **not** add a pull-up at the tap: any bias current through the 50 kΩ
  source shifts the main reading. Proposed change: record this in §5.6 as an accepted R11 exception with that
  mitigation, or have sheet 11 add an open-tap detector.
- **C-4 Rails table.** §4 lists sheet 06 as a user of `3V3_MAIN`; the captured sheet 06 uses only `3V3_AON`,
  `5V0_SYS` and `GND`. Proposed change: remove 06 from the 3V3_MAIN row.
- **C-5 OVP latch.** §B4.6 says the over-voltage comparator "empties the capacitor"; a non-latching comparator
  cannot. Without a new net I chose a release near 1,000 V. Proposed decision: either accept that, or add a latch
  with a supervisor reset (would need a new inter-sheet net, e.g. `OVP_RST_N`, 05 → 08).
- **C-6 OVP_TRIP load.** TLV9031 VOH is specified to 4 mA (175 mV drop max). Two opto LEDs in series (≈ 2.4 V) from
  ≈ 3.15 V leave ≈ 0.75 V for WP-F's resistor, so the LED current is sensitive to VOH. Proposed: WP-F states the
  LED current (≤ 4 mA) and checks the opto CTR at the minimum.
- **C-7 MODE_CHILD_HW needs 5V0_SYS.** With `EN_5V0` low the line reads low (adult ceiling) even in CHILD; harmless
  (the charger has no supply then), but `MODE_HW_RB_N` is only meaningful with 5V0_SYS up. Proposed: firmware F-5
  compares only after `EN_5V0` is high (note for WP-B/firmware).
- **C-8 NTC_CAP_M return.** §5.6 does not say where the NTC's other end goes; I assume GND on sheet 11.

## 8. Things a reviewer should check first (my top five doubts)

1. **Main chain over temperature and life.** HVCR's ±100 ppm/K against a 25 ppm/K bottom leg is 0.56 % alone; the
   budget fits only if the string's life drift is ≤ ≈ 0.6 % (not found). Either make the bottom leg the same
   thick-film family so the coefficients track, or compensate with the board temperature, or use thin film on both
   chains (owner question 4).
2. **Tap clamp leakage on sheet 11** (C-2): one wrong diode turns a 7 V budget into tens of volts.
3. **LOWV_OK failure modes** (C-3) and its closeness to the supervisor's 50 V test-permit limit: band 50.4–57.0 V.
4. **OVP behaviour**: band top 11 V under the rating; non-latching; release depends on VOH and the LED load; and
   while the firmware keeps `CHG_RUN` high the charger and the forced dump will cycle (average dump power ≈ charger
   output) until a controller stops it.
5. **Mechanical parts**: the mode switch's SMT pin numbering, break-before-make and low-current contact
   reliability; the speaker's loudness, temperature and sealing; the display FPC orientation.

## 9. Not done

- No circuit simulation (follower stability with 10 nF behind 1 kΩ, comparator behaviour at the hysteresis points).
- ADI and Maxim data sheets read only from third-party copies; ADA4528-1 not obtained.
- KSC6 and JS mechanical drawings not read from C&K directly.
- Footprints for AD7171, MAX98357A and TPD1E10B06 not checked against the makers' land patterns.
