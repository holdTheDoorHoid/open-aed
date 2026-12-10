// SPDX-License-Identifier: GPL-3.0-or-later
//! Every timing and limit the rescue sequence, the supervisor and the
//! self-test use, kept in one place.
//!
//! ARCHITECTURE.md requires that timings live "in one place in the firmware,
//! to be set from the current resuscitation guidelines and the purchased
//! standard, not scattered through the code". This is that place.
//!
//! **Every default below is a provisional starting value.** None has yet been
//! set from the resuscitation guidelines or from the defibrillator standard
//! (IEC 60601-2-4), which has not been purchased and read. Each must be
//! reviewed and replaced with a sourced figure before anything relies on it.

use crate::heat::DeciC;
use aed_types::figures as f;
use aed_types::{fig, PatientMode, Volts};

/// Consecutive main readings for stop-miss and over-voltage
/// (`[sensors] main_confirm_samples`, issue 3: 3 readings, 1 ms apart).
const CONFIRM_SAMPLES: u8 = f::sensors::main_confirm_samples::NOM as u8;

/// FW5-3 (HARDWARE_DESIGN v0.5.1 §V5.5, TLV9031 power-on reset withdrawn):
/// the SUPERVISOR gives no `PERMIT_CLK`, `TEST_PERMIT_CLK` or `OVP_RST` edge
/// until this long after 3V3_SUP is up, ms (`[timing.powerup]
/// supervisor_permit_delay` min, 10 ms; figures issue 5). The supervisor's
/// first tick is taken as 3V3_SUP up (it runs on that rail).
pub const SUPERVISOR_PERMIT_DELAY_MS: u32 =
    fig::ms_up(f::timing::powerup::supervisor_permit_delay::MIN);

/// FW5-3: the supervisor makes its cross-check of `CHILD_V_OK` against its
/// own reading no earlier than this after 3V3_SUP is up, ms
/// (`[timing.powerup] supervisor_child_v_ok_check_delay` min, 15 ms: longer
/// than the 10.4 ms in which a healthy `CHILD_V_OK` may still read "OK"
/// above the ceiling, `child_v_ok_powerup_window`).
pub const SUPERVISOR_CHILD_V_OK_CHECK_DELAY_MS: u32 =
    fig::ms_up(f::timing::powerup::supervisor_child_v_ok_check_delay::MIN);

/// FW5-3 (finding R5-F2, batch 1): a "must read low" verdict on `CHILD_V_OK`
/// is given only on an own reading that has not fallen by more than 2 V for
/// this long, ms: the reading's lag (`[sensors] supervisor_reading_lag`,
/// 13.5 ms, rounded up) plus one sample. At power-up nobody holds the
/// capacitor, so a charge left on it is being emptied and the lagging
/// reading is above the capacitor; this is a property of the reading, not
/// of the comparator, so it stays a reading-lag figure.
pub const SUPERVISOR_READING_STEADY_MS: u32 =
    fig::ms_up(f::sensors::supervisor_reading_lag::MAX) + 1;

/// FW5-3: the MAIN raises no `CHG_RUN` until this long after 5V0_SYS is
/// GOOD, ms (`[timing.powerup] main_chg_run_delay` min, 10 ms; counted from
/// the rail, not from `EN_5V0`). The main has no power-good line for
/// 5V0_SYS (the TPS62130's PG pins are not connected, specs/03); it takes
/// the rail as good at the first sample in which `DRY_OK_RB_N` reads low
/// ("passing"), which only U944 on 5V0_SYS can drive (FW5-2; a dead or
/// unpowered U944 reads high). See [`crate::readback::GateMonitor`] and
/// figure request R5-5 in REV5_NOTES.
pub const MAIN_CHG_RUN_DELAY_MS: u32 = fig::ms_up(f::timing::powerup::main_chg_run_delay::MIN);

/// What the device does after a real over-voltage latch trip during a
/// rescue (change order FW-10; owner decision **D-71**, 5 Dec 2026, answering
/// Q-62: one recorded reset per rescue under the conditions below). The
/// switch is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OvpRescuePolicy {
    /// Owner decision D-71, 5 Dec 2026 (Q-62; HARDWARE_DESIGN v0.4 §V4.6 S-5): allow ONE
    /// reset of the latch per rescue, and only if both controllers' readings
    /// in the 100 ms before the trip were below the mode's stop-miss reading
    /// and both now read empty. A second trip, or a trip with either reading
    /// above, stays latched for the rest of the rescue (CPR guidance).
    OneResetPerRescue,
    /// Every trip stays latched for the rescue (the revision 0.3 behaviour).
    NeverReset,
}

/// The firmware's charge window for one patient mode (change order FW-4,
/// D-68): the charge counts as "at plan" while the controller's OWN reading
/// is within `centre ± halfwidth`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChargeWindow {
    /// Centre of the window, reading.
    pub centre: Volts,
    /// Half its width, reading.
    pub halfwidth: Volts,
}

impl ChargeWindow {
    /// True if `reading` lies inside the window.
    #[must_use]
    pub const fn contains(self, reading: Volts) -> bool {
        reading.0.abs_diff(self.centre.0) <= self.halfwidth.0
    }
}

/// All timings and limits, in milliseconds and volts.
///
/// Both controllers are given a copy of the same `Config`. They do not share
/// it at run time: each keeps its own copy, as they would on two separate chips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// How long one period of CPR lasts before the device stops to analyse again.
    /// Provisional: 120 s, the two-minute cycle in current resuscitation guidelines.
    pub cpr_period_ms: u32,
    /// Compression metronome rate, in beats per minute. Must be 100 to 120.
    /// Provisional: 110, the middle of the guideline range.
    pub metronome_per_min: u16,
    /// Length of the "stand clear" countdown before an automatic shock
    /// ("Stand clear. Three, two, one."). The supervisor also requires the
    /// main controller to have been counting down for at least this long, by
    /// the supervisor's own clock, before it gives a permit.
    /// Owner decision D-30: 3 s (users are trained responders). To be checked
    /// against the defibrillator standard once it is bought.
    pub countdown_ms: u32,
    /// Charge during analysis (owner decision D-29). When true, the capacitor
    /// starts charging as soon as an analysis starts (state
    /// [`crate::RescueState::AnalysingCharging`]), so that a "shock advised"
    /// can go straight to the countdown without a charging wait. If no shock
    /// is advised the charge is emptied into the internal load. When false,
    /// charging starts only once a shock is advised (the first design).
    /// Default: true.
    pub charge_during_analysis: bool,
    /// Longest the capacitor may take to charge to the shock voltage, counted
    /// from the moment charging is asked for, before it counts as a fault.
    /// With charging during analysis this runs from the start of the
    /// analysis. Provisional: 12 s (the requirement is 8 s or less; this
    /// leaves margin).
    pub charge_time_limit_ms: u32,
    /// The charge voltage that [`Config::charge_time_limit_ms`] is sized for.
    /// Shorter charges get a proportionally shorter limit (see
    /// [`Config::charge_time_limit_for`]), so that a weak charger shows up
    /// quickly in the 400 V switch-on self-test (finding F-7) instead of
    /// after 12 s of silence. Provisional: 2,000 V, the highest voltage the
    /// capacitor may ever be charged to (aed-waveform `max_charge`).
    pub charge_limit_reference_voltage: Volts,
    /// The shortest charge time limit for any charge, however small, ms.
    /// Provisional: 1 s. The model charger takes about 0.27 s to reach the
    /// 400 V self-test voltage (it is current-limited at low voltage), so 1 s
    /// is between three and four times that.
    pub min_charge_time_limit_ms: u32,
    /// Longest the capacitor may stay charged before it must be emptied.
    /// The main controller counts from the moment charging is asked for; the
    /// supervisor counts, on its own clock, for as long as its own reading
    /// is not empty. Each empties the capacitor on its own at this limit.
    ///
    /// Provisional: 25 s. The longest a normal shock cycle keeps the
    /// capacitor charged, with charging during analysis (D-29) and the 3 s
    /// countdown (D-30), is:
    ///
    /// * a "shock" answer can arrive as late as the 12 s analysis limit
    ///   (the capacitor charged early, about 6.3 s in for an adult), or the
    ///   charge can take up to its 12 s limit: at most 12 s either way;
    /// * plus the 3 s countdown, plus up to 1 s waiting for delivery: 16 s
    ///   for the main controller;
    /// * plus up to the 3 s emptying limit before the supervisor's own
    ///   reading shows empty (about 0.8 s in the model), and a few
    ///   heartbeats of message delay: about 19.3 s for the supervisor, or
    ///   19.7 s if its clock runs 2 % slow.
    ///
    /// That is shorter than before D-29/D-30 (12 + 5 + 1 + 3 = 21 s), so the
    /// 25 s limit still has about 5 s in hand and is not changed. The shock
    /// sequence's own stage limits (D-59: start 50 ms, end 60 ms, settling
    /// 20 ms) add 0.13 s to the sum [`Config::validate`] checks.
    /// [`Config::validate`] refuses a value that does not exceed the sum.
    pub max_charged_ms: u32,
    /// Longest emptying the capacitor may take. If the main controller's
    /// reading does not show empty by then, that is the most serious fault.
    /// Emptying runs in the background (see [`crate::rescue`]): the device
    /// gives its next instruction at once and does not wait for it, but
    /// starts no new charge until the capacitor is confirmed empty.
    /// Provisional: 3 s (the model empties 1,950 V in about 0.8 s through
    /// both discharge paths, about 1.5 s through one alone).
    pub disarm_time_limit_ms: u32,
    /// Below this voltage the capacitor counts as empty. Provisional: 50 V,
    /// matching the project's "no circuit above 50 volts" line (D-10).
    ///
    /// A controller only counts the capacitor as empty when its reading is
    /// below this voltage by at least its own sensor's allowed error (see
    /// [`Config::reads_empty`]), so a sensor that reads low cannot report an
    /// empty capacitor that is really above this voltage.
    pub empty_voltage: Volts,
    /// How close one controller's own voltage reading must be to the planned
    /// voltage for the capacitor to count as charged, and to stay armed:
    /// within this percentage of the planned voltage plus
    /// [`Config::at_plan_abs_volts`]. Used by the main controller (charged,
    /// and drifting off target during the countdown), by the supervisor (its
    /// reading against the plan before a permit) and by the self-test.
    ///
    /// It must be at least the sensor error allowed by
    /// [`Config::agree_percent`] and [`Config::agree_abs_volts`], or an
    /// in-tolerance sensor would cause false faults. Together with that
    /// sensor error it also bounds how far the true voltage can be from the
    /// plan when a shock fires, which sets the delivered energy (finding
    /// F-9). Provisional: 1 % (see `at_plan_abs_volts` for the reasoning).
    pub at_plan_percent: u8,
    /// The fixed part of the "at the planned voltage" window, volts.
    ///
    /// Provisional: 12 V, the same as one sensor's allowance (the narrowest
    /// [`Config::validate`] accepts). With 1 % this gives 32 V at 1,950 V
    /// (adult), 24 V at 1,150 V (child) and 16 V at 400 V (self-test).
    ///
    /// Why so narrow: the window, widened by the sensor's own error, is how
    /// far the TRUE voltage may be from the plan when a shock fires. At the
    /// child top edge (charger regulating high, both sensors reading 1 % +
    /// 7 V low) the true voltage can be (1,150 + 24 + 7) / 0.99 = 1,193 V,
    /// which the model puts at about +14 % over 50 J into 25 Ω, just inside
    /// the ±15 % placeholder tolerance. A 17 V fixed part (the old "10 V more
    /// than the sensor" margin) would allow 1,198 V, right on the edge.
    /// The 5 V above the 7 V sensor error covers rounding and a charger that
    /// regulates up to about 5 V away from its set point; a real charger
    /// must be specified to that, or this must be revisited.
    pub at_plan_abs_volts: Volts,
    /// The error each of the two independent voltage sensors is allowed,
    /// as a percentage of the reading (plus [`Config::agree_abs_volts`]).
    ///
    /// "Each sensor may be off by `agree_percent` % + `agree_abs_volts` V."
    /// The supervisor counts its reading and the main controller's as agreeing
    /// while they differ by no more than twice that allowance (taken at the
    /// higher reading), so two sensors with opposite errors inside their
    /// allowance always agree. A bigger difference, lasting longer than
    /// [`Config::disagreement_persist_ms`], is a fault.
    ///
    /// Provisional: 1 % + 12 V, from owner decision D-28: each real sensor
    /// must be accurate to about ±1 % ± 7 V. The arithmetic, per sensor:
    ///
    /// * the sensor itself: 1 % of the reading + 7 V;
    /// * rounding of each reading to a whole volt: up to 1 V;
    /// * the main controller's claimed reading arriving slightly old (it is
    ///   read when the status message is sent): 4 V.
    ///
    /// 7 + 1 + 4 = 12 V. Two sensors may then differ by 2 % + 24 V (64 V at
    /// 1,950 V, 47 V at 1,150 V, 32 V at 400 V); two in-spec sensors with
    /// opposite errors differ by at most 2 % + 14 V, leaving 10 V.
    ///
    /// While the capacitor is charging fast a heartbeat-old claim can lag by
    /// far more than 4 V (about 15,000 / V volts in the model: 15 V at
    /// 1,000 V). That is covered by [`Config::disagreement_persist_ms`],
    /// not by this allowance: the readings agree again each time a fresh
    /// status message arrives, which resets the persistence timer. On a
    /// slow message wire (tens of ms of delay) with sensors at opposite
    /// ends of their accuracy this margin is thin; see the aed-core README.
    /// Not from any part's datasheet: no sensor is chosen.
    pub agree_percent: u8,
    /// The fixed part of each sensor's allowed error, volts. Provisional:
    /// 12 V (7 V sensor + 1 V rounding + 4 V stale reading; see
    /// [`Config::agree_percent`]).
    pub agree_abs_volts: Volts,
    /// Above this voltage the capacitor is over-charged and is emptied at once.
    /// Both controllers. Change order FW-10 (design revision 0.3): 2,070 V
    /// reading, just below the lowest trip of the supervisor-side hardware
    /// over-voltage latch (2,073–2,142 V, calculated band, charger-storage
    /// notes Q4) and above the highest reading a normal charge gives (the
    /// top of the at-plan window at the 2,000 V maximum charge, 2,032 V).
    /// Was 2,200 V.
    pub overvoltage_limit: Volts,
    /// How often the main controller sends its status (heartbeat) message to the
    /// supervisor, and the supervisor its report back. Provisional: 50 ms.
    pub heartbeat_period_ms: u32,
    /// If no new heartbeat arrives within this time, the other controller counts
    /// as stopped. Provisional: 250 ms (five missed heartbeats).
    pub heartbeat_timeout_ms: u32,
    /// How long one supervisor permit lasts if no shock sequence starts
    /// within it. Change order FW-5: 120 ms, below the hardware window's
    /// lowest simulated value (131.8 ms, logic-relay notes §1.3) and above
    /// the latest a legitimate sequence starts (about 70 ms after the rail:
    /// 30 ms rail-ready wait, up to 40 ms for the relay, the lead). Was
    /// 200 ms. Once the hardware reports a
    /// sequence, the permit is held until the hardware reports it ended
    /// (it no longer matters then, D-59). Must be shorter than
    /// [`Config::hardware_permit_cap_ms`], so firmware ends an unused
    /// permit before the hardware's own limit does.
    pub permit_window_ms: u32,
    /// After the hardware shows the interlock rail up ("armed"), the longest
    /// the main controller waits for the sequence to start: the relay moving
    /// the pads to the bridge (up to about 10 ms, HARDWARE_DESIGN.md §B8.4,
    /// unverified for any chosen relay) plus the drivers starting.
    /// Change order FW-6: 80 ms (the 30 ms rail-ready wait, up to 40 ms for
    /// the relay to settle, the 0.2 ms lead, and margin). Was 50 ms.
    pub sequence_start_timeout_ms: u32,
    /// After the sequence starts, the longest until the hardware reports it
    /// ended. Must exceed [`Config::hardware_time_cap_ms`]: the hardware
    /// cap ends any sequence first, so this only catches a hardware that
    /// reports nothing. Provisional: 60 ms.
    pub sequence_end_timeout_ms: u32,
    /// After a sequence ends (or a request is withdrawn with the relay
    /// moved), the longest until the relay's position sense reads "front
    /// ends" again. Longer is a fault (the pads would stay on the bridge,
    /// and nothing can be analysed). Provisional: 50 ms (relay release up
    /// to about 10 ms, §B8.4, unverified).
    pub relay_return_timeout_ms: u32,
    /// After the relay is back on the front ends following a sequence (or
    /// any move to the bridge), how long pad, heart-signal and
    /// pad-impedance readings are not believed: the front ends are
    /// recovering from the disconnection and the pulse (polarisation of the
    /// pads, saturated amplifiers). During this time pad contact is neither
    /// declared lost nor regained, nothing is analysed, and afterwards the
    /// rhythm analysis and compression sensing restart from scratch.
    /// Provisional: 1,500 ms, the heart-signal blanking the simulator
    /// assumes (HARDWARE_DESIGN.md §B3.3); the real figure must be measured.
    pub front_end_recovery_ms: u32,
    /// After the hardware reports a sequence ended, how long each controller
    /// waits before judging its own capacitor reading (so a converter that
    /// samples every 8 ms has a fresh reading). Provisional: 20 ms.
    pub post_shock_settle_ms: u32,
    /// A completed sequence counts as delivered when the capacitor reading
    /// afterwards is between this and [`Config::shock_residual_max_percent`]
    /// of the planned voltage. Below it: implausible (more energy left the
    /// capacitor than any plan takes). Provisional: 10 %. The model leaves
    /// 19 % (25 Ω) to 43 % (175 Ω) of an adult charge and 19 % to 47 % of
    /// a child charge (aed-waveform DESIGN_TABLE, residual energy).
    pub shock_residual_min_percent: u8,
    /// See [`Config::shock_residual_min_percent`]. Provisional: 60 %.
    pub shock_residual_max_percent: u8,
    /// A completed sequence after which the reading is still at least this
    /// percentage of the plan delivered nothing ("not delivered", for
    /// example open pads). Between the delivered range and this: an
    /// implausible part-way fall. Provisional: 80 %, leaving room for the
    /// capacitor emptying a little through one discharge path during
    /// [`Config::post_shock_settle_ms`].
    pub shock_not_delivered_percent: u8,
    /// The hardware's non-retriggerable time cap from the first conducting
    /// moment, ms (a hardware figure the firmware only checks against).
    /// Proposed 25 ms (HARDWARE_DESIGN.md §B6.4).
    pub hardware_time_cap_ms: u32,
    /// The hardware's limit on how long a permit may hold the rail up
    /// before a sequence starts, ms (a hardware figure, review R-4).
    /// Design v0.3: 150 ms nominal, 131.8–161.5 ms simulated (FW-5).
    pub hardware_permit_cap_ms: u32,
    /// How long one TEST permit lasts (D-61). Must exceed
    /// [`Config::hardware_permit_cap_ms`] so the self-test can see the
    /// hardware cut the rail. Provisional: 400 ms.
    pub test_permit_window_ms: u32,
    /// The supervisor gives a test permit only with its own capacitor
    /// reading below this, and withdraws it above. The hardware enforces
    /// its own, higher limit too. Provisional: 60 V.
    pub test_permit_max_voltage: Volts,
    /// At most this many test permits per self-test (the supervisor counts
    /// from the moment the main controller reports "self-test"). The
    /// switch-on test uses one, a periodic test five (interlock, phase-1
    /// cap, phase-2 cap, overall cap, permit cap). Provisional: 6.
    pub test_permits_per_self_test: u8,
    /// How long the self-test watches the interlock after each probe (for
    /// example "request alone") to see that the rail does NOT rise, or that
    /// it does. Longer than the rail's rise (about 2 ms, §B8.4).
    /// Provisional: 10 ms.
    pub interlock_probe_ms: u32,
    /// The longest a self-test sequence into the internal load may take to
    /// start and end. Provisional: 50 ms.
    pub test_sequence_timeout_ms: u32,
    /// The self-test lets each discharge path empty the capacitor on its
    /// own for this long, ms. Provisional: 100 ms.
    pub discharge_path_test_ms: u32,
    /// ... and the reading after that time must be at most this percentage
    /// of the reading before, or that path is too slow (failed open). One
    /// model path (4 kΩ with 100 µF, τ 0.4 s) leaves 78 %; a failed-open
    /// path leaves about 100 %. Provisional: 90 %.
    pub discharge_path_max_remaining_percent: u8,
    /// The adult/child switch's two contacts must disagree for this long
    /// before it counts (D-60): while the switch is being moved the two
    /// contacts change at slightly different moments. Provisional: 500 ms.
    pub mode_contacts_disagree_ms: u32,

    // ----- design revision 0.3 (change order FW-1 … FW-19) ---------------
    /// FW-2: after the rail reads armed (`BRIDGE_ARMED_N` low) the
    /// delivery sequencer commands nothing (`RELAY_CMD`, `BTEST_CMD`, any
    /// `CMD_*`) for this long; `RAIL_READY` comes 21.56–26.67 ms after it
    /// (simulated, logic-relay notes §1.1). 30 ms. The rail must read armed
    /// without a break for the whole wait, which also covers FW-3.
    pub rail_ready_wait_ms: u32,
    /// FW-3: a rail-armed reading shorter than this is not "armed" (the
    /// permit detector can give up to 7.5 ms of spurious consent). 10 ms.
    /// Must not exceed [`Config::rail_ready_wait_ms`].
    pub armed_min_ms: u32,
    /// FW-1: the patient relay counts as settled on the bridge once its
    /// rest contact has read "left rest" without a break for this long
    /// (restart on any sample at rest). The hardware's transfer timer is
    /// 10.42–12.17 ms (simulated). 14 ms.
    pub relay_settle_ms: u32,
    /// FW-1: give up the start if the relay has not settled this long after
    /// `RELAY_CMD`. 40 ms.
    pub relay_settle_abort_ms: u32,
    /// FW-7: in test mode, `CMD_*` this long after `BTEST_CMD` (the
    /// hardware's test-relay timer is 4.74–5.52 ms with change D-16). 7 ms.
    pub test_relay_wait_ms: u32,
    /// FW-4: between two attempts (two rail episodes), request, permit and
    /// test permit must all have been absent this long, counted from the
    /// later of the main dropping its request and the supervisor reporting
    /// its permit down. Re-arm 51.24–60.34 ms plus the permit detector's
    /// drop-out ≤ 7.50 ms after the clock stops (simulated). 75 ms.
    pub rearm_wait_ms: u32,
    /// FW-12: `K_SUPPLY_EN` (the coil supply's pre-charge) must have been
    /// raised at least this long before `RELAY_CMD`; the reservoir is full
    /// 74–99 ms after it (simulated, logic-relay notes §3.2). 200 ms.
    pub coil_supply_lead_ms: u32,
    /// FW-11: any wait on a discharge path reading "not held" after its
    /// hold clock stops allows this long (up to 22.2 ms simulated, rev3
    /// notes §2). 25 ms.
    pub hold_release_wait_ms: u32,
    /// FW-11: "held" after the hold clocks start allows this long (up to
    /// 32.9 ms simulated). 35 ms.
    pub hold_engage_wait_ms: u32,
    /// FW-13: pad-impedance (compression) samples are thrown away while the
    /// charger is commanded on and for this long after (D-67; the 10 Hz
    /// demodulation bandwidth, estimated). 100 ms.
    pub impedance_blank_after_charge_ms: u32,
    /// FW-18: with the charger commanded on and the capacitor below plan,
    /// no rise for this long means the charger has stopped silently; it is
    /// restarted. 200 ms.
    pub charger_stall_ms: u32,
    /// FW-18: how long the charger is held off for a restart (≥ 2 ms).
    pub charger_restart_off_ms: u32,
    /// FW-18: after a charger (re)start, no rise is expected for this long.
    /// 15 ms.
    pub charger_start_ms: u32,
    /// FW-16 (D-62): how long the supervisor gives the REAL permit for one
    /// self-test step, at most. 150 ms.
    pub real_test_permit_ms: u32,
    /// At most this many real-permit grants per self-test (D-62). The
    /// switch-on test uses four (T-1, T-2/T-3, T-4, and the coil-cap or
    /// dry-run steps in the periodic tests). Provisional: 6.
    pub real_test_permits_per_self_test: u8,
    /// The hardware's phase-1 cap, ms, nominal (D-63; 11.37 ms, band
    /// 10.75–11.85 ms). The self-test accepts a cut within 2 ms of it.
    pub hardware_phase1_cap_ms: u32,
    /// The hardware's phase-2 cap, ms, nominal (7.73 ms, band 7.31–8.06 ms).
    pub hardware_phase2_cap_ms: u32,
    /// FW-14: `I_SHOCK` scale, microvolts per ampere (24.0 mV/A since the
    /// v0.3 change G-2). A board-layer figure.
    pub shock_current_uv_per_a: u32,
    /// FW-14: the board layer counts current as present at or above this,
    /// mA (the self-test current is about 0.2–0.29 A).
    pub current_present_ma: u16,
    /// FW-14 (J-25): the main's reading the capacitor is brought to before
    /// the switch and current checks and T-12, volts. From the figures
    /// ([`bridge_test_reading_from_figures`]): the highest reading whose true
    /// voltage, with both sensors at the ends of their error, still lets the
    /// supervisor give the test permit (its reading below `[limits]
    /// test_permit_reading`) and `LOWV_OK` allow test mode (its lowest trip),
    /// less the allowed reading noise and 1 V. 31 V on figures issue 3: the
    /// change order's "45 V" fails that at the main-low / supervisor-high
    /// corner (REV4_NOTES §000).
    pub bridge_test_reading: Volts,
    /// FW-14 / FW5-6: the lowest acceptable reading for those checks, volts:
    /// the lowest whose true voltage at the main sensor's worst error still
    /// drives [`Config::current_present_ma`] through the test load at its
    /// top after the `I_SHOCK` offset. `[bridge] bridge_test_reading` min,
    /// 24 V since figures issue 6 (review 4 U-5; issues 4–5 said 18 V);
    /// [`bridge_test_floor_from_figures`] is the cross-check.
    pub bridge_test_min_reading: Volts,
    /// FW5-1 (figures issue 4, K-24): the highest acceptable reading for
    /// those checks, volts (`[bridge] bridge_test_reading` max, 34 V: the
    /// target plus the allowed reading noise). Was `bridge_test_reading` +
    /// the noise, computed in the self-test.
    pub bridge_test_max_reading: Volts,
    /// FW-16 (T-12): how long the high-side lead is held in the idle-current
    /// injection runs, ms (inside the permit cap's lowest 131.8 ms).
    pub lead_hold_ms: u32,
    /// FW-19: the battery load test pulse lasts at most this long, ms.
    pub battery_load_pulse_max_ms: u32,
    /// FW-19: and is not repeated within this long, ms.
    pub battery_load_min_interval_ms: u32,
    /// Run the REAL-permit self-test steps of D-62 (T-1 … T-6). Default
    /// true. Switched off only by the unit-test harness whose simple board
    /// model does not implement those hardware paths; the time-resolved
    /// simulator always runs them.
    pub self_test_real_permit_steps: bool,
    /// Pass 4 (task 6): the periodic runs include the level tests: T-10
    /// (charger ratio, daily and weekly) and, weekly, T-11 and T-6 inside
    /// the full-energy charge (the self-test sequence then runs at the daily
    /// voltage). On by default; only the simplified unit-test board, which
    /// has no level circuits, turns it off.
    pub periodic_level_tests: bool,
    /// FW-13 (D-67): throw compression readings away while the charger
    /// runs. Default true. Switched off only by unit tests of the chest
    /// logic itself, which charge on a much slower mock board.
    pub blank_compressions_while_charging: bool,

    // ----- design revision 0.4 (change order FW-3 … FW-16) ---------------
    // Every hardware figure below comes from `aed_types::figures`, which is
    // generated from hardware/aed-main/system-figures.toml (FW-1).
    /// FW-4 (D-68): the adult charge window (own reading), 1,953 ± 73 V.
    pub charged_window_adult: ChargeWindow,
    /// FW-4 (D-68): the child charge window (own reading), 1,139 ± 53 V.
    pub charged_window_child: ChargeWindow,
    /// FW-6: the child over-voltage limit, reading, both controllers
    /// (1,215 V). [`Config::overvoltage_limit`] stays the adult limit.
    pub overvoltage_limit_child: Volts,
    /// FW5-12 (K-28, provisional D-77): the SUPERVISOR's own adult
    /// over-voltage limit, reading (`[windows.adult]
    /// overvoltage_limit_reading_supervisor`, 2,024 V since figures issue 6,
    /// review 4 U-7; 2,025 V before). Its action takes up to 18 ms (it can
    /// only release its hold) and its reading carries its own noise
    /// allowance, so it acts 6 V lower than the main
    /// ([`Config::overvoltage_limit`], 2,030 V).
    pub supervisor_overvoltage_limit: Volts,
    /// FW5-12: the supervisor's own child limit, reading (1,197 V since
    /// figures issue 6, = the child window's top; 1,200 V before; the main
    /// keeps [`Config::overvoltage_limit_child`], 1,205 V).
    pub supervisor_overvoltage_limit_child: Volts,
    /// FW-5: adult stop-miss reading (2,040 V): above it with the adult
    /// stop still not reached, the charger is stopped, the capacitor
    /// emptied and the device faulted (`ChargerStopMissing`).
    pub stop_miss_adult: Volts,
    /// FW-5: child stop-miss reading (1,200 V).
    pub stop_miss_child: Volts,
    /// FW-5: `CHG_STOP_A_N` reading "at stop" below this reading, outside a
    /// `CHG_TEST` charge, is the fault `ChargerStopsEarly`. 1,000 V (change
    /// order; a firmware threshold, not a hardware figure).
    pub stop_early_below: Volts,
    /// FW-3 (D-69): the final top-up at "shock advised" lasts at most this
    /// long, ms (system-figures `[timing.rescue] final_topup`, 450 ms).
    pub final_topup_max_ms: u32,
    /// FW-9 (S-3): the self-test accepts a phase-1 cap measured inside this
    /// band, µs (10.6–12.1 ms).
    pub phase1_cap_accept_us: (u32, u32),
    /// FW-9: phase-2 cap acceptance band, µs (7.2–8.2 ms).
    pub phase2_cap_accept_us: (u32, u32),
    /// FW-9: overall cap acceptance band, µs (23.5–26.5 ms).
    pub overall_cap_accept_us: (u32, u32),
    /// FW-10: over-voltage latch policy in a rescue. The default is owner
    /// decision D-71 (5 Dec 2026). Clearing a latch that powered up tripped
    /// does not use up this reset (D-72).
    pub ovp_rescue_policy: OvpRescuePolicy,
    /// FW-12 (S-13): `SEQ_ACT_M_N` must go low within this long of the
    /// `CMD_LB` edge, µs, or `CMD_HA` is dropped. 200 µs.
    pub seq_act_after_lb_us: u32,
    /// FW-7 (v0.4.1): with the adult hardware stop selected in the CHILD
    /// position, the main ends the child charge at this own reading
    /// (`[windows.child] firmware_stop_reading`, 1,152 V).
    pub child_firmware_stop: Volts,
    /// Review 3 T-7 (figures issue 3, `[sensors] main_confirm_samples`): the
    /// main's stop-miss and over-voltage checks act only on this many
    /// consecutive readings (the supervisor acts on one).
    pub main_confirm_samples: u8,
    /// How long the supervisor tolerates its voltage reading disagreeing with the
    /// main controller's claim before it empties the capacitor and latches a fault.
    /// A short allowance is needed because the claim is up to one heartbeat old.
    /// Provisional: 500 ms.
    pub disagreement_persist_ms: u32,
    /// A change in pad contact (on to off, or off to on) must last this long
    /// before the device acts on it. The shock plan itself always uses a fresh,
    /// un-smoothed reading. Provisional: 200 ms.
    pub pad_debounce_ms: u32,
    /// Longest an analysis may take. "Not sure" answers do not end an analysis
    /// (movement is the usual cause, so the device keeps looking); if neither
    /// "shock" nor "no shock" has arrived by this limit the analysis is
    /// inconclusive and the device goes to CPR without a shock.
    ///
    /// Provisional: 12 s. The rhythm analysis needs about 6 to 7 s of clean
    /// signal (1 s settling, a 4 s window, 3 agreeing windows), so with 12 s
    /// a shock can still be advised if compressions stop up to about 5 s
    /// after "Analysing" (simulated: 6.0 s late for 400 µV VF, 7.0 s for
    /// 800 µV, 7.5 s for 1,500 µV; the requirement was at least 3 s). The
    /// cost: when the signal never becomes clean (fine VF, interference, a
    /// responder who keeps going), the hands-off pause before "Start CPR"
    /// lasts the whole 12 s. A longer limit tolerates later stops but makes
    /// that pause longer.
    pub analysis_time_limit_ms: u32,
    /// While analysing, after a "not sure" answer the device repeats "Do not
    /// touch the patient", at most once per this interval. Provisional: 3 s.
    pub hands_off_reminder_ms: u32,
    /// At the moment of delivery the latest "shockable" decision must be no older
    /// than this. If it is older, no shock is given. Must be longer than the
    /// interval between the rhythm analyser's decisions. Provisional: 5 s.
    pub confirmation_max_age_ms: u32,
    /// After the shock is requested, how long the main controller waits for
    /// the interlock rail to rise (the supervisor's permit) before giving
    /// up: "Shock not delivered", CPR. The later stages have their own
    /// limits ([`Config::sequence_start_timeout_ms`],
    /// [`Config::sequence_end_timeout_ms`]). Provisional: 1 s.
    pub delivery_timeout_ms: u32,
    /// Voltage the power-on self-test charges to. A full-energy test (D-15) is
    /// left to the periodic self-test, so that switching on in an emergency is
    /// not delayed by a full charge. Provisional: 400 V.
    pub self_test_voltage: Volts,
    /// How long the self-test waits to hear from the supervisor. Provisional: 1 s.
    pub self_test_link_wait_ms: u32,
    /// How long the self-test waits for the two voltage readings to agree.
    /// Provisional: 500 ms.
    pub self_test_agree_wait_ms: u32,
    /// How often the "attach pads" prompt is repeated while waiting. Provisional: 15 s.
    pub attach_pads_repeat_ms: u32,
    /// How often "Press pads firmly" is repeated during CPR while the pads
    /// are on but read above the shock range (decision D-32). It is also
    /// said once as each analysis starts. Never during the hands-off and
    /// stand-clear phases, which would tell the responder to touch the
    /// patient. Provisional: 15 s, the same as "attach pads".
    pub press_pads_repeat_ms: u32,
    /// The cancel control counts as stuck once it has read pressed without a
    /// break for this long (decision D-31). A stuck cancel would block every
    /// shock, so it is a fault with its own prompt rather than a silent
    /// "cancel". Both controllers apply the rule to their own view of the
    /// button.
    ///
    /// Provisional: 10 s. A deliberate press lasts a second or two, and
    /// someone holding cancel through a whole 3 s countdown has already
    /// stopped that shock; 10 s is well beyond both. It is also shorter than
    /// the time from switch-on to a first shock with the pads already on
    /// (self-test about 0.6 s, analysis about 7 s, countdown 3 s), so a
    /// button stuck from switch-on is reported before a first shock would
    /// have been due. A rule of "pressed from switch-on to the end of the
    /// self-test" alone was not used: the self-test takes well under a
    /// second, so it would turn a brief stray press, the very thing D-31
    /// protects against, into a permanent fault.
    pub cancel_stuck_ms: u32,
    /// How often the fault prompt is repeated in the Fault state. Provisional: 30 s.
    pub fault_reminder_ms: u32,
    /// Use compression sensing through the pads (decision D-36), if the
    /// device has it. When true:
    ///
    /// * the rhythm analysis is fed only while the chest is still ("hands
    ///   off"); whenever it is not (compressing, or cannot tell) the
    ///   analysis is reset, and the "Do not touch the patient" reminder is
    ///   driven by that, not by a "not sure" answer;
    /// * a shock being prepared is held back if the chest is not still
    ///   (see [`Config::hands_on_reanalyses`]);
    /// * compressions, pauses and time on chest are recorded during CPR.
    ///
    /// When false (or with no sensor fitted) the device behaves exactly as
    /// before compression sensing: heart signal only. Default: true. The
    /// switch exists so that the effect can be measured.
    pub chest_sensing: bool,
    /// If no impedance sample arrives for this long, the chest counts as
    /// "cannot tell", ms. Provisional: 100 ms (about 12 samples).
    pub impedance_stale_ms: u32,
    /// A compression-sensing channel that has been missing, saturated, out of
    /// range or stuck for this long while the pads read as on counts as
    /// failed, ms. The device then records it and carries on from the heart
    /// signal alone (as with [`Config::chest_sensing`] off) rather than
    /// faulting: a failed sensing channel must not stop every shock (no
    /// single fault may block an advised shock, SAFETY.md). Until then
    /// "cannot tell" holds the analysis. Provisional: 5 s, longer than the
    /// time the front end is saturated after a shock.
    pub chest_channel_fail_ms: u32,
    /// A failed channel that has been good again for this long is used
    /// again, ms. Provisional: 3 s.
    pub chest_channel_recover_ms: u32,
    /// During CPR, say "Continue CPR." if compression sensing has seen the
    /// chest still, with no compressions, for this long (and again after the
    /// same time), ms. 0 switches it off.
    ///
    /// Default: on, 15 s. Guidelines ask for pauses under 10 s (UNVERIFIED
    /// against the current guideline text). In the development half of the
    /// Paris recordings the pauses between runs of compressions (breaths,
    /// analyses, shocks) had a median of 3 s and 90 % were under 12 s
    /// (aed-cpr-eval, after-the-fact reference), so 15 s is past nearly all
    /// normal pauses, and a responder who has stopped for that long has most
    /// likely stopped for good (tired, confused, distracted). The metronome keeps running regardless. Nothing is said
    /// while sensing "cannot tell", and no "faster/slower" prompts are given:
    /// the evidence for real-time feedback prompts is weak and too many
    /// prompts is a known risk (research notes on CPR feedback).
    pub no_compression_prompt_ms: u32,
    /// During CPR, pauses between compressions at least this long are
    /// recorded in the event record, ms. Provisional: 2 s.
    pub pause_record_ms: u32,
    /// How many times in one analysis cycle a shock held back because the
    /// chest was not still leads to a fresh analysis instead of CPR.
    /// Provisional: 1 (see the aed-core README for why).
    pub hands_on_reanalyses: u8,
    /// Periodic self-test (decision D-15, confirmed by the owner): the
    /// low-voltage check runs every this many seconds. 86,400 s: once a day.
    /// Seconds, on the low-power timer that keeps running while the device
    /// is off (see [`crate::schedule`]).
    pub daily_test_interval_s: u32,
    /// Periodic self-test (D-15): the full-energy test into the internal
    /// load runs every this many seconds. 604,800 s: once a week. A passed
    /// full-energy test also counts as that day's low-voltage check.
    pub full_test_interval_s: u32,
    /// A periodic test that has not passed for its interval plus this many
    /// seconds is overdue, and the device shows "not ready". Provisional:
    /// 86,400 s (one day), so one missed day is tolerated but two are not.
    pub test_overdue_grace_s: u32,
    /// After a failed low-voltage check, try it again after this many
    /// seconds. Provisional: 3,600 s (one hour): a fault that clears (for
    /// example a cold battery warming up) is seen to clear within the hour.
    pub failed_daily_retry_s: u32,
    /// After a failed full-energy test, try it again after this many
    /// seconds. Provisional: 86,400 s (one day). Not sooner, because every
    /// full-energy test wears the capacitor (the reason D-15 chose weekly).
    pub failed_full_retry_s: u32,
    /// While a due test is put off (device in use, or for the full-energy
    /// test: too cold or hot, or battery not good), wake again after this
    /// many seconds to see whether it can run. Provisional: 3,600 s.
    pub deferred_recheck_s: u32,
    /// The weekly full check (T-10, T-11 / T-6, RB-5, the adult window)
    /// needs the adult/child switch in ADULT: in CHILD the charger always
    /// stops at the child point. When it falls due with the switch in CHILD
    /// it is put off without counting as a fault, the daily checks go on,
    /// and the device asks for the switch to be set to adult
    /// ([`crate::readiness::Reason::WeeklyCheckNeedsAdultSwitch`]). If it has
    /// still not passed this many seconds after it was due, the device
    /// shows "not ready" (weekly check overdue: service needed). Owner
    /// decision Q-65, option (b), 9 December 2026: 14 days = 1,209,600 s.
    pub weekly_child_deferral_limit_s: u32,
    /// The full-energy test runs only with the battery cells between these
    /// temperatures, degrees Celsius. 0 to 45 °C: the battery charging range
    /// of D-48, which parts study R-H4 also asks for the weekly test (it
    /// draws a full charge from the cells), and is inside the 60 °C limit
    /// for charging the capacitor. The figures are to be confirmed against
    /// the chosen cells' data sheet (D-48). With [`crate::Standby`] the
    /// capacitor must also be at or below
    /// [`Config::full_test_max_capacitor`]. The daily low-voltage check has
    /// no cold limit: if the device does not work in the cold, that is what
    /// it should report.
    pub full_test_min_temp_c: i8,
    /// See [`Config::full_test_min_temp_c`].
    pub full_test_max_temp_c: i8,
    /// The weekly full-energy test runs only with the capacitor at or below
    /// this. 50 °C, from parts study R-H4: 10 °C inside its 60 °C working
    /// limit (D-41), so a test never takes the capacitor near its limit.
    pub full_test_max_capacitor: DeciC,

    // ----- heat (D-41, D-48, D-51, D-52); see `crate::heat` -------------
    /// "Normal" up to this; "warm" above. D-48: 40 °C.
    pub heat_normal_max: DeciC,
    /// Time above this counts towards the warm-spell limit. D-48 and parts
    /// study H5: 50 °C.
    pub heat_warm_spell_above: DeciC,
    /// Longest warm spell above [`Config::heat_warm_spell_above`] before the
    /// device is "not ready" until cooled and re-tested, seconds. D-48: 8 h
    /// (one shift).
    pub heat_warm_spell_limit_s: u32,
    /// "Too hot" (not ready at once) above this. D-48: 60 °C.
    pub heat_too_hot_above: DeciC,
    /// "Service needed" (latched) when any trusted reading is above this.
    /// D-48: 70 °C.
    pub heat_service_above: DeciC,
    /// How far a reading must come back below a heat line before the band
    /// changes back. Provisional: 2 °C, the ±2 °C sensor accuracy of parts
    /// study R-H1.
    pub heat_hysteresis: DeciC,
    /// After being too hot (or a long warm spell) every sensor must read
    /// below this ... Parts study R-H3: 45 °C.
    pub heat_cooled_below: DeciC,
    /// ... for this long, seconds, before the re-test may clear it. Parts
    /// study R-H3: 30 minutes (marked EST there).
    pub heat_cooled_for_s: u32,
    /// The capacitor is charged (for a shock, the switch-on test or a
    /// periodic test) only at or below this. D-41: 60 °C working limit.
    pub capacitor_charge_max: DeciC,
    /// ... and only with both cells at or below this (the cells' discharge
    /// rating). D-48: 60 °C.
    pub cell_discharge_max: DeciC,
    /// Hysteresis on the charging limits: once held back, charging resumes
    /// only this far inside the limit. Provisional: 1 °C, half the sensor
    /// accuracy, so a reading on the line does not flap between cycles.
    pub charge_limit_hysteresis: DeciC,
    /// Charging during the analysis (D-29), before a shock is advised, only
    /// with the capacitor and cells at or below this. Above it the device
    /// charges only once a shock is advised (as before D-29): a no-shock
    /// analysis burns a whole charge inside the device, so on a hot day a
    /// long no-shock rescue would heat it towards the 60 °C limit.
    /// Provisional (Claude): 55 °C, 5 °C under the limit.
    pub precharge_max: DeciC,
    /// Battery (dock) charging only with both cells at or above this. D-48: 0 °C.
    pub battery_charge_min: DeciC,
    /// Battery (dock) charging only with both cells at or below this. D-48: 45 °C.
    pub battery_charge_max: DeciC,
    /// The supervisor holds charging back (releases its hold, refuses a
    /// permit) when its own reading is above this. Provisional: 65 °C, the
    /// 60 °C limit plus two sensors' ±2 °C accuracy (R-H1) and 1 °C, so the
    /// supervisor's backstop never trips before the main controller's own
    /// 60 °C limit on a healthy pair of sensors. See [`crate::supervisor`].
    pub supervisor_temp_limit: DeciC,
    /// A reading below this is out of range (broken sensor). R-H1: sensors
    /// readable from −40 °C.
    pub temp_plausible_min: DeciC,
    /// A reading above this is out of range. R-H1: readable to +100 °C.
    pub temp_plausible_max: DeciC,
    /// A reading further than this from the median of the others is not
    /// trusted. Provisional (Claude): 15 °C. The box's thermal time constant
    /// is about 25 minutes (parts study §4), so its inside evens out; the
    /// discharge resistors get much hotter (about 84 °C) but no sensor is
    /// on them. Too small a figure would distrust good sensors during a
    /// rescue; too large would let a sensor that reads room temperature at
    /// 60 °C pass. To be set from measurements on a real enclosure.
    pub temp_max_gradient: DeciC,
    /// A reading unchanged for this many wakes ... (standby). Provisional: 12
    /// (one hour at 5-minute wakes).
    pub temp_stuck_wakes: u32,
    /// ... while another sensor moved by at least this, is stuck.
    /// Provisional: 3 °C.
    pub temp_stuck_min_change: DeciC,
    /// In a rescue, a point with no trusted reading takes the hottest trusted
    /// reading plus this. Provisional: 5 °C.
    pub failed_sensor_margin: DeciC,
    /// Wake to log the temperature every this many seconds while the
    /// hottest reading is at or below [`Config::heat_normal_max`]. R-H2:
    /// 5 minutes.
    pub heat_wake_cool_s: u32,
    /// ... and every this many seconds above it (or when unknown). R-H2: 1 minute.
    pub heat_wake_warm_s: u32,
    /// A wake later than asked by more than this is a gap in the record
    /// (temperature unknown in between), seconds. Provisional: 5 minutes.
    pub heat_gap_tolerance_s: u32,
    /// One heat record entry (hottest and coolest reading) per this many
    /// seconds. Provisional: 1 hour; with
    /// [`crate::heat::HEAT_LOG_CAPACITY`] entries that is 90 days.
    pub heat_log_period_s: u32,
    /// Pad heat (D-52): time with the pad sensor above this counts. 50 °C.
    pub pad_heat_above: DeciC,
    /// Pad heat allowance, seconds above [`Config::pad_heat_above`] over the
    /// life of a pad set, before "replace pads". D-52: about 7 days, "from
    /// the pad maker": a PLACEHOLDER until the pad maker gives the figure.
    pub pad_heat_allowance_s: u32,
    /// Capacitor life in full charges (tests and rescues). D-41, D-53: 2,500.
    pub capacitor_life_charges: u32,
    /// "Capacitor service soon" (advisory) from this percentage of the life.
    /// Provisional (Claude): 90 %, 250 charges ahead: about a year for a
    /// heavy user (parts study §1: about 410 a year), several for a typical one.
    pub capacitor_service_soon_percent: u8,
}

/// FW-14: the board layer counts current as present at or above this, mA.
/// Since figures issue 4 (rev 0.5, FW5-1) the table holds it:
/// `[thresholds.bridge] current_present` (50 mA, the firmware's pass-4 choice
/// confirmed by the design authority; ≥ 2.5 × `i_shock_offset_noise_low`).
const CURRENT_PRESENT_MA: u16 = f::thresholds::bridge::current_present::NOM as u16;

/// FW-14: the highest main reading (volts, whole) at which the bridge
/// switch checks may run, from the figures: the true voltage must stay
/// below both the supervisor's test-permit limit read high by its full
/// error and `LOWV_OK`'s lowest trip; the main reading low by its full error
/// gives the reading; less the allowed reading noise (a noisy reading can
/// end the bleed-back early) and 1 V for resolution.
#[must_use]
pub const fn bridge_test_reading_from_figures() -> f64 {
    use f::sensors as fs;
    let sup_true = (f::limits::test_permit_reading::MAX - fs::supervisor_error_abs::MAX)
        / (1.0 + fs::supervisor_error_pct::MAX / 100.0);
    let lowv = f::limits::lowv_ok::MIN;
    let true_max = if sup_true < lowv { sup_true } else { lowv };
    let reading = true_max * (1.0 - fs::main_error_pct::MAX / 100.0)
        - fs::main_error_abs::MAX
        - fs::main_reading_noise_allowed::MAX
        - 1.0;
    // Whole volts, rounded down.
    reading as u16 as f64
}

/// FW-14: the lowest main reading (volts, whole) at which the true voltage,
/// with the main sensor reading high by its full error, still drives
/// [`CURRENT_PRESENT_MA`] through the test load and the bridge's internal
/// resistance, rounded up.
#[must_use]
pub const fn bridge_test_min_reading_from_figures() -> f64 {
    use f::sensors as fs;
    let ohms = f::bridge::test_load::NOM + f::bridge::internal_resistance::NOM;
    let true_min = CURRENT_PRESENT_MA as f64 / 1_000.0 * ohms;
    let reading = true_min * (1.0 + fs::main_error_pct::MAX / 100.0) + fs::main_error_abs::MAX;
    let whole = reading as u16 as f64;
    if whole < reading {
        whole + 1.0
    } else {
        whole
    }
}

/// FW5-6 (rev 0.5, K-24; finding R5-F1): the lowest main reading at which
/// the switch and current checks may run, volts (whole, rounded up), such
/// that a HEALTHY unit always reads at least
/// `[thresholds.bridge] current_present` (50 mA) on `I_SHOCK` at every
/// corner of the static figures: the main's reading high by its full error
/// (`main_error_pct`, `main_error_abs`); the test load at its top (`[bridge]
/// test_load` max, 232 Ω) plus the bridge's internal resistance at its top
/// (`internal_resistance` max, 5.2 Ω since figures issue 6; batch 3 used the
/// nominal 5 Ω because the table had no max); and `I_SHOCK` read low by its
/// offset-plus-noise requirement (`i_shock_offset_noise_low`, 20 mA).
/// (50 + 20) mA × 237.2 Ω = 16.6 V true → 16.6 × 1.01 + 7 = 23.8 V → **24 V**.
/// The reading's 3 V noise allowance (`main_reading_noise_allowed`, defined
/// for the charger switching) is NOT added: the charger is off at this
/// check (issue 6's `main_reading_noise_charger_off`, ≤ 0.2 V, is what the
/// single-sample floor relies on, K-42), and with 3 V the floor (27 V) would
/// lie above what the bleed-back can leave after the re-hold's droop
/// (finding R5-F14). Issues 4–5's `bridge_test_reading` min (18 V) gave
/// 46 mA at the same corner without the offset (R5-F1). Since figures issue
/// 6 (figure request R5-9) the table's `bridge_test_reading` min is this
/// floor; [`Config::default`] takes the table's figure and this stays as
/// the cross-check.
#[must_use]
pub const fn bridge_test_floor_from_figures() -> f64 {
    use f::sensors as fs;
    use f::thresholds::bridge as tb;
    let amps = (tb::current_present::NOM + tb::i_shock_offset_noise_low::MAX) / 1_000.0;
    let ohms = f::bridge::test_load::MAX + f::bridge::internal_resistance::MAX;
    let reading = amps * ohms * (1.0 + fs::main_error_pct::MAX / 100.0) + fs::main_error_abs::MAX;
    let whole = reading as u16 as f64;
    if whole < reading {
        whole + 1.0
    } else {
        whole
    }
}

impl Default for Config {
    /// The provisional starting values listed on each field.
    fn default() -> Self {
        Config {
            cpr_period_ms: 120_000,
            metronome_per_min: 110,
            countdown_ms: fig::ms(f::timing::rescue::countdown::NOM),
            charge_during_analysis: true,
            charge_time_limit_ms: 12_000,
            charge_limit_reference_voltage: Volts(2_000),
            min_charge_time_limit_ms: 1_000,
            max_charged_ms: 25_000,
            disarm_time_limit_ms: 3_000,
            empty_voltage: fig::volts(f::limits::empty_reading::NOM),
            at_plan_percent: 1,
            at_plan_abs_volts: Volts(12),
            agree_percent: f::sensors::main_error_pct::MAX as u8,
            // 7 V sensor (D-28) + 5 V rounding and staleness.
            agree_abs_volts: fig::volts(
                f::sensors::main_error_abs::MAX + f::sensors::rounding_and_staleness::MAX,
            ),
            overvoltage_limit: fig::volts(f::windows::adult::overvoltage_limit_reading::NOM),
            heartbeat_period_ms: 50,
            heartbeat_timeout_ms: 250,
            permit_window_ms: 120,
            sequence_start_timeout_ms: 80,
            sequence_end_timeout_ms: 60,
            relay_return_timeout_ms: 50,
            front_end_recovery_ms: 1_500,
            post_shock_settle_ms: 20,
            shock_residual_min_percent: 10,
            shock_residual_max_percent: 60,
            shock_not_delivered_percent: 80,
            hardware_time_cap_ms: fig::ms(f::timing::sequencer::overall_cap::NOM),
            hardware_permit_cap_ms: fig::ms(f::timing::sequencer::permit_window::NOM),
            test_permit_window_ms: 400,
            // FW-13 (S-17, J-16): 60 V -> 50 V.
            test_permit_max_voltage: fig::volts(f::limits::test_permit_reading::MAX),
            test_permits_per_self_test: 11,
            interlock_probe_ms: 10,
            test_sequence_timeout_ms: 80,
            discharge_path_test_ms: 100,
            discharge_path_max_remaining_percent: 90,
            mode_contacts_disagree_ms: 500,
            rail_ready_wait_ms: 30,
            armed_min_ms: 10,
            relay_settle_ms: 14,
            relay_settle_abort_ms: 40,
            test_relay_wait_ms: 7,
            rearm_wait_ms: 75,
            coil_supply_lead_ms: 200,
            hold_release_wait_ms: 25,
            hold_engage_wait_ms: 35,
            impedance_blank_after_charge_ms: fig::ms(f::timing::rescue::blank_tail::NOM),
            charger_stall_ms: 200,
            charger_restart_off_ms: 2,
            charger_start_ms: fig::ms_up(f::charger::time::start_delay::MAX),
            real_test_permit_ms: 150,
            real_test_permits_per_self_test: 6,
            hardware_phase1_cap_ms: fig::ms(f::timing::sequencer::phase1_cap::NOM),
            hardware_phase2_cap_ms: fig::ms(f::timing::sequencer::phase2_cap::NOM),
            shock_current_uv_per_a: (f::thresholds::bridge::i_shock_scale::NOM * 1_000.0) as u32,
            current_present_ma: CURRENT_PRESENT_MA,
            // FW5-1: from the table (`[bridge] bridge_test_reading`, K-24); the
            // pass-4 derivations above are kept as cross-checks (tests).
            bridge_test_reading: fig::volts(f::bridge::bridge_test_reading::NOM),
            // FW5-6 (R5-F1): 24 V, at which a healthy unit always drives
            // ≥ 50 mA. From the table since figures issue 6 (review 4 U-5);
            // `bridge_test_floor_from_figures` agrees (tests).
            bridge_test_min_reading: fig::volts(f::bridge::bridge_test_reading::MIN),
            bridge_test_max_reading: fig::volts(f::bridge::bridge_test_reading::MAX),
            lead_hold_ms: 60,
            battery_load_pulse_max_ms: 100,
            battery_load_min_interval_ms: 1_000,
            self_test_real_permit_steps: true,
            periodic_level_tests: true,
            blank_compressions_while_charging: true,
            charged_window_adult: ChargeWindow {
                centre: fig::volts(f::windows::adult::at_plan_centre_reading::NOM),
                halfwidth: fig::volts(f::windows::adult::at_plan_halfwidth_reading::NOM),
            },
            charged_window_child: ChargeWindow {
                centre: fig::volts(f::windows::child::at_plan_centre_reading::NOM),
                halfwidth: fig::volts(f::windows::child::at_plan_halfwidth_reading::NOM),
            },
            overvoltage_limit_child: fig::volts(f::windows::child::overvoltage_limit_reading::NOM),
            supervisor_overvoltage_limit: fig::volts(
                f::windows::adult::overvoltage_limit_reading_supervisor::NOM,
            ),
            supervisor_overvoltage_limit_child: fig::volts(
                f::windows::child::overvoltage_limit_reading_supervisor::NOM,
            ),
            stop_miss_adult: fig::volts(f::windows::adult::stop_miss_reading::NOM),
            stop_miss_child: fig::volts(f::windows::child::stop_miss_reading::NOM),
            stop_early_below: Volts(1_000),
            final_topup_max_ms: fig::ms(f::timing::rescue::final_topup::MAX),
            phase1_cap_accept_us: (
                fig::us_of_ms(f::timing::sequencer::phase1_cap_accept::MIN),
                fig::us_of_ms(f::timing::sequencer::phase1_cap_accept::MAX),
            ),
            phase2_cap_accept_us: (
                fig::us_of_ms(f::timing::sequencer::phase2_cap_accept::MIN),
                fig::us_of_ms(f::timing::sequencer::phase2_cap_accept::MAX),
            ),
            overall_cap_accept_us: (
                fig::us_of_ms(f::timing::sequencer::overall_cap_accept::MIN),
                fig::us_of_ms(f::timing::sequencer::overall_cap_accept::MAX),
            ),
            ovp_rescue_policy: OvpRescuePolicy::OneResetPerRescue,
            seq_act_after_lb_us: 200,
            child_firmware_stop: fig::volts(f::windows::child::firmware_stop_reading::NOM),
            main_confirm_samples: CONFIRM_SAMPLES,
            disagreement_persist_ms: 500,
            pad_debounce_ms: 200,
            analysis_time_limit_ms: 12_000,
            hands_off_reminder_ms: 3_000,
            confirmation_max_age_ms: 5_000,
            delivery_timeout_ms: 1_000,
            self_test_voltage: Volts(400),
            self_test_link_wait_ms: 1_000,
            self_test_agree_wait_ms: 500,
            attach_pads_repeat_ms: 15_000,
            press_pads_repeat_ms: 15_000,
            cancel_stuck_ms: 10_000,
            fault_reminder_ms: 30_000,
            chest_sensing: true,
            impedance_stale_ms: 100,
            chest_channel_fail_ms: 5_000,
            chest_channel_recover_ms: 3_000,
            no_compression_prompt_ms: 15_000,
            pause_record_ms: 2_000,
            hands_on_reanalyses: 1,
            daily_test_interval_s: 86_400,
            full_test_interval_s: 604_800,
            test_overdue_grace_s: 86_400,
            failed_daily_retry_s: 3_600,
            failed_full_retry_s: 86_400,
            deferred_recheck_s: 3_600,
            // Q-65 (b): 14 days.
            weekly_child_deferral_limit_s: 14 * 86_400,
            full_test_min_temp_c: 0,
            full_test_max_temp_c: 45,
            full_test_max_capacitor: DeciC::from_c(50),
            heat_normal_max: DeciC::from_c(40),
            heat_warm_spell_above: DeciC::from_c(50),
            heat_warm_spell_limit_s: 8 * 3_600,
            heat_too_hot_above: DeciC::from_c(60),
            heat_service_above: DeciC::from_c(70),
            heat_hysteresis: DeciC::from_c(2),
            heat_cooled_below: DeciC::from_c(45),
            heat_cooled_for_s: 1_800,
            capacitor_charge_max: DeciC::from_c(60),
            cell_discharge_max: DeciC::from_c(60),
            charge_limit_hysteresis: DeciC::from_c(1),
            precharge_max: DeciC::from_c(55),
            battery_charge_min: DeciC::from_c(0),
            battery_charge_max: DeciC::from_c(45),
            supervisor_temp_limit: DeciC::from_c(65),
            temp_plausible_min: DeciC::from_c(-40),
            temp_plausible_max: DeciC::from_c(100),
            temp_max_gradient: DeciC::from_c(15),
            temp_stuck_wakes: 12,
            temp_stuck_min_change: DeciC::from_c(3),
            failed_sensor_margin: DeciC::from_c(5),
            heat_wake_cool_s: 300,
            heat_wake_warm_s: 60,
            heat_gap_tolerance_s: 300,
            heat_log_period_s: 3_600,
            pad_heat_above: DeciC::from_c(50),
            pad_heat_allowance_s: 7 * 86_400,
            capacitor_life_charges: 2_500,
            capacitor_service_soon_percent: 90,
        }
    }
}

/// Why a `Config` was refused. The controllers will not start with a
/// configuration whose numbers contradict each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// The metronome rate is outside 100 to 120 per minute.
    MetronomeRateOutOfRange,
    /// A time limit that must be above zero is zero.
    ZeroTimeLimit,
    /// The longest-charged limit is not longer than the longest normal shock
    /// cycle (the longer of charging and, when charging during analysis, the
    /// analysis limit; plus countdown, delivery and emptying), so a normal
    /// shock could be cut off.
    MaxChargedTooShort,
    /// The heartbeat timeout is not longer than the heartbeat period.
    HeartbeatTimeoutTooShort,
    /// The self-test voltage is so low that a reading that counts as
    /// "charged to the test voltage" could come from a capacitor that is
    /// really empty, once sensor error is allowed for.
    SelfTestVoltageTooLow,
    /// The two sensors' allowed error is zero: two real sensors never read
    /// exactly the same, so every rescue would fault.
    SensorAllowanceZero,
    /// The two sensors' allowed error is so wide that a dead sensor reading
    /// zero would still "agree" with a capacitor charged to the self-test
    /// voltage, so the cross-check would catch nothing; or so wide that no
    /// reading could ever count as empty.
    SensorAllowanceTooWide,
    /// The "at the planned voltage" window is narrower than one sensor's
    /// allowed error, so a sensor within its allowance would cause false
    /// "charge off target" faults.
    AtPlanNarrowerThanSensorError,
    /// The self-test voltage is above the overvoltage limit.
    SelfTestVoltageTooHigh,
    /// The CPR period is not longer than the analysis time limit (sanity check).
    CprPeriodTooShort,
    /// A compression-sensing time is zero, the "Continue CPR" prompt time is
    /// shorter than 5 s (prompting sooner would talk over every breath
    /// pause), or the channel failure time is not longer than the
    /// stale-sample time.
    ChestSensingTimes,
    /// A periodic self-test time is zero, the full-energy interval is
    /// shorter than the daily one, a retry is longer than its own test's
    /// interval, or the full-energy test's temperature range is empty.
    SelfTestSchedule,
    /// The heat lines are not in order (normal < warm spell < too hot <
    /// service; cooled below too hot; battery charging range not empty and
    /// inside the capacitor charging limit; pre-charge at or below the
    /// charging limit; supervisor limit at or above it), a hysteresis is not
    /// positive or is wider than the gap it sits in, the plausible range is
    /// empty, or a heat time is zero.
    HeatThresholds,
    /// The capacitor life is zero or the "service soon" percentage is not
    /// 1 to 100.
    CapacitorLife,
    /// The shock-sequence times or limits (D-59, D-61) contradict each
    /// other: a time is zero; the sequence-end timeout does not exceed the
    /// hardware time cap; the permit window is not shorter than the
    /// hardware permit cap, or the test permit window not longer; the
    /// residual percentages are not in order; the test permit voltage is
    /// not below the self-test voltage; or the path-test percentage is not
    /// 1 to 99.
    ShockSequence,
    /// FW5-12 (K-28): a supervisor over-voltage limit is not above its
    /// mode's charge window, or is above the main's limit of that mode.
    SupervisorOvLimits,
}

impl Config {
    /// Check that the numbers do not contradict each other.
    ///
    /// # Errors
    /// Returns the first problem found.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if !(100..=120).contains(&self.metronome_per_min) {
            return Err(ConfigError::MetronomeRateOutOfRange);
        }
        let must_be_positive = [
            self.cpr_period_ms,
            self.countdown_ms,
            self.charge_time_limit_ms,
            self.max_charged_ms,
            self.disarm_time_limit_ms,
            self.heartbeat_period_ms,
            self.heartbeat_timeout_ms,
            self.permit_window_ms,
            self.disagreement_persist_ms,
            self.analysis_time_limit_ms,
            self.hands_off_reminder_ms,
            self.confirmation_max_age_ms,
            self.delivery_timeout_ms,
            self.self_test_link_wait_ms,
            self.self_test_agree_wait_ms,
            self.attach_pads_repeat_ms,
            self.press_pads_repeat_ms,
            self.cancel_stuck_ms,
            self.min_charge_time_limit_ms,
            u32::from(self.charge_limit_reference_voltage.0),
            self.fault_reminder_ms,
        ];
        if must_be_positive.contains(&0) {
            return Err(ConfigError::ZeroTimeLimit);
        }
        // With charging during analysis the capacitor may already be
        // charged when a late "shock" answer arrives at the analysis limit.
        let before_countdown = if self.charge_during_analysis {
            self.charge_time_limit_ms.max(self.analysis_time_limit_ms)
        } else {
            self.charge_time_limit_ms
        };
        let normal_shock = before_countdown
            .saturating_add(self.countdown_ms)
            .saturating_add(self.delivery_timeout_ms)
            .saturating_add(self.sequence_start_timeout_ms)
            .saturating_add(self.sequence_end_timeout_ms)
            .saturating_add(self.post_shock_settle_ms)
            .saturating_add(self.disarm_time_limit_ms);
        if self.max_charged_ms <= normal_shock {
            return Err(ConfigError::MaxChargedTooShort);
        }
        if self.heartbeat_timeout_ms <= self.heartbeat_period_ms {
            return Err(ConfigError::HeartbeatTimeoutTooShort);
        }
        if self.agree_percent == 0 && self.agree_abs_volts.0 == 0 {
            return Err(ConfigError::SensorAllowanceZero);
        }
        // A dead sensor (reading 0 V) must disagree with a capacitor at the
        // self-test voltage, or the self-test's agreement check proves nothing.
        // And even a perfect reading of 0 V must count as empty.
        if self.readings_agree(Volts(0), self.self_test_voltage) || !self.reads_empty(Volts(0)) {
            return Err(ConfigError::SensorAllowanceTooWide);
        }
        if self.at_plan_percent < self.agree_percent
            || self.at_plan_abs_volts < self.agree_abs_volts
        {
            return Err(ConfigError::AtPlanNarrowerThanSensorError);
        }
        // The lowest reading that counts as charged to the self-test voltage,
        // less one sensor's allowed error, must still be above "empty".
        let lowest_charged = self
            .self_test_voltage
            .0
            .saturating_sub(self.at_plan_allowance(self.self_test_voltage).0);
        let lowest_true =
            lowest_charged.saturating_sub(self.sensor_allowance(Volts(lowest_charged)).0);
        if lowest_true <= self.empty_voltage.0 {
            return Err(ConfigError::SelfTestVoltageTooLow);
        }
        if self.self_test_voltage >= self.overvoltage_limit {
            return Err(ConfigError::SelfTestVoltageTooHigh);
        }
        if self.cpr_period_ms <= self.analysis_time_limit_ms {
            return Err(ConfigError::CprPeriodTooShort);
        }
        let prompt_ok =
            self.no_compression_prompt_ms == 0 || self.no_compression_prompt_ms >= 5_000;
        let chest_ok = self.impedance_stale_ms > 0
            && self.chest_channel_fail_ms > self.impedance_stale_ms
            && self.chest_channel_recover_ms > 0
            && self.pause_record_ms > 0
            && prompt_ok;
        if !chest_ok {
            return Err(ConfigError::ChestSensingTimes);
        }
        let schedule_ok = [
            self.daily_test_interval_s,
            self.full_test_interval_s,
            self.test_overdue_grace_s,
            self.failed_daily_retry_s,
            self.failed_full_retry_s,
            self.deferred_recheck_s,
            self.weekly_child_deferral_limit_s,
        ]
        .iter()
        .all(|t| *t > 0)
            && self.full_test_interval_s >= self.daily_test_interval_s
            && self.failed_daily_retry_s <= self.daily_test_interval_s
            && self.failed_full_retry_s <= self.full_test_interval_s
            && self.full_test_min_temp_c < self.full_test_max_temp_c;
        if !schedule_ok {
            return Err(ConfigError::SelfTestSchedule);
        }
        if !self.heat_ok() {
            return Err(ConfigError::HeatThresholds);
        }
        if self.capacitor_life_charges == 0
            || !(1..=100).contains(&self.capacitor_service_soon_percent)
        {
            return Err(ConfigError::CapacitorLife);
        }
        if !self.sequence_ok() {
            return Err(ConfigError::ShockSequence);
        }
        if !self.supervisor_limits_ok() {
            return Err(ConfigError::SupervisorOvLimits);
        }
        Ok(())
    }

    /// FW5-12 (K-28): each mode's supervisor limit lies above the top of
    /// that mode's charge window and not above the main's limit.
    fn supervisor_limits_ok(&self) -> bool {
        // The supervisor trips only on a reading strictly ABOVE its limit
        // (supervisor.rs `voltage > self.ov_limit()`), so a limit equal to
        // the window's top never trips on an in-window reading. Figures
        // issue 6 (review 4 U-7) sets the child limit to exactly the child
        // window's top, 1,197 V.
        let top = |w: ChargeWindow| w.centre.0.saturating_add(w.halfwidth.0);
        top(self.charged_window_adult) <= self.supervisor_overvoltage_limit.0
            && self.supervisor_overvoltage_limit <= self.overvoltage_limit
            && top(self.charged_window_child) <= self.supervisor_overvoltage_limit_child.0
            && self.supervisor_overvoltage_limit_child <= self.overvoltage_limit_child
    }

    fn sequence_ok(&self) -> bool {
        let positive = [
            self.sequence_start_timeout_ms,
            self.sequence_end_timeout_ms,
            self.relay_return_timeout_ms,
            self.front_end_recovery_ms,
            self.post_shock_settle_ms,
            self.hardware_time_cap_ms,
            self.hardware_permit_cap_ms,
            self.test_permit_window_ms,
            self.interlock_probe_ms,
            self.test_sequence_timeout_ms,
            self.discharge_path_test_ms,
            self.mode_contacts_disagree_ms,
            u32::from(self.test_permits_per_self_test),
            u32::from(self.test_permit_max_voltage.0),
        ]
        .iter()
        .all(|t| *t > 0);
        positive
            && self.sequence_end_timeout_ms > self.hardware_time_cap_ms
            && self.permit_window_ms < self.hardware_permit_cap_ms
            && self.test_permit_window_ms > self.hardware_permit_cap_ms
            && self.shock_residual_min_percent > 0
            && self.shock_residual_min_percent < self.shock_residual_max_percent
            && self.shock_residual_max_percent < self.shock_not_delivered_percent
            && self.shock_not_delivered_percent <= 100
            && self.test_permit_max_voltage < self.self_test_voltage
            && (1..=99).contains(&self.discharge_path_max_remaining_percent)
            && self.rev3_ok()
    }

    /// The v0.3 waits against each other and against the hardware bands
    /// they must cover (change order FW-1 … FW-7).
    fn rev3_ok(&self) -> bool {
        // Latest legitimate start after the rail reads armed: the rail-ready
        // wait, the relay abort limit, the lead.
        let latest_start = self
            .rail_ready_wait_ms
            .saturating_add(self.relay_settle_abort_ms)
            .saturating_add(1);
        self.armed_min_ms > 0
            && self.armed_min_ms <= self.rail_ready_wait_ms
            && self.relay_settle_ms > 0
            && self.relay_settle_ms < self.relay_settle_abort_ms
            && self.test_relay_wait_ms > 0
            && self.sequence_start_timeout_ms > latest_start
            && self.permit_window_ms > latest_start
            && self.real_test_permit_ms > 0
            && self.charger_restart_off_ms > 0
            && self.charger_stall_ms > self.charger_start_ms
            && self.hardware_phase1_cap_ms > 0
            && self.hardware_phase2_cap_ms > 0
            && self.battery_load_pulse_max_ms > 0
            && self.battery_load_pulse_max_ms < self.battery_load_min_interval_ms
            && self.current_present_ma > 0
            && self.bridge_test_min_reading <= self.bridge_test_reading
            && self.bridge_test_reading <= self.bridge_test_max_reading
            && self.lead_hold_ms > 0
            && self.lead_hold_ms < self.hardware_permit_cap_ms
    }

    /// What a controller concludes from its own capacitor reading after a
    /// sequence the hardware reports completed, against the planned
    /// voltage (D-59): delivered, not delivered, or implausible. The two
    /// controllers apply it independently to their own readings.
    #[must_use]
    pub fn check_shock_residual(&self, reading: Volts, plan: Volts) -> crate::link::ShockCheck {
        use crate::link::ShockCheck;
        let r = u32::from(reading.0) * 100;
        let p = u32::from(plan.0);
        if p == 0 {
            return ShockCheck::Implausible;
        }
        if r >= p * u32::from(self.shock_not_delivered_percent) {
            ShockCheck::NotDelivered
        } else if r >= p * u32::from(self.shock_residual_min_percent)
            && r <= p * u32::from(self.shock_residual_max_percent)
        {
            ShockCheck::Delivered
        } else {
            ShockCheck::Implausible
        }
    }

    fn heat_ok(&self) -> bool {
        let h = self.heat_hysteresis;
        let ch = self.charge_limit_hysteresis;
        let ordered = self.heat_normal_max < self.heat_warm_spell_above
            && self.heat_warm_spell_above < self.heat_too_hot_above
            && self.heat_too_hot_above < self.heat_service_above
            && self.heat_cooled_below < self.heat_too_hot_above
            && self.battery_charge_min < self.battery_charge_max
            && self.battery_charge_max <= self.capacitor_charge_max
            && self.precharge_max <= self.capacitor_charge_max
            && self.full_test_max_capacitor <= self.capacitor_charge_max
            && self.supervisor_temp_limit >= self.capacitor_charge_max
            && self.temp_plausible_min < self.temp_plausible_max;
        // Each hysteresis must be positive and smaller than the band it
        // sits in, or a band could never be left.
        let hyst_ok = h.0 > 0
            && h < self.heat_warm_spell_above.minus(self.heat_normal_max)
            && h < self.heat_too_hot_above.minus(self.heat_warm_spell_above)
            && ch.0 > 0
            && ch.0.saturating_mul(2) < self.battery_charge_max.minus(self.battery_charge_min).0;
        let times_ok = [
            self.heat_warm_spell_limit_s,
            self.heat_cooled_for_s,
            self.heat_wake_cool_s,
            self.heat_wake_warm_s,
            self.heat_log_period_s,
            self.pad_heat_allowance_s,
            self.temp_stuck_wakes,
        ]
        .iter()
        .all(|t| *t > 0)
            && self.heat_wake_warm_s <= self.heat_wake_cool_s
            && self.temp_max_gradient.0 > 0
            && self.temp_stuck_min_change.0 > 0;
        ordered && hyst_ok && times_ok
    }

    /// The charge time limit for a charge to `target`, ms: the full
    /// [`Config::charge_time_limit_ms`] scaled by the stored energy, which
    /// grows with the square of the voltage, relative to
    /// [`Config::charge_limit_reference_voltage`], and never less than
    /// [`Config::min_charge_time_limit_ms`] nor more than the full limit.
    ///
    /// For the 400 V switch-on self-test: 12 s × (400 / 2,000)² = 0.48 s,
    /// so the 1 s floor applies (finding F-7: a weak charger is reported
    /// about 1 s into the self-test, not 12 s). For a full-energy test at
    /// 1,950 V: 12 s × 0.95 = 11.4 s.
    #[must_use]
    pub fn charge_time_limit_for(&self, target: Volts) -> u32 {
        let full = u64::from(self.charge_time_limit_ms);
        let v = u64::from(target.0);
        let reference = u64::from(self.charge_limit_reference_voltage.0);
        let scaled = full
            .saturating_mul(v.saturating_mul(v))
            .checked_div(reference.saturating_mul(reference))
            .unwrap_or(full);
        let scaled = u32::try_from(scaled).unwrap_or(self.charge_time_limit_ms);
        scaled
            .max(self.min_charge_time_limit_ms)
            .min(self.charge_time_limit_ms)
    }

    /// Time between metronome beats, in milliseconds (545 ms at 110 per minute).
    #[must_use]
    pub fn metronome_interval_ms(&self) -> u32 {
        60_000u32
            .checked_div(u32::from(self.metronome_per_min))
            .unwrap_or(600)
    }
}

/// `percent` % of `v` plus `abs`, in volts, rounded up and capped at the
/// largest voltage the type can hold. Never panics.
fn allowance(v: Volts, percent: u8, abs: Volts) -> Volts {
    let part = (u32::from(v.0) * u32::from(percent)).div_ceil(100);
    let total = part.saturating_add(u32::from(abs.0));
    Volts(u16::try_from(total).unwrap_or(u16::MAX))
}

impl Config {
    /// The error one voltage sensor is allowed at reading `v`:
    /// [`Config::agree_percent`] % of it plus [`Config::agree_abs_volts`].
    #[must_use]
    pub fn sensor_allowance(&self, v: Volts) -> Volts {
        allowance(v, self.agree_percent, self.agree_abs_volts)
    }

    /// FW5-3 (the FW-5 check before every charge): true if a charger stop
    /// reads "at stop" (`CHG_STOP_A_N` or `CHG_STOP_C_N` low) while the
    /// own reading, even read low by its full allowance, is below the child
    /// stop's lowest point (`[charger.stop] child` min, 1,138.5 V): with the
    /// TLV9031's power-up guarantee gone (and for a stuck comparator), the
    /// stops must read "below the stop" before `CHG_RUN` rises. Not for a
    /// `CHG_TEST` charge (its stops sit at about 205 / 350 V).
    #[must_use]
    pub fn stops_contradict_reading(
        &self,
        stops: crate::hal::ChargerStops,
        reading: Volts,
    ) -> bool {
        let top = u32::from(reading.0) + u32::from(self.sensor_allowance(reading).0);
        (stops.adult || stops.child) && f64::from(top) < f::charger::stop::child::MIN
    }

    /// True if two independent readings of the same capacitor agree: they
    /// differ by no more than two sensors' allowed error (taken at the higher
    /// reading), so two sensors with opposite errors inside their allowance
    /// always agree.
    #[must_use]
    pub fn readings_agree(&self, a: Volts, b: Volts) -> bool {
        let budget = u32::from(self.sensor_allowance(a.max(b)).0).saturating_mul(2);
        u32::from(a.0.abs_diff(b.0)) <= budget
    }

    /// How far a reading may be from the planned voltage `plan` and still
    /// count as "at the planned voltage": [`Config::at_plan_percent`] % of
    /// the plan plus [`Config::at_plan_abs_volts`].
    #[must_use]
    pub fn at_plan_allowance(&self, plan: Volts) -> Volts {
        allowance(plan, self.at_plan_percent, self.at_plan_abs_volts)
    }

    /// True if one controller's own reading counts as at the planned voltage.
    #[must_use]
    pub fn is_at_plan(&self, reading: Volts, plan: Volts) -> bool {
        within(reading, plan, self.at_plan_allowance(plan))
    }

    /// True if one controller's own reading counts as charged to `plan`
    /// (no lower than the bottom of the "at the planned voltage" window).
    #[must_use]
    pub fn reached_plan(&self, reading: Volts, plan: Volts) -> bool {
        reading.0 >= plan.0.saturating_sub(self.at_plan_allowance(plan).0)
    }

    /// The charge window for a planned voltage (FW-4, D-68): the adult
    /// window if the plan lies inside it, the child window if the plan lies
    /// inside that, otherwise (the self-test's low charges) the older
    /// percentage rule around the plan. Used by both controllers; the
    /// supervisor knows only the planned voltage the main reports.
    #[must_use]
    pub fn charge_window(&self, plan: Volts) -> ChargeWindow {
        if self.charged_window_adult.contains(plan) {
            self.charged_window_adult
        } else if self.charged_window_child.contains(plan) {
            self.charged_window_child
        } else {
            ChargeWindow {
                centre: plan,
                halfwidth: self.at_plan_allowance(plan),
            }
        }
    }

    /// FW-11 (b): a CRC-32 over the safety constants both controllers must
    /// share (voltage limits and windows, the empty and test-permit levels,
    /// the sensor allowance, the countdown, the hardware caps and the
    /// over-voltage policy). Each controller sends its own at every message;
    /// both refuse permits on a mismatch.
    #[must_use]
    pub fn safety_constants_crc(&self) -> u32 {
        let volts = [
            self.empty_voltage,
            self.agree_abs_volts,
            self.at_plan_abs_volts,
            self.overvoltage_limit,
            self.overvoltage_limit_child,
            self.supervisor_overvoltage_limit,
            self.supervisor_overvoltage_limit_child,
            self.stop_miss_adult,
            self.stop_miss_child,
            self.test_permit_max_voltage,
            self.charged_window_adult.centre,
            self.charged_window_adult.halfwidth,
            self.charged_window_child.centre,
            self.charged_window_child.halfwidth,
            self.child_firmware_stop,
        ];
        let words = [
            self.countdown_ms,
            self.hardware_time_cap_ms,
            self.hardware_permit_cap_ms,
            self.hardware_phase1_cap_ms,
            self.hardware_phase2_cap_ms,
            self.permit_window_ms,
            u32::from(self.agree_percent),
            u32::from(self.at_plan_percent),
            u32::from(self.ovp_rescue_policy == OvpRescuePolicy::OneResetPerRescue),
        ];
        let mut crc = 0;
        for v in volts {
            crc = crate::export::crc32_update(crc, &v.0.to_le_bytes());
        }
        for w in words {
            crc = crate::export::crc32_update(crc, &w.to_le_bytes());
        }
        crc
    }

    /// The charge window of a patient mode (FW-4).
    #[must_use]
    pub const fn charge_window_for(&self, mode: PatientMode) -> ChargeWindow {
        match mode {
            PatientMode::Adult => self.charged_window_adult,
            PatientMode::Child => self.charged_window_child,
        }
    }

    /// True if `reading` is inside the charge window for `plan` (FW-4).
    #[must_use]
    pub fn in_charge_window(&self, reading: Volts, plan: Volts) -> bool {
        self.charge_window(plan).contains(reading)
    }

    /// The firmware over-voltage limit for a planned voltage (FW-6): the
    /// child limit when the plan is a child plan, otherwise the adult one.
    #[must_use]
    pub fn overvoltage_limit_for_plan(&self, plan: Volts) -> Volts {
        if self.charged_window_child.contains(plan) {
            self.overvoltage_limit_child
        } else {
            self.overvoltage_limit
        }
    }

    /// The SUPERVISOR's own firmware over-voltage limit for a planned
    /// voltage (FW5-12, K-28): 1,197 V reading for a child plan, 2,024 V
    /// otherwise (figures issue 6; 1,200 / 2,025 V before).
    #[must_use]
    pub fn supervisor_overvoltage_limit_for_plan(&self, plan: Volts) -> Volts {
        if self.charged_window_child.contains(plan) {
            self.supervisor_overvoltage_limit_child
        } else {
            self.supervisor_overvoltage_limit
        }
    }

    /// The firmware over-voltage limit of a patient mode (FW-6).
    #[must_use]
    pub const fn overvoltage_limit_for(&self, mode: PatientMode) -> Volts {
        match mode {
            PatientMode::Adult => self.overvoltage_limit,
            PatientMode::Child => self.overvoltage_limit_child,
        }
    }

    /// The stop-miss reading of a patient mode (FW-5).
    #[must_use]
    pub const fn stop_miss_for(&self, mode: PatientMode) -> Volts {
        match mode {
            PatientMode::Adult => self.stop_miss_adult,
            PatientMode::Child => self.stop_miss_child,
        }
    }

    /// True if a reading shows the capacitor empty even if the sensor reads
    /// low by its full allowed error: reading plus allowance below
    /// [`Config::empty_voltage`].
    #[must_use]
    pub fn reads_empty(&self, reading: Volts) -> bool {
        u32::from(reading.0) + u32::from(self.sensor_allowance(reading).0)
            < u32::from(self.empty_voltage.0)
    }
}

/// True if `a` and `b` differ by no more than `tolerance`.
#[must_use]
pub fn within(a: Volts, b: Volts, tolerance: Volts) -> bool {
    a.0.abs_diff(b.0) <= tolerance.0
}
