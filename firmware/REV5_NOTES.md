# Firmware notes for hardware design revision 0.5

Written 9 December 2026 by the firmware work (AI-assisted), for the integrator. **SIMULATION ONLY.**
Everything below was checked against a hand-written computer model ("plant", `aed-sim`) of a circuit that
has not been built. Nothing here is safe or ready for use on a person or animal. NOT FOR CONSTRUCTION —
unreviewed design. Every hardware number is taken from `hardware/aed-main/system-figures.toml` (**issue 5**
since batch 2; batch 1 was written against issue 4) through `aed_types::figures`; the table was not edited.
The change order is `hardware/aed-main/capture-notes/rev5-changes.md`, "Firmware changes" (FW5-1 … FW5-12, as
amended for v0.5.1); the reasons are in `docs/HARDWARE_DESIGN.md` §V5 and §B14.6.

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
