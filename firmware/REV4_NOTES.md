# Firmware notes for hardware design revision 0.4

Written 4–5 December 2026 by the firmware work (AI-assisted), for the integrator. **SIMULATION ONLY.**
Everything below was checked against a hand-written computer model of a circuit that has not been built.
Nothing here is safe or ready for use on a person or animal. Every hardware number the firmware and its
simulated device use now comes from `hardware/aed-main/system-figures.toml` (issue 2 since the second pass, §0), where each figure is
calculated [CALC], simulated [SIM] or estimated [EST]; none is measured. NOT FOR CONSTRUCTION — unreviewed design.

## 00. Third pass, 5 December 2026: figures issue 3, FW-15, FW-11 (c) (read this first)

**Verification of the final tree (pass 3):** `cargo test --workspace` **610 passed, 0 failed, 8 ignored**; fmt, clippy (-D warnings) clean; thumbv8m build OK.

**Figures issue 3.** Regenerated (aed-figgen run only in this worktree). The main's stop-miss and over-voltage
checks now act on `[sensors] main_confirm_samples` (3) consecutive readings; the supervisor acts on one. The noise
test uses the allowed 3 V peak (`main_reading_noise_allowed`): no false stop-miss trip at 0, 3 or 6 V peak [SIM].
All "does it shock" scenarios pass on issue 3. **DS-7 at its own worst corners** against the issue-3 band
(−10.0 … +13.3 %) and child window (1,141 ± 56 V): low corner −5.5 / **−9.9** / −9.7 % (25 / 60 / 175 Ω),
high corner **+12.4** / +4.5 / +4.2 %: both shock, margins 0.1 % and 0.9 % [SIM].

**Plant, new in this pass (all from figures):** `OVP_TEST` lowers the latch's trip to `ovp_test_trip` (a level on
the supervisor's own chain; the v0.3 behaviour of forcing the supervisor's reading to full scale is removed);
`CHILD_V_OK` at `child_delivery_gate_t11_reading` on the supervisor's chain; the sheet-09 gates on the real
permit, SW2A_EN = PERMIT_OK · (MC_ADULT OR CHILD_V_OK) · (NOT DRY_RUN OR LOWV_OK) with `LOWV_OK` from `[limits]
lowv_ok`; `DRY_RUN`; reading lags 5 ms (main) and 14 ms (supervisor, 13.5 ms rounded up to whole ms) on EVERY
reading in every test; fault knobs: latch test level scaled, child gate stuck OK or scaled, `CHG_TEST` stuck,
`DRY_RUN` stuck. `CHG_TEST` moves the stops to the `adult_test` / `child_test` figures (which already equal the
stops ÷ `test_scale` plus tap lag; `test_scale` itself is therefore not used separately).

**Self-tests: what each catches and what it does not** [SIM, `aed-sim/tests/level_tests.rs`, low / nominal /
high corner each]:

| Self-test | Passes healthy units | Fails for (tested) | Does NOT catch |
|---|---|---|---|
| **T-10** charger stops (`level_tests::ChargerRatioTest`), adult and child position | yes, all corners, both positions | adult stop outside its band (band top × 1.08, bottom × 0.92); child stop outside (× 1.12, × 0.86, child position too); test charge that never stops (ended at the 375 V `test_runaway_reading`); `CHG_TEST` stuck low (ended at 375 V) | **stop errors smaller than about ±8 % (adult) / ±13 % (child)**: at 350 V and 205 V one sensor's error (1 % + 7 V, + 5 V rounding/staleness) is as large as that, so the window must be that wide (finding); `CHG_TEST` stuck HIGH is left to the rescue's FW-5 "stops early" check |
| **T-11** child gate (`WeeklyLevelTest`, on the way up) | yes | gate stuck "OK" (never falls); gate threshold +5 % | a gate error inside 1,243.4–1,259.1 V ± 2 V |
| **T-6** latch level, latch, force, reset (`WeeklyLevelTest`) | yes | trip level ±5 %; latch not latching; latch not resetting; comparator dead (no trip) | a force failure is checked (all four holds released ≤ 25 ms) but no plant fault for "trip without force" exists to show it fails |
| **DRY_RUN** (FW-11 c) | yes (switch-on test reads it high under each real permit) | stuck low (switch-on self-test fails `DryRunNotRaised`); stuck high (rescue faults `DryRunStuck`, no shock) | — |

Every level is judged on the reading plus the measured rate (last 20 readings) × the lag, with a 2 V allowance for
the reading's 1 V resolution and the rate estimate (firmware choice).

**Third review T-2 (dry-run gate).** The firmware cannot read `LOWV_OK` (no reader on either controller as drawn),
so it cannot check the gate's (NOT DRY_RUN OR LOWV_OK) term directly. What it checks: that `DRY_RUN` is high under
every real self-test permit and low before a rescue request (above). What it cannot check: that `LOWV_OK` itself
works — a `LOWV_OK` stuck "low voltage" would let a dry-run permit through at any voltage, unseen (latent, a second
fault with `DRY_RUN` mis-timed).

**§B14.5 vs sheet 08:** both say re-hold at ≈ 1,450 V reading (§B14.5: "re-hold it when the reading is ≈ 1,450 V
(it settles near 1,400 V)"); no inconsistency. The firmware re-holds at 1,450 V reading.

**Findings from modelling the reading lags (most serious first):**

1. **DS-9 overruns the stop-miss band by ≈ 0.5 V** at the all-low corner (≈ 2,055 V true against `[limits]
   stop_miss_adult` max 2,054.x V) once the 5 ms main lag and the 3-reading confirmation are modelled: the table's
   band does not include the 1–2 ms control-loop latency (one decision tick, one tick for the charger to stop).
   Still 10 V under the latch's lowest trip. Kept as an `#[ignore]`d failing test
   (`ds9_true_voltage_stays_under_the_stop_miss_band`); the DS-9 test itself still requires no shock and a fault.
2. With the supervisor's 14 ms lag, an over-voltage the latch sees first can be recorded as `OvpTripped` rather
   than the firmware's `Overvoltage`, and with the main's 3-reading confirmation the supervisor's one-reading check
   usually acts first. Tests now accept either (both are safe dumps).

3. **Open item: FW-17 reset after a real trip is unverified on the lagged plant.** `rev3.rs::a_real_over_voltage_trip_is_latched_and_reset_only_once_both_readings_are_empty`
   no longer sees the reset once both readings are empty; not diagnosed in this pass (ignored with the reason).
4. The over-voltage latch's **reset-switch-shorted** and **reset-coupling-shorted** faults were found by the v0.3
   periodic T-6; the v0.4.1 weekly T-6 here tests comparator dead, latch open and reset dead, but no test yet
   shows it catching those two.

**Tests made obsolete by the drawn `OVP_TEST`** (ignored with the reason): the v0.3 T-6 supervisor-step tests
`the_voltage_check_suspension_lasts_only_for_the_over_voltage_test_step` and
`the_over_voltage_test_is_entered_only_with_both_readings_empty` (their behaviour, `OVP_TEST` tripping an empty
capacitor and the supervisor's reading going to full scale, no longer exists in the circuit); the supervisor's
old `OvpStep` code is now unreachable from the self-test and should be removed with the schedule wiring.

**Removed:** the v0.3 periodic T-6 step (`OVP_TEST` forcing a trip at an empty capacitor) — impossible on the
drawn circuit, replaced by the weekly T-6.

**Still not done (reason):**

1. **FW-14** (switch and current checks at 40–50 V) and **FW-16** (the three J-3 injection tests with dead-path
   cases): not implemented, and the plant does not yet model the injection lines. Reason: this agent's working
   budget ran out after FW-15 and FW-11 (c); nothing in the design blocks them.
2. **T-10, T-11 and T-6 are not wired into the daily/weekly schedule** (`schedule.rs`): they exist as procedures
   with their tests, but the standby scheduler does not run them yet. `WeeklyLevelTest` drives both controllers in
   one procedure; the link messages that split it between main and supervisor are not designed (§B14.5 does not
   say which controller commands which step).
3. Plant: the coil held while `IDLE_ANY` is high is not modelled.

## 0. Second pass, 5 December 2026: figures table issue 2, design v0.4.1 (read this first)

**What changed in this pass.**

1. `figures.rs` regenerated from issue 2; the figures test checks issue 2. Every changed value is taken from the
   table with nothing typed again: stop-miss 2,025 / 1,200 V reading, over-voltage limits 2,030 / 1,205 V reading,
   at-plan half-widths 71 / 51 V, test stops, charge times (3.82 / 4.34 / 6.21 s), latch band 2,065.8–2,140 V,
   child gate, `hold_held_from_cold` 25 ms, `xfer_after_rest` max 12.6 ms, standing load. The plant now takes
   btok, detector collapse, reservoir fill, slow relay transfer, relay-transfer minimum, rail-ready nominal and
   the charger start delay from the table (were typed); the child stop uses `hysteresis_child`; the dump uses
   `[discharge] path_resistance` (4,526 Ω, was 4,000 Ω); no overshoot is added on top of any band.
2. Rescue unit test "two voltage readings disagree": the supervisor offset is now −80 V (it was +80 V, which on
   the 1,973 V stop met the new 2,030 V over-voltage limit first). Still a disagreement test.
3. Scenarios: pass bands from `[energy]`; DS-7 from the firmware-stopped child charge with its own band
   `child_band_firmware_stop`; DS-9 accepts a supervisor over-voltage fault or a latched trip as well as the
   stop-miss fault, never a shock, never above `[limits] stop_miss_adult` max; DS-4 and DS-6 as restated and
   **no longer ignored**; the pessimistic charge time comes from `to_adult_if_refresh`.
4. FW-7: the firmware-stopped child charge ends at `windows.child.firmware_stop_reading` (1,152 V).
5. FW-11 (b) **done**: each controller sends a CRC-32 of its safety constants in every message
   (`Config::safety_constants_crc`); the supervisor latches `ConstantsMismatch` and refuses permits, the main
   faults `ConstantsMismatch`. Test: `supervisor_tests::fw11b_a_main_with_different_safety_constants_gets_no_permit`.
6. Relay rule P-7 **done in the firmware**: `RELAY_CMD` is held after the last phase until `SEQ_ACT_M_N` reads
   done and `I_SHOCK` is below 1 A for 2 ms (at most 100 ms). Test: `rev3_tests::p7_relay_cmd_…`. The plant's
   sheet 12 still cuts the coil 1 ms after done; it does **not** model the coil being held while `IDLE_ANY` is
   high, nor the edge-triggered start beyond what rev 3 modelled.

**Scenario results on issue 2 [SIM, this plant]** (same corners as §2; energy against 150 / 50 J; bands
adult −7.2…+8.7 %, child −9.4…+11.8 %, DS-7 −9.8…+12.8 %): **every corner shocks, every energy is inside its
band, no fault, no refusal.**

| Corner | Adult 25 / 80 / 175 Ω | Child 25 / 60 / 175 Ω | V at pulse (adult / child) |
|---|---|---|---|
| all-low | −5.1 / −5.7 / −5.5 % | −3.5 / −8.0 / −7.7 % | 1,926 / 1,121 |
| all-high | +7.6 / +4.5 / +4.3 % | **+10.7** / +2.9 / +2.6 % | 1,963 / 1,149 |
| mixed-i | +1.9 / +0.1 / +0.1 % | +4.8 / −1.4 / −1.4 % | 1,951 / 1,142 |
| mixed-i, C 95 µF | −2.6 / −3.3 / −3.1 % | +0.1 / −4.5 / −4.3 % | 1,951 / 1,142 |
| mixed-i, C 105 µF | +6.3 / +3.2 / +3.1 % | +9.3 / +1.6 / +1.3 % | 1,951 / 1,142 |
| mixed-ii | +0.3 / −1.6 / −1.5 % | +1.9 / −4.1 / −4.1 % | 1,935 / 1,126 |
| mixed-ii, C 95 µF | −4.2 / −4.8 / −4.6 % | −2.6 / −7.1 / −6.9 % | 1,935 / 1,126 |
| mixed-ii, C 105 µF | +4.6 / +1.6 / +1.4 % | +6.3 / −1.1 / −1.4 % | 1,935 / 1,126 |
| nominal | +1.9 / +0.0 / +0.1 % | +4.1 / −2.0 / −2.0 % | 1,951 / 1,139 |

* DS-4 (hands off 4.5 s into the analysis): shock at every corner, advice 3.6–6.1 s after the stop, final top-up
  180–258 ms.
* DS-6 (1,300 s at 45 °C, all-high): ≈ 10 shocks, all in band, no heat hold.
* DS-7: child shock at every corner, −8.0 … +2.4 % (own band −9.8 … +12.8 %); highest true voltage 1,171 V, below
  the child gate's lowest 1,235 V.
* DS-9: no shock at any corner; ended by `ChargerStopMissing` or (supervisor reading high) the supervisor's
  over-voltage fault; highest true voltage **2,053 V at all-low, 1 V under `stop_miss_adult` max (2,054 V)** and
  13 V under the latch's lowest trip (2,065.8 V). The new ordering holds in this model, with 1 V to spare.
* DS-10: one reset then a shock at every corner (recommended Q-62 policy); never-reset gives CPR guidance.
* `to_adult_if_refresh` (7.43 s, all-high): shock in band, 13.4 s after pads on (budget 17.65 s).

**Requirement: main reading lag ≤ 5 ms while charging (`[sensors] main_reading_lag`).** The firmware cannot
say whether it meets it: the main's converter is configured in the board layer, which is not written (the
firmware sees only `MainHardware::capacitor_voltage`). In the simulator the reading has no lag (sampled every
1 ms, `PlantConfig::voltage_sample_ms` = 1), so every scenario above assumes the requirement is met. A board
layer must be checked against it; the supervisor's 13.5 ms (`supervisor_reading_lag`) is not modelled either.

**Still not done after this pass (most important first):**

1. **FW-15 (T-6 level test inside the weekly charge, T-10 charger ratio test with its 375 V ceiling and the
   "stops early" check suspended, T-11 child gate level)**, with the lag correction
   (`supervisor_reading_lag` × measured rate). Not written. The plant does not yet model `OVP_TEST` lowering the
   latch threshold to `ovp_test_trip`, nor `CHILD_V_OK`. Nothing in the firmware therefore checks the latch
   level, the charger's stop levels or the child gate's level.
2. **FW-11 (c) DRY_RUN**, and the plant's DRY_OK / CHILD_OK gates on the permit path (sheet 09).
3. **FW-16 (J-3 injection tests)** and **FW-14 (switch and current checks at 40–50 V)**.
4. Plant: coil held while `IDLE_ANY` is high; supervisor reading lag; separate CHG_SESSION line.

These were not attempted in this pass for lack of time, not because anything in the design blocks them. Each
needs plant modelling first (so that the test can be shown to FAIL on the fault it is for), which is the larger
part of the work. Until they exist, the weekly and daily self-tests do **not** check what §B14.5 says they check.

**Third review (T-1, T-7, T-8), added to this pass.**

* **T-8, DS-7 at its own worst corners** (`does_it_shock.rs::ds7_at_its_own_worst_corners`; child position,
  adult hardware stop selected, charge ended by the main's reading at 1,152 V) [SIM]:

  | Corner | 25 Ω | 60 Ω | 175 Ω | V at pulse | highest V |
  |---|---|---|---|---|---|
  | low (main reads high, supervisor low, τ 199 s, 4 s countdown, C 95 µF) | −5.3 % | **−9.7 %** | −9.5 % | 1,110 | 1,134 |
  | high (main low, supervisor high, τ 286 s, 3 s, C 105 µF) | **+12.4 %** | +4.5 % | +4.2 % | 1,158 | 1,171 |

  **Both corners shock**; no `VoltageNotAtPlan`. Energy inside the table's band (−9.8 … +12.8 %) but with
  **0.1 V-scale margins: −9.7 % against −9.8 %, +12.4 % against +12.8 %**. The reviewer's band with the main's
  reading lag (−9.8 … +13.3 %) is wider at the top; this plant has no reading lag (see the 5 ms requirement
  below), so the lag case is not simulated. Nothing was widened.
* **T-7, the stop-miss check.** It acts on a **single reading** (no debounce, no consecutive-sample count): one
  main reading above 2,025 V with the selected stop not "at stop" ends the charge. It is suspended only while the
  selected stop reads "at stop". **The figures table has no sensor-noise figure.** Test
  `t7_stop_miss_false_trips_with_reading_noise` sweeps an assumed Gaussian noise [EST, not a figure] of 0–4 V RMS
  on every reading at the corner nearest the limit (stop high 1,990.9 V, main reading high by 1 % + 7 V: 2,017.8 V,
  7.2 V below 2,025 V), 5 runs each: **no false trip at any level** [SIM] (the stop reads "at stop" for the
  0.28–0.40 s it takes the capacitor to droop 2.63 V, and by then the reading has fallen further below the
  limit). This is a model result with an invented noise; a measured noise figure is needed. If a debounce is
  wanted: the stop-miss band top is 2,054.0 V true (`[limits] stop_miss_adult` max, incl. 5 ms lag) and the latch
  band bottom is 2,065.8 V (`ovp_latch` min): 11.8 V; at `rate_at_adult_stop` max 304 V/s that is **38.8 ms**, so
  N consecutive samples are acceptable while N × (sample period) ≤ 38 ms (e.g. 3 samples at 8 ms = 24 ms, adds
  7.3 V). Not implemented (no false trip seen).
* **Figures issue check** now follows the table's own `[meta] issue` line (and requires ≥ 2); the staleness test
  is unchanged. No test is tuned to issue 2's numbers: corners, bands and limits are read from `figures`. aed-figgen
  was run only inside this worktree (it writes to its own workspace's `crates/aed-types/src/figures.rs`).

**Tests changed in this pass:** `frozen_main.rs` — its emptying allowance was "1,950 V through 2 kΩ, 1.5 s",
written for the plant's old 4 kΩ paths; with the drawn 4,526 Ω per path and only one path released (the frozen
main still holds its own) the capacitor takes about 1.7 s from the top of the adult stop band to 50 V [SIM].
The allowance is now computed from `[discharge] path_resistance`, `[capacitor] capacitance` and
`[charger.stop] adult` max, plus 10 %. **Finding:** a frozen main leaves a charged capacitor above 50 V for about
2 s (heartbeat timeout + one-path dump), 0.3 s longer than the rev 0.3 model said.

**Findings still open:** the slow-hands-off reminder (§7, ignored test, Q-58). The rev 0.3 ignored findings are
unchanged. DS-4 is no longer ignored.

## In plain language

**Why this round mattered.** Revision 0.3's firmware passed 578 tests, yet the circuit as drawn would never have
delivered a shock. The tests ran against a simulated device that had been written early and never made to
agree with the drawing: its charger stopped exactly where the firmware asked, and its capacitor hardly leaked
(50 MΩ instead of about 2.6 MΩ). This round removes that possibility as far as software can:

1. **One table of numbers (FW-1).** A small program in the firmware workspace (`aed-figgen`, plain Rust, no
   outside code) reads `system-figures.toml` and writes `aed-types/src/figures.rs`. The firmware's settings, the
   hardware timing bands and the simulated device all take their hardware numbers from that file. A test fails
   if the committed file and the table ever disagree, so nobody can change one without the other.
2. **The simulated charger now behaves like the drawn one (FW-2).** It runs while the firmware's "run" line is
   high and stops by itself at its own hardware stopping point (about 1,973 V adult, 1,151 V child), anywhere
   in the band the table gives; it only restarts after the capacitor has drooped 2.6 V. The capacitor leaks
   with the table's time constant (199–286 s), not the old 80 minutes. The capacitor's size can be at either
   end of its ±5 %.
3. **The firmware follows the owner's decisions D-68 and D-69 (FW-3…FW-7).** It no longer stops the charge
   on its own reading: it lets the charger's hardware stop act, then checks the result against the wider
   windows (adult 1,953 ± 73 V, child 1,139 ± 53 V reading). No top-ups during the rest of the analysis; one
   short top-up when a shock is advised (at most 0.45 s); none in the countdown. New checks catch a charger
   whose stop never acts, a stop that acts far too early, and the two ways the adult/child switch's two
   contacts can disagree.
4. **The "does it shock" tests (FW-18).** For adult and child, at every combination of extreme figures the
   design names (§RC.3), plus the capacitor at both ends of its tolerance, the simulated device is put through
   a whole rescue. **Result: a shock is delivered at every corner, inside the time budget, with the energy
   inside the stated band** (table in §2). A non-shockable rhythm is never shocked at any corner. Two of the
   design's scenarios cannot be run as written (DS-4 and DS-6, §4) — one is left as an ignored, failing test
   so it stays visible.
5. **The owner's open question Q-62 (FW-10)** — what to do after the over-voltage latch trips during a
   rescue — is implemented with the *recommended* answer (one reset per rescue, under conditions) behind a
   single setting, `Config::ovp_rescue_policy`. **The owner has not answered Q-62.** Switching the setting to
   `NeverReset` gives the revision 0.3 behaviour (CPR guidance for the rest of the rescue); both are tested.

**What this does not show.** That the real circuit has these figures; anything the simulated device does not
model (§3, read it beside every "passes" above); anything about a real patient.

---

## 1. Each change-order item (FW-1 … FW-20)

| Item | Status | What the firmware does now | Where | Test |
|---|---|---|---|---|
| FW-1 | **Done** | `aed-figgen` (host-only, `std` only, **no dependencies**) parses the table's restricted TOML subset and refuses anything else (rule 3); writes one module per section and per entry with `MIN`/`NOM`/`MAX` (`f64`), `UNIT`, `SOURCE`, `STATUS`, and a doc comment with source and status. `aed_types::fig` converts figures to volts/ms/µs in `const` items. Config defaults, `LatchTiming` and the plant take every hardware figure the table holds from `figures`. Device crates gain no dependency (D-24: still only `libm`). `cargo run -p aed-figgen` regenerates; `--check` only compares | `crates/aed-figgen/`, `crates/aed-types/src/figures.rs` (generated, committed), `aed-types/src/lib.rs` (`fig`), `aed-core/src/config.rs`, `interlock.rs`, `aed-sim/src/plant.rs` | `aed-sim/tests/figures.rs::the_committed_figures_file_matches_the_system_figures_table`; parser unit test in `aed-figgen` |
| FW-2 | **Done, two departures** | Plant charger: no set point (`charger_set_point_gain` removed); runs while `CHG_RUN` is high until the TRUE voltage reaches the selected stop; two stop comparators with 2.6 V hysteresis read back as `CHG_STOP_A_N`/`CHG_STOP_C_N` (`MainHardware::charger_stops`); child stop in the chain only when pole B is in the child position; `CHG_TEST` (`set_charger_test`) moves the stops to the `_test` figures; standing load = `[standing_load] tau`; true capacitance from `[capacitor]`; charger power chosen so the corner's `[charger.time] to_adult` is met. `PlantConfig::with_figures(FigureCorners)` puts each figure at Low/Nominal/High | `plant.rs`, `hw.rs` | `does_it_shock.rs` (all), `voltage_sensors.rs`, `findings.rs` |
| FW-3 | **Done** (one departure) | `ChargeControl` rewritten: initial charge until the selected stop reads "at stop", then off with no top-ups; at "shock advised" one final top-up (until the stop reads "at stop" again — immediately if it still does — or 450 ms); countdown with the charger off. The 1 V-sag top-up and the "no top-up in the last second" rule are gone | `rescue.rs` | `ds3_…` (final top-up 96–246 ms measured), `decision_tests::shockable_when_already_charged_…` |
| FW-4 | **Done** | "Charged" = the stop has acted since `CHG_RUN` rose AND the own reading is in the mode's window; a stop outside the window is a fault. Window applied again from the end of the final top-up through the countdown (not during the analysis hold, where drift of up to ≈ 80 V is expected, D-69). The supervisor applies the window to its own reading before a permit | `config.rs` (`ChargeWindow`, `charge_window`), `rescue.rs`, `supervisor.rs` | `ds1`, `ds2`, `supervisor_tests` |
| FW-5 | **Done** | Stop-miss: own reading above 2,040 V (adult) / 1,200 V (child) with the selected stop not acted → charger off, capacitor emptied, fault `ChargerStopMissing`. Adult stop "at stop" below 1,000 V → `ChargerStopsEarly` | `rescue.rs` | `ds9_an_open_charger_string_never_shocks` |
| FW-6 | **Done** | Child over-voltage limit 1,215 V reading in both controllers (supervisor picks it from the planned voltage the main reports) | `config.rs`, `rescue.rs`, `supervisor.rs` | `ds2`, `ds7` |
| FW-7 | **Done** | Pole A child + adult stop selected: charge ended on the own reading at the child window centre (1,139 V). Pole A adult + child stop selected: new fault `NoAdultDose` at arming, CPR guidance, never a shock | `rescue.rs` (`begin_arming`) | `ds7_…`, `ds8_…`, `sequence_tests::mode_switch_contacts_…` |
| FW-8 | **Done** (no rule change) | Blanking rule unchanged; with top-ups gone it now covers only the initial charge and the final top-up | `rescue.rs` | `ds3_…` |
| FW-9 | **Done** | New HAL `MainHardware::sequence_capture_us` (input capture of `SEQ_ACT_M_N`, ≤ 0.1 ms). T-8/T-9 judge phase 1 against 10.6–12.1 ms, phase 2 (capture minus the test plan's 1.5 ms lead-in) against 7.2–8.2 ms, overall against 23.5–26.5 ms, all from `figures` | `hal.rs`, `selftest.rs`, `hw.rs` | `rev3.rs::fw9_a_phase1_cap_at_9_5_or_12_5_ms_fails_and_the_hardware_band_passes` (9.5 ms and 12.5 ms fail; band ends pass; also phase 2 at 6.9/8.5 ms fail) |
| FW-10 | **Done, pending Q-62** | `Config::ovp_rescue_policy` (default `OneResetPerRescue`, the recommendation). Supervisor keeps the highest of both readings over the last 100 ms; the first real trip in a rescue with that peak below the mode's stop-miss reading is recorded (`SupervisorOvpRescueReset`) and the latch reset once both read empty; a second trip, or one with a higher reading, latches `OvpTripped` as before. Main: a reading leaving the window in the countdown with a hold reading released waits up to a heartbeat timeout for the supervisor's report, then re-analyses (`OvpTripReanalysis`) instead of faulting. In standby: unchanged (not ready until a self-test passes) | `config.rs`, `supervisor.rs`, `rescue.rs`, `link.rs` | `ds10_one_spurious_over_voltage_trip_in_the_countdown` (shock after one reset at every corner), `ds10_with_never_reset_policy_…`, `fw10_a_second_over_voltage_trip_…` |
| FW-11 | **Part done**: (a) done; (b), (c) **not done** | (a) New module `supervisor_checks`: the supervisor's own "empty" (raw < 40 V AND main's report < 50 V), "agree" (2 % + 24 V) and "at plan", in millivolts at its tap, own unit tests; used for the real self-test permit and the shock permit. (b) constants checksum at link-up: not done (needs a link-protocol change on both sides). (c) `DRY_RUN` line: not done (needs a new HAL line each side and a plant gate) | `supervisor_checks.rs`, `supervisor.rs` | `supervisor_checks::tests` (4) |
| FW-12 | **Done** | Sequencer drops `CMD_HA`/`CMD_LB` if `SEQ_ACT_M_N` is not active 0.2 ms after the `CMD_LB` edge (`SequencerAbort::StartNotLatched`); new `SequencerLines::seq_active` | `sequencer.rs`, plant | `rev3_tests::fw12_cmd_ha_is_dropped_if_the_start_is_not_latched_within_0_2_ms` |
| FW-13 | **Done** | `test_permit_max_voltage` 50 V (from `[limits] test_permit_reading`) | `config.rs` | existing self-test tests |
| FW-14 | **Not done** | Switch and current checks at 40–50 V: the self-test still runs them near 0 V (REV3_NOTES §3.6) | — | — |
| FW-15 | **Not done** | T-10 (charger ratio), T-6 level test, T-11 child gate level: not written. The plant can already do `CHG_TEST` and the HAL has `set_charger_test`. See §5 for the integrator's changes to these steps | — | — |
| FW-16 | **Not done** | J-3 injection tests (`BTI_*`): no HAL lines or plant model yet | — | — |
| FW-17 | **Done** (unchanged) | 25 ms / 35 ms hold allowances kept; plant now uses `[timing.rescue] hold_not_held` 17 ms and `hold_held_from_cold` 22 ms | `config.rs`, plant | rev3 hold tests |
| FW-18 | **Done**; two scenarios cannot be run as written | `aed-sim/tests/does_it_shock.rs`: DS-1, DS-2, DS-3, DS-6 (as far as possible), DS-7, DS-8, DS-9, DS-10, DS-11; DS-4 present but `#[ignore]`d with its reason; DS-5 approximated (below). Plant figures only from `figures`; the energy-band pass criterion from §V4.4 (not in the table) | `does_it_shock.rs` | §2 |
| FW-19 | **Done** | This document names the plant's limits beside each claim (§3) | — | — |
| FW-20 | **Done** | Compression detector: over each quiet 2 s (chest "hands off" throughout), white noise estimated from second differences; above 10 mΩ RMS the signal is `Noisy`, so the rescue declares compression sensing failed after its usual 5 s and relies on the heart signal (D-38) | `aed-cpr/src/detector.rs`, `settings.rs` | `aed-cpr::tests::fw20_a_quiet_channel_noisier_than_10_mohm_is_reported_noisy` |

Also done at the integrator's request (§5): the first `OVP_RST` after switch-on waits ≥ 10 ms
(`supervisor::OVP_FIRST_RESET_AFTER_MS`).

## 2. What the "does it shock" tests showed [SIM, this plant only]

Corners (HARDWARE_DESIGN §RC.3): **all-low** = every figure at its low end (stop low, τ 199 s, C 95 µF, fastest
charger, both sensors reading low by 1 % + 7 V, earliest timings), 3 s countdown; **all-high** = every figure
high, 4 s countdown; **mixed-i** = stop high, main sensor low, supervisor high, τ short, 4 s; **mixed-ii** =
stop low, main high, supervisor low, τ long, 3 s; each mixed corner also with C at 95 and 105 µF. The 4 s
countdown is run as a 4 s configured countdown, which gives the same droop as a 3 s countdown stretched by
the chest check (DS-5 is covered only in this sense). Pass band (§V4.4 with C ±5 %): adult −7.3 … +9.0 %,
child −9.7 … +12.2 % of 150 J / 50 J. Time budget: pads on → shock ≤ 0.2 + 12 + 0.45 + 4 + 1 s = 17.65 s.

DS-1 / DS-2 (VF, compressions stop at the analysis start), delivered energy against the target:

| Corner | Adult 25 Ω | Adult 80 Ω | Adult 175 Ω | Child 25 Ω | Child 60 Ω | Child 175 Ω | V at pulse (adult / child) |
|---|---|---|---|---|---|---|---|
| all-low | −5.2 % | −5.8 % | −5.6 % | −3.9 % | **−8.3 %** | −8.1 % | 1,925 / 1,119 |
| all-high | +7.9 % | +4.8 % | +4.6 % | **+11.1 %** | +3.3 % | +3.0 % | 1,965 / 1,151 |
| mixed-i | +2.2 % | +0.3 % | +0.3 % | +5.2 % | −1.0 % | −1.0 % | 1,953 / 1,144 |
| mixed-i, C 95 µF | −2.4 % | −3.0 % | −2.8 % | +0.5 % | −4.2 % | −3.9 % | 1,953 / 1,144 |
| mixed-i, C 105 µF | +6.6 % | +3.5 % | +3.3 % | +9.7 % | +2.0 % | +1.7 % | 1,953 / 1,144 |
| mixed-ii | +0.2 % | −1.6 % | −1.6 % | +1.6 % | −4.4 % | −4.4 % | 1,934 / 1,124 |
| mixed-ii, C 95 µF | −4.3 % | −4.9 % | −4.7 % | −2.9 % | −7.5 % | −7.2 % | 1,934 / 1,124 |
| mixed-ii, C 105 µF | +4.5 % | +1.5 % | +1.3 % | +5.9 % | −1.5 % | −1.8 % | 1,934 / 1,124 |
| nominal | +1.9 % | +0.0 % | +0.1 % | +4.0 % | −2.1 % | −2.1 % | 1,951 / 1,138 |

**Every corner shocked**, 10.3–12.4 s after the pads went on, with no `VoltageNotAtPlan` refusal, no
"unable to analyse", and no fault. The tightest results are the child at the all-high corner, 25 Ω (+11.1 %
against +12.2 %) and the child at all-low, 60 Ω (−8.3 % against −9.7 %).

Other scenarios [SIM]:

| # | Result |
|---|---|
| DS-3 (compressions continue 0.7 / 2 / 4 s) | Shock at every corner; final top-up 96–246 ms (≤ 450 ms); longest stop-to-advice gap reached 6.2 s |
| DS-4 (advice ≈ 10 s after the stop) | **Fails / cannot be reached** (ignored test, reason recorded): with compressions continuing 5 s the 12 s analysis limit ends the analysis with "Unable to analyse. No shock." at every corner except all-high, before any decision. Not caused by the charging: no shock is lost to the charge. See §4 |
| DS-5 | Covered only as the 4 s configured countdown in the all-high and mixed-i corners: the window held to the end |
| DS-6 (persistent VF, 1,300 s, 45 °C, all-high corner) | 10 shocks, all delivered, all in band, no heat hold, peak inside 46.7 °C. 20 shocks are not possible with the 2-minute CPR period (§4) |
| DS-7 (child position, adult stop selected) | Child shock at every corner (−10.0 … +0.2 %); highest true voltage 1,158 V, below the child gate's lowest 1,236 V. **Note:** at mixed-ii with C 95 µF the energy is −10.0 %, outside the −9.7 % child band; DS-7's pass criterion in §RC.3 does not name an energy band, so the test does not assert one; reported here as a finding (the firmware-stopped child charge sits at the window centre, 1,139 V reading, lower than the hardware stop) |
| DS-8 (adult position, child stop selected) | Never a shock; `NoAdultDose` fault; highest voltage ≈ 430 V (the switch-on self-test charge) |
| DS-9 (charger stop never acts) | Never a shock; stopped either by the main's stop-miss (`ChargerStopMissing`) or, when the supervisor's sensor reads high, first by the supervisor's own 2,070 V limit (`Supervisor(Overvoltage)`). Highest true voltage 2,068 V at all-low — **3 V below the over-voltage latch's lowest trip (2,071 V)**: see §4 |
| DS-10 (one spurious latch trip 1 s into the countdown) | With the recommended Q-62 policy: one reset, re-analysis, one shock in band at every corner (18.4–22.5 s after pads on). With `NeverReset`: no shock, fault, CPR guidance. A second trip in the same rescue: latched, no shock |
| DS-11 (asystole, normal rhythm; adult and child; every corner) | Never a shock, never a countdown, no fault |

## 3. What the simulated device still does not model (S-11) — read beside every result above

* **Charger.** Constant power set so the charge time matches `[charger.time] to_adult`; no LT3751 refresh-clock
  limit (J-13, SIM-E2 open), no switching ripple or noise on the stop comparators (SIM-E1), no tap-filter lag:
  the comparators are ideal with 2.6 V hysteresis. The stop band's high end already includes the 1.5 V overshoot
  (bands.py); the plant uses the band itself as the final voltage.
* **`CHG_SESSION` and `CHG_RUN`** are one line in the HAL and the plant.
* **Sensors.** Constant gain and offset at the corner; no noise, drift, or temperature change during a run;
  readings every 1 ms (the AD7171's 8 ms rate is not used in these tests).
* **Standing load** is one time constant; no dielectric absorption, no voltage dependence of the leakage.
* **Capacitor and pulse.** The aed-waveform exponential model with a fixed 5 Ω internal resistance; patient
  purely resistive; true capacitance varied, planner at the nominal 100 µF.
* **Over-voltage latch** has an exact threshold and no input filter (C-1's ≈ 85 µs filter is not modelled).
* **Child delivery gate (`CHILD_V_OK`)** is not modelled at all: DS-7/DS-8 only check the voltage reached.
* **Not modelled:** `DRY_RUN`, the J-3 injection lines, the T-10/T-11/T-6 level tests, `MODE_CHILD_N`, any
  separate `MODE_HW_RB_N` timing; the relay figures are estimates (no relay chosen, D-64).
* **Timing figures the table lacks** keep their revision 0.3 values in the plant (listed in §6).
* The aed-core unit-test board ("mock") is simpler still: its stops are the nominal figures only.

## 4. Change-order items that were wrong or could not be done as written

1. **DS-4 cannot be produced as written.** A decision ≈ 10 s after the charger stops needs the analysis to
   decide ≈ 13–16 s after it started (charge 3.3–5.9 s), but the analysis time limit is 12 s. The longest gap
   reached was 6.2 s (DS-3, 4 s of compressions). The DS-4 test is kept, `#[ignore]`d, with this reason.
   The design authority should restate DS-4 (for example "the latest decision the 12 s limit allows").
2. **DS-6 "20 shocks in 1,300 s"** is not possible with the 2-minute CPR period between analyses (one shock
   about every 130 s): 10 is the most. The heat assumption in §V4.5 (20 shocks in 1,300 s) is therefore
   pessimistic by about 2×; the test asserts ≥ 9 shocks, all in band, no heat hold.
3. **FW-2 overshoot.** The change order asks for "overshoots by up to 1.5 V" on top of the stop; the table's
   stop band already includes it at its high end, so adding it again would double-count. The plant uses the
   band as the final voltage (departure, recorded here).
4. **FW-5 and `CHG_TEST`.** "Stops early below 1,000 V outside a `CHG_TEST` charge": the firmware has no
   `CHG_TEST` charge yet (FW-15 not done), so the check is always active; T-10 must suspend it.
5. **DS-9 margin (finding).** With the main sensor reading low by its full error, the stop-miss limit
   (2,040 V reading) corresponds to a true 2,068 V; the over-voltage latch's lowest trip is 2,071 V
   (2,065.8 V after the integrator's announced update, which would make it *below* that point). In this
   fault (charger stop never acts) the hardware latch may trip before the firmware's stop-miss check. That is
   a safe outcome (the latch empties the capacitor), but the two limits are not ordered as §V4.3 implies for
   this case; worth a line in §V4.3.
6. **DS-7 energy (finding).** The firmware-stopped child charge (FW-7) sits at the window centre, 1,139 V
   reading; at the low capacitor tolerance and a main sensor reading high the child energy was −10.0 %,
   just outside the child band. DS-7's pass rule names no band; the design authority should say whether it
   should.
7. **FW-11 (b), (c), FW-14, FW-15, FW-16 not done** in this round (time); nothing in them is blocked by the
   design, except that FW-15 has changed (§5).

## 5. Integrator update received during the work (applied or recorded)

1. **T-6 OVP level test (FW-15) changes** (WP-C DEP-C2): it now runs inside the weekly full-energy charge with
   the adult stop selected, `CHG_TEST` low and `OVP_TEST` high; `OVP_TRIP` must rise with the supervisor's own
   reading in 1,486.2 / 1,503.5 / 1,520.8 V. **Not implemented** (FW-15 not done). When it is written it must
   take the band from `figures::limits::ovp_test_trip`; **that figure is pending the integrator's update** —
   the generated `figures.rs` still carries 295.5 / 302.5 / 309.5 V.
2. **Reading lag:** T-6 and T-11 must correct the supervisor's reading by (12 ms AD7171 + 1.5 ms tap filter) ×
   the measured charge rate before comparing. Not implemented (FW-15); the two lags should be table figures.
3. **T-11 window** 1,243.4 / 1,251.3 / 1,259.1 V reading (`limits.child_delivery_gate_t11_reading`, to be
   added). Requested figure; not implemented.
4. **Other coming figure changes** (`limits.ovp_latch` 2,065.8 / 2,104.4 / 2,140.0, `limits.child_delivery_gate`
   1,235.0 / 1,251.3 / 1,267.6): the plant and the scenario tests read these from `figures` and need no edit;
   after the table changes, run `cargo run -p aed-figgen` and `cargo test --workspace`. With the new latch
   minimum, re-check DS-9 (§4 item 5): at the all-low corner the latch (2,065.8 V) would now trip before the
   stop-miss check (≈ 2,068 V true); the DS-9 test accepts either check acting but **not** a supervisor
   `OvpTripped` fault — it may need that third outcome added (a test expectation, not a figure).
5. **Switch-on `OVP_RST` ≥ 10 ms after the supervisor's 3.3 V rail** — done (`OVP_FIRST_RESET_AFTER_MS`, on the
   supervisor's own clock, which starts with its rail).
6. **Pins (WP-B), recorded only; the logic uses the HAL traits and holds no pin numbers:** `BR_FAULT_N` on two
   main-controller pins, PA1 (TIM5_CH2 input capture) and PE15 (TIM1 break input); `SEQ_ACT_M_N` PF8 = TIM5_CH3
   (the FW-9 input capture, `sequence_capture_us`); `SEQ_DONE_M_N` PF9 = TIM5_CH4; PF7 (`MODE_CHILD_N`) must
   stay a plain GPIO input (it is also TIM5_CH2 in AF2 — the board layer must not select AF2 on PF7 while PA1
   uses TIM5_CH2). Full table: `capture-notes/WP-B.md` on branch `worktree-agent-a8ac08ab1f9bde070`.

### 5b. Integrator update 2 (WP-E, charger)

1. **Test ratio 1/5.614**, test stops adult 347.8 / 351.5 / 358.2 V and child 202.4 / 205.2 / 211.5 V, new
   figure `test_scale`: the plant takes the `_test` stops from `figures` and follows at merge. T-10 itself is
   **not implemented** (FW-15); when written its windows must come from `[charger.stop] adult_test / child_test`
   (plus 1.8–3.6 V reading lag), not 349 ± 15 / 204 ± 12.
2. **Stop bands, overshoot, hysteresis, charge time**: taken from `figures` (no code change needed; the plant
   uses one hysteresis for both stops — 2.63 / 2.65 V would need two figures). The **pessimistic 7.43 s charge**
   was run: `does_it_shock.rs::slow_chargers_and_a_stop_just_before_the_advice_still_shock` (all-high corner,
   charge 6.21–7.43 s, with and without compression sensing): **shock in band inside the time budget in every
   case** [SIM]; slowest pads-on-to-shock 13.4 s against a 17.65 s budget.
3. **T-10 ceiling ≈ 375 V reading** (shorted test resistor/FET): **not implemented** (T-10 not written).
4. **Reading rises while `CHG_RUN` is low, or keeps rising after the selected stop reads "at stop"**: **done**.
   A rise of more than 20 V (firmware choice: above the 0.07–0.33 V overshoot and the 1 V resolution, below the
   66 V to the over-voltage limit) → charger off, capacitor emptied, new fault `ChargerRunsWhileOff`
   (`rescue.rs`, `CHARGER_RUNAWAY_RISE_V`). Test: `a_charger_running_with_chg_run_low_is_faulted_and_never_shocks`
   (charger stuck on 7 s into the analysis, every corner: `ChargerRunsWhileOff`, no shock, highest 2,010 V true
   at all-high). `CHG_SESSION` is not a separate line in the HAL (§3), so "lower `CHG_SESSION`" is the same call.
5. **T-10 in the child position too**: not implemented (T-10 not written); recorded for FW-15.
6. **Stop not yet re-armed at "shock advised"**: the final top-up already does not need a new stop edge — the
   stop reading "at stop" at the moment `CHG_RUN` rises counts at once, and the countdown's window check then
   decides. Covered by the slow-charger test above: without compression sensing the advice came **2 ms and
   212 ms after the stop** and before it (−208 … −660 ms, i.e. during the charge), and every case shocked in band.
   With compression sensing the advice never came sooner than 1.2 s after the stop (a "shock" answer reached
   while blanked waits for the chest to be seen again). The 450 ms allowance comes from
   `[timing.rescue] final_topup`.
7. **Start delay 14.7 ms (+13.7 ms per enable)**: `Config::charger_start_ms` is taken from
   `[charger.time] start_delay` max (now 15 ms) and follows the table at merge; if the table's figure becomes
   28.4 ms, the silent-stop logic's `charger_stall_ms` (200 ms) still exceeds it (checked by the configuration).

## 6. Figures to change or add in system-figures.toml (requests; the table was not edited)

Missing (the plant keeps a typed revision 0.3 value, marked "not in the table" in `plant.rs`):

| Key (proposed) | Value used now | Source of the value used |
|---|---|---|
| `[timing.sequencer] btok` min/nom/max | 4.74 / 5.13 / 5.52 ms | LR §1.3 (rev 0.3) |
| `[timing.sequencer] detector_collapse` min, nom | 4.63 / 6.63 ms | LR §1.2 |
| `[timing.sequencer] reservoir_fill` | 74 / 86 / 99 ms | LR §3.2 |
| `[timing.sequencer] relay_transfer_slow` | 23.7 / 27.3 / 31.8 ms | LR §3.1 |
| `[timing.sequencer] relay_transfer` min | 15.9 ms (= nom) | LR §3.2 |
| nominals for `rail_ready`, `xfer_after_rest`, `coil_start_window`, `coil_cap`, `rearm` | middle of the band | — |
| `[timing.rescue] hold_held_from_cold` min/nom, `hold_not_held` min/nom | 19.2 / mid; 1.4 / 1.7 ms | rev 0.3 R3 §2 (pre-FIX circuit) |
| `[limits] ovp_reset_min` | 100 µs | controller capture (rev 0.3) |
| `[charger.time] start_delay` min/nom | 5 / 10 ms | rev 0.3 model choice |
| `[energy] adult_band`, `child_band` (pass criteria) | −7.3…+9.0 %, −9.7…+12.2 % | §V4.4 |
| discharge path resistance per path | 4.0 kΩ (plant) vs 4.5 kΩ (§B5.3) | model choice |
| bridge test load, internal resistance | 200 Ω; 5 Ω | §B14.4; D-23 |
| AD7171 lag, tap filter lag (for T-6/T-11) | — | integrator update §5 |
| `limits.child_delivery_gate_t11_reading` | — | integrator update §5 |
| `[charger.stop] hysteresis_adult`, `hysteresis_child` (2.63 / 2.65 V) | one value, 2.6 V | integrator update 2 |
| `[charger.time] to_adult` pessimistic case (7.43 s) | run in a test by setting the charger power | integrator update 2 |
| `[charger.stop] test_scale` (5.614) | — (plant uses the `_test` stops directly) | integrator update 2 |

Looks inconsistent:

* `[charger.stop] rate_full_charge` (205 V/s at 1,950 V nominal → ≈ 40 W) and `[charger.time] to_adult`
  (3.74 s nominal → ≈ 52 W from 0 V) imply different charger powers. The plant follows `to_adult`.
* `[charger.stop] adult` / `child`: `max` includes the 1.5 V overshoot but `nom` does not; the table should
  say so in the entry.
* `[limits] ovp_test_trip`: pending the integrator's change (§5).

## 7. Existing tests changed, and why

* `voltage_sensors.rs::delivered_energy_at_the_edges_…` and `findings.rs::child_energy_at_the_top_…`: the
  "charger regulating at the window edge" no longer exists (no set point); they now put the stop at the ends
  of its band with both sensors erring towards the window centre.
* aed-core mock board: planner voltages 1,950 / 1,150 V (were 1,800 / 1,000, outside the new windows); its
  charger stops at the nominal hardware stop and reports the comparators.
* `decision_tests::shockable_when_already_charged_…`: a brief `Charging` state (the final top-up) now comes
  between the advice and the countdown; analyser answer at 11 s (the mock charge to 1,973 V takes ≈ 9.6 s).
* `rescue_tests` "charger runs away": now ends in `ChargerRunsWhileOff` (the new WP-E problem 6 check sees
  the rise first), was `ChargeOffTarget`.
* `rev3.rs` frozen-timer phase-1 cap: band ends from `LatchTiming` (figures: 11.92 ms, was a typed 11.85 ms).
* `fresh_window.rs` D-47 hands-off timings: upper ends raised by the final top-up's 450 ms (D-69); measured
  10.54 s and 9.46 s (were 10.0–10.5 s and 9.2–9.4 s).
* **`scenarios.rs` `slow-hands-off` (finding):** the responder compressing 2.5 s into the analysis no longer
  hears "Do not touch the patient": with the v0.4 charge (≈ 3.8 s nominal) the compressions fall entirely
  inside the charge, when compression readings are thrown away (D-67), so the device does not see them. The
  shock still follows correctly. The reminder check is kept as a separate `#[ignore]`d test with this reason,
  for the owner's Q-58 decision; it was not adjusted to pass.
* Child-voltage expectations 950–1,050 V → 1,100–1,160 V; disagreement fault case 100 V → 80 V offset (100 V
  on top of the 1,973 V stop crossed the 2,070 V limit first); supervisor bench planned voltage 1,950 V.

## 8. Verification

Run on 5 December 2026 in `firmware/` with the pinned toolchain (1.99.1), commands as in
`.github/workflows/firmware.yml`, plus `cargo fmt --check`:

* `cargo fmt --check`: clean.
* `cargo clippy --workspace --all-targets -- -D warnings`: clean.
* Device crates build for `thumbv8m.main-none-eabihf`: yes.
* `cargo test --workspace`: **601 passed, 0 failed, 5 ignored** (was 578 passed, 3 ignored). The two new
  ignored tests are findings, not passes: DS-4 (§4 item 1) and the slow-hands-off reminder (§7).
