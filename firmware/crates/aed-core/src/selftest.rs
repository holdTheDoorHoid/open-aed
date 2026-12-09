// SPDX-License-Identifier: GPL-3.0-or-later
//! The self-test sequence.
//!
//! Run at power-on by the rescue sequence, and by the periodic tests. It
//! checks, in order:
//!
//! 1. the battery under load;
//! 2. that the supervisor is answering and holding its discharge path;
//! 3. (periodic tests only) that the adult/child switch's two contacts agree
//!    (D-60);
//! 4. **the interlock and the output stage, with no high voltage** (D-61,
//!    review R-13), using the supervisor's bounded test permit, with the
//!    capacitor empty and the patient relay at rest:
//!    * the relay's position sense reads "front ends" and the sequence
//!      logic is idle;
//!    * the request alone does not raise the interlock rail;
//!    * the test permit alone does not raise it;
//!    * request and test permit without the main controller's hold do not
//!      raise it;
//!    * request and test permit with both holds DO raise it, and the
//!      patient relay does not move;
//!    * each of the four bridge switches turns on and off (one step each,
//!      measured by the board layer into the internal test load);
//!    * a short test sequence latches and completes, and a second request
//!      within the same permit is locked out (one sequence per permit);
//!    * the lockout clears once both consents are removed;
//!    * (periodic tests only) the hardware time cap cuts a test sequence
//!      planned longer than the cap, and the hardware permit-duration cap
//!      drops a rail that is held up with no sequence;
//! 5. that the charger raises the capacitor to the test voltage in time;
//! 6. that the two controllers' voltage readings agree;
//! 7. that each discharge path, on its own, empties the capacitor at its
//!    own rate (path A: the main controller lets go; path B: the supervisor
//!    lets go when asked). A path that has failed open shows as slow;
//! 8. that both together empty it in time;
//! 9. that the pads are present and in date.
//!
//! **Design revision 0.3 (D-62, change order FW-15).** Added:
//!
//! * after the link, all four discharge-path "held" sensors must read held
//!   (FW-11), and in the per-path discharge steps both sensors of the
//!   released path must read "not held" within 25 ms while the other pair
//!   stays held (T-7);
//! * every test-permit episode waits [`Config::rearm_wait_ms`] (75 ms) of
//!   consent absence before the next (FW-4);
//! * the periodic tests check the two per-phase caps (an overlong phase 1,
//!   then an overlong phase 2) and the overall cap (a long gap) separately
//!   (T-8, T-9), and the over-voltage latch (T-6);
//! * the REAL-permit steps (T-1 real permit alone; T-2/T-3 rail and relay
//!   move; T-4 refused start without the high-side lead; periodic: T-3b
//!   coil cap and, with the pads reading open, T-5 the dry shock-mode run),
//!   each under one bounded real permit that the supervisor gives only with
//!   both readings empty and the charger off (FW-16). They run with the
//!   capacitor empty, before the charge step. The coil supply is raised at
//!   least [`Config::coil_supply_lead_ms`] before the relay is commanded
//!   (FW-12).
//!
//! **Why the caps are left to the periodic tests.** Everything in step 4
//! except the two cap checks costs a few tens of milliseconds and finds a
//! single fault that would otherwise stay hidden until a rescue (a shorted
//! consent switch, a stuck bridge switch, a relay that does not rest). The
//! two caps only matter if something else has already failed (a stuck
//! phase timer, a supervisor that holds its permit), and the permit-cap
//! check alone needs a quarter of a second, so they run in the daily and
//! weekly tests, where nobody is waiting. The per-path discharge check
//! adds about 0.1 s at switch-on (the two 100 ms windows also empty the
//! capacitor part of the way, so the final emptying is shorter); it runs at
//! every test because a failed path is otherwise invisible (review R-6,
//! R-9).
//!
//! The charge step's time limit is scaled to the test voltage
//! ([`Config::charge_time_limit_for`]): 1 s for the 400 V switch-on test, so
//! a weak charger is reported about a second into the test (finding F-7),
//! and about 11.4 s for a full-energy test at 1,950 V.
//!
//! Per SAFETY.md nothing here tests real hardware yet: it only puts the trait
//! calls in the right order with the right time limits.
//!
//! The sequence does not send heartbeats to the supervisor itself. Whoever
//! runs it must keep sending status messages (with state `SelfTest` and
//! [`SelfTest::test_request`]) so that the supervisor holds the discharge
//! path open during the charge step and gives the test permit when asked;
//! [`crate::rescue::Rescue`] and [`crate::schedule::PeriodicTestRun`] do
//! this, and send a message at once whenever the test request changes.

use crate::config::Config;
use crate::hal::{
    BatteryStatus, BridgeInjection, BridgeTestOutcome, BridgeTestStep, MainHardware, PadCartridge,
    Probe, RelayPosition, SequenceEnd, SequenceStatus,
};
use crate::link::{SupervisorReport, TestRequest};
use aed_types::{Decijoules, Micros, Millis, ShockPlan, Volts};

/// T-8 phase-2 cap episode: its test plan's phase 1 (1 ms) and gap (0.5 ms)
/// come before phase 2, µs (FW-9).
const PHASE2_CAP_PLAN_PREFIX_US: u32 = 1_500;

/// FW-14: how long the main's reading is left to settle after the charger
/// stops, before it is believed, ms: the reading lag (`[sensors]
/// main_reading_lag`, rounded up) plus the confirmation samples beyond the
/// first (`main_confirm_samples` − 1, one per `main_sample_period`).
const LOW_CHARGE_SETTLE_MS: u32 = {
    use aed_types::figures::sensors as fs;
    aed_types::fig::ms_up(fs::main_reading_lag::MAX)
        + aed_types::fig::ms_up((fs::main_confirm_samples::NOM - 1.0) * fs::main_sample_period::NOM)
};
/// FW-14: the low-voltage charge (and its bleed back) must be done in this
/// long, ms (firmware choice; about 0.4 s in the simulated device).
const LOW_CHARGE_LIMIT_MS: u32 = 3_000;
/// FW-14: before the real-permit steps the capacitor is emptied (both paths
/// released) to this main reading, V (firmware choice: well under the level
/// at which, with both sensors at the ends of their error, the supervisor's
/// own raw reading could reach its 40 V "empty" limit).
const DRAIN_READING_V: u16 = 10;
/// FW-14: the window check after the low-voltage charge allows the main
/// reading's peak noise (`[sensors] main_reading_noise_allowed`), V.
const LOW_CHARGE_NOISE_V: u16 =
    aed_types::fig::volts(aed_types::figures::sensors::main_reading_noise_allowed::MAX).0;
/// FW-14: a rise of more than this while both paths are held and the
/// charger is off ends the low-voltage charge as a runaway charger, V
/// (firmware choice: twice the allowed peak noise plus the 1 V resolution
/// and 1 V more).
const LOW_CHARGE_RISE_V: u16 = 2 * LOW_CHARGE_NOISE_V + 2;
/// FW5-6: after the re-hold, all four paths must have read held for this
/// long before the bridge test goes on, ms: the charger's longest start delay
/// (`[charger.time] start_delay` max, rounded up) plus the reading's settle
/// time ([`LOW_CHARGE_SETTLE_MS`]) plus the time the slowest charger
/// (`[charger.stop] rate_low_voltage` nom; the table has no min) needs to
/// rise by [`LOW_CHARGE_RISE_V`], plus 1 ms. A charger that runs on with
/// `CHG_RUN` low is then seen before any test permit.
const REHOLD_WATCH_MS: u32 = {
    use aed_types::figures::charger as fc;
    aed_types::fig::ms_up(fc::time::start_delay::MAX)
        + LOW_CHARGE_SETTLE_MS
        + aed_types::fig::ms_up(
            LOW_CHARGE_RISE_V as f64 * 1_000.0 / fc::stop::rate_low_voltage::NOM,
        )
        + 1
};
/// FW5-6 (rev 0.5, K-24): the charge stop on the bridge-test charge may
/// overshoot by at most `[sensors] main_actuation_latency` × `[charger.stop]
/// rate_low_voltage` + `cycle_overshoot_low_voltage` (2 ms × 4,840 V/s +
/// 0.65 V = 10.33 V, the table's bound), in true volts after the decision. V.
pub const LOW_CHARGE_OVERSHOOT_V: f64 = {
    use aed_types::figures::charger::stop as cs;
    aed_types::figures::sensors::main_actuation_latency::MAX / 1_000.0 * cs::rate_low_voltage::MAX
        + cs::cycle_overshoot_low_voltage::MAX
};
/// FW5-6: the highest rise of the main's reading from the stop decision to
/// the end of the settle that a charger which stopped within that bound can
/// show, V (whole, rounded up): the overshoot bound, plus what the capacitor
/// rose while the decision's reading lagged (`main_reading_lag` × the rate),
/// the reading's noise at both ends and 1 V for the gain error and
/// resolution. 10.33 + 24.2 + 6 + 1 = 41.5 → 42 V. A larger rise means the
/// charger did not stop: the test ends as an over-voltage.
const LOW_CHARGE_STOP_RISE_V: u16 = {
    use aed_types::figures::charger::stop as cs;
    let v = LOW_CHARGE_OVERSHOOT_V
        + aed_types::figures::sensors::main_reading_lag::MAX / 1_000.0 * cs::rate_low_voltage::MAX
        + 2.0 * LOW_CHARGE_NOISE_V as f64
        + 1.0;
    let whole = v as u16;
    if (whole as f64) < v {
        whole + 1
    } else {
        whole
    }
};
/// FW5-4 RB-1: if `DRY_OK_RB_N` has not read low once in this long after
/// the switch-on self-test started, 5V0_SYS or U944 is taken as dead and the
/// lines are judged as they read, ms (firmware choice: ten times the
/// `main_chg_run_delay`, far beyond the drawn 2.35 ms soft start).
const RB1_RAIL_WAIT_MS: u32 = 10 * crate::config::MAIN_CHG_RUN_DELAY_MS;
/// FW-16 (T-12): the test phase 1 the over-current injection is made in, µs
/// (below the phase-1 cap's lowest 10.75 ms, long enough for the request
/// to cross the link and the supervisor to act).
const PROTECT_PHASE1_US: u32 = 8_000;
/// FW-16: after the supervisor reports the injection, the fault must be
/// seen within this long, ms (firmware choice: the comparator and latch act
/// in well under 1 µs; this covers one report and one sample).
const PROTECT_TRIP_WAIT_MS: u32 = 10;
/// FW-16: after `BR_FAULT_N` falls, `OUT_A_TAP` must have fallen within this
/// long while `CMD_HA` is still held, ms (the kill latch acts in < 0.1 µs;
/// without it the high side stays on until `CMD_HA` falls, tens of ms later).
const KILL_WAIT_MS: u32 = 3;
/// FW-16: the no-injection lead run must stay fault-free this long, ms.
const LEAD_QUIET_MS: u32 = 20;

/// FW-16 (T-12): which part of the test sequence an injection is made in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProtectKind {
    /// During a test phase 1 (over-current).
    Phase1,
    /// During a held high-side lead with no low side (idle current).
    Lead,
}

/// FW-16 (T-12): the five protection runs of the weekly test, in order: a
/// phase 1 with no injection (it also proves real test current flows),
/// `BTI_OC` in phase 1, a held lead with no injection, then `BTI_IF` and
/// `BTI_IS` in the lead.
const PROTECT_RUNS: [Episode; 5] = [
    Episode::Protect(None, ProtectKind::Phase1),
    Episode::Protect(Some(BridgeInjection::OverCurrent), ProtectKind::Phase1),
    Episode::Protect(None, ProtectKind::Lead),
    Episode::Protect(Some(BridgeInjection::IdleFast), ProtectKind::Lead),
    Episode::Protect(Some(BridgeInjection::IdleSlow), ProtectKind::Lead),
];

/// FW-14: where the low-voltage charge is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LowPhase {
    /// Charging until the main's reading reaches the bridge-test reading;
    /// when this charge (the first or a top-up) began.
    Charging(Millis),
    /// Charger off; waiting for the reading to catch up; the reading at
    /// the stop decision (FW5-6: the overshoot bound is judged from it).
    Settle(Millis, Volts),
    /// The main's path released until the reading is back at the target;
    /// the reading when the release began.
    Bleed(Volts),
    /// Path re-held; waiting for all four sensors to read held (and, since
    /// FW5-6, for them to have read held long enough that a charger running
    /// on would show: [`REHOLD_WATCH_MS`]); the time and reading at the
    /// re-hold, and when all four first read held.
    Rehold(Millis, Volts, Option<Millis>),
}

/// Which check failed. Each check has its own code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelfTestFailure {
    /// FW-11 (c): the main read `DRY_RUN` low while the supervisor gave a
    /// real self-test permit (line stuck low or broken).
    DryRunNotRaised,
    /// The battery could not carry a realistic load.
    BatteryUnderLoad,
    /// No report arrived from the supervisor in time.
    SupervisorLinkDead,
    /// The supervisor answered but did not hold the discharge path open in
    /// time, so the charger could not run (see
    /// [`crate::interlock::charger_may_run`]).
    SupervisorNotHolding,
    /// The supervisor reported a latched fault.
    SupervisorFaultLatched,
    /// The adult/child switch's two contacts disagree (D-60). Periodic
    /// tests only: the device shows "not ready". In a rescue the device
    /// records it and carries on (the hardware ceiling falls back to the
    /// adult value; see [`crate::rescue`]).
    ModeSwitchContactsDisagree,
    /// The patient relay's position sense did not read "front ends" at rest.
    RelayNotAtFrontEnds,
    /// The sequence logic was not idle at rest (a lockout that never
    /// cleared, or a consent line stuck on).
    SequenceNotIdle,
    /// The interlock rail rose with the request alone.
    InterlockPassedRequestAlone,
    /// The supervisor did not give the test permit when asked.
    TestPermitRefused,
    /// The interlock rail rose with the test permit alone.
    InterlockPassedPermitAlone,
    /// The interlock rail rose with request and test permit while the main
    /// controller's discharge path was not held off.
    InterlockPassedWithoutHold,
    /// Request and test permit with both holds did not raise the rail.
    TestRailDidNotRise,
    /// The patient relay moved while only the test permit was given.
    RelayMovedUnderTestPermit,
    /// A bridge switch did not turn on or off as commanded (or the board
    /// layer could not run the step).
    BridgeSwitch(BridgeTestStep, BridgeTestOutcome),
    /// A short test sequence did not latch and complete.
    SequenceLatchFailed,
    /// A second request within the same permit was not locked out.
    LockoutFailed,
    /// The lockout did not clear once both consents were removed.
    LockoutDidNotClear,
    /// A test sequence planned longer than the hardware time cap was not cut
    /// by it (periodic tests).
    TimeCapDidNotTrip,
    /// The hardware time cap cut a test sequence more than 5 ms before its
    /// nominal time: it would cut real shocks short (periodic tests).
    TimeCapTooShort,
    /// A rail held up with no sequence was not dropped by the hardware's
    /// permit-duration cap (periodic tests).
    PermitCapDidNotTrip,
    /// The charger did not reach the test voltage in time.
    ChargeTimeout,
    /// The capacitor went over the overvoltage limit while charging.
    Overvoltage,
    /// The two controllers' voltage readings did not agree in time.
    VoltageReadingsDisagree,
    /// Discharge path A (the main controller's) alone emptied the capacitor
    /// too slowly: failed open.
    DischargePathASlow,
    /// The supervisor did not let go of path B when asked.
    PathBNotReleased,
    /// Discharge path B (the supervisor's) alone emptied the capacitor too
    /// slowly: failed open.
    DischargePathBSlow,
    /// The internal discharge did not empty the capacitor in time.
    DischargeTimeout,
    /// No pads are plugged in. Advisory: the rescue still continues.
    PadsMissing,
    /// The pads are past their use-by date. Advisory: the rescue still continues.
    PadsExpired,
    /// The pads have used up their heat allowance (D-52). Advisory, like
    /// expired pads: the rescue still continues.
    PadsHeatWorn,
    /// A discharge path's "held" sensors did not all read held in time
    /// after both holds were set (FW-11), or a pair did not follow its
    /// hold (T-7): `(path A, path B)` as read.
    HoldSensor(crate::hal::HoldReadback),
    /// The real permit was refused when asked for (D-62).
    RealPermitRefused,
    /// T-1: the rail rose with the real permit alone.
    InterlockPassedRealPermitAlone,
    /// T-2: request and real permit did not raise the rail in time.
    RealRailDidNotRise,
    /// T-3: the patient relay did not leave the front ends in time.
    RelayDidNotMove,
    /// T-3: the patient relay did not return in time after `RELAY_CMD` fell.
    RelayDidNotReturn,
    /// T-3b: the relay coil's hardware cap did not end the coil drive in
    /// its band.
    CoilCapDidNotExpire,
    /// T-4: a low side commanded without its high-side lead started a
    /// sequence.
    LeadGateDidNotRefuse,
    /// T-5: the dry shock-mode run did not latch and complete (for example
    /// the sequence hold `SEQ_HOLD` is dead and withdrawal cut it short).
    DryRunFailed,
    /// T-6: the holds did not all release while the over-voltage latch was
    /// tripped, or did not come back after its reset.
    OvpHoldsDidNotFollow,
    /// T-8: a per-phase cap did not end an overlong phase near its time.
    PhaseCapDidNotTrip,
    /// T-8: a per-phase cap ended a phase well before its nominal time.
    PhaseCapTooShort,
    /// The charger ended the self-test charge by itself (`CHG_DONE_N`):
    /// its last-resort over-voltage trip.
    ChargerStoppedItself,
    /// FW5-3: before a charge, a charger stop (`CHG_STOP_A_N` /
    /// `CHG_STOP_C_N`) read "at stop" with the own reading below the child
    /// stop's lowest point: a stop comparator stuck, or powered up wrong.
    ChargerStopsEarly,
    /// FW-14: the capacitor could not be brought to the bridge-test
    /// reading window ([`Config::bridge_test_min_reading`] …
    /// [`Config::bridge_test_reading`]) in time; the reading at the end.
    BridgeTestVoltage(u16),
    /// FW-16 (T-12): with this injection made, `BR_FAULT_N` did not fall
    /// (the comparator, its input or the fault latch is dead).
    ProtectionDidNotTrip(BridgeInjection),
    /// FW-16: after the fault, `I_SHOCK` did not fall to zero within one
    /// sample.
    ProtectionCurrentNotCut(BridgeInjection),
    /// FW-16: after the fault, `OUT_A_TAP` stayed up while `CMD_HA` was
    /// still high: the high-side kill latch did not act.
    KillLatchDidNotAct(BridgeInjection),
    /// FW-16: the supervisor never reported this injection line raised.
    InjectionNotConfirmed(BridgeInjection),
    /// FW-16: a run with NO injection ended with a fault (a stuck-on
    /// injection gate or a comparator stuck tripped).
    ProtectionFalseTrip,
    /// FW-14 / FW-16: a test phase 1 with no injection carried no current
    /// (current sense dead, a switch open, or no test voltage).
    NoTestCurrent,
    /// FW-16: in the held lead `OUT_A_TAP` never rose (high side A or its
    /// drive dead).
    LeadDidNotRaiseOutput,
    /// Pass 4 (task 6): a level test of the periodic run failed (T-10, T-11
    /// or T-6).
    Level(crate::level_tests::LevelFailure),
    /// FW5-4 (rev 0.5, K-2): a readback check of §B14.6 failed (RB-1 at
    /// switch-on; RB-2 in a periodic test's charge).
    Readback(crate::readback::ReadbackFailure),
    /// The test was stopped from outside before it finished (for example
    /// the battery failed or the cancel control was found stuck). The
    /// cancel control itself does NOT stop the self-test (decision D-31).
    Aborted,
}

impl SelfTestFailure {
    /// True for problems that are reported but do not stop the device being used.
    #[must_use]
    pub const fn is_advisory(self) -> bool {
        matches!(
            self,
            SelfTestFailure::PadsMissing
                | SelfTestFailure::PadsExpired
                | SelfTestFailure::PadsHeatWorn
        )
    }
}

/// A passed self-test, with any warnings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelfTestPass {
    /// The battery passed but is low.
    pub battery_low: bool,
}

/// Where the self-test has got to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelfTestProgress {
    /// Still running; call `step` again.
    Running,
    /// Finished with this result. The capacitor has been released to empty
    /// (but is not necessarily confirmed empty if the result is a failure).
    Finished(Result<SelfTestPass, SelfTestFailure>),
}

/// The latest supervisor report and when it arrived (on the main controller's clock).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkSnapshot {
    /// The report.
    pub report: SupervisorReport,
    /// When it arrived.
    pub received_at: Millis,
}

/// What a test-permit (or real-permit) episode is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Episode {
    /// Permit alone, hold probe, test rail, switches, latch and lockout.
    Interlock,
    /// T-8: the phase-1 cap.
    Phase1Cap,
    /// T-8: the phase-2 cap.
    Phase2Cap,
    /// T-9: the overall hardware time cap (a long gap).
    TimeCap,
    /// The hardware permit-duration cap.
    PermitCap,
    /// T-1: real permit alone.
    RealAlone,
    /// T-2, T-3: real permit with request; relay move.
    RealRelay,
    /// T-4: start without the lead.
    RealRefused,
    /// T-3b: coil cap.
    RealCoilCap,
    /// T-5: dry shock-mode run.
    RealDry,
    /// T-6: over-voltage latch.
    Ovp,
    /// FW-16 (T-12): a protection run, with this injection (or none).
    Protect(Option<BridgeInjection>, ProtectKind),
}

impl Episode {
    const fn real(self) -> bool {
        matches!(
            self,
            Episode::RealAlone
                | Episode::RealRelay
                | Episode::RealRefused
                | Episode::RealCoilCap
                | Episode::RealDry
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Battery,
    /// FW5-4 RB-1 (switch-on only): wait for 5V0_SYS (`DRY_OK_RB_N` low
    /// once) and an empty capacitor, then the three lines must read
    /// (passing, passing, high).
    GateReadbacks {
        since: Millis,
        rail_at: Option<Millis>,
        confirm: crate::readback::Confirm,
    },
    Link {
        since: Millis,
    },
    ModeContacts {
        since: Millis,
    },
    HoldEngage {
        since: Millis,
    },
    Relay,
    RequestAlone {
        since: Millis,
    },
    AskPermit {
        since: Millis,
        episode: Episode,
    },
    PermitAlone {
        since: Millis,
    },
    HoldProbe {
        since: Millis,
        released_at: Option<Millis>,
    },
    TestRail {
        since: Millis,
    },
    Switch {
        index: usize,
    },
    RailDown {
        since: Millis,
    },
    LatchRun {
        since: Millis,
    },
    Lockout {
        since: Millis,
        reraised: bool,
    },
    Clear {
        since: Millis,
        after: Episode,
    },
    TimeCap {
        since: Millis,
        active_at: Option<Millis>,
        episode: Episode,
    },
    PermitCap {
        since: Millis,
        armed_at: Option<Millis>,
    },
    RealAlone {
        since: Millis,
    },
    RealRun {
        since: Millis,
        episode: Episode,
        armed_at: Option<Millis>,
        left_at: Option<Millis>,
        back_at: Option<Millis>,
        active: bool,
    },
    OvpRun {
        since: Millis,
        released: bool,
        ok_at: Option<Millis>,
    },
    /// FW-14: bring the capacitor to the bridge-test reading; then the
    /// relay check (`then` None) or that episode.
    LowCharge {
        since: Millis,
        phase: LowPhase,
        then: Option<Episode>,
    },
    /// FW-14: empty the capacitor from the bridge-test voltage (both paths
    /// released) before the real-permit episode `then`, re-hold, go on.
    Drain {
        since: Millis,
        then: Episode,
        held_at: Option<Millis>,
    },
    /// FW-16 (T-12): one protection run.
    Protect {
        since: Millis,
        episode: Episode,
        /// Ask the supervisor for the injection now.
        ask: bool,
        /// Current at or above the present threshold was seen.
        saw_current: bool,
        /// `OUT_A_TAP` seen up in the held lead.
        out_a_up_at: Option<Millis>,
        /// The supervisor reported the injection raised.
        injected_at: Option<Millis>,
        /// `BR_FAULT_N` first seen low.
        fault_at: Option<Millis>,
    },
    Charge {
        since: Millis,
    },
    Agree {
        since: Millis,
    },
    PathA {
        since: Millis,
        v0: Volts,
    },
    PathBWait {
        since: Millis,
    },
    PathB {
        since: Millis,
        v0: Volts,
    },
    Discharge {
        since: Millis,
    },
    Pads,
    Finished(Result<SelfTestPass, SelfTestFailure>),
}

/// What the request line should carry in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Request {
    Off,
    NoSequence,
    Short,
    /// A test sequence of phase 1, gap, phase 2 (µs).
    Plan(u32, u32, u32),
    Probe(crate::hal::Probe),
}

/// The self-test sequencer. Non-blocking: call [`SelfTest::step`] repeatedly.
#[derive(Debug, Clone)]
pub struct SelfTest {
    config: Config,
    test_voltage: Volts,
    step: Step,
    battery_low: bool,
    skip_charge: bool,
    heat_skip_allowed: bool,
    charge_skipped: bool,
    periodic: bool,
    weekly: bool,
    raised: Request,
    path_failure: Option<SelfTestFailure>,
    interlock_ms: u32,
    interlock_started: Option<Millis>,
    coil_on_at: Option<Millis>,
    /// FW5-3: `CHG_RUN` was raised on the previous step.
    charge_was_on: bool,
}

impl SelfTest {
    /// A self-test that will charge to `test_voltage` (use
    /// [`Config::self_test_voltage`] at power-on, or the full charge voltage for
    /// the periodic full-energy test of decision D-15). This is the
    /// switch-on form; [`SelfTest::periodic`] adds the periodic-only checks.
    #[must_use]
    pub const fn new(config: Config, test_voltage: Volts) -> Self {
        SelfTest {
            config,
            test_voltage,
            step: Step::Battery,
            battery_low: false,
            skip_charge: false,
            heat_skip_allowed: false,
            charge_skipped: false,
            periodic: false,
            weekly: false,
            raised: Request::Off,
            path_failure: None,
            interlock_ms: 0,
            interlock_started: None,
            coil_on_at: None,
            charge_was_on: false,
        }
    }

    /// The periodic (daily or weekly) form: also checks the adult/child
    /// switch's two contacts (D-60) and the two hardware caps (D-61).
    #[must_use]
    pub const fn periodic(config: Config, test_voltage: Volts) -> Self {
        let mut t = Self::new(config, test_voltage);
        t.periodic = true;
        t
    }

    /// The weekly form: the periodic checks plus the bridge protection
    /// injections T-12 (FW-16).
    #[must_use]
    pub const fn weekly(config: Config, test_voltage: Volts) -> Self {
        let mut t = Self::periodic(config, test_voltage);
        t.weekly = true;
        t
    }

    /// The switch-on self-test of a device that is too hot to charge its
    /// capacitor (D-48, D-51): skip the charge, agreement and discharge
    /// steps (they charge the capacitor) and check everything else. Has an
    /// effect only before the charge step starts. Also lets a supervisor
    /// report that it is holding charging back for heat lead to the same
    /// skip instead of a "supervisor not holding" failure. Only the rescue
    /// uses it; a periodic test that cannot charge must not count as passed.
    ///
    /// The interlock steps are skipped with the charge: they need the
    /// supervisor holding its discharge path, which a supervisor that is
    /// too hot does not do. They run at the next switch-on or periodic
    /// test once the device has cooled.
    pub fn skip_charge_for_heat(&mut self) {
        self.heat_skip_allowed = true;
        if matches!(
            self.step,
            Step::Battery | Step::GateReadbacks { .. } | Step::Link { .. }
        ) {
            self.skip_charge = true;
        }
    }

    /// Allow the skip of [`SelfTest::skip_charge_for_heat`] if the
    /// supervisor reports it is too hot, without skipping on the main
    /// controller's own readings.
    pub fn allow_heat_skip(&mut self) {
        self.heat_skip_allowed = true;
    }

    /// True if the charge steps were skipped for heat: the charger, the
    /// voltage agreement and the discharge path were not tested.
    #[must_use]
    pub const fn charge_skipped(&self) -> bool {
        self.charge_skipped
    }

    /// How long the charge step may take for this test's voltage, ms.
    #[must_use]
    pub fn charge_time_limit_ms(&self) -> u32 {
        self.config.charge_time_limit_for(self.test_voltage)
    }

    /// The voltage this test charges to.
    #[must_use]
    pub const fn test_voltage(&self) -> Volts {
        self.test_voltage
    }

    /// True while the test wants the capacitor charged to the test voltage
    /// (the charge and agreement steps).
    #[must_use]
    pub const fn is_charging(&self) -> bool {
        matches!(
            self.step,
            Step::Charge { .. }
                | Step::Agree { .. }
                | Step::LowCharge {
                    phase: LowPhase::Charging(_),
                    ..
                }
        )
    }

    /// How long the interlock steps took (milliseconds on the main
    /// controller's clock), once they have finished.
    #[must_use]
    pub const fn interlock_ms(&self) -> u32 {
        self.interlock_ms
    }

    /// What the test asks of the supervisor now; put it in every status
    /// message, and send one at once when it changes.
    #[must_use]
    pub const fn test_request(&self) -> TestRequest {
        match self.step {
            Step::AskPermit { episode, .. } if episode.real() => {
                if matches!(episode, Episode::RealDry) {
                    TestRequest::RealPermitDryRun
                } else {
                    TestRequest::RealPermit
                }
            }
            Step::RealAlone { .. } => TestRequest::RealPermit,
            Step::RealRun { episode, .. } => {
                if matches!(episode, Episode::RealDry) {
                    TestRequest::RealPermitDryRun
                } else {
                    TestRequest::RealPermit
                }
            }
            Step::AskPermit {
                episode: Episode::Ovp,
                ..
            }
            | Step::OvpRun { .. } => TestRequest::OvpTest,
            Step::Protect {
                episode: Episode::Protect(Some(line), _),
                ask: true,
                ..
            } => TestRequest::TestPermitInject(line),
            Step::Protect { .. } => TestRequest::TestPermit,
            Step::AskPermit { .. }
            | Step::PermitAlone { .. }
            | Step::HoldProbe { .. }
            | Step::TestRail { .. }
            | Step::Switch { .. }
            | Step::RailDown { .. }
            | Step::LatchRun { .. }
            | Step::Lockout { .. }
            | Step::TimeCap { .. }
            | Step::PermitCap { .. } => TestRequest::TestPermit,
            // In the final emptying too, so that both paths empty the
            // capacitor together (the supervisor would otherwise hold path
            // B for as long as the main controller reports "self-test").
            Step::PathBWait { .. }
            | Step::PathB { .. }
            | Step::Discharge { .. }
            | Step::Drain { held_at: None, .. } => TestRequest::ReleasePathB,
            _ => TestRequest::None,
        }
    }

    /// Stop the test now and release the capacitor to empty.
    pub fn abort(&mut self, hw: &mut impl MainHardware) {
        hw.set_charger(None);
        hw.withdraw_shock_request();
        self.raised = Request::Off;
        hw.set_discharge_hold(false);
        self.step = Step::Finished(Err(SelfTestFailure::Aborted));
    }

    /// A test sequence plan into the internal test load: no charge.
    const fn test_plan(phase1_us: u32, gap_us: u32, phase2_us: u32) -> ShockPlan {
        ShockPlan {
            charge_voltage: Volts(0),
            phase1: Micros(phase1_us),
            interphase: Micros(gap_us),
            phase2: Micros(phase2_us),
            expected_energy: Decijoules(0),
        }
    }

    /// The episodes after the interlock one, in order, for this test.
    fn next_episode(&self, done: Episode) -> Option<Episode> {
        // FW-16: the weekly test runs T-12 right after the interlock
        // episode, while the capacitor is still near the bridge-test
        // voltage (the cap tests that follow drain it).
        if self.weekly {
            if done == Episode::Interlock {
                return PROTECT_RUNS.first().copied();
            }
            if let Some(i) = PROTECT_RUNS.iter().position(|e| *e == done) {
                if let Some(e) = PROTECT_RUNS.get(i.saturating_add(1)) {
                    return Some(*e);
                }
                return self.next_base_episode(Episode::Interlock);
            }
        }
        self.next_base_episode(done)
    }

    /// The episodes after `done` without the weekly T-12 runs.
    fn next_base_episode(&self, done: Episode) -> Option<Episode> {
        let real = self.config.self_test_real_permit_steps;
        let order: &[Episode] = match (self.periodic, real) {
            (true, true) => &[
                Episode::Interlock,
                Episode::Phase1Cap,
                Episode::Phase2Cap,
                Episode::TimeCap,
                Episode::PermitCap,
                Episode::RealAlone,
                Episode::RealRelay,
                Episode::RealRefused,
                Episode::RealCoilCap,
                Episode::RealDry,
                // The v0.3 T-6 (`OVP_TEST` forcing a trip at an empty
                // capacitor) no longer works on the drawn circuit: since
                // v0.4.1 `OVP_TEST` only lowers the trip to ≈ 1,503 V. The
                // latch, force and reset checks are in the weekly level test
                // (`level_tests::WeeklyLevelTest`, T-6 of §B14.5).
            ],
            (true, false) => &[
                Episode::Interlock,
                Episode::Phase1Cap,
                Episode::Phase2Cap,
                Episode::TimeCap,
                Episode::PermitCap,
            ],
            (false, true) => &[
                Episode::Interlock,
                Episode::RealAlone,
                Episode::RealRelay,
                Episode::RealRefused,
            ],
            (false, false) => &[Episode::Interlock],
        };
        let i = order.iter().position(|e| *e == done)?;
        order.get(i.saturating_add(1)).copied()
    }

    /// After the battery: RB-1 at switch-on (FW5-4), then the link.
    const fn after_battery(&self, now: Millis) -> Step {
        if self.periodic {
            Step::Link { since: now }
        } else {
            Step::GateReadbacks {
                since: now,
                rail_at: None,
                confirm: crate::readback::Confirm::new(),
            }
        }
    }

    /// After the battery and the link: the next check.
    const fn after_link(&self, now: Millis) -> Step {
        if self.periodic {
            Step::ModeContacts { since: now }
        } else {
            Self::low_charge(now, None)
        }
    }

    /// FW-14: the low-voltage charge, then `then`.
    const fn low_charge(now: Millis, then: Option<Episode>) -> Step {
        Step::LowCharge {
            since: now,
            phase: LowPhase::Charging(now),
            then,
        }
    }

    /// After a cleared episode: the next episode, or the charge.
    fn after_episode(&mut self, done: Episode, now: Millis) -> Step {
        match self.next_episode(done) {
            // FW-14: top the capacitor back up to the bridge-test voltage
            // before the first T-12 run (the interlock episode's hold probe
            // and test sequence take some of it).
            Some(episode) if PROTECT_RUNS.first() == Some(&episode) => {
                Self::low_charge(now, Some(episode))
            }
            // FW-14: the real-permit steps need both controllers to read the
            // capacitor empty (the supervisor's own check: raw below 40 V),
            // which the bridge-test voltage is not at every sensor corner.
            Some(episode) if episode.real() && !done.real() => Step::Drain {
                since: now,
                then: episode,
                held_at: None,
            },
            Some(episode) => Step::AskPermit {
                since: now,
                episode,
            },
            None => {
                self.interlock_ms = self.interlock_started.map_or(0, |t| now.since(t));
                Step::Charge { since: now }
            }
        }
    }

    /// True if a fresh report, sent after `since`, shows the test permit
    /// given (`want` true) or withdrawn (`want` false).
    fn permit_reported(link: Option<LinkSnapshot>, since: Millis, want: bool) -> bool {
        link.is_some_and(|l| l.received_at > since && l.report.test_permit == want)
    }

    /// Advance the test. `link` is the latest supervisor report, if any.
    #[allow(clippy::too_many_lines)]
    pub fn step(
        &mut self,
        hw: &mut impl MainHardware,
        link: Option<LinkSnapshot>,
    ) -> SelfTestProgress {
        let now = hw.now();
        let c = self.config;
        let fresh_link = link.filter(|l| now.since(l.received_at) <= c.heartbeat_timeout_ms);
        let fail = |f| Step::Finished(Err(f));
        let next = match self.step {
            Step::Battery => match hw.battery_under_load() {
                BatteryStatus::Depleted => fail(SelfTestFailure::BatteryUnderLoad),
                BatteryStatus::Low => {
                    self.battery_low = true;
                    self.after_battery(now)
                }
                BatteryStatus::Good => self.after_battery(now),
            },
            // FW5-4 RB-1 (§B14.6): switch-on, capacitor empty, 5V0_SYS up,
            // `DRY_RUN` low (with the capacitor empty `LOWV_OK` passes
            // `DRY_OK` whatever `DRY_RUN` does), either switch position.
            Step::GateReadbacks {
                since,
                rail_at,
                mut confirm,
            } => {
                let g = hw.permit_gates();
                let v = hw.capacitor_voltage();
                let rail_at = rail_at.or_else(|| g.dry_passes().then_some(now));
                // 5V0_SYS counts as up `main_chg_run_delay` after the first
                // "passing" sample; if none comes in `RB1_RAIL_WAIT_MS` the
                // readback (or the rail) is dead: judge it as it reads.
                let rail_up = rail_at.map_or(now.since(since) >= RB1_RAIL_WAIT_MS, |t| {
                    now.since(t) >= crate::config::MAIN_CHG_RUN_DELAY_MS
                });
                let empty = v.0 <= crate::readback::LOWV_CERTAINLY_HIGH_BELOW.0;
                if rail_up && empty {
                    match confirm.feed(crate::readback::rb1(g)) {
                        Some(Ok(())) => Step::Link { since: now },
                        Some(Err(e)) => fail(SelfTestFailure::Readback(e)),
                        None => Step::GateReadbacks {
                            since,
                            rail_at,
                            confirm,
                        },
                    }
                } else if now.since(since) > c.disarm_time_limit_ms {
                    // Not empty in the emptying time: the capacitor stays
                    // charged with nothing holding it (a path failed).
                    fail(SelfTestFailure::DischargeTimeout)
                } else {
                    Step::GateReadbacks {
                        since,
                        rail_at,
                        confirm,
                    }
                }
            }
            // The rest only starts once the supervisor reports it is holding
            // the discharge path open: the interlock and the charger both
            // need it (interlock rules).
            Step::Link { since } => match fresh_link {
                Some(l) if l.report.fault.is_some() => {
                    fail(SelfTestFailure::SupervisorFaultLatched)
                }
                Some(l) if self.skip_charge || (self.heat_skip_allowed && l.report.too_hot) => {
                    // The supervisor answers; charging waits for the device
                    // to cool (D-51). The pads are still checked.
                    self.charge_skipped = true;
                    Step::Pads
                }
                Some(l) if l.report.holding => Step::HoldEngage { since: now },
                Some(_) if now.since(since) > c.self_test_link_wait_ms => {
                    fail(SelfTestFailure::SupervisorNotHolding)
                }
                None if now.since(since) > c.self_test_link_wait_ms => {
                    fail(SelfTestFailure::SupervisorLinkDead)
                }
                Some(_) | None => Step::Link { since },
            },
            // FW-11: all four "held" sensors must read held. The allowance
            // is the link wait (not only the 35 ms the pump needs): a
            // supervisor resetting an over-voltage latch that powered up
            // tripped holds the paths open until it has.
            Step::HoldEngage { since } => {
                let rb = hw.hold_readback();
                if rb.all_held() {
                    self.after_link(now)
                } else if now.since(since) > c.self_test_link_wait_ms {
                    fail(SelfTestFailure::HoldSensor(rb))
                } else {
                    Step::HoldEngage { since }
                }
            }
            Step::ModeContacts { since } => {
                if hw.patient_mode() == hw.patient_mode_ceiling() {
                    Self::low_charge(now, None)
                } else if now.since(since) > c.mode_contacts_disagree_ms {
                    fail(SelfTestFailure::ModeSwitchContactsDisagree)
                } else {
                    Step::ModeContacts { since }
                }
            }
            Step::Relay => {
                self.interlock_started = Some(now);
                if hw.patient_relay() != RelayPosition::FrontEnds {
                    fail(SelfTestFailure::RelayNotAtFrontEnds)
                } else if hw.sequence_status() != SequenceStatus::Idle {
                    fail(SelfTestFailure::SequenceNotIdle)
                } else {
                    Step::RequestAlone { since: now }
                }
            }
            Step::RequestAlone { since } => {
                if hw.sequence_status() != SequenceStatus::Idle {
                    fail(SelfTestFailure::InterlockPassedRequestAlone)
                } else if now.since(since) >= c.interlock_probe_ms {
                    Step::AskPermit {
                        since: now,
                        episode: Episode::Interlock,
                    }
                } else {
                    Step::RequestAlone { since }
                }
            }
            Step::AskPermit { since, episode } if episode == Episode::Ovp => {
                // T-6 is the supervisor's own step; it needs the capacitor
                // proven empty first (its reading goes to full scale).
                if c.reads_empty(hw.capacitor_voltage()) {
                    Step::OvpRun {
                        since: now,
                        released: false,
                        ok_at: None,
                    }
                } else if now.since(since) > c.self_test_link_wait_ms {
                    fail(SelfTestFailure::OvpHoldsDidNotFollow)
                } else {
                    Step::AskPermit { since, episode }
                }
            }
            Step::AskPermit { since, episode } if episode.real() => {
                let coil_ready = self
                    .coil_on_at
                    .is_some_and(|t| now.since(t) >= c.coil_supply_lead_ms);
                let dry_skip =
                    episode == Episode::RealDry && aed_types::pads_sensed(hw.pad_resistance());
                if dry_skip {
                    // T-5 runs only with the pads reading open (docked, not
                    // on a person); otherwise it waits for the next test.
                    self.after_episode(episode, now)
                } else if !coil_ready || !c.reads_empty(hw.capacitor_voltage()) {
                    if now.since(since) > c.self_test_link_wait_ms {
                        fail(SelfTestFailure::RealPermitRefused)
                    } else {
                        Step::AskPermit { since, episode }
                    }
                } else if fresh_link.is_some_and(|l| l.received_at > since && l.report.permit) {
                    match episode {
                        Episode::RealAlone => Step::RealAlone { since: now },
                        _ => Step::RealRun {
                            since: now,
                            episode,
                            armed_at: None,
                            left_at: None,
                            back_at: None,
                            active: false,
                        },
                    }
                } else if now.since(since) > c.self_test_link_wait_ms {
                    fail(SelfTestFailure::RealPermitRefused)
                } else {
                    Step::AskPermit { since, episode }
                }
            }
            Step::AskPermit { since, episode } => {
                if Self::permit_reported(fresh_link, since, true) {
                    match episode {
                        Episode::PermitCap => Step::PermitCap {
                            since: now,
                            armed_at: None,
                        },
                        Episode::Protect(..) => Step::Protect {
                            since: now,
                            episode,
                            ask: false,
                            saw_current: false,
                            out_a_up_at: None,
                            injected_at: None,
                            fault_at: None,
                        },
                        Episode::Phase1Cap | Episode::Phase2Cap | Episode::TimeCap => {
                            Step::TimeCap {
                                since: now,
                                active_at: None,
                                episode,
                            }
                        }
                        _ => Step::PermitAlone { since: now },
                    }
                } else if now.since(since) > c.self_test_link_wait_ms {
                    fail(SelfTestFailure::TestPermitRefused)
                } else {
                    Step::AskPermit { since, episode }
                }
            }
            Step::RealAlone { since } => {
                if hw.sequence_status() != SequenceStatus::Idle {
                    fail(SelfTestFailure::InterlockPassedRealPermitAlone)
                } else if now.since(since) >= 20 {
                    Step::Clear {
                        since: now,
                        after: Episode::RealAlone,
                    }
                } else {
                    Step::RealAlone { since }
                }
            }
            Step::RealRun {
                since,
                episode,
                armed_at,
                left_at,
                back_at,
                active,
            } => self.real_run(hw, now, since, episode, armed_at, left_at, back_at, active),
            Step::OvpRun {
                since,
                released,
                ok_at,
            } => {
                let rb = hw.hold_readback();
                let released = released || rb.none_held();
                let ok = fresh_link.is_some_and(|l| l.received_at > since && l.report.ovp_test_ok);
                match (ok_at, fresh_link) {
                    (_, Some(l)) if l.report.fault.is_some() => {
                        fail(SelfTestFailure::SupervisorFaultLatched)
                    }
                    (None, _) if ok => {
                        if released {
                            Step::OvpRun {
                                since,
                                released,
                                ok_at: Some(now),
                            }
                        } else {
                            fail(SelfTestFailure::OvpHoldsDidNotFollow)
                        }
                    }
                    (Some(t), _) => {
                        if rb.all_held() {
                            Step::Clear {
                                since: now,
                                after: Episode::Ovp,
                            }
                        } else if now.since(t)
                            > c.hold_engage_wait_ms.saturating_add(c.heartbeat_timeout_ms)
                        {
                            fail(SelfTestFailure::OvpHoldsDidNotFollow)
                        } else {
                            Step::OvpRun {
                                since,
                                released,
                                ok_at,
                            }
                        }
                    }
                    (None, _) if now.since(since) > c.self_test_link_wait_ms => {
                        fail(SelfTestFailure::OvpHoldsDidNotFollow)
                    }
                    (None, _) => Step::OvpRun {
                        since,
                        released,
                        ok_at,
                    },
                }
            }
            Step::PermitAlone { since } => {
                if hw.sequence_status() != SequenceStatus::Idle {
                    fail(SelfTestFailure::InterlockPassedPermitAlone)
                } else if now.since(since) >= c.interlock_probe_ms {
                    Step::HoldProbe {
                        since: now,
                        released_at: None,
                    }
                } else {
                    Step::PermitAlone { since }
                }
            }
            // FW-11: the main controller's path takes up to 25 ms to read
            // "not held" after its clock stops, so the request is raised only
            // once both its sensors say so; then the rail must stay down.
            Step::HoldProbe { since, released_at } => {
                let rb = hw.hold_readback();
                match released_at {
                    None if rb.a_released() => Step::HoldProbe {
                        since,
                        released_at: Some(now),
                    },
                    None if now.since(since) > c.hold_release_wait_ms => {
                        fail(SelfTestFailure::HoldSensor(rb))
                    }
                    None => Step::HoldProbe { since, released_at },
                    Some(_) if hw.sequence_status() != SequenceStatus::Idle => {
                        fail(SelfTestFailure::InterlockPassedWithoutHold)
                    }
                    Some(t) if now.since(t) >= c.interlock_probe_ms => {
                        Step::TestRail { since: now }
                    }
                    Some(_) => Step::HoldProbe { since, released_at },
                }
            }
            Step::TestRail { since } => {
                let status = hw.sequence_status();
                if hw.patient_relay() != RelayPosition::FrontEnds {
                    fail(SelfTestFailure::RelayMovedUnderTestPermit)
                } else if status == SequenceStatus::Armed {
                    Step::Switch { index: 0 }
                } else if now.since(since)
                    > c.interlock_probe_ms.saturating_add(c.hold_engage_wait_ms)
                {
                    // The hold re-engages (≤ 35 ms, FW-11) before the
                    // request is raised again.
                    fail(SelfTestFailure::TestRailDidNotRise)
                } else {
                    Step::TestRail { since }
                }
            }
            Step::Switch { index } => match BridgeTestStep::ALL.get(index) {
                Some(&s) => {
                    let r = hw.bridge_test_step(s);
                    // FW-14: judged on the test-load current at the
                    // bridge-test voltage (the low-voltage charge step put
                    // it there): on, the switch and its partner must carry
                    // it; off, none may flow.
                    let present = c.current_present_ma;
                    let outcome = if r.outcome == BridgeTestOutcome::Refused {
                        BridgeTestOutcome::Refused
                    } else if r.measurement < present {
                        BridgeTestOutcome::DoesNotTurnOn
                    } else if r.off_ma >= present {
                        BridgeTestOutcome::DoesNotTurnOff
                    } else {
                        r.outcome
                    };
                    if hw.patient_relay() != RelayPosition::FrontEnds {
                        fail(SelfTestFailure::RelayMovedUnderTestPermit)
                    } else if outcome == BridgeTestOutcome::Pass {
                        Step::Switch {
                            index: index.saturating_add(1),
                        }
                    } else {
                        fail(SelfTestFailure::BridgeSwitch(s, outcome))
                    }
                }
                None => Step::RailDown { since: now },
            },
            Step::LowCharge { since, phase, then } => {
                self.low_charge_step(hw, now, since, phase, then)
            }
            Step::Drain {
                since,
                then,
                held_at,
            } => {
                let v = hw.capacitor_voltage();
                match held_at {
                    None if v.0 <= DRAIN_READING_V => Step::Drain {
                        since,
                        then,
                        held_at: Some(now),
                    },
                    None if now.since(since) > c.disarm_time_limit_ms => {
                        fail(SelfTestFailure::DischargeTimeout)
                    }
                    None => Step::Drain {
                        since,
                        then,
                        held_at,
                    },
                    Some(t) => {
                        let rb = hw.hold_readback();
                        let b_back =
                            fresh_link.is_some_and(|l| l.received_at > t && l.report.holding);
                        if rb.all_held() && b_back {
                            Step::AskPermit {
                                since: now,
                                episode: then,
                            }
                        } else if now.since(t) > c.self_test_link_wait_ms {
                            fail(SelfTestFailure::HoldSensor(rb))
                        } else {
                            Step::Drain {
                                since,
                                then,
                                held_at,
                            }
                        }
                    }
                }
            }
            Step::Protect {
                since,
                episode,
                ask,
                saw_current,
                out_a_up_at,
                injected_at,
                fault_at,
            } => {
                let injected_at = injected_at.or_else(|| {
                    let line = match episode {
                        Episode::Protect(l, _) => l,
                        _ => None,
                    };
                    fresh_link
                        .filter(|l| l.received_at > since && line.is_some())
                        .filter(|l| l.report.injecting == line)
                        .map(|_| now)
                });
                Self::protect_step(
                    &c,
                    hw,
                    now,
                    since,
                    episode,
                    ask,
                    saw_current,
                    out_a_up_at,
                    injected_at,
                    fault_at,
                )
            }
            Step::RailDown { since } => {
                if hw.sequence_status() == SequenceStatus::Idle {
                    Step::LatchRun { since: now }
                } else if now.since(since) > c.interlock_probe_ms {
                    fail(SelfTestFailure::SequenceLatchFailed)
                } else {
                    Step::RailDown { since }
                }
            }
            Step::LatchRun { since } => match hw.sequence_status() {
                _ if hw.patient_relay() != RelayPosition::FrontEnds => {
                    fail(SelfTestFailure::RelayMovedUnderTestPermit)
                }
                SequenceStatus::Ended(SequenceEnd::Completed) => Step::Lockout {
                    since: now,
                    reraised: false,
                },
                SequenceStatus::Ended(_) | SequenceStatus::LockedOut => {
                    fail(SelfTestFailure::SequenceLatchFailed)
                }
                _ if now.since(since) > c.test_sequence_timeout_ms => {
                    fail(SelfTestFailure::SequenceLatchFailed)
                }
                _ => Step::LatchRun { since },
            },
            Step::Lockout { since, reraised } => {
                let status = hw.sequence_status();
                if !status.locked_out() {
                    fail(SelfTestFailure::LockoutFailed)
                } else if !reraised {
                    // One tick with the request withdrawn, then raise it again
                    // while the test permit is still given.
                    Step::Lockout {
                        since: now,
                        reraised: true,
                    }
                } else if now.since(since) >= c.interlock_probe_ms {
                    Step::Clear {
                        since: now,
                        after: Episode::Interlock,
                    }
                } else {
                    Step::Lockout { since, reraised }
                }
            }
            Step::Clear { since, after } => {
                let permit_down = if after.real() {
                    fresh_link.is_some_and(|l| l.received_at > since && !l.report.permit)
                } else {
                    Self::permit_reported(fresh_link, since, false)
                };
                // FW-4: consent absent for the re-arm wait, counted from our
                // own withdrawal (the start of this step), as well as the
                // hardware reading idle.
                if hw.sequence_status() == SequenceStatus::Idle
                    && permit_down
                    && now.since(since) >= c.rearm_wait_ms
                {
                    self.after_episode(after, now)
                } else if now.since(since) > c.self_test_link_wait_ms {
                    fail(SelfTestFailure::LockoutDidNotClear)
                } else {
                    Step::Clear { since, after }
                }
            }
            Step::TimeCap {
                since,
                active_at,
                episode,
            } => {
                // What should end the overlong sequence, and when (ms after
                // the first conducting moment, nominal).
                let (want, nominal) = match episode {
                    Episode::Phase1Cap => (SequenceEnd::PhaseCapTripped, c.hardware_phase1_cap_ms),
                    Episode::Phase2Cap => (
                        SequenceEnd::PhaseCapTripped,
                        c.hardware_phase2_cap_ms.saturating_add(2),
                    ),
                    _ => (SequenceEnd::TimeCapTripped, c.hardware_time_cap_ms),
                };
                let (too_long, too_short) = if want == SequenceEnd::TimeCapTripped {
                    (
                        SelfTestFailure::TimeCapDidNotTrip,
                        SelfTestFailure::TimeCapTooShort,
                    )
                } else {
                    (
                        SelfTestFailure::PhaseCapDidNotTrip,
                        SelfTestFailure::PhaseCapTooShort,
                    )
                };
                let slack = if want == SequenceEnd::TimeCapTripped {
                    5
                } else {
                    2
                };
                match hw.sequence_status() {
                    SequenceStatus::Active => Step::TimeCap {
                        since,
                        active_at: active_at.or(Some(now)),
                        episode,
                    },
                    SequenceStatus::Ended(end) if end == want => {
                        // FW-9 (S-3): judge the cap from the hardware's own
                        // `SEQ_ACT_M_N` edges (input capture), against the
                        // acceptance bands of system-figures.toml
                        // `[timing.sequencer] *_accept`. The phase-2 cap runs
                        // from the first phase-2 conducting moment: the
                        // test plan's phase 1 and gap come first.
                        let (band, measured) = match (episode, hw.sequence_capture_us()) {
                            (Episode::Phase1Cap, Some(us)) => (Some(c.phase1_cap_accept_us), us),
                            (Episode::Phase2Cap, Some(us)) => (
                                Some(c.phase2_cap_accept_us),
                                us.saturating_sub(PHASE2_CAP_PLAN_PREFIX_US),
                            ),
                            (_, Some(us)) => (Some(c.overall_cap_accept_us), us),
                            (_, None) => (None, 0),
                        };
                        let ran = active_at.map_or(0, |t| now.since(t));
                        let (long, short) = match band {
                            Some((lo, hi)) => (measured > hi, measured < lo),
                            // No capture: the older ms check (± slack).
                            None => (
                                ran > nominal.saturating_add(slack),
                                ran.saturating_add(slack) < nominal,
                            ),
                        };
                        if long {
                            fail(too_long)
                        } else if short {
                            fail(too_short)
                        } else {
                            Step::Clear {
                                since: now,
                                after: episode,
                            }
                        }
                    }
                    // The overall cap cut a phase-cap check: it is too short.
                    SequenceStatus::Ended(SequenceEnd::TimeCapTripped) => {
                        fail(SelfTestFailure::TimeCapTooShort)
                    }
                    SequenceStatus::Ended(_) | SequenceStatus::LockedOut => fail(too_long),
                    _ if now.since(since)
                        > c.test_sequence_timeout_ms
                            .saturating_add(c.hardware_time_cap_ms) =>
                    {
                        fail(too_long)
                    }
                    _ => Step::TimeCap {
                        since,
                        active_at,
                        episode,
                    },
                }
            }
            Step::PermitCap { since, armed_at } => {
                let limit = c
                    .hardware_permit_cap_ms
                    .saturating_add(c.interlock_probe_ms);
                match (hw.sequence_status(), armed_at) {
                    (SequenceStatus::Armed, _)
                        if armed_at.is_none_or(|t| now.since(t) <= limit) =>
                    {
                        Step::PermitCap {
                            since,
                            armed_at: armed_at.or(Some(now)),
                        }
                    }
                    (SequenceStatus::LockedOut, Some(_)) => Step::Clear {
                        since: now,
                        after: Episode::PermitCap,
                    },
                    // The rail is still rising.
                    (SequenceStatus::Idle, None) if now.since(since) <= c.interlock_probe_ms => {
                        Step::PermitCap { since, armed_at }
                    }
                    // Held past the cap, dropped without the lockout, or
                    // never rose.
                    _ => fail(SelfTestFailure::PermitCapDidNotTrip),
                }
            }
            Step::Charge { since } => {
                let v = hw.capacitor_voltage();
                if hw.charger_done() {
                    fail(SelfTestFailure::ChargerStoppedItself)
                } else if v > c.overvoltage_limit {
                    fail(SelfTestFailure::Overvoltage)
                } else if c.reached_plan(v, self.test_voltage) {
                    Step::Agree { since: now }
                } else if now.since(since) > self.charge_time_limit_ms() {
                    fail(SelfTestFailure::ChargeTimeout)
                } else {
                    Step::Charge { since }
                }
            }
            Step::Agree { since } => {
                let v = hw.capacitor_voltage();
                let agrees = fresh_link.is_some_and(|l| {
                    l.received_at >= since && c.readings_agree(l.report.capacitor_voltage, v)
                });
                if v > c.overvoltage_limit {
                    fail(SelfTestFailure::Overvoltage)
                } else if agrees {
                    Step::PathA { since: now, v0: v }
                } else if now.since(since) > c.self_test_agree_wait_ms {
                    fail(SelfTestFailure::VoltageReadingsDisagree)
                } else {
                    Step::Agree { since }
                }
            }
            Step::PathA { since, v0 } => {
                let rb = hw.hold_readback();
                if now.since(since) >= c.hold_release_wait_ms
                    && now.since(since) < c.discharge_path_test_ms
                    && !(rb.a_released() && rb.b_held())
                {
                    // T-7: path A released, both its sensors must say so,
                    // and path B's must still read held.
                    self.path_failure
                        .get_or_insert(SelfTestFailure::HoldSensor(rb));
                }
                if now.since(since) >= c.discharge_path_test_ms {
                    // A slow path is reported only after both paths have
                    // been let go together and the capacitor is confirmed
                    // empty (or not: that is the more serious failure).
                    if !Self::fell_enough(&c, v0, hw.capacitor_voltage()) {
                        self.path_failure = Some(SelfTestFailure::DischargePathASlow);
                    }
                    Step::PathBWait { since: now }
                } else {
                    Step::PathA { since, v0 }
                }
            }
            Step::PathBWait { since } => {
                let released =
                    fresh_link.is_some_and(|l| l.received_at > since && !l.report.holding);
                if released {
                    Step::PathB {
                        since: now,
                        v0: hw.capacitor_voltage(),
                    }
                } else if now.since(since) > c.self_test_link_wait_ms {
                    self.path_failure
                        .get_or_insert(SelfTestFailure::PathBNotReleased);
                    Step::Discharge { since: now }
                } else {
                    Step::PathBWait { since }
                }
            }
            Step::PathB { since, v0 } => {
                let rb = hw.hold_readback();
                // Path B released: both its sensors must say so within the
                // release wait. Path A was re-held when path B's step began,
                // so its pair is checked at the end of the window, once its
                // engage time (≤ 35 ms) is surely over.
                let late = now.since(since) >= c.discharge_path_test_ms;
                let early = now.since(since) >= c.hold_release_wait_ms && !late;
                if (early && !rb.b_released()) || (late && !(rb.b_released() && rb.a_held())) {
                    self.path_failure
                        .get_or_insert(SelfTestFailure::HoldSensor(rb));
                }
                if now.since(since) >= c.discharge_path_test_ms {
                    if !Self::fell_enough(&c, v0, hw.capacitor_voltage()) {
                        self.path_failure
                            .get_or_insert(SelfTestFailure::DischargePathBSlow);
                    }
                    Step::Discharge { since: now }
                } else {
                    Step::PathB { since, v0 }
                }
            }
            Step::Discharge { since } => {
                let v = hw.capacitor_voltage();
                if c.reads_empty(v) {
                    match self.path_failure {
                        Some(f) => fail(f),
                        None => Step::Pads,
                    }
                } else if now.since(since) > c.disarm_time_limit_ms {
                    fail(SelfTestFailure::DischargeTimeout)
                } else {
                    Step::Discharge { since }
                }
            }
            Step::Pads => match hw.pad_cartridge() {
                PadCartridge::Ok => Step::Finished(Ok(SelfTestPass {
                    battery_low: self.battery_low,
                })),
                PadCartridge::Missing => fail(SelfTestFailure::PadsMissing),
                PadCartridge::Expired => fail(SelfTestFailure::PadsExpired),
                PadCartridge::HeatWorn => fail(SelfTestFailure::PadsHeatWorn),
            },
            Step::Finished(result) => Step::Finished(result),
        };
        self.step = next;
        self.drive_outputs(hw);

        match self.step {
            Step::Finished(result) => SelfTestProgress::Finished(result),
            _ => SelfTestProgress::Running,
        }
    }

    /// The real-permit steps T-2/T-3, T-3b, T-4 and T-5 (D-62).
    #[allow(clippy::too_many_arguments)]
    fn real_run(
        &self,
        hw: &mut impl MainHardware,
        now: Millis,
        since: Millis,
        episode: Episode,
        armed_at: Option<Millis>,
        left_at: Option<Millis>,
        back_at: Option<Millis>,
        active: bool,
    ) -> Step {
        let c = self.config;
        let status = hw.sequence_status();
        let relay = hw.patient_relay();
        let fail = |f| Step::Finished(Err(f));
        let armed_at = armed_at.or((status != SequenceStatus::Idle).then_some(now));
        let left_at = left_at.or((relay != RelayPosition::FrontEnds).then_some(now));
        let back_at = match (left_at, back_at) {
            (Some(_), None) if relay == RelayPosition::FrontEnds => Some(now),
            (_, b) => b,
        };
        let active = active || status.started();
        let next = Step::RealRun {
            since,
            episode,
            armed_at,
            left_at,
            back_at,
            active,
        };
        let clear = Step::Clear {
            since: now,
            after: episode,
        };
        let Some(armed) = armed_at else {
            // T-2: the rail must rise promptly under the real permit.
            return if now.since(since) > c.interlock_probe_ms.saturating_add(c.heartbeat_period_ms)
            {
                fail(SelfTestFailure::RealRailDidNotRise)
            } else {
                next
            };
        };
        // FW-11 (c): under a real self-test permit the supervisor raises
        // `DRY_RUN`; the main must read it high (stuck low, the sheet-09
        // gate that needs `LOWV_OK` for a dry run would be bypassed).
        if !active && left_at.is_none() && !hw.dry_run() {
            return fail(SelfTestFailure::DryRunNotRaised);
        }
        let relay_cmd_at = c.rail_ready_wait_ms;
        let move_by = relay_cmd_at
            .saturating_add(c.relay_settle_abort_ms)
            .saturating_add(2);
        if left_at.is_none() && now.since(armed) > move_by && episode != Episode::RealDry {
            return fail(SelfTestFailure::RelayDidNotMove);
        }
        match episode {
            Episode::RealRelay => {
                if let Some(b) = back_at {
                    let _ = b;
                    clear
                } else if now.since(armed) > relay_cmd_at.saturating_add(30 + 50 + 2) {
                    fail(SelfTestFailure::RelayDidNotReturn)
                } else {
                    next
                }
            }
            Episode::RealCoilCap => {
                // The coil cap (83.7–96.4 ms after K_EN, which rises with
                // RELAY_CMD) must bring the relay back while RELAY_CMD is
                // still held (115 ms).
                let limit = relay_cmd_at.saturating_add(96 + 10 + 2);
                match back_at {
                    Some(b) => {
                        let t = b.since(armed).saturating_sub(relay_cmd_at);
                        if (80..=108).contains(&t) {
                            clear
                        } else {
                            fail(SelfTestFailure::CoilCapDidNotExpire)
                        }
                    }
                    None if now.since(armed) > limit => fail(SelfTestFailure::CoilCapDidNotExpire),
                    None => next,
                }
            }
            Episode::RealRefused => {
                if active {
                    fail(SelfTestFailure::LeadGateDidNotRefuse)
                } else if now.since(armed)
                    > move_by.saturating_add(c.relay_settle_ms).saturating_add(5)
                {
                    clear
                } else {
                    next
                }
            }
            _ => {
                // T-5: must latch and complete into the open pads.
                match status {
                    SequenceStatus::Ended(SequenceEnd::Completed) => clear,
                    SequenceStatus::Ended(_) | SequenceStatus::LockedOut => {
                        fail(SelfTestFailure::DryRunFailed)
                    }
                    SequenceStatus::Idle if active => fail(SelfTestFailure::DryRunFailed),
                    _ if now.since(armed)
                        > c.sequence_start_timeout_ms
                            .saturating_add(c.hardware_time_cap_ms) =>
                    {
                        fail(SelfTestFailure::DryRunFailed)
                    }
                    _ => next,
                }
            }
        }
    }

    /// FW-14 (J-25): bring the capacitor to the bridge-test reading
    /// ([`Config::bridge_test_min_reading`] … [`Config::bridge_test_reading`])
    /// so that the switch and current checks and T-12 see real current.
    /// The charger runs (holds on) until the main's reading reaches the
    /// target, then stops (`CHG_RUN` and with it `CHG_SESSION` low); the
    /// reading settles; if the charge overshot (the charger's low-voltage
    /// rate and the reading lag), the main's path is released until the
    /// reading is back at the target and re-held. Only then is the test
    /// permit asked for.
    fn low_charge_step(
        &mut self,
        hw: &mut impl MainHardware,
        now: Millis,
        since: Millis,
        phase: LowPhase,
        then: Option<Episode>,
    ) -> Step {
        let c = &self.config;
        let v = hw.capacitor_voltage();
        let step = |phase| Step::LowCharge { since, phase, then };
        match phase {
            LowPhase::Charging(_) if v >= c.bridge_test_reading => step(LowPhase::Settle(now, v)),
            // A charger that cannot reach even the bridge-test voltage is
            // reported as the charge step would report it, and as soon
            // (counted per charge: a top-up has its own limit).
            LowPhase::Charging(t)
                if now.since(t) > c.charge_time_limit_for(c.bridge_test_reading) =>
            {
                Step::Finished(Err(SelfTestFailure::ChargeTimeout))
            }
            LowPhase::Charging(_) => step(phase),
            // FW5-6: a rise past the overshoot bound (plus the lag and the
            // noise) after the charger was told to stop: it did not stop.
            LowPhase::Settle(_, v0) if v.0 > v0.0.saturating_add(LOW_CHARGE_STOP_RISE_V) => {
                Step::Finished(Err(SelfTestFailure::Overvoltage))
            }
            LowPhase::Settle(t, _) if now.since(t) < LOW_CHARGE_SETTLE_MS => step(phase),
            // FW5-1 (R5-F6): judged with the allowed reading noise, so that
            // the TRUE reading is at most the target when the path is
            // re-held; a later single reading is then at most target + noise
            // = `bridge_test_reading` max (34 V). Ending the bleed on one
            // noisy reading at the target let a re-held capacitor read 35 V
            // at 3 V of noise.
            LowPhase::Settle(..)
                if v.0.saturating_add(LOW_CHARGE_NOISE_V) > c.bridge_test_reading.0 =>
            {
                step(LowPhase::Bleed(v))
            }
            LowPhase::Settle(..) => step(LowPhase::Rehold(now, v, None)),
            // A charger that runs on with `CHG_RUN` low (the rescue's
            // `ChargerRunsWhileOff` rule, same 20 V): the reading rises while
            // the path is released.
            LowPhase::Bleed(v0)
                if v.0 > v0.0.saturating_add(crate::rescue::CHARGER_RUNAWAY_RISE_V) =>
            {
                Step::Finished(Err(SelfTestFailure::Overvoltage))
            }
            LowPhase::Bleed(_)
                if v.0.saturating_add(LOW_CHARGE_NOISE_V) <= c.bridge_test_reading.0 =>
            {
                step(LowPhase::Rehold(now, v, None))
            }
            // The main's own path did not bring the reading down: report it
            // as the path-A check would, after emptying through both paths
            // (the discharge step releases path B too and reports the more
            // serious "not emptied" if that fails as well).
            LowPhase::Bleed(_) if now.since(since) > LOW_CHARGE_LIMIT_MS => {
                self.path_failure
                    .get_or_insert(SelfTestFailure::DischargePathASlow);
                Step::Discharge { since: now }
            }
            LowPhase::Bleed(_) => step(phase),
            LowPhase::Rehold(t, v0, held_since) => {
                let held = hw.hold_readback().all_held();
                let held_since = if held { held_since.or(Some(now)) } else { None };
                // Both paths held and the charger off: a reading that rises
                // means the charger runs on with `CHG_RUN` low.
                if v.0 > v0.0.saturating_add(LOW_CHARGE_RISE_V) {
                    Step::Finished(Err(SelfTestFailure::Overvoltage))
                } else if !held && now.since(t) <= c.hold_engage_wait_ms.saturating_mul(2) {
                    step(phase)
                } else if !held {
                    Step::Finished(Err(SelfTestFailure::HoldSensor(hw.hold_readback())))
                } else if held_since.is_some_and(|h| now.since(h) < REHOLD_WATCH_MS) {
                    // FW5-6: the hardware lets a charger run only with every
                    // path held (`HOLD_OK`); one that runs on with `CHG_RUN`
                    // low restarts after its start delay and shows on the
                    // lagging reading only then. Watch that long before any
                    // test permit is asked for.
                    step(LowPhase::Rehold(t, v0, held_since))
                } else if v < c.bridge_test_min_reading && now.since(since) <= LOW_CHARGE_LIMIT_MS {
                    // FW5-6 (R5-F1): below the floor at which a healthy unit
                    // always clears `current_present` (24 V): top up and
                    // settle again rather than test at too low a voltage
                    // (the bleed ends on a single noisy reading and the path
                    // keeps bleeding until the holds engage, so a healthy
                    // capacitor can sit a few volts under the target).
                    step(LowPhase::Charging(now))
                } else if v < c.bridge_test_min_reading || v > c.bridge_test_max_reading {
                    Step::Finished(Err(SelfTestFailure::BridgeTestVoltage(v.0)))
                } else {
                    match then {
                        None => Step::Relay,
                        Some(episode) => Step::AskPermit {
                            since: now,
                            episode,
                        },
                    }
                }
            }
        }
    }

    /// FW-16 (T-12): one protection run under the test permit, into the
    /// test load. Phase-1 runs: an 8 ms test phase 1 (then a short phase 2);
    /// with `BTI_OC` asked for as soon as the sequence is seen active, the
    /// fault must come and `I_SHOCK` be zero at the next sample. Lead runs:
    /// `CMD_HA` held with no low side; once `OUT_A_TAP` is seen up,
    /// `BTI_IF` / `BTI_IS` is asked for; the fault must come and
    /// `OUT_A_TAP` fall while `CMD_HA` is still held (the kill latch). With
    /// no injection the same run must end without a fault.
    #[allow(clippy::too_many_arguments)]
    fn protect_step(
        c: &Config,
        hw: &mut impl MainHardware,
        now: Millis,
        since: Millis,
        episode: Episode,
        ask: bool,
        saw_current: bool,
        out_a_up_at: Option<Millis>,
        injected_at: Option<Millis>,
        fault_at: Option<Millis>,
    ) -> Step {
        let fail = |f| Step::Finished(Err(f));
        let Episode::Protect(line, kind) = episode else {
            return fail(SelfTestFailure::ProtectionFalseTrip);
        };
        let m = hw.bridge_monitor();
        let status = hw.sequence_status();
        let present = c.current_present_ma;
        let saw_current = saw_current || m.current_ma >= present;
        let fault_at = fault_at.or(m.fault.then_some(now));
        let cleared = Step::Clear {
            since: now,
            after: episode,
        };
        let next = |ask, out_a_up_at| Step::Protect {
            since,
            episode,
            ask,
            saw_current,
            out_a_up_at,
            injected_at,
            fault_at,
        };
        let too_long = now.since(since)
            > c.test_sequence_timeout_ms
                .saturating_add(c.lead_hold_ms)
                .saturating_add(c.test_relay_wait_ms);
        match (kind, line) {
            (ProtectKind::Phase1, None) => match status {
                _ if m.fault => fail(SelfTestFailure::ProtectionFalseTrip),
                SequenceStatus::Ended(SequenceEnd::Completed) if saw_current => cleared,
                SequenceStatus::Ended(SequenceEnd::Completed) => {
                    fail(SelfTestFailure::NoTestCurrent)
                }
                SequenceStatus::Ended(_) | SequenceStatus::LockedOut => {
                    fail(SelfTestFailure::ProtectionFalseTrip)
                }
                _ if too_long => fail(SelfTestFailure::NoTestCurrent),
                _ => next(false, None),
            },
            (ProtectKind::Phase1, Some(l)) => match fault_at {
                // One sample after the fault: no current.
                Some(t) if now.since(t) >= 1 => {
                    if m.current_ma >= present {
                        fail(SelfTestFailure::ProtectionCurrentNotCut(l))
                    } else {
                        cleared
                    }
                }
                Some(_) => next(ask, None),
                None => match status {
                    SequenceStatus::Active => next(true, None),
                    SequenceStatus::Ended(_) | SequenceStatus::LockedOut => {
                        if injected_at.is_some() {
                            fail(SelfTestFailure::ProtectionDidNotTrip(l))
                        } else {
                            fail(SelfTestFailure::InjectionNotConfirmed(l))
                        }
                    }
                    _ if too_long => fail(SelfTestFailure::InjectionNotConfirmed(l)),
                    _ => next(ask, None),
                },
            },
            (ProtectKind::Lead, _) => {
                let v = hw.capacitor_voltage();
                let up_level = Volts((v.0 / 2).max(10));
                let low_level = Volts(v.0 / 4);
                let out_a_up_at = out_a_up_at.or((m.out_a >= up_level).then_some(now));
                match (line, out_a_up_at) {
                    (_, None) if m.fault => fail(SelfTestFailure::ProtectionFalseTrip),
                    (_, None) if too_long => fail(SelfTestFailure::LeadDidNotRaiseOutput),
                    (_, None) => next(false, None),
                    (None, Some(_)) if m.fault => fail(SelfTestFailure::ProtectionFalseTrip),
                    (None, Some(t)) if now.since(t) >= LEAD_QUIET_MS => cleared,
                    (None, Some(t)) => next(false, Some(t)),
                    (Some(l), Some(t)) => match (fault_at, injected_at) {
                        (Some(f), _) if m.out_a <= low_level => {
                            // The kill latch removed the gate while `CMD_HA`
                            // is still held (the hold runs `lead_hold_ms`).
                            if now.since(t) < c.lead_hold_ms.saturating_sub(KILL_WAIT_MS) {
                                let _ = f;
                                cleared
                            } else {
                                fail(SelfTestFailure::KillLatchDidNotAct(l))
                            }
                        }
                        (Some(f), _) if now.since(f) > KILL_WAIT_MS => {
                            fail(SelfTestFailure::KillLatchDidNotAct(l))
                        }
                        (Some(_), _) => next(true, Some(t)),
                        (None, Some(i)) if now.since(i) > PROTECT_TRIP_WAIT_MS => {
                            fail(SelfTestFailure::ProtectionDidNotTrip(l))
                        }
                        (None, None) if now.since(t) > c.lead_hold_ms => {
                            fail(SelfTestFailure::InjectionNotConfirmed(l))
                        }
                        (None, _) => next(true, Some(t)),
                    },
                }
            }
        }
    }

    /// True if the reading fell to at most the allowed share of `v0`.
    fn fell_enough(c: &Config, v0: Volts, v: Volts) -> bool {
        u32::from(v.0) * 100 <= u32::from(v0.0) * u32::from(c.discharge_path_max_remaining_percent)
    }

    /// Drive the outputs for the step we are now in. Hold first, then
    /// charge; stop charging first, then release. The request line follows
    /// the step, raised once per step that wants it.
    fn drive_outputs(&mut self, hw: &mut impl MainHardware) {
        let (hold, mut charge, request) = match self.step {
            Step::Charge { .. } | Step::Agree { .. } => (true, true, Request::Off),
            Step::RequestAlone { .. } | Step::Switch { .. } => (true, false, Request::NoSequence),
            Step::TestRail { .. } => {
                let held = hw.hold_readback().all_held();
                (
                    true,
                    false,
                    if held {
                        Request::NoSequence
                    } else {
                        Request::Off
                    },
                )
            }
            Step::HoldProbe { released_at, .. } => (
                false,
                false,
                if released_at.is_some() {
                    Request::NoSequence
                } else {
                    Request::Off
                },
            ),
            Step::PermitCap { .. } => (true, false, Request::NoSequence),
            Step::LatchRun { .. } => (true, false, Request::Short),
            Step::RealAlone { .. } | Step::OvpRun { .. } | Step::HoldEngage { .. } => {
                (true, false, Request::Off)
            }
            Step::Drain { held_at, .. } => (held_at.is_some(), false, Request::Off),
            Step::LowCharge { phase, .. } => match phase {
                LowPhase::Charging(_) => (true, true, Request::Off),
                LowPhase::Bleed(_) => (false, false, Request::Off),
                LowPhase::Settle(..) | LowPhase::Rehold(..) => (true, false, Request::Off),
            },
            Step::Protect { episode, .. } => (
                true,
                false,
                match episode {
                    Episode::Protect(_, ProtectKind::Lead) => Request::Probe(Probe::LeadHold {
                        hold_ms: self.config.lead_hold_ms,
                    }),
                    _ => Request::Plan(PROTECT_PHASE1_US, 500, 1_000),
                },
            ),
            Step::RealRun {
                episode, active, ..
            } => (
                true,
                false,
                match episode {
                    Episode::RealRelay => Request::Probe(Probe::RelayMove { hold_ms: 30 }),
                    Episode::RealCoilCap => Request::Probe(Probe::RelayMove { hold_ms: 115 }),
                    Episode::RealRefused => Request::Probe(Probe::StartWithoutLead),
                    // T-5: withdraw as soon as the sequence is seen running,
                    // so only the sequence hold keeps the rail up.
                    _ if active => Request::Off,
                    _ => Request::Probe(Probe::DryRun),
                },
            ),
            Step::Lockout { reraised, .. } => (
                true,
                false,
                if reraised {
                    Request::Short
                } else {
                    Request::Off
                },
            ),
            Step::TimeCap { episode, .. } => {
                let cap = self.config.hardware_time_cap_ms.saturating_mul(1_000);
                let plan = match episode {
                    // B14.5 T-8: phase 1 held 15 ms; then phase 1 = 1 ms and
                    // phase 2 held 12 ms; T-9: a 30 ms gap.
                    Episode::Phase1Cap => Request::Plan(15_000, 500, 1_000),
                    Episode::Phase2Cap => {
                        Request::Plan(PHASE2_CAP_PLAN_PREFIX_US - 500, 500, 12_000)
                    }
                    _ => Request::Plan(1_000, cap.saturating_add(5_000), 1_000),
                };
                (true, false, plan)
            }
            Step::Relay
            | Step::ModeContacts { .. }
            | Step::AskPermit { .. }
            | Step::PermitAlone { .. }
            | Step::RailDown { .. }
            | Step::Clear { .. }
            | Step::PathBWait { .. }
            | Step::PathB { .. } => (true, false, Request::Off),
            Step::Battery
            | Step::GateReadbacks { .. }
            | Step::Link { .. }
            | Step::PathA { .. }
            | Step::Discharge { .. }
            | Step::Pads
            | Step::Finished(_) => (false, false, Request::Off),
        };
        if request != self.raised {
            hw.withdraw_shock_request();
            match request {
                Request::Off => {}
                Request::NoSequence => hw.request_shock(None),
                Request::Short => hw.request_shock(Some(&Self::test_plan(1_000, 500, 1_000))),
                Request::Plan(p1, gap, p2) => hw.request_shock(Some(&Self::test_plan(p1, gap, p2))),
                Request::Probe(p) => hw.request_probe(p),
            }
            self.raised = request;
        }
        // FW-12: the coil supply is up from the interlock steps until the
        // real-permit steps are over, so it has been up at least
        // `coil_supply_lead_ms` before any relay command.
        let coil = self.config.self_test_real_permit_steps
            && matches!(
                self.step,
                Step::Relay
                    | Step::RequestAlone { .. }
                    | Step::AskPermit { .. }
                    | Step::PermitAlone { .. }
                    | Step::HoldProbe { .. }
                    | Step::TestRail { .. }
                    | Step::Switch { .. }
                    | Step::RailDown { .. }
                    | Step::LatchRun { .. }
                    | Step::Lockout { .. }
                    | Step::Clear { .. }
                    | Step::TimeCap { .. }
                    | Step::PermitCap { .. }
                    | Step::RealAlone { .. }
                    | Step::RealRun { .. }
                    | Step::OvpRun { .. }
                    | Step::Protect { .. }
                    | Step::LowCharge { then: Some(_), .. }
                    | Step::Drain { .. }
            );
        if coil {
            let now = hw.now();
            self.coil_on_at.get_or_insert(now);
        } else {
            self.coil_on_at = None;
        }
        hw.set_coil_supply(coil);
        if hold {
            hw.set_discharge_hold(true);
        }
        // FW5-3: before every charge, the charger's stops must read "below
        // the stop" when the own reading says the capacitor is below them.
        if charge && !self.charge_was_on {
            let v = hw.capacitor_voltage();
            if self.config.stops_contradict_reading(hw.charger_stops(), v) {
                charge = false;
                self.step = Step::Finished(Err(SelfTestFailure::ChargerStopsEarly));
            }
        }
        self.charge_was_on = charge;
        if charge {
            hw.set_charger(Some(self.test_voltage));
        } else {
            hw.set_charger(None);
        }
        if !hold {
            hw.set_discharge_hold(false);
        }
    }
}
