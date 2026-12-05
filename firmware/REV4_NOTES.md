# Firmware notes for hardware design revision 0.4

Written 4–5 December 2026 by the firmware work (AI-assisted), for the integrator. **SIMULATION ONLY.**
Everything below was checked against a hand-written computer model of a circuit that has not been built.
Nothing here is safe or ready for use on a person or animal. Every hardware number the firmware and its
simulated device use now comes from `hardware/aed-main/system-figures.toml` (issue 1), where each figure is
calculated [CALC], simulated [SIM] or estimated [EST]; none is measured. NOT FOR CONSTRUCTION — unreviewed design.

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
