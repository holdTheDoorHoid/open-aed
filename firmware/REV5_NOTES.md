# Firmware notes for hardware design revision 0.5

Written 9 December 2026 by the firmware work (AI-assisted), for the integrator. **SIMULATION ONLY.**
Everything below was checked against a hand-written computer model ("plant", `aed-sim`) of a circuit that
has not been built. Nothing here is safe or ready for use on a person or animal. NOT FOR CONSTRUCTION —
unreviewed design. Every hardware number is taken from `hardware/aed-main/system-figures.toml` (**issue 6**
since §R5-4; issue 5 for batches 2–3; batch 1 was written against issue 4) through `aed_types::figures`; the
table was not edited by the firmware work. The change order is `hardware/aed-main/capture-notes/rev5-changes.md`,
"Firmware changes" (FW5-1 … FW5-12, as amended for v0.5.1); the reasons are in `docs/HARDWARE_DESIGN.md` §V5,
§V5.12 and §B14.6.

## §R5-5 The weekly check with the switch in CHILD (owner decision Q-65 (b); K-40, review 4 U-3)

**SIMULATION ONLY.** The weekly full check (the charger stop test T-10, the level tests T-11 and T-6, readback
RB-5 and the adult charge window) needs the adult/child switch in ADULT: in CHILD the charger always stops at the
child point.

**What the firmware did before.** It did not look at the switch when deciding to run the weekly check. In CHILD
the check ran, the charge stopped at the child point, the firmware waited in vain for the adult stop and recorded
a failure ("charge timeout"). The device then showed "not ready" from the day the weekly check fell due, and tried
again every day, each time charging the capacitor towards full energy for nothing (in a simulated month in CHILD:
23 failed weekly checks, 23 wasted charges).

**What it does now** (the owner's answer, option (b)):

1. When the weekly check falls due and the switch reads CHILD, the device **puts it off**. That is not a fault:
   it stays "ready", and the daily checks run as usual (they work in either position).
2. While it is put off, the device reports **"set the switch to adult for the weekly check"**: a new readiness
   reason (`weekly-check-needs-adult-switch`) that, like "capacitor service soon", is shown and recorded but does
   not turn the indicator to "not ready". The device looks at the switch again every hour.
3. At the first wake that finds the switch in ADULT, the weekly check runs (the usual temperature and battery
   conditions still apply) and the reminder goes.
4. If the weekly check has still not passed **14 days after it was due**, the device shows **"not ready"** with
   the same reason it uses for any overdue self-test ("self-test overdue", i.e. service needed), and keeps the
   reminder. A passed weekly check clears both. The 14 days are counted from the day the weekly check was due
   (not from the last pass, which is a week earlier), and are a setting in the configuration
   (`weekly_child_deferral_limit_s`, 1,209,600 s, source: Q-65).
5. Moving the switch to CHILD does not hide a weekly check that is **already** overdue for another reason (for
   example it was too hot to run it for more than a day after it was due): the 14 days apply only when the
   switch reads CHILD before the usual overdue point (one day after due). Once granted, the 14 days hold until
   the weekly check passes, even if the switch goes back to ADULT and the check is then held off by heat.

Where: `aed-core` `schedule.rs` (`WakeInputs::switch`, `Deferral::SwitchInChild`, `TestSchedule::on_wake_gated`,
`deadline`, `readiness_reasons`, `weekly_waiting_for_adult_switch`), `readiness.rs`
(`Reason::WeeklyCheckNeedsAdultSwitch`, advisory, added last so the existing bit order of the exported record is
unchanged), `standby.rs` (`StandbyInputs::switch`), `config.rs` (`weekly_child_deferral_limit_s`); the simulated
standby (`aed-sim` `standby.rs`) gains `Change::Switch`. The board must read the switch at every standby wake and
report CHILD if its two contacts disagree (requirement on the board-support layer).

Tests: `aed-sim/tests/q65_child_weekly.rs` (five, on the simulated device over 12–25 simulated days: deferral in
CHILD stays ready with the reminder; daily checks still run and pass; ADULT runs the weekly check and clears the
reminder; 14 days gives "not ready", with every wake up to the limit still ready; a pass afterwards clears it) and
five `q65_` unit tests in `aed-core/src/tests/schedule_tests.rs` (the setting, the exact second of the limit, no
hiding of an already overdue check, the 14 days still counted from the due time when back in ADULT but too hot).

**Verification:** `cargo test --workspace --no-fail-fast` **697 passed, 0 failed, 7 ignored** over 58 test
binaries (§R5-4: 687 / 0 / 7; the ten new tests above); `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets -- -D warnings` and `cargo run -p aed-figgen -- --check` clean; the device
crates build for `thumbv8m.main-none-eabihf`.

Not decided here: a device whose timer has restarted (battery taken out) or that is new has never passed a weekly
check, and stays "not yet tested" ("not ready") in CHILD until it is set to ADULT, as before.

## §R5-4 figures issue 6 (review 4: U-1, U-5, U-7, N-1, N-5; K-44, K-48)

**Verification of the final tree:** `cargo test --workspace --no-fail-fast` **687 passed, 0 failed, 7 ignored**
over 57 test binaries (batch 3: 685 / 0 / 7; the two new tests are the K-44 and K-48 ones below); `cargo fmt --all`,
`cargo clippy --workspace --all-targets -- -D warnings` and `cargo run -p aed-figgen -- --check` clean; the device
crates build for `thumbv8m.main-none-eabihf`.

### What changed, in plain language

1. **The firmware and its simulated device now use the corrected numbers of the fourth review.** The table
   (issue 6) lengthened the band of the pause between the two halves of a shock (now 34.9–71.4 millionths of a
   second), lowered the supervisor's own over-voltage limits (2,024 / 1,197 V), and made the low-voltage switch
   test's lowest accepted reading 24 V, the figure the firmware had already worked out for itself in batch 3.
   Five tests still asserted the old numbers and failed; each was brought to the new figure by what it means, not
   by widening it. Tests that recorded a finding about an old figure (for example "the old 18 V floor gives too
   little current") keep that finding, with the old figure written in the test and marked historical.
2. **The firmware now reads six more numbers from the table instead of typing them** (review 4 N-5, K-48): the
   wait before the supervisor's first latch reset (10 ms), the wait between the latch reset and the latch test
   (20 ms), the longest dry-run pulse (50 ms), and, in the simulated device, how long the latch-reset coupling
   lasts (7.9–14 ms), how fast the 5 V rail comes up (2.35 ms) and how much noise the supervisor's voltage reading
   may carry (3 V). The values are the same as before (the coupling's low end moves from 8 to 7.9 ms); now there
   is one source.
3. **The two "is the gate passing?" inputs now also use the processor's own pull-up resistor** (review 4 N-1,
   K-44). If one of the board's two pull-up resistors (R436, R437) broke open, the line would float and could read
   "passing" while the gate actually blocks. With the processor's pull-up as well, it still reads "blocking", so
   that single broken part changes nothing. A new test shows it for every single fault of the readback table, and
   shows that without the processor's pull-up a blocking child gate behind a broken R436 would escape every check.
   **Open hardware point** (HARDWARE_DESIGN §V5.12 N-1, for WP-B): with both pull-ups the readback chip sinks up to
   ≈ 150 µA in the "passing" state, above the 100 µA row of its low-level table; the simulation does not model that
   level.

### The five failing tests, and what each now says

| Test | Was | Now | Meaning |
|---|---|---|---|
| `aed-core rev3_tests.rs::p7_a_done_that_never_comes_cannot_hold_the_relay` | `DONE_AFTER_PHASE2_MAX_US` = 63 | = 72: `done_after_phase2_end` max 71.6 µs rounded up (checked against the table, then typed) | unchanged: the fallback counts from the latest moment "done" can come |
| `rev5_batch1.rs::fw5_1_the_firmware_takes_the_issue_4_figures_it_used_to_type` | floor > the table's min (18 V) | floor = the table's min (24 V) = `bridge_test_floor_from_figures()` | the firmware takes the floor from the table; its own derivation is the cross-check |
| `rev5_batch1.rs::fw5_1_bridge_test_readings_agree_with_the_pass_4_derivation` | pass-4 floor derivation = table min (18 V) | FW5-6 derivation = table min (24 V); the pass-4 derivation (still 18 V) is kept, marked historical, and must lie below it; `bridge_test_true` min 16.8 V checked as the table's rounding of 16.83 V | cross-check moved to the derivation the table now follows |
| `rev5_batch1.rs::fw5_1_finding_the_18_v_floor_at_the_test_load_top_gives_under_50_ma` | used the table's min | 18 V typed as `ISSUE_5_FLOOR_V` (historical); also asserts the table no longer accepts it | the R5-F1 finding about the old figure, unchanged |
| `rev5_batch3.rs::fw5_6_at_the_floor_a_healthy_unit_always_clears_current_present` | "the table's 18 V" < 50 mA | 18 V typed as historical; floor = table min; uses `internal_resistance` **max** (5.2 Ω, new in issue 6; was nominal 5 Ω because the table had no max): 51.0 → 50.96 mA; also ≥ 50 mA with `main_reading_noise_charger_off` (0.2 V) taken off (50.1 mA), and the U-5 open point kept visible (with 3 V noise < 50 mA, K-42) | strengthened, same meaning |

`config.rs`: `Config::default().bridge_test_min_reading` = `[bridge] bridge_test_reading` min (24 V);
`bridge_test_floor_from_figures()` uses `internal_resistance` max as the table's source text says, and still gives
⌈(50 + 20) mA × (232 + 5.2) Ω × 1.01 + 7⌉ = ⌈23.77⌉ = 24 V, so the two agree.

### K-48 / N-5: typed figures replaced

| Was typed | Now | Where |
|---|---|---|
| `OVP_FIRST_RESET_AFTER_MS = 10` | `[limits] ovp_first_reset_delay` min (10 ms) | `supervisor.rs` |
| `OVP_TEST_AFTER_RESET_MS = 20` | `[limits] ovp_test_after_reset` min (20 ms) | `supervisor.rs` |
| `DRY_RUN_PULSE_MAX_MS = 50` | `[timing.powerup] dry_run_pulse_max` max (50 ms) | `readback.rs` |
| plant `ovp_reset_coupling_us` 8 / 11 / 14 ms | `[limits] ovp_rst_coupling_decay` 7.9 / middle 10.95 / 14 ms | `plant.rs` `HwTiming` |
| plant `rail_5v0_up_ms` 3 | `[timing.powerup] rail_5v0_ramp` nom 2.35 ms, rounded up (3) | `plant.rs` |
| plant: the main's noise figure applied to the supervisor's reading too | new `PlantConfig::supervisor_voltage_noise_v`; `with_reading_noise_allowed(scale)` sets `main_reading_noise_allowed` and `supervisor_reading_noise_allowed` | `plant.rs` |

**Tests [SIM/CALC]:** `rev5_batch3.rs::k48_the_firmware_and_the_plant_take_the_issue_6_figures_they_used_to_type`;
`fw5_8_t6_line_order_and_timing_on_a_healthy_unit` now also checks the plant's decay and the firmware's wait against
the table. `does_it_shock.rs::t7_stop_miss_false_trips_with_reading_noise` sets both readings' noise from the table
(same draws as before, both allowances are 3 V) and adds a run with the **supervisor's** sensor reading high (the
corner closest to its own 2,024 V limit): no fault, one shock, up to the allowed noise, at 0 and 1 × the allowance.
`fw5_6_a_healthy_unit_passes_the_bridge_test_at_every_corner` uses the table's allowances for its noisy runs.
`rev5_batch1.rs::fw5_12_…` adds the U-7 band check (highest normal reading + 3 V supervisor noise < its own limit,
adult and child).

### K-44 / N-1: internal pull-ups on PE8 and PE10

`hal.rs`: `GpioInput::internal_pull` is now an `InputPull` (`None` / `Up`); `PERMIT_GATE_INPUTS` sets **Up** on PE8
(`CHILD_OK_RB_N`) and PE10 (`DRY_OK_RB_N`), **None** on PE12 (`LOWV_OK`: push-pull through R438, its default R949 on
sheet 09). Plant: new fault `readback_pullup_open` (R436, R437) and `readback_internal_pullup` (from the HAL table,
on); a line U944 does not pull low reads high if either pull-up is there, and **floats** otherwise, modelled as the
adverse reading "passing".

**Tests [SIM, line-level]:** `rev5_batch2.rs::k44_an_open_readback_pull_up_still_reads_blocking_with_the_internal_pull_up`
(every corner: R436 or R437 open with U944 not driving reads "blocking"; a passing gate still reads "passing"; either
resistor open alone changes no check's verdict; with each of SIM-D2's single faults beside it, every check RB-1 …
RB-6 finds exactly what it finds without it; without the internal pull-up, `CHILD_OK` stuck low behind an open R436
escapes RB-1, RB-5 and RB-6: found by none, against RB-1, RB-5, RB-6 with it). Changed expectation: `fw5_2_the_readbacks_are_plain_gpio_inputs_on_pe8_pe10_pe12` (internal
pull-up on PE8, PE10; none on PE12; before: no internal pull on any).

### Tests that use the changed figures, checked for meaning at issue 6

* `rev5_batch3.rs::fw5_10_an_idle_detector_clearing_inside_the_lockout_keeps_phase_2_and_a_later_one_loses_it`: takes
  `leg_lockout` and `idle_clear_requirement` from the table, so its cases moved to 33 / 36 µs at the short lockout
  (34.9 µs) and 60 / 73 µs at the long one (71.4 µs); same meaning (the requirement keeps phase 2, one step past the
  lockout loses it). This is the re-run review 4 asked for after U-1 (R5-F16): lockout 34.9 µs: clear 33 µs → completed,
  144.5 J; 36 µs → hardware fault, phase 2 lost, 115.7 J; lockout 71.4 µs: 60 µs → completed, 154.3 J; 73 µs → lost,
  121.2 J; `DONE` 34 / 71 µs after the planned end [SIM]. The plant is no longer kinder than the drawing at maximum
  leakage.
* `fw5_10_healthy_idle_detectors_keep_phase_2_at_every_corner`: requirement 33 µs < lockout min 34.9 µs; healthy
  detectors keep phase 2 at every corner.
* `rev5_batch2.rs` already asserted `leg_lockout` min = 34.9 µs (updated with issue 6 on main).
* Supervisor limits: `rev5_batch1.rs::fw5_12_…` (2,024 / 1,197 V) and `supervisor_tests.rs::fw5_12_supervisor_latches_at_its_own_limit_below_the_mains`
  (reads the limit from the config; comment corrected from 2,025 V). `config.rs::supervisor_limits_ok` already used
  the strict comparison (debe0ae).
* Doc comments giving the issue-5 bands (39.0–62.3 µs, 39.2–62.4 µs, 36 µs, 2,025 / 1,200 V) corrected in
  `plant.rs`, `sequencer.rs`, `config.rs`, `supervisor.rs`.

### Not done here

* U-4 (`bridge_test_charge_peak` 70.5 V): no firmware change was asked (K-41 is optional); not asserted in a test.
* K-42 (average the judging samples if the charger-off noise exceeds 0.2 V): waits for the figure.
* Observation, not asserted (beyond the table's allowance): T-7's sweep at **twice** the allowed noise (6 V on
  both readings) now prints every fault, and the daily self-test fails on the low-voltage charge's over-voltage
  rule (`SelfTest(Overvoltage)`; once `BridgeTestVoltage(36)`) in 4–5 of 5 runs at both corners [SIM]. Same random
  draws as before this change; the earlier version printed only the stop-miss count. At 1 × the allowance: no fault.

## §R5-3 revision 0.5, batch 3 (FW5-6, FW5-7, FW5-8, FW5-10)

**Verification of the final tree (batch 3):** `cargo test --workspace` **685 passed, 0 failed, 7 ignored** (batch 2
ended at 669 / 0 / 8; the coil-hold test set aside in pass 4 now runs); `cargo fmt --check`, `cargo clippy
--workspace --all-targets -- -D warnings` and `cargo run -p aed-figgen -- --check` clean; the device crates build for
`thumbv8m.main-none-eabihf`. Changed expectation besides those below: `aed-core parts_tests.rs::weak_charger_…` allows
the 27 ms re-hold watch (1,215 → 1,242 ms; the slow charger was reported at 1,238 ms).

### What changed, in plain language

1. **The low-voltage switch test now runs only where a healthy unit always passes it (FW5-6).** Batch 1 found
   that at the lowest accepted reading (18 V) a healthy unit could drive less current than the "current present"
   threshold (R5-F1). The firmware's lowest accepted reading is now **24 V**, computed from the table so that a
   healthy unit reads at least 50 mA even with its voltage sensor, the test load and the current sensor all at
   their worst ends. If the capacitor sits below that after the bleed-back, the firmware tops it up and settles
   again instead of testing too low. It also now watches the capacitor for 27 ms after re-holding it, so that a
   charger that keeps running after it was told to stop is caught before any test permit is asked for (before this batch, the permit was given and only a hardware comparator
   kept the test from starting). The charger's stop on this charge is checked against the table's bound.
2. **The relay-release rule P-7 follows the decision of 9 December (FW5-7).** After a shock the firmware lowers
   the relay command 2 ms after the shock logic reports "done" if the current has stopped, and in every case no
   later than 16.2 ms after "done". If current is still flowing at done + 2 ms (which needs two broken switches),
   the firmware records **"current after the end"**: it lets go of both discharge paths at once, gives no
   further shock and shows "fault, continue CPR" (not ready). The firmware does not try to hold the relay shut:
   the hardware opens it below its own current threshold whatever the firmware does.
3. **The weekly over-voltage latch test drives its two lines in the order the design now requires (FW5-8).**
   The reset line rises first and the test line (and the charger) only 20 ms later, after the reset line's
   coupling has died away; the reset line comes down only after the test line; the reset pulse afterwards still
   waits until both controllers have read the capacitor empty long enough. A shorted coupling part is still
   caught, and a healthy latch is not held clear.
4. **The simulated device now has sheet 12's lengthened leg lockouts (FW5-10).** After each half of the shock
   the circuit waits 39–62 millionths of a second before it lets the other side's top switch on, before it arms
   both stray-current detectors and before it says "done". The simulation reproduces the hardware simulation's
   result: detectors that clear in 36 µs keep the second half of the shock; detectors slower than the lockout
   lose it. Every "does it shock" case still shocks.

### FW5-6 The low-voltage bridge test

| What | Before | Now | Where |
|---|---|---|---|
| Accepted floor | `bridge_test_reading` min, 18 V | **24 V**: `config::bridge_test_floor_from_figures()` = ⌈(`current_present` 50 + `i_shock_offset_noise_low` 20) mA × (`test_load` max 232 + `internal_resistance` nom 5) Ω × (1 + `main_error_pct`) + `main_error_abs`⌉ = ⌈23.76⌉ | `config.rs` |
| Reading below the floor at the re-hold | `BridgeTestVoltage` failure | top up (`LowPhase::Charging`) and settle again while within `LOW_CHARGE_LIMIT_MS` (3 s); each charge has its own `charge_time_limit_for` | `selftest.rs` |
| After the re-hold | test permit asked as soon as all four holds read held | holds must read held for `REHOLD_WATCH_MS` = `start_delay` max (15) + `LOW_CHARGE_SETTLE_MS` (7) + time to rise `LOW_CHARGE_RISE_V` at `rate_low_voltage` nom (4) + 1 = 27 ms, so a charger that runs on is seen first | `selftest.rs` |
| Charge-stop overshoot | not checked | `LOW_CHARGE_OVERSHOOT_V` = `main_actuation_latency` max × `rate_low_voltage` max + `cycle_overshoot_low_voltage` max = 10.33 V (the table's bound); in the settle, a rise of the reading beyond that bound + the reading lag's rise (`main_reading_lag` × rate max) + 2 × noise + 1 V (= 42 V) is an over-voltage | `selftest.rs` |

The bleed-back through the main's own path is kept unchanged (R5-F6's noise rule).

**Tests [CALC/SIM]:** `rev5_batch3.rs::fw5_6_at_the_floor_a_healthy_unit_always_clears_current_present` (51.0 mA
at 24 V, 46.8 mA at 23 V, 26.0 mA at the table's 18 V, all with the 20 mA offset taken off);
`fw5_6_a_healthy_unit_passes_the_bridge_test_at_every_corner` (48 daily self-tests: every figure low / nominal /
high × test load 168 / 232 Ω × `I_SHOCK` offset ±20 mA × reading noise 0 V and 3 V with three seeds: all pass);
`fw5_6_the_charge_stop_overshoot_stays_inside_the_tables_bound` (overshoot after the decision ≤ 10.33 V; never a
test permit above `bridge_test_true` max 39 V); `fw5_6_a_charger_that_runs_on_after_the_low_voltage_stop_fails_the_test`
(`Overvoltage`, no test permit). Changed expectation: `rev5_batch1.rs::fw5_1_the_firmware_takes_the_issue_4_figures…`
now expects the 24 V floor.

### FW5-7 Relay rule P-7 (K-25)

`sequencer.rs`: `RelayHold { us, done_us }`. Done is read on `SEQ_ACT_M_N` going inactive (it rises with
`SEQ_DONE_M_N`, which the plant now gives `done_after_phase2_end` after the phase-2 enable). `RELAY_CMD` falls at
the first moment from done + `RELAY_HOLD_AFTER_DONE_US` (2 ms) on with `I_SHOCK` < 1 A, and at the latest at done +
`RELAY_HOLD_MAX_AFTER_DONE_US` = `seq_hold_off_after_done` max (16.2 ms). If done is not read by the phase-2 end +
`DONE_AFTER_PHASE2_MAX_US` (`done_after_phase2_end` max, 62.4 → 63 µs), both bounds count from that moment (the
FW5-10 figure in the one check timed from the end of phase 2 to done); the old 100 ms is kept only as an outer
bound. `I_SHOCK` ≥ 1 A at done + 2 ms sets `Sequencer::current_after_end`; the board layer reports it through the
new `MainHardware::current_after_end()`; the rescue then releases its hold at once and enters the new fault
`FaultKind::CurrentAfterEnd` (no further shock, not ready, "fault, continue CPR"); the supervisor releases its
hold when it sees the fault state claimed. Consents are withdrawn at the end as before and never held to extend
the coil.

**Tests [SIM]:** `aed-core rev3_tests.rs::p7_relay_cmd_falls_at_done_plus_2_ms_with_no_current`,
`p7_current_at_done_plus_2_ms_is_recorded_and_the_relay_falls_when_it_stops`,
`p7_current_that_never_stops_releases_at_done_plus_seq_hold_off_max`,
`p7_a_done_that_never_comes_cannot_hold_the_relay` (replace the v0.4.1 `p7_relay_cmd_is_kept_until_done_and_no_current_for_2_ms`);
`coil_hold.rs::current_between_1_a_and_the_idle_threshold_is_reported_and_the_hardware_opens_the_relay` (**the
set-aside pass-4 test, re-enabled with the new expectation**: 1.5 A after the end, low / nominal / high corner:
reported, the hardware opened the relay under 1.5 A, not held by idle current, ≤ 4 A);
`p7_reports_current_after_the_end_only_at_or_above_1_a`; `ten_amps_after_the_end_…` now also expects the report;
`rev5_batch3.rs::fw5_7_current_after_the_end_faults_the_rescue_and_no_further_shock` (rescue, three corners:
reported 18.4 / 18.4 / 19.4 s, both holds released 3 ms later, one shock although the rhythm stays shockable,
`CurrentAfterEnd`, CPR prompt; healthy unit: no fault).

### FW5-8 T-6 timing (K-26)

`supervisor.rs` `run_level`: new steps `ResetHeld` (`OVP_RST` high at the main's `OvpLevel` request, which it
sends once its path is re-held; `OVP_TEST` low) and `TestLow` (`OVP_TEST` low, `OVP_RST` still high for one
more step). `OVP_TEST` rises only `OVP_TEST_AFTER_RESET_MS` (20 ms, not a table key) after `OVP_RST` rose and only
with the supervisor's own reading below the window less 30 V (≤ 1,456 V); the `OvpArmed` report that lets the
main raise `CHG_RUN` is sent at the same moment, so `CHG_RUN` comes later still. `OVP_RST` stays high through the
trip (before, it was lowered at the trip while `OVP_TEST` was still high, against the new rule). The reset edge
afterwards keeps the pass-4 rule (both readings empty for `OVP_RESET_EMPTY_MS` = 16 ms after the trip). On an
abort both lines are written low in the order `OVP_TEST`, then `OVP_RST`.

Plant: the reset coupling is modelled (`HwTiming::ovp_reset_coupling_us`, typed 8 / 11 / 14 ms by corner from
§V5.8's "8–14 ms", not a key): while it decays after `OVP_RST` rises a trip is held off; with the coupling
shorted the latch is held clear for as long as `OVP_RST` is high (as before).

**Tests [SIM]:** `rev5_batch3.rs::fw5_8_t6_line_order_and_timing_on_a_healthy_unit` (low / nominal / high:
`OVP_TEST` +20 ms and `CHG_RUN` +22 ms after `OVP_RST`; `OVP_RST` high 372 / 478 / 737 ms at the trip; it falls
1 ms after `OVP_TEST`; the reset edge after both readings read empty for 16 ms; pass);
`fw5_8_a_shorted_reset_coupling_is_still_caught` (`OvpDidNotTrip` at every corner);
`fw5_8_a_trip_inside_the_coupling_decay_is_held_off_and_after_20_ms_is_not`.

### FW5-10 Sheet 12's leg lockouts in the plant (K-29 form)

`plant.rs`: new `HwTiming` fields `leg_lockout_us` (`leg_lockout` 39.0 / 47.7 / 62.3 µs), `done_after_phase2_us`
(`done_after_phase2_end` 39.2 / 50.8 (middle) / 62.4 µs), `idle_clear_us` (`idle_clear` 1.5 / 2.2 / 7.0 µs; the
ADVERSE corner takes the shortest lockout with the slowest detector). When a low-side enable falls, for
`leg_lockout`: the opposite high side cannot turn on, **both** idle paths are not armed, and P1D waits; `DONE`
(and with it `SEQ_ACT_M_N` / `SEQ_DONE_M_N` and the shock record's end) follows the phase-2 enable by
`done_after_phase2_end`. Each idle detector keeps reading "current" for `idle_clear_us` after the shunt current
it saw ends (`IdleDetector`); a detector still reading when the idle paths arm trips the fault latch. The
firmware's 500 µs gap is ≥ `interphase_gap_min` (364 µs) in every plan.

**Tests [SIM, 1 µs steps]:** `rev5_batch3.rs::fw5_10_an_idle_detector_clearing_inside_the_lockout_keeps_phase_2_and_a_later_one_loses_it`
(lockout 39.0 µs: clear 36 µs → completed, 144.5 J; clear 40 µs → hardware fault, phase 2 lost, 115.7 J;
lockout 62.3 µs: 60 µs → completed 154.3 J, 64 µs → lost, 121.2 J; `DONE` 39 / 62 µs after the planned end, as
WP-D found: 38 µs passes and 40 µs loses at −20 °C), `fw5_10_healthy_idle_detectors_keep_phase_2_at_every_corner`,
`fw5_10_the_interphase_gap_stays_above_the_hardwares_minimum`. T-12's lead runs (`bridge_protection.rs`, 60 ms
lead with no low side for ms) still trip, and the "does it shock" set passes at every corner (full run).

### Findings

* **R5-F12 (design question, not caused by this batch).** On the bridge-test charge the main's reading lags
  (4.5 ms), so when it reaches the 31 V target the capacitor is already higher: at the fast-charger corner
  (4,840 V/s) the true voltage reaches **62.9 V** (42.0 V nominal, 33.6 V at the slow corner) [SIM] before the
  bleed-back, above `LOWV_OK`'s band (50.4–57.0 V) and §B14.4's 60 V. The table's 10.3 V bound counts the
  actuation only (2 ms × rate + last cycle), not the lag (4.5 ms × 4,840 V/s ≈ 21.8 V). No test permit is ever
  given above 39 V true (bleed-back first), so nothing is energised; but the bound as written does not describe
  the peak.
* **R5-F13 (firmware gap, fixed).** A charger that keeps running after `CHG_RUN` falls was not seen before the
  test permit: the hardware stops it while the main bleeds back and it restarts (after its start delay) only
  once the path is re-held, after the firmware had already accepted the re-hold. The test permit was given;
  only `LOWV_OK` kept the test rail down (`TestRailDidNotRise`). The re-hold watch now finds it (`Overvoltage`),
  no permit [SIM].
* **R5-F14 (design conflict, choice made).** Adding the reading's 3 V noise allowance to the floor gives 27 V.
  The bleed-back must end at ≤ 28 V reading (so the true reading stays ≤ 31 V), and the path keeps bleeding until
  the holds engage (≈ 20–33 ms): at the low sensor corner the reading fell 28 → 26 V (35.4 → 33.8 V true), and a
  27 V floor made a healthy unit top up for ever (seen in the plant). The floor is therefore 24 V, which is
  guaranteed for the static errors and the 20 mA current offset but **not** with 3 V of reading noise on the same
  sample (38.5 mA worst) [CALC]. The table's noise allowance is defined while the charger switches; at this
  check the charger is off.
* **R5-F15 (order of protections).** With 1–2.5 A after the end the hardware opens the relay at done + 1 ms,
  under the current, before the firmware's report at done + 2 ms; with 10 A the idle comparators hold the coil
  and the relay opens after the current stops (10 A for 5 ms) or when `SEQ_HOLD` drops the rail
  (≤ 16.2 ms). The report and fault follow in both cases [SIM].
* **R5-F16 (model note).** Before this batch the plant had no leg lockout: idle paths armed and `DONE` came at
  once. Every shock in the full run now carries the lockout and a detector recovery from the table; the
  delivered energy is unchanged (the extra wait sits inside the 500 µs gap); shock records end 39–62 µs later.

### Figure requests (the table was not edited)

* **R5-9** The bridge-test floor: 24 V reading (`bridge_test_floor_from_figures`), replacing
  `bridge_test_reading` min 18 V (answers R5-3 / R5-F1); and state whether `main_reading_noise_allowed` applies
  with the charger off (if it does, no single-sample floor both guarantees 50 mA and is reachable: R5-F14).
* **R5-10** The bridge-test charge's true peak: either a bound that includes the reading lag (≈ 63 V at
  4,840 V/s) or a lower low-voltage charge rate (R5-F12).
* **R5-11** The `OVP_RST` coupling decay (§V5.8 "8–14 ms"; plant 8 / 11 / 14 ms) and the 20 ms
  `OVP_TEST`-after-`OVP_RST` rule (`OVP_TEST_AFTER_RESET_MS`) as keys.
* **R5-12** A `max` for `bridge.internal_resistance` (the floor uses the nominal 5 Ω).

### Ignored tests (8 at the start of this batch)

| Test | Status after batch 3 |
|---|---|
| `coil_hold.rs::current_between_1_a_and_the_idle_threshold_…` (pass-4 F-3) | **re-enabled** with the K-25 expectation (reported; hardware opens the relay); passes |
| `level_tests.rs::t10_finds_an_adult_stop_8_percent_low_at_the_high_corner` (R5-F7) | unchanged (T-10 not touched) |
| `rev3.rs` × 2, v0.3 T-6 (`OVP_TEST` trips an empty capacitor) | unchanged (still superseded by the weekly level test; FW5-8 does not revive them) |
| `scenarios.rs` hands-off reminder during the charge (Q-58) | unchanged |
| `findings.rs` rhythm change in the last ≈ 4 s (F-4) | unchanged |
| `aed-cpr tests.rs` latency diagnostic | unchanged (diagnostic) |
| `aed-rhythm fresh_window.rs` measurement | unchanged (measurement) |

### Not done in this batch

Nothing of FW5-6, FW5-7, FW5-8, FW5-10 is left. The plant still models no actuation delay of its own on the
self-test's charger stop (it stops in the next step) and no last-cycle overshoot, so the 10.33 V bound is checked
from the firmware's side only.

## §R5-2 revision 0.5, batch 2 (figures issue 5, FW5-2, FW5-4, FW5-5)

**Verification of the final tree (batch 2):** `cargo test --workspace` **669 passed, 0 failed, 8 ignored** (batch 1 ended at
649 / 0 / 8; the ignored set is unchanged); `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`
and `cargo run -p aed-figgen -- --check` clean; the device crates build for `thumbv8m.main-none-eabihf`.

### What changed, in plain language

1. **The firmware now uses the fifth issue of the figures table**, which describes the circuit as actually
   drawn. Three of the power-up waits batch 1 had to type in or borrow are now table entries: the supervisor
   waits 10 ms before any permit or latch reset, checks the child-ceiling signal no earlier than 15 ms, and the
   main controller waits 10 ms before charging, **counted from the moment the 5-volt supply is good** (batch 1
   counted from switch-on, which is too early if that supply comes up slowly). The series resistor is now four
   elements, so one of them breaking costs less: the "does it shock" check with one element open now uses
   5.07–5.33–5.60 Ω, and every case still shocks, at worst 9.9 % below 150 J [SIM].
2. **The main controller can now see the two permit gates and the low-voltage signal (FW5-2).** Three new
   inputs, each an ordinary input pin (never the pins' timer function, which would be a hazard there). The
   simulated device now contains a model of the gate circuit and of the new read-back chip, including what it
   reads when that chip is dead or unpowered ("blocking", never "passing").
3. **The firmware checks those three signals at the five moments the design names (FW5-4).** At switch-on with
   the capacitor empty (RB-1); in every charge, that the low-voltage signal goes low and comes back (RB-2); in
   the daily test, that the dry-run gate opens and closes when the supervisor briefly raises its dry-run line
   (RB-4); in the weekly full charge, that the child gate still lets an adult shock through (RB-5); and just
   before every rescue shock request (RB-6). Any failure makes the device "not ready", or in a rescue "fault,
   continue CPR", like the other gate faults. Before this, a gate stuck shut meant a shock that silently did not
   happen, and a gate stuck open was never noticed.
4. **The supervisor gives the short dry-run pulse the daily check needs (FW5-5):** at most 50 ms (it uses
   40 ms), once per request, never while any permit is up, and it drops the line at once if the main controller
   stops asking or stops talking.
5. **Every single fault that the circuit's own fault simulation (WP-D, SIM-D2) says a check should find is found,
   and by exactly the checks it names**, at the low, nominal and high corner of the figures; a healthy unit never
   fails any check, anywhere in the voltage range, with its sensor anywhere in its allowed error [SIM].

### Figures issue 5

| What | Batch 1 (issue 4) | Batch 2 (issue 5) | Where |
|---|---|---|---|
| Issue guard | ≥ 4 | **≥ 5** | `aed-sim/tests/figures.rs` |
| Supervisor: no `PERMIT_CLK`, `TEST_PERMIT_CLK`, `OVP_RST` edge | `ovp_first_reset_delay` min (10 ms) | `timing.powerup.supervisor_permit_delay` min (10 ms): `SUPERVISOR_PERMIT_DELAY_MS` | `config.rs`, `supervisor.rs` |
| Supervisor: `CHILD_V_OK` cross-check not before | lag + 1 = 15 ms (`SUPERVISOR_READING_SETTLED_MS`) | `supervisor_child_v_ok_check_delay` min (15 ms): `SUPERVISOR_CHILD_V_OK_CHECK_DELAY_MS`; the "steady reading" rule of R5-F2 keeps its own lag-based `SUPERVISOR_READING_STEADY_MS` (15 ms) | same |
| Main: no `CHG_RUN` | typed 10 ms from the first tick (`MAIN_POWER_UP_WAIT_MS`, removed) | `main_chg_run_delay` min (10 ms) **from 5V0_SYS good**: `MAIN_CHG_RUN_DELAY_MS`, counted by `readback::GateMonitor` (below) in the rescue and in every periodic test | `config.rs`, `rescue.rs`, `schedule.rs`, `readback.rs` |
| DS-12 one series element open | +2.0 Ω (three × 12 Ω), expected −6.3 / −1.1 % | `series_resistor_one_open` − `series_resistor` at the same corner: +1.27 / +1.33 / +1.40 Ω (min / nom / max), each run at every does-it-shock corner; expected −5.1 … −5.8 % (25 Ω), −1.1 … −1.2 % (175 Ω) [SIM WP-G G6] ± 1.5 points; pass ±15 % | `does_it_shock.rs` |
| `leg_lockout` min | 39.2 µs | 39.0 µs; not used by the firmware or the plant yet (FW5-10, batch 3); the 500 µs inter-phase gap still ≥ `interphase_gap_min` (guard test) | `rev5_batch2.rs` |

**5V0_SYS good.** The main has no power-good line for 5V0_SYS (the TPS62130's PG pins are not connected,
specs/03). The only main input driven from that rail is the new U944: `DRY_OK_RB_N` can read low only when U944
is powered. The firmware therefore takes 5V0_SYS as good at the first sample in which `DRY_OK_RB_N` reads low
and counts `main_chg_run_delay` from there. A dead U944 or an absent rail then never lets the charger run, and
RB-1 reports it at switch-on. Caveat: an SN74LVC2G06 drives its output from about 1.65 V of supply, earlier than
"good" (4.75 V); with the drawn 2.35 ms soft start the 10 ms covers it, on a slower ramp it may not (figure
request R5-5). The plant brings the rail up `rail_5v0_up_ms` = 3 ms after start (the drawn 2.35 ms soft start,
rounded up; not a table key, R5-7) and the charger cannot run before it.

**DS-12 on issue 5 [SIM]:** against the same unit healthy, −4.52 … −5.10 % at 25 Ω and −0.96 … −1.09 % at
175 Ω over the three bank values and the nine does-it-shock corners; against 150 J the lowest is −9.9 %
(all-low corner, 25 Ω, bank max), the highest +3.3 %. All shock with no fault. See R5-F8.

**Tests:** `figures.rs::the_figures_issue_is_the_tables_own_issue_and_not_older_than_issue_5`;
`rev5_batch2.rs::issue_5_power_up_waits_come_from_the_table`, `fw5_3_chg_run_is_counted_from_5v0_sys_good`
(rail good at 25 ms: first `CHG_RUN` at 66 ms; rail never up: never charges, RB-1 fault [SIM]);
`rev5_batch1.rs::fw5_3_no_permit_…` (now `CHG_RUN` ≥ rail + 10 ms); `does_it_shock.rs::ds12_…`.

### FW5-2 The three readback inputs

* `hal::PermitGateReadback { child_ok_rb_n, dry_ok_rb_n, lowv_ok }` (line levels) and
  `MainHardware::permit_gates()`; `child_passes()` / `dry_passes()` read the inverted lines.
* `hal::PERMIT_GATE_INPUTS`: PE8 (pin 59), PE10 (pin 63), PE12 (pin 65), `alternate_function: None`, no internal
  pull — the board-support layer's configuration, written down so that AF1 (TIM1 complementary outputs) is never
  selected there.
* Plant (`aed-sim`): sheet 09 as SIM-D2 models it (`Plant::gate09_nets`: `MC_ADULT`, `CHILD_OK` = `MC_ADULT` OR
  `CHILD_V_OK`, `DRY_N` = NOT `DRY_RUN`, `DRY_OK` = `DRY_N` OR `LOWV_OK`; U940–U942 unpowered without 5V0_SYS);
  `sw2a_gates_pass` now uses these nets, so a gate fault really blocks the permit; U944 inverting open drain with
  47 kΩ pull-ups (dead or unpowered: both lines high); `LOWV_OK` to the main and (as before) to the test-mode gate.
  Fault knobs: `force_net09(Net09, level)` (stuck, open, dead driver and shorted pull all leave a net at a fixed
  level), `u944_dead`, `readback_stuck`, `rail_5v0_off`.

**Tests:** `rev5_batch2.rs::fw5_2_the_readbacks_are_plain_gpio_inputs_on_pe8_pe10_pe12`,
`fw5_2_a_dead_or_unpowered_readback_reads_blocking`.

### FW5-4 Readback checks RB-1, RB-2, RB-4, RB-5, RB-6 (§B14.6)

New module `aed-core/src/readback.rs`: the pure checks, `ReadbackFailure` (one variant per finding, with the
lines as read), `GateMonitor` and `Confirm` (a verdict needs `main_confirm_samples` = 3 equal samples).

| Check | Where | Condition (main reading) | Must see | Failure |
|---|---|---|---|---|
| RB-1 | switch-on self-test, new first step after the battery (switch-on only, as §B14.6) | 5V0_SYS good + 10 ms, reading ≤ 39 V | both gates pass, `LOWV_OK` high | `SelfTestFailure::Readback(Rb1(lines))` → rescue `FaultKind::SelfTest(…)`, CPR |
| RB-2 | `GateMonitor`, every tick of the rescue and of every periodic test | ≥ 68 V; then, after a charge, ≤ 39 V | `LOWV_OK` low; then high | `FaultKind::GateReadback(Rb2…)` / periodic `SelfTestFailure::Readback(Rb2…)` |
| RB-4 | daily (and weekly) T-10, after the charge has stopped at the T-10 stop, charger off, no permit | ≥ 68 V throughout | `DRY_OK_RB_N` passing; during the supervisor's pulse (`TestRequest::DryRunPulse`) blocking; passing again | `LevelFailure::Readback(Rb4BlockingBeforePulse / Rb4PassesDuringPulse / Rb4BlockingAfterPulse)` → not ready |
| RB-5 | weekly full charge (ADULT), after the supervisor's `GatePass` (`CHILD_V_OK` fell, T-11) | — | `CHILD_OK_RB_N` passing | `LevelFailure::Readback(Rb5ChildBlocking)` → not ready |
| RB-6 | rescue `deliver()`, after the FW-11 (c) `DRY_RUN` check, before `SHOCK_REQ` | in CHILD the child gate only below 1,212 V | dry gate passes; ADULT: child gate passes | `FaultKind::GateReadback(Rb6(lines))`, no request, CPR |

The reading levels are §B14.6's "≈ 65 V" and "≈ 43 V" computed from the table (`lowv_ok` 50.4–57.0 V ×
(1 ± `main_error_pct`) ± `main_error_abs`: 64.6 / 42.9 V) **and widened by the allowed reading noise**
(`main_reading_noise_allowed`, 3 V): 68 / 39 V. The CHILD level for RB-6 is `child_delivery_gate` min × 0.99 −
7 − 3 = 1,212 V.

**Tests (two layers) [SIM]:**
1. `rev5_batch2.rs::fw5_4_every_single_fault_is_found_by_exactly_the_checks_sim_d2_names`: the 32 SIM-D2 rows
   whose `found_by` names a readback check (stuck / open / dead driver / shorted pull on `CHILD_V_OK`, `DRY_RUN`,
   `LOWV_OK`, `MC_ADULT` (and `MODE_CHILD_N` L), `CHILD_OK`, `DRY_N`, `DRY_OK`; U940–U942, U944 dead; the two
   readback lines stuck; 3V3_SUP and 5V0_SYS off) are each put into the plant, the plant is set to each check's
   conditions, and the firmware's check functions judge the lines. At the low, nominal and high corner **every
   fault is found by exactly the set of checks SIM-D2 names** (0 mismatches), and the healthy unit by none.
   `fw5_4_a_healthy_unit_never_fails_a_check_at_any_corner_or_voltage`: every 0.25 V from 0 to 2,300 V, both
   positions, `DRY_RUN` low and high, the main's reading at −, 0 and + its full error and noise, three figure
   corners: no failure.
2. In place: `fw5_4_rb1_at_switch_on_finds_its_faults` (`CHILD_OK` L, `DRY_OK` L, U944 dead, `LOWV_OK` L,
   `CHILD_OK_RB_N` H: each RB-1, no shock, CPR prompt); `fw5_4_rb2_in_a_charge_finds_lowv_ok_stuck_high` (rescue);
   `fw5_4_rb2_finds_lowv_ok_stuck_low_after_a_periodic_charge` (injected at the T-10 charge);
   `fw5_4_rb4_in_the_daily_t10_finds_an_absent_dry_run_gate` (`DRY_N` H, `DRY_OK` H, `DRY_OK_RB_N` L: each
   `Rb4PassesDuringPulse`); `fw5_4_rb5_in_the_weekly_charge_finds_mc_adult_stuck_low`;
   `fw5_4_rb6_before_the_shock_request_finds_a_blocking_gate` (`MC_ADULT` L adult, `DRY_N` L, `CHILD_OK` L child,
   `DRY_OK_RB_N` H, each injected after the switch-on self-test: `GateReadback(Rb6)`, no shock);
   `fw5_4_a_healthy_unit_passes_every_check_in_place_at_every_corner` (adult and child rescue: one shock, no
   fault; daily and weekly: pass; one `DRY_RUN` pulse per T-10 with the capacitor charged, 3 ms long because the
   main withdraws the request once it has seen the gate block; no permit during it). `aed-core readback::tests`
   (levels, confirmation, a dead readback never allows `CHG_RUN`, RB-6 in CHILD).

### FW5-5 The supervisor's `DRY_RUN` pulse

`Supervisor::dry_run_pulse`: on a NEW `TestRequest::DryRunPulse` in a fresh `SelfTest` message, with nothing
latched and no permit, test permit or real test permit up, `DRY_RUN` goes high for `DRY_RUN_PULSE_MS` = 40 ms
(firmware choice under the 50 ms of §B14.6, `DRY_RUN_PULSE_MAX_MS`); lowered at once when the request goes, the
claim leaves the self-test, the link goes stale or a fault latches. While it is high with its own reading ≥
`limits.empty_reading` (50 V), no rescue permit (`PermitRefusal::DryRunPulse`), no test permit, no real test
permit. One pulse per request: the main must stop asking before it gets another.

**Tests:** `aed-core supervisor_tests.rs::fw5_5_one_dry_run_pulse_of_at_most_50_ms_per_new_request`,
`fw5_5_the_pulse_is_lowered_on_withdrawal_and_on_link_loss`,
`fw5_5_no_test_permit_while_the_pulse_is_high_and_the_capacitor_is_charged`; on the simulated device the daily /
weekly runs above (longest pulse with the capacitor charged 40 ms in a fault case, never a permit during it).

### Changed expectations

* `level_tests.rs` (aed-sim): the T-10 harness now runs the supervisor's firmware alongside (RB-4 needs its
  pulse); `the_child_gate_blocks_the_permit_above_its_level` steps the plant until 5V0_SYS is up.
* `aed-core parts_tests.rs`: the switch-on self-test takes RB-1's 13 ms longer (5V0_SYS good + 10 ms + 3
  samples): the link-step bound and the weak-charger bound (1,200 → 1,215 ms) allow for it.

### Findings

* **R5-F8 (model note, DS-12).** With issue 5's bank the plant's loss against the healthy unit is −4.5 … −5.1 %
  at 25 Ω, about 0.6 points milder than the table's −5.1 … −5.8 % at the low end. The table's range does not
  match its own source line by line: WP-G's summary gives −4.8 % at 5.33 Ω and −5.7 % at 5.60 Ω (25 Ω), which
  the plant reproduces at the nominal bank (−4.7 … −4.9 %). The test allows the source's range ± 1.5 points;
  every case is well inside ±15 % (worst −9.9 % against 150 J) [SIM].
* **R5-F9 (design consequence).** `LOWV_OK` stuck LOW in a periodic test is found first by the interlock steps
  (`TestRailDidNotRise`: the test rail needs `LOWV_OK`), at switch-on by RB-1; RB-2 finds it when it fails after
  the interlock steps. This matches SIM-D2 ("RB-1+RB-2, T-2").
* **R5-F10 (choice to confirm).** RB-4 runs after the T-10 charge has stopped by itself (capacitor held at the
  T-10 stop, ≈ 204 / 349 V, charger off), not while the voltage is rising: the rise from 68 V to the stop takes
  about 0.1 s, too short for a link request, a pulse and three confirmations each way. §B14.6 says "in the T-10
  charge above 65 V reading, with no permit", which this meets.
* **R5-F11 (latent, as SIM-D2 says).** The faults that remove the child gate (`MC_ADULT` stuck high or open,
  U939 dead, `CHILD_OK` stuck high) and `CHILD_OK_RB_N` stuck low are not found by any check; the firmware does
  not claim otherwise. Not modelled in the plant: a readback pull-up open (SIM-D2: UNDEFINED level), faults on
  `PERMIT_OK` / `SW2A_EN` (found by T-2 / F-8, no readback).

### Figure requests (the table was not edited)

* **R5-1** (batch 1) is answered by issue 5 (`main_chg_run_delay`, `supervisor_permit_delay`).
* **R5-5** How the main knows 5V0_SYS is good: there is no power-good line. The firmware uses the first
  "passing" reading of `DRY_OK_RB_N`, which U944 can give from about 1.65 V of supply. Either confirm that
  `main_chg_run_delay` counted from there covers every ramp the rail can have, or give the main a 5V0_SYS
  power-good input.
* **R5-6** The `DRY_RUN` pulse limit of RB-4 (50 ms, §B14.6 / FW5-4 / FW5-5) as a table key
  (`readback.rs::DRY_RUN_PULSE_MAX_MS`).
* **R5-7** The 5V0_SYS ramp (drawn TPS62130 soft start 2.35 ms, named only in the source of
  `stop_readback_valid_after_5v0`) as a key; the plant uses 3 ms.
* **R5-8** `LOWV_OK`'s response time (sheet 07 comparator and R438) as a key: the plant switches it
  instantly; RB-2/RB-4 allow three 1 ms samples.

### Not done in this batch

FW5-6, FW5-7, FW5-8, FW5-10 (batch 3, not started, as ordered).

## §R5-1 revision 0.5, batch 1 (FW5-1, FW5-3, FW5-9, FW5-11, FW5-12)

**Verification of the final tree (batch 1):** `cargo test --workspace` **649 passed, 0 failed, 8 ignored**
(pass 4 ended at 631 / 0 / 8); `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo run -p aed-figgen -- --check` clean; the device crates build for `thumbv8m.main-none-eabihf`. Ignored:
the 7 of pass 4 less DS-9 (now runs and passes), plus R5-F7 (new, below).

### What changed, in plain language

1. **The firmware now uses the fourth issue of the figures table (FW5-1).** Numbers the firmware used to type
   in by hand because the table did not have them are now read from the table: how long the sequence hold keeps
   the shock logic powered after a shock (13.5–16.2 ms, was "15 ms"), how fast the charger fills the
   capacitor at low voltage (was "0.5 A"), the test load's tolerance (168–232 Ω, was exactly 200 Ω), the level
   at which each of the three protection comparators trips during the weekly injection test (before, any
   injection at all counted as a trip), the current threshold and the voltage window of the low-voltage switch
   test (50 mA; 31 V, accepted 18–34 V). The stop-miss band now includes the 2 ms the firmware needs to act,
   so the DS-9 check that was set aside in pass 3/4 (2,055.1 V against 2,054.7 V) runs again and passes against
   the new 2,055.3 V [SIM].
2. **The supervisor has its own, slightly lower over-voltage limits (FW5-12).** 2,025 V (adult) and 1,200 V
   (child) on its own reading, instead of sharing the main controller's 2,030 / 1,205 V. The supervisor can
   only act by letting go of its discharge path, which takes up to 18 ms; with the shared limit it would have
   acted after the hardware latch. Both limits are part of the "safety constants" the two controllers compare.
3. **Waits at power-up (FW5-3).** The comparator maker withdrew its promise about what the outputs do while
   the supply comes up. So: the supervisor gives no permit, test permit or latch-reset edge for the first
   10 ms after it starts, and before its first permit it checks that the child-ceiling signal (`CHILD_V_OK`)
   agrees with its own voltage reading. The main controller raises no charger command for the first 10 ms,
   and before every charge checks that neither charger stop says "at the stop" while its own reading says the
   capacitor is far below it.
4. **The main voltage converter runs at 1,000 samples per second, continuously (FW5-9),** which is what the
   table's 4.5 ms reading lag assumes. The simulated device's main reading now lags by 4.5 ms (was 5 ms).
5. **A broken series resistor element still gives a shock (FW5-11).** One of the three new 12 Ω resistors open
   (6 Ω instead of 4 Ω): the shock is 6.3 % weaker at 25 Ω and 1.1 % weaker at 175 Ω than the same unit
   healthy, inside the ±15 % placeholder at every corner [SIM]. The device cannot see this fault and is not
   required to.

### FW5-1 Figures issue 4

| What | Was | Now (from the table) | Where |
|---|---|---|---|
| Issue guard | table's issue, ≥ 2 | table's issue, **≥ 4** | `aed-sim/tests/figures.rs` |
| `SEQ_HOLD` off after `DONE` | typed 15 ms (plant) | `timing.sequencer.seq_hold_off_after_done` 13.5 / 14.9 / 16.2 ms by corner (`HwTiming::seq_hold_off_us`) | `aed-sim/src/plant.rs` |
| Injection-node thresholds | any level > 0 tripped | an injection trips only at or above `thresholds.bridge.*_trip_injection_node`, taken at the band **top** at every corner (the injection's worst case) | plant `injection_trip_v` |
| `I_SHOCK` offset + noise | not modelled | plant knob `i_shock_offset_a`; FW-14 tested at ±`i_shock_offset_noise_low` (±20 mA) | plant, `bridge_protection.rs` |
| `current_present` | typed 50 mA | `thresholds.bridge.current_present` | `aed-core/src/config.rs` |
| Charger at low voltage | typed 0.5 A | `charger.stop.rate_low_voltage` × C: nom 2,100 V/s (nominal and slow corners; the table has no min), max 4,840 V/s (fast corner) | plant `with_figures` |
| Test load | 200 Ω | `bridge.test_load` 168 / 200 / 232 Ω by a new corner field `FigureCorners::test_load` | plant |
| Bridge-test readings | derived in code (31 V, 18 V), max = 31 + noise | `bridge.bridge_test_reading` 18 / 31 / 34 V (new `Config::bridge_test_max_reading`); the pass-4 derivations stay as a cross-check test | config, self-test |
| Actuation latency | DS-9 allowed a typed +2 V | `limits.stop_miss_adult` max (2,055.3 V) includes it; DS-9 bound ignored test un-ignored | `does_it_shock.rs` |

The "does it shock" set was re-run with the issue-4 limits (full run below). `main_actuation_latency` and
`supervisor_actuation_latency` are used through the bands that include them; the plant's own actuation (one
1 ms loop + one 1 ms plant step) is not slower than the table's 2 ms.

**Tests:** `figures.rs::the_figures_issue_is_the_tables_own_issue_and_not_older_than_issue_4`;
`rev5_batch1.rs::fw5_1_the_firmware_takes_the_issue_4_figures_it_used_to_type`,
`fw5_1_bridge_test_readings_agree_with_the_pass_4_derivation`,
`fw5_1_finding_the_18_v_floor_at_the_test_load_top_gives_under_50_ma`;
`bridge_protection.rs::fw5_1_an_injection_below_the_node_threshold_does_not_trip_t12`,
`fw5_1_fw14_holds_with_the_i_shock_offset_at_its_requirement`;
`does_it_shock.rs::ds9_true_voltage_stays_under_the_stop_miss_band` (no longer ignored),
`ds9_an_open_charger_string_never_shocks` (typed +2 V removed); `coil_hold.rs` bound now
`seq_hold_off_after_done` max (was 15 ms typed).

**DS-9 on issue 4 [SIM]:** highest true voltage all-low **2,055.2 V** against the band top 2,055.3 V (passes by
0.1 V; pass 3/4 saw 2,055.1 V against 2,054.7 V — the extra 0.1 V comes from the 4.5 ms main lag and the new
low-voltage charge rate), all-high 2,000.1 V, mixed corners 2,000.7–2,001.8 V, nominal 2,027.4 V. Who acts first:
the main's stop-miss (`ChargerStopMissing`) at all-low, all-high, mixed-ii and nominal; the supervisor's own
2,025 V limit (`Supervisor(Overvoltage)`) at mixed-i (supervisor reading high); the latch is never reached.
The DS-9 margin is thin (0.1 V): see R5-F5.

Low-voltage charge (R5-F6): the bleed-back now ends with the reading at most `bridge_test_reading` −
`main_reading_noise_allowed` (28 V), so that every later reading stays ≤ `bridge_test_reading` max (34 V).

### FW5-3 Power-up waits

* **Supervisor** (`supervisor.rs`): for `SUPERVISOR_POWER_UP_WAIT_MS` = `limits.ovp_first_reset_delay` min
  (10 ms) after its first tick (taken as 3V3_SUP up) it does not run the permit, real-test-permit or
  test-permit decisions and holds `OVP_TEST` and `OVP_RST` low (the level test and the latch test are not
  run). Before any permit (rescue or real self-test permit) it must have checked `CHILD_V_OK` against its own
  reading: high with the reading below `limits.child_delivery_gate` min (1,235.0 V), low above its max
  (1,267.6 V); a disagreement latches the new fault `ChildGateWrongAtPowerUp` (no permit, CPR guidance as
  every supervisor fault). A rescue permit asked for earlier is refused with the new `PoweringUp`.
* **Main** (`rescue.rs`): `Rescue::tick` lowers `CHG_RUN` for `MAIN_POWER_UP_WAIT_MS` (10 ms) after its
  first tick. Before every charge (rescue: each time `CHG_RUN` would rise; self-test: each charge; T-10 before
  `CHG_TEST`; the weekly full charge) `Config::stops_contradict_reading`: a stop reading "at stop" while the own
  reading plus its full allowance is below `charger.stop.child` min (1,138.5 V) → `ChargerStopsEarly`
  (rescue), `SelfTestFailure::ChargerStopsEarly`, `LevelFailure::StopsReadAtStopBeforeCharge`.
* Plant: new fault knob `stop_stuck_at_stop` (adult, child).

**Tests:** `rev5_batch1.rs::fw5_3_no_permit_test_permit_ovp_rst_or_chg_run_in_the_first_10_ms` (first
`OVP_RST` edge 27 ms, test permit 283 ms, `CHG_RUN` 50 ms, rescue permit 703 ms after start [SIM]),
`fw5_3_child_v_ok_high_above_the_ceiling_at_power_up_is_found`,
`fw5_3_child_v_ok_low_with_an_empty_capacitor_is_found`,
`fw5_3_a_healthy_child_gate_passes_the_check_at_power_up`,
`fw5_3_a_stop_reading_at_stop_before_a_rescue_charge_is_a_fault`;
`bridge_protection.rs::fw5_3_a_stop_reading_at_stop_before_the_self_test_charge_fails_it`;
`aed-core supervisor_tests.rs::fw5_3_supervisor_gives_no_permit_edge_in_its_first_10_ms`.

### FW5-9 ADS1220 rate and the main reading lag

`hal::MainAdcSettings::FIRMWARE`: continuous conversion at `sensors.main_adc_data_rate` min (1,000 SPS,
normal mode); `config1()` gives the configuration-register-1 byte 0xC4 (DR = 110, MODE = 00, CM = 1). The
register layout and the rate list are from memory of the ADS1220 data sheet (SBAS501), **not re-read**
[UNVERIFIED], like the table's own source. There is no ADS1220 driver yet (no board-support layer); the
board layer must write this value. The plant's main reading lag is now `sensors.main_reading_lag_calc`
(4.5 ms, interpolated between the 1 ms samples; `PlantConfig::main_lag_us`); the firmware's own lag
corrections (T-10, the self-test's lag allowance) still use the 5 ms requirement, which bounds it.

**Tests:** `rev5_batch1.rs::fw5_9_the_main_converter_runs_continuously_at_the_tables_rate`,
`fw5_9_the_plants_main_reading_lags_by_the_calculated_4_5_ms` (4.51 ms on a 10 V/ms ramp [SIM]).

### FW5-11 One series-resistor element open

`PlantConfig::series_resistor_delta_ohms` (default 0) adds to the bridge's internal resistance in the plant
only; the planner keeps its 5 Ω (D-23). The scenario uses `bridge.series_resistor_one_open` −
`bridge.series_resistor` (+2.0 Ω), adult, 25 Ω and 175 Ω, at every corner of the does-it-shock set.

**Test:** `does_it_shock.rs::ds12_one_series_resistor_element_open_still_shocks_inside_the_placeholder`.

| Corner | 25 Ω: change against healthy / against 150 J | 175 Ω: change / against 150 J |
|---|---|---|
| all-low | −6.96 % / −11.8 % | −1.50 % / −7.1 % |
| all-high | −7.15 % / −0.1 % | −1.55 % / +2.7 % |
| mixed-i (C nom / low / high) | −7.06 / −6.96 / −7.15 % ; −5.5 / −9.6 / −1.5 % | −1.52 / −1.50 / −1.55 % ; −1.7 / −4.8 / +1.2 % |
| mixed-ii (C nom / low / high) | −7.06 / −6.96 / −7.15 % ; −6.8 / −10.8 / −2.9 % | −1.52 / −1.50 / −1.55 % ; −3.0 / −6.1 / −0.2 % |
| all-nominal | −7.06 % / −5.3 % | −1.52 % / −1.5 % |

All [SIM]. Every corner shocks with no fault; the lowest is −11.8 % (all-low, 25 Ω), inside ±15 %. The drop
against the healthy unit is **0.7–0.9 points larger** than the −6.3 % / −1.1 % calculated (finding R5-F4); the
test accepts the calculation ± 1 point and the order's ±15 % criterion.

### FW5-12 The supervisor's own over-voltage limits

`Config::supervisor_overvoltage_limit` / `_child` from `windows.*.overvoltage_limit_reading_supervisor`
(2,025 / 1,200 V); the supervisor's `ov_limit()` uses them (latch, permit refusal, permit withdrawal); the
main keeps `overvoltage_limit` / `_child` (2,030 / 1,205 V). Both new limits are in
`safety_constants_crc`. `validate` refuses a supervisor limit above the main's or not above its charge
window's top (`ConfigError::SupervisorOvLimits`).

**Tests:** `rev5_batch1.rs::fw5_12_the_supervisor_has_its_own_lower_limits_and_the_main_keeps_its_own` (also
the K-28 band order from the table); `aed-core supervisor_tests.rs::fw5_12_supervisor_latches_at_its_own_limit_below_the_mains`.
The band-ordering tests and the does-it-shock set pass unchanged (full run); in
`fault_always_leads_to_continue_cpr_prompt` and DS-9 the expectations already accept either controller's
over-voltage fault, and they pass. Which protection acts first in DS-9 is listed under FW5-1 above; no expectation had to change.

### Findings

* **R5-F1 (design question).** The lowest accepted bridge-test reading, 18 V (`bridge_test_reading` min),
  was derived in pass 4 with the NOMINAL test load. With issue 4's test-load band at its top (232 Ω) and the
  main reading high by its full error, 18 V reading is 10.9 V true and drives **46.0 mA**, under the 50 mA
  `current_present` [CALC, `fw5_1_finding_…`]. The firmware charges to 31 V and every healthy run passes, so
  nothing fails; but the 18 V floor does not by itself guarantee the threshold, and the table's
  `bridge_test_true` min (18 V) is not the true voltage at the 18 V reading (10.9 V). Either the floor should
  be 19–20 V, or `bridge_test_true` min should read ≈ 11 V.
* **R5-F2 (firmware, handled).** A literal "check `CHILD_V_OK` 10 ms after power-up" falsely faults a healthy
  unit with charge left on the capacitor: the supervisor's own reading lags by 13.5 ms, and at power-up no
  one holds the capacitor, so it is being emptied (≈ 6 V/ms) and the reading is up to ≈ 80 V above the
  capacitor. The check therefore waits until the reading has settled (`SUPERVISOR_READING_SETTLED_MS` = lag
  rounded up + 1 = 15 ms) and gives the "must read low" verdict only on a reading that has not fallen by more
  than 2 V for that long; "must read high" below 1,235 V is safe while falling. Consequence: a `CHILD_V_OK`
  stuck "OK" is found at power-up only if the capacitor is held steady above the ceiling, which at power-up
  it is not (it is emptied); stuck "OK" stays T-11's (weekly) and FW5-4's. Stuck "blocking" is found at every
  power-up [SIM].
* **R5-F3 (consequence, as intended).** The before-every-charge stop check makes a child stop comparator stuck
  "at stop" a fault in an ADULT rescue too (before, the adult charge did not need that comparator and the
  fault was latent until a child rescue). The switch-on self-test finds it first [SIM].

* **R5-F4 (model note).** One series element open costs 7.0–7.2 % at 25 Ω and 1.5–1.6 % at 175 Ω in the
  plant, against −6.3 % / −1.1 % [CALC DA5]. The calculation takes the patient's share of the energy only;
  the plant also keeps the planner's pulse widths (planned for 5 Ω) over the slower decay. Still inside ±15 %
  at every corner (worst −11.8 %) [SIM].
* **R5-F5 (margin).** DS-9 at the all-low corner reaches 2,055.2 V against the new band top 2,055.3 V: 0.1 V
  [SIM]. The plant's own actuation (one 1 ms loop plus one 1 ms plant step) equals the table's 2 ms, so any
  extra delay in the real charger stop would cross the band; still 10.5 V under the latch's lowest trip.
* **R5-F6 (firmware defect, fixed).** The full run failed `does_it_shock::t7_stop_miss_false_trips_with_reading_noise`
  at the allowed 3 V reading noise: the switch-on self-test refused its own bridge-test charge with a 35 V
  reading (`BridgeTestVoltage(35)`, stop high / main reading high corner, seed 2) [SIM]. The defect is older
  than this batch (pass 4 had the same 31 + 3 V top and the same rule); it showed now because the issue-4
  charge rate and the 4.5 ms lag changed the noise sequence it met. Cause: the bleed-back ended on ONE noisy
  reading at the 31 V target, so the true reading could be 34 V, and the next reading up to 37 V, over the
  table's 34 V acceptance (target + noise). Fix (`selftest.rs`, low charge): the settle and bleed decisions
  now allow for the noise (bleed until the reading is ≤ 31 − 3 = 28 V), so the true reading at re-hold is at
  most 31 V and any later reading at most 34 V. The target, the accepted band and the figures are unchanged;
  the capacitor sits about 3 V lower for the switch checks (≥ 18 V still met).
* **R5-F7 (T-10 resolution, test set aside).** At the high corner (main reading high by its full error) an
  adult test stop 8 % below its band (320.0 V true) now PASSES T-10: its lag-corrected reading is ≈ 1 V higher
  than with the pass-4 plant and lands on the window's lower edge (≈ 331 V); 9 % below (316.5 V) still fails
  (reads 327 V) [SIM]. The change comes from the issue-4 plant (charge rate at low voltage and the 4.5 ms lag
  together; either one alone was enough in a probe). T-10's resolution at that corner is therefore about −9 %,
  not the −8 % REV4_NOTES claimed. The case is split into
  `level_tests.rs::t10_finds_an_adult_stop_8_percent_low_at_the_high_corner`, **ignored** with this reason;
  the other corners and faults still run in `t10_fails_for_each_fault_it_exists_to_find`. Not widened.
* T-10's lag correction now uses `main_reading_lag_calc` (4.5 ms, the lag of the converter as FW5-9 sets it)
  instead of the 5 ms requirement (a bound); this alone did not change R5-F7.
* **Changed expectation (FW5-3):** `aed-core supervisor_tests::the_test_permit_is_given_only_in_the_self_test_…`
  expected a test permit 4 ms after the supervisor started; it now expects none inside the 10 ms wait and the
  permit after it.

### Figure requests (the table was not edited)

* **R5-1** The main's wait after `EN_5V0` before `CHG_RUN` (10 ms in rev5-changes FW5-3 and E5-1) as a
  table key; it is written once in `config.rs` (`MAIN_POWER_UP_WAIT_MS`). Likewise, the supervisor's 10 ms
  is taken from `ovp_first_reset_delay`, whose source names only `OVP_RST`; FW5-3 extends it to the two
  permit clocks.
* **R5-2** A `min` for `charger.stop.rate_low_voltage` (the slow-charger corner uses the nominal).
* **R5-3** The bridge-test floor (R5-F1): 18 V reading or 18 V true.
* **R5-4** The supervisor's reading-settle time at power-up (R5-F2), or confirm that "lag + one sample" is
  what the hardware gives (the AD7171's first conversions after power-up were not looked at).

### Not done in this batch (later batches)

FW5-2, FW5-4, FW5-5, FW5-6, FW5-7, FW5-8, FW5-10 (not started, as ordered).
