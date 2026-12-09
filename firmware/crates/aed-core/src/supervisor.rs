// SPDX-License-Identifier: GPL-3.0-or-later
//! The supervisor: the second, independent check before any shock.
//!
//! It runs on a separate, simpler chip in the real design. It shares nothing
//! with the main controller ([`crate::rescue::Rescue`]): it sees only its own
//! sensors (through [`SupervisorHardware`]) and the status messages the main
//! controller sends it.
//!
//! It does two jobs (ARCHITECTURE.md, "Three independent checks before a shock"):
//!
//! 1. **Permit.** It raises the permit line only when ALL of these hold:
//!    the main controller's heartbeat is fresh; the main controller says it
//!    is delivering; it has said "counting down" continuously for at least the
//!    countdown time, measured on the supervisor's own clock; the supervisor's
//!    own voltage reading agrees with the main controller's claim and with the
//!    planned voltage, and is under the overvoltage limit; its own pad
//!    reading is in the patient range; cancel is not pressed; it is not too
//!    hot; and the hardware's sequence status is idle (not locked out). The
//!    permit is given at most once per arming.
//!
//!    **Consent starts the shock; it does not have to last through it
//!    (D-59, review R-1).** Once the permit is up, the patient relay moves
//!    the pads from the front ends to the bridge, so the supervisor's own pad
//!    reading goes open, and in the pulse the capacitor voltage falls out of
//!    the "at plan" window within tens of microseconds. Those changes are
//!    caused by the shock and are never reasons to withdraw. Before the
//!    hardware reports the sequence started, the permit is taken back only
//!    for: a latched fault (over-voltage is one, at all times), a stale
//!    heartbeat, cancel, its own heat limit, or the main controller no
//!    longer saying "delivering" (it withdrew). If no sequence starts within
//!    [`Config::permit_window_ms`] the permit is released and the event
//!    recorded; that is not a fault (the main controller reports "shock not
//!    delivered", the permit is spent for this arming, and the hardware's
//!    own permit-duration cap is a backstop). While the hardware reports the
//!    sequence active the permit is simply held (withdrawing would have no
//!    effect by design) until the hardware reports the end.
//!
//!    **After the end** it waits [`Config::post_shock_settle_ms`] for a
//!    fresh reading of its own and gives its verdict
//!    ([`Config::check_shock_residual`]): the voltage fell into the range a
//!    planned shock leaves: delivered; it hardly fell: not delivered (no
//!    fault: open pads do that); it fell further than any plan or stopped
//!    part-way, or the hardware reports its time cap or over-current trip:
//!    a latched fault. The verdict goes to the main controller in its
//!    report. Its "readings disagree with the main controller" check is
//!    suspended from the permit for a bounded time (the permit window, the
//!    end timeout, the settling time and a heartbeat timeout), because the
//!    main controller's claim is up to a heartbeat old while the voltage
//!    falls by over a thousand volts.
//!
//!    It also latches a fault if the hardware reports a sequence running
//!    that it never permitted (a shorted consent path).
//!
//!    **Test permit** (D-61). While the main controller reports its
//!    self-test and asks for it, it gives a separate, bounded test permit
//!    ([`Config::test_permit_window_ms`], at most
//!    [`Config::test_permits_per_self_test`] per self-test, one per request)
//!    only with its own reading below [`Config::test_permit_max_voltage`],
//!    and withdraws it above. The hardware never lets the patient relay
//!    move on a test permit. When the self-test asks, it also lets go of
//!    its discharge path for a moment so that path B can be timed alone.
//! 2. **Emptying.** It holds the discharge path open only while the main
//!    controller says it is charging or armed. It lets go, which empties the
//!    capacitor, on its own if: the heartbeat stops; the capacitor stays
//!    charged too long; the voltage goes over the limit; its reading and the
//!    main controller's claim disagree; or cancel is pressed. The first four
//!    are faults and are latched until power-off.
//!
//!    With charging during analysis (D-29) the main controller also says
//!    "analysing and charging" ([`RescueState::AnalysingCharging`]). The
//!    supervisor holds then, and accepts a charged capacitor, but never
//!    gives a permit from it: a permit still needs the countdown, held
//!    without a break for the full countdown time on its own clock.
//!
//!    **Cancel** (D-31): while the main controller says it is running its
//!    switch-on self-test, the supervisor ignores the cancel control, as the
//!    main controller does, so a stray press cannot fail the self-test. A
//!    cancel that reads pressed without a break for
//!    [`Config::cancel_stuck_ms`] is latched as a stuck-button fault, since
//!    a stuck cancel would otherwise block every permit without a word.
//! 3. **Alarm.** It has its own fault alarm (a buzzer and light only it
//!    drives), switched on whenever a fault is latched, so the device is
//!    not silent if the main controller has died. It also sounds the alarm,
//!    without latching a fault, if the main controller never sends a single
//!    message within [`Config::self_test_link_wait_ms`] of switch-on.
//!
//! 4. **Heat** (D-41, D-48). It reads its own temperature sensor on the
//!    capacitor body. Above [`Config::supervisor_temp_limit`] (65 °C, 5 °C
//!    over the main controller's own 60 °C limit, for two sensors' error)
//!    it holds charging back: it lets go of the discharge path and gives no
//!    permit, and says so in its report (`too_hot`), so the main controller
//!    guides CPR instead of faulting. It is not latched and sounds no
//!    alarm; it clears when the reading falls 2 °C below the limit. It is a
//!    backstop for a main controller that ignores heat, so it must not
//!    itself become a single fault that blocks every shock:
//!
//!    * a reading that is missing or outside −40 to +100 °C is ignored
//!      (recorded once): the main controller's own five sensors still
//!      apply;
//!    * a reading more than [`Config::temp_max_gradient`] (15 °C) above
//!      the main controller's own reported temperature is ignored as well
//!      (recorded): one of the two sensors is wrong, and a supervisor
//!      sensor stuck high must not stop every shock on a cool day. If the
//!      main controller reports no temperature at all, the supervisor acts
//!      on its own reading.
//!
//! Voltage comparisons: its own reading must agree with the main
//! controller's claim within two sensors' allowed error
//! ([`Config::readings_agree`]) and be at the planned voltage
//! ([`Config::is_at_plan`]) before a permit; the overvoltage limit is a hard
//! limit on its own reading.
//!
//! It does NOT second-guess the heart rhythm (an open design question in
//! ARCHITECTURE.md).

use crate::config::{Config, ConfigError};
use crate::events::{Event, EventRecord, SUPERVISOR_EVENT_CAPACITY};
use crate::hal::{SequenceEnd, SequenceStatus, SupervisorHardware};
use crate::heat::DeciC;
use crate::link::{MainStatus, ShockCheck, SupervisorFault, SupervisorReport, TestRequest};
use crate::rescue::RescueState;
use aed_types::{in_shock_range, Millis, Ohms, Volts, PAD_SENSE_MAX_OHMS};

/// Where the over-voltage latch test (D-62 step T-6) has got to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OvpStep {
    /// Not running.
    Idle,
    /// `OVP_RST` held high before the injection (reveals a shorted
    /// coupling capacitor in the reset path).
    ResetPre(Millis),
    /// `OVP_TEST` up; the latch must trip within 2 ms.
    TestHigh(Millis),
    /// `OVP_TEST` down; the latch must stay set (and force both discharge
    /// paths open long enough for the main controller to see all four
    /// "held" sensors release, ≤ 25 ms) before the reset.
    TestLow(Millis),
    /// `OVP_RST` high for at least 1 ms (the hardware needs ≥ 100 µs
    /// through its 220 Ω series resistor).
    ResetHigh(Millis),
    /// `OVP_RST` down again; the latch must now be clear.
    ResetLow(Millis),
}

/// How long the latch is kept set in the test so the main controller can
/// see the holds release (25 ms worst case, FW-11), ms.
const OVP_TEST_HOLD_MS: u32 = 30;
/// The firmware's reset pulse, ms (≥ 1 ms; hardware minimum about 100 µs
/// through the 220 Ω series resistor). 2 ms so that a 1 ms tick can never
/// shorten it below 1 ms.
pub const OVP_RESET_PULSE_MS: u32 = 2;
/// Integrator update (WP-C, revision 0.4): the first `OVP_RST` after switch-on
/// comes at least this long after the supervisor's 3.3 V rail is up (its
/// clock starts with the rail); an earlier reset was simulated to re-trip at
/// 1 ms. ms. From the table since figures issue 6 (review 4 N-5, K-48):
/// `[limits] ovp_first_reset_delay` min (10 ms), rounded up.
pub const OVP_FIRST_RESET_AFTER_MS: u32 =
    aed_types::fig::ms_up(aed_types::figures::limits::ovp_first_reset_delay::MIN);
/// `OVP_RST` is held high this long before `OVP_TEST` rises, ms.
pub const OVP_RESET_PRE_MS: u32 = 50;
/// Pass-4 fix (REV4_NOTES §000, task 1): after the latch is seen tripped,
/// both readings must have read empty CONTINUOUSLY for at least this long,
/// counted from the moment the trip was first seen, before any `OVP_RST`.
/// Each reading lags the capacitor (`[sensors] supervisor_reading_lag`
/// 13.5 ms, `main_reading_lag` 5 ms); a reading taken less than one lag
/// after the trip still describes the capacitor BEFORE the trip and can read
/// "empty" while the capacitor is full. The longer lag rounded up, plus one
/// tick for the main's report to cross the link and one for rounding (firmware
/// choice). ms.
pub const OVP_RESET_EMPTY_MS: u32 = {
    use aed_types::figures::sensors::{main_reading_lag, supervisor_reading_lag};
    let lag = if supervisor_reading_lag::MAX > main_reading_lag::MAX {
        supervisor_reading_lag::MAX
    } else {
        main_reading_lag::MAX
    };
    aed_types::fig::ms_up(lag) + 2
};

/// Why the supervisor refused a permit. Recorded in its event record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermitRefusal {
    /// A fault is latched.
    Faulted,
    /// The main controller's heartbeat is not fresh.
    HeartbeatStale,
    /// A permit was already given during this arming.
    AlreadyUsed,
    /// The cancel control is pressed.
    CancelPressed,
    /// The main controller has not been counting down for the full countdown
    /// time on the supervisor's clock (or skipped the countdown).
    CountdownTooShort,
    /// The supervisor is not holding the discharge path open.
    NotHolding,
    /// The supervisor's voltage reading is over the limit.
    Overvoltage,
    /// The supervisor's voltage reading disagrees with the main controller's claim.
    VoltageDisagreesWithMain,
    /// The supervisor's voltage reading is not at the planned charge voltage.
    VoltageNotAtPlan,
    /// The supervisor's own pad reading is outside the shock range (25 to
    /// 175 Ω). The wider pad-sensing range of D-32 does not apply here.
    PadsOutOfRange,
    /// The supervisor's own temperature reading is over its limit.
    TooHot,
    /// The hardware's sequence logic was not idle (still locked out after
    /// an earlier sequence, or a consent line stuck on), so a permit could
    /// not start a sequence of its own.
    SequenceNotIdle,
    /// FW5-3: less than [`crate::config::SUPERVISOR_PERMIT_DELAY_MS`] since
    /// this controller came up, or `CHILD_V_OK` not yet checked against its
    /// own reading.
    PoweringUp,
    /// FW5-5: its RB-4 `DRY_RUN` pulse is high with its own reading at or
    /// above `[limits] empty_reading` (50 V).
    DryRunPulse,
}

/// Why the supervisor took back a permit before the shock sequence started
/// (D-59). Once the hardware reports the sequence active, nothing the
/// supervisor does can stop it, by design.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermitWithdrawal {
    /// A fault was latched.
    Fault,
    /// The main controller's heartbeat went stale.
    HeartbeatStale,
    /// The cancel control was pressed.
    Cancel,
    /// Its own temperature reading went over its limit.
    TooHot,
    /// Its own voltage reading went over the overvoltage limit.
    Overvoltage,
    /// The main controller no longer says it is delivering (it withdrew).
    MainNotDelivering,
}

/// Why the supervisor refused the self-test's test permit (D-61).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestPermitRefusal {
    /// A fault is latched.
    Faulted,
    /// Its own capacitor reading is at or above
    /// [`Config::test_permit_max_voltage`].
    VoltageTooHigh,
    /// This self-test has already had [`Config::test_permits_per_self_test`].
    TooMany,
}

/// The supervisor's record of one shock sequence it permitted, from the
/// permit to its own verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SequenceWatch {
    /// The planned voltage the main controller reported at the permit.
    plan: Volts,
    /// The hardware showed the sequence running (or ended).
    started: bool,
    /// When the hardware first showed it ended, and how.
    ended: Option<(Millis, SequenceEnd)>,
    /// When the permit was released.
    released_at: Option<Millis>,
    /// The verdict has been given.
    judged: bool,
}

/// Why the supervisor is not acting on its own temperature reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempIgnored {
    /// The sensor did not answer, or read outside its range.
    SensorFailed,
    /// It reads over the limit, far above the main controller's sensors.
    DisagreesWithMain,
}

/// Why the supervisor let go of the discharge path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseReason {
    /// The main controller no longer says it is charging or armed (normal).
    MainNotArmed,
    /// The main controller's heartbeat went stale.
    HeartbeatStale,
    /// The cancel control was pressed.
    Cancel,
    /// A fault was latched.
    Fault(SupervisorFault),
    /// Its own temperature reading is over its limit.
    TooHot,
    /// The main controller's self-test asked it to let go of path B for a
    /// moment, to time that path on its own (D-61).
    SelfTestPathB,
}

/// The supervisor controller.
#[derive(Debug, Clone)]
pub struct Supervisor {
    config: Config,
    started: bool,
    started_at: Millis,
    /// FW5-3: `CHILD_V_OK` has been checked against the own reading since
    /// power-up (needed before the first permit).
    child_gate_checked: bool,
    /// FW5-3: when the own reading was last seen to fall, and that reading
    /// (the "steady" reference for the power-up `CHILD_V_OK` check).
    child_gate_ref: Option<(Millis, Volts)>,
    alarm: bool,
    last_status: Option<MainStatus>,
    last_status_at: Option<Millis>,
    countdown_since: Option<Millis>,
    permit_used: bool,
    permit_given_at: Option<Millis>,
    cancel_since: Option<Millis>,
    last_refusal: Option<PermitRefusal>,
    permit_until: Option<Millis>,
    holding: bool,
    fault: Option<SupervisorFault>,
    charged_since: Option<Millis>,
    disagree_since: Option<Millis>,
    report_sequence: u32,
    last_report_at: Option<Millis>,
    last_report_flags: ReportFlags,
    too_hot: bool,
    own_temp: Option<DeciC>,
    temp_ignored: Option<TempIgnored>,
    seq: Option<SequenceWatch>,
    shock_check: Option<ShockCheck>,
    disagree_suspended_until: Option<Millis>,
    emptying_claim_since: Option<Millis>,
    test_permit_until: Option<Millis>,
    test_permit_released_at: Option<Millis>,
    test_permits_given: u8,
    test_request_cleared: bool,
    last_test_refusal: Option<TestPermitRefusal>,
    real_test_until: Option<Millis>,
    real_test_released_at: Option<Millis>,
    real_tests_given: u8,
    real_request_cleared: bool,
    real_refusal_noted: bool,
    ovp_step: OvpStep,
    ovp_test_ok: bool,
    ovp_request_cleared: bool,
    ovp_reset_at: Option<Millis>,
    /// The one reset after a trip in a rescue (FW-10, D-71) or after a
    /// real trip (FW-17) has been given.
    ovp_reset_done: bool,
    /// D-72: the once-only clearing of a latch that powered up tripped has
    /// been given. Separate from `ovp_reset_done`, so that it does not use
    /// up the rescue's one reset.
    ovp_powerup_reset_done: bool,
    /// The reset pulse under way is the power-up clearing (D-72).
    ovp_reset_is_powerup: bool,
    /// FW5-5: when the RB-4 `DRY_RUN` pulse was raised (high while `Some`).
    dry_pulse_since: Option<Millis>,
    /// FW5-5: the main has stopped asking since the last pulse (one pulse
    /// per new request).
    dry_pulse_cleared: bool,
    /// FW5-5: the pulse is high and the own reading is at or above
    /// `[limits] empty_reading`: no permit and no test permit.
    dry_pulse_blocks: bool,
    ovp_seen_clear: bool,
    /// FW-10: the highest of its own reading and the main's claim in each
    /// of the last [`OVP_HISTORY_MS`] ticks, volts (a ring).
    ovp_history: [u16; OVP_HISTORY_MS],
    ovp_history_head: usize,
    /// FW-10: the one reset of this rescue has been used.
    ovp_rescue_reset: bool,
    /// When the latch was first seen tripped (cleared once it reads clear
    /// with no reset under way).
    ovp_trip_seen_at: Option<Millis>,
    /// Start of the current run of ticks in which both readings read empty.
    ovp_empty_since: Option<Millis>,
    /// FW-16: the bridge injection line driven high now.
    injecting: Option<crate::hal::BridgeInjection>,
    /// Pass 4 (task 6): this controller's half of the weekly level test.
    level: crate::link::LevelReport,
    level_step: LevelStep,
    level_rate: crate::level_tests::RateMeter,
    level_request_seen: bool,
    events: EventRecord<SUPERVISOR_EVENT_CAPACITY>,
}

/// FW-10: how far back the readings before an over-voltage trip are
/// looked at, ms (one entry per supervisor tick of about 1 ms).
const OVP_HISTORY_MS: usize = 100;

/// The report fields whose change sends a report at once: permit, holding,
/// fault, too hot, test permit, shock verdict.
type ReportFlags = (
    bool,
    bool,
    Option<SupervisorFault>,
    bool,
    bool,
    Option<ShockCheck>,
    Option<crate::hal::BridgeInjection>,
    crate::link::LevelReport,
);

/// Pass 4 (task 6): the supervisor's T-6 steps in the weekly level test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LevelStep {
    /// Nothing under way (the latch is `run_ovp`'s).
    Idle,
    /// FW5-8 (K-26): `OVP_RST` raised at the re-hold, `OVP_TEST` still low;
    /// waiting out the reset coupling's decay ([`OVP_TEST_AFTER_RESET_MS`]).
    ResetHeld(Millis),
    /// `OVP_TEST` and `OVP_RST` high; waiting for the trip.
    Armed(Millis),
    /// Tripped; `OVP_TEST` lowered a moment later (`OVP_RST` still high).
    Tripped(Millis),
    /// FW5-8: `OVP_TEST` low, `OVP_RST` still high; it is lowered at the
    /// next step, never before `OVP_TEST`.
    TestLow(Millis),
    /// `OVP_TEST` low; the latch must hold.
    Latched(Millis),
    /// Waiting for both readings to read empty after the trip.
    WaitEmpty(Millis),
    /// `OVP_RST` pulse.
    Reset(Millis),
    /// After the pulse: the latch must be clear.
    Check(Millis),
}

/// T-6: the supervisor arms only with its own reading at least this far
/// below the `ovp_test_trip` window, V (firmware choice: the window is
/// judged on the way up).
const LEVEL_ARM_BELOW_V: f64 = 30.0;
/// T-6: a reading this far above the window without a trip is "did not
/// trip", V (firmware choice; the main also stops at its adult stop).
const LEVEL_OVERRUN_V: f64 = 50.0;
/// T-6: `OVP_TEST` is lowered this long after the trip is seen, ms.
const LEVEL_TEST_LOW_AFTER_MS: u32 = 5;
/// FW5-8 (rev 0.5, K-26, §B14.5 T-6 step 3): `OVP_TEST` (and, through the
/// `OvpArmed` report, the main's `CHG_RUN`) rise at least this long after
/// `OVP_RST` rose: the reset coupling's decay (`[limits]
/// ovp_rst_coupling_decay`, 7.9–14 ms) must be over, or a healthy latch is
/// held clear at the trip. ms. From the table since figures issue 6 (figure
/// request R5-11, review 4 N-5, K-48): `[limits] ovp_test_after_reset` min
/// (20 ms), rounded up.
pub const OVP_TEST_AFTER_RESET_MS: u32 =
    aed_types::fig::ms_up(aed_types::figures::limits::ovp_test_after_reset::MIN);

/// True for the states in which the main controller may want the capacitor charged.
const fn holdable(state: RescueState) -> bool {
    matches!(state, RescueState::SelfTest) || state.holds_charge()
}

/// True for the states that make up one "arming" (charging, including
/// charging during analysis, through delivery).
const fn armed(state: RescueState) -> bool {
    state.holds_charge()
}

impl Supervisor {
    /// A new supervisor, holding nothing and permitting nothing.
    ///
    /// # Errors
    /// Refuses a configuration whose numbers contradict each other.
    pub fn new(config: Config) -> Result<Self, ConfigError> {
        config.validate()?;
        Ok(Supervisor {
            config,
            started: false,
            started_at: Millis(0),
            child_gate_checked: false,
            child_gate_ref: None,
            alarm: false,
            last_status: None,
            last_status_at: None,
            countdown_since: None,
            permit_used: false,
            permit_given_at: None,
            cancel_since: None,
            last_refusal: None,
            permit_until: None,
            holding: false,
            fault: None,
            charged_since: None,
            disagree_since: None,
            report_sequence: 0,
            last_report_at: None,
            last_report_flags: (
                false,
                false,
                None,
                false,
                false,
                None,
                None,
                crate::link::LevelReport::Idle,
            ),
            too_hot: false,
            own_temp: None,
            temp_ignored: None,
            seq: None,
            shock_check: None,
            disagree_suspended_until: None,
            emptying_claim_since: None,
            test_permit_until: None,
            test_permit_released_at: None,
            test_permits_given: 0,
            test_request_cleared: true,
            last_test_refusal: None,
            real_test_until: None,
            real_test_released_at: None,
            real_tests_given: 0,
            real_request_cleared: true,
            real_refusal_noted: false,
            ovp_step: OvpStep::Idle,
            ovp_test_ok: false,
            ovp_request_cleared: true,
            ovp_reset_at: None,
            ovp_reset_done: false,
            ovp_powerup_reset_done: false,
            ovp_reset_is_powerup: false,
            dry_pulse_since: None,
            dry_pulse_cleared: true,
            dry_pulse_blocks: false,
            ovp_seen_clear: false,
            ovp_history: [0; OVP_HISTORY_MS],
            ovp_history_head: 0,
            ovp_rescue_reset: false,
            ovp_trip_seen_at: None,
            ovp_empty_since: None,
            injecting: None,
            level: crate::link::LevelReport::Idle,
            level_step: LevelStep::Idle,
            level_rate: crate::level_tests::RateMeter::new(),
            level_request_seen: false,
            events: EventRecord::new(),
        })
    }

    /// The latched fault, if any.
    #[must_use]
    pub const fn fault(&self) -> Option<SupervisorFault> {
        self.fault
    }

    /// The configuration in use.
    #[must_use]
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// True while a permit is being given.
    #[must_use]
    pub const fn permit_active(&self) -> bool {
        self.permit_until.is_some()
    }

    /// True while the self-test's test permit is being given (D-61).
    #[must_use]
    pub const fn test_permit_active(&self) -> bool {
        self.test_permit_until.is_some()
    }

    /// True while the REAL permit is given for a self-test step (D-62).
    #[must_use]
    pub const fn real_test_permit_active(&self) -> bool {
        self.real_test_until.is_some()
    }

    /// The supervisor's verdict on the most recent shock sequence it
    /// permitted, if it has given one.
    #[must_use]
    pub const fn shock_check(&self) -> Option<ShockCheck> {
        self.shock_check
    }

    /// True while the supervisor's own fault alarm is on.
    #[must_use]
    pub const fn alarm_active(&self) -> bool {
        self.alarm
    }

    /// True while the supervisor holds charging back for its own
    /// temperature reading.
    #[must_use]
    pub const fn too_hot(&self) -> bool {
        self.too_hot
    }

    /// True while the supervisor holds the discharge path open.
    #[must_use]
    pub const fn holding(&self) -> bool {
        self.holding
    }

    /// The supervisor's own event record.
    #[must_use]
    pub const fn events(&self) -> &EventRecord<SUPERVISOR_EVENT_CAPACITY> {
        &self.events
    }

    /// Run one step. Call frequently (every few milliseconds).
    pub fn tick(&mut self, hw: &mut impl SupervisorHardware) {
        let now = hw.now();
        if !self.started {
            self.started = true;
            self.started_at = now;
            self.events.push(now, Event::PowerOn);
        }

        if let Some(status) = hw.receive_status() {
            let is_new = self.last_status.map(|s| s.sequence) != Some(status.sequence);
            if is_new {
                self.on_status(status, now);
            }
        }

        let fresh = self
            .last_status_at
            .is_some_and(|t| now.since(t) <= self.config.heartbeat_timeout_ms);
        let voltage = hw.capacitor_voltage();
        let pads = hw.pad_resistance();
        let raw_cancel = hw.cancel_pressed();
        if raw_cancel {
            let since = *self.cancel_since.get_or_insert(now);
            if now.since(since) >= self.config.cancel_stuck_ms {
                self.latch(now, SupervisorFault::CancelStuck);
            }
        } else {
            self.cancel_since = None;
        }

        // During the over-voltage latch test the own reading is full scale
        // (its input is the test injection): the checks on it are
        // suspended for exactly that step and no longer.
        let ovp_running = self.ovp_test_running();
        if ovp_running {
            self.check_heartbeat(now, fresh);
        } else {
            self.check_latched_faults(now, fresh, voltage);
        }
        self.check_temperature(hw, now, fresh);
        // FW5-3: nothing that clocks a permit or resets the latch for the
        // first `SUPERVISOR_PERMIT_DELAY_MS`; `CHILD_V_OK` is checked against
        // the own reading (no earlier than
        // `SUPERVISOR_CHILD_V_OK_CHECK_DELAY_MS`) before the first permit.
        let settled = self.power_up_settled(now);
        if settled {
            self.check_child_gate_at_power_up(hw, now, voltage);
        }
        let claim = self.last_status.map(|s| s.state);
        // Ignored during the main controller's switch-on self-test (D-31).
        let cancel = raw_cancel && claim != Some(RescueState::SelfTest);

        // The self-test asking to time path B on its own (D-61).
        let test_request = self
            .last_status
            .filter(|s| fresh && s.state == RescueState::SelfTest)
            .map_or(TestRequest::None, |s| s.test_request);
        let path_b_test = test_request == TestRequest::ReleasePathB;
        self.dry_run_pulse(now, fresh, claim, test_request, voltage);

        // Decide whether to hold the discharge path open.
        let hold = self.fault.is_none()
            && fresh
            && claim.is_some_and(holdable)
            && !cancel
            && !self.too_hot
            && !path_b_test;
        if self.holding && !hold {
            let reason = if let Some(f) = self.fault {
                ReleaseReason::Fault(f)
            } else if cancel {
                ReleaseReason::Cancel
            } else if self.too_hot {
                ReleaseReason::TooHot
            } else if !fresh {
                ReleaseReason::HeartbeatStale
            } else if path_b_test {
                ReleaseReason::SelfTestPathB
            } else {
                ReleaseReason::MainNotArmed
            };
            self.events.push(now, Event::SupervisorReleasedHold(reason));
        }
        self.holding = hold;
        if cancel && claim.is_some_and(armed) {
            // Cancel spends this arming's permit: no shock until the main
            // controller has left the armed states and armed again.
            self.permit_used = true;
        }

        // Decide the permit (D-59: consent is needed to START a shock).
        let status = hw.sequence_status();
        self.watch_sequence(now, status, voltage);
        if let Some(until) = self.permit_until {
            let started = self.seq.is_some_and(|w| w.started);
            match status {
                // Running: nothing the supervisor does now has any effect,
                // and nothing it reads now (its pad reading is open, the
                // voltage is falling) is a reason to try. Held until the
                // hardware reports the end, at most the end timeout past
                // the window.
                SequenceStatus::Active => {
                    let limit = until.0.saturating_add(self.config.sequence_end_timeout_ms);
                    if now.0 >= limit {
                        self.release_permit(now);
                    }
                }
                SequenceStatus::Ended(_) | SequenceStatus::LockedOut => self.release_permit(now),
                SequenceStatus::Idle | SequenceStatus::Armed if started => self.release_permit(now),
                SequenceStatus::Idle | SequenceStatus::Armed => {
                    // Before the first conducting moment: only these take
                    // the permit back. NOT the pad reading (it reads open
                    // as soon as the relay moves) and NOT the at-plan
                    // window (checked when the permit was given).
                    let reason = if self.fault.is_some() {
                        Some(PermitWithdrawal::Fault)
                    } else if !fresh {
                        Some(PermitWithdrawal::HeartbeatStale)
                    } else if cancel {
                        Some(PermitWithdrawal::Cancel)
                    } else if self.too_hot {
                        Some(PermitWithdrawal::TooHot)
                    } else if voltage > self.ov_limit() {
                        Some(PermitWithdrawal::Overvoltage)
                    } else if claim != Some(RescueState::Delivering) {
                        Some(PermitWithdrawal::MainNotDelivering)
                    } else {
                        None
                    };
                    if let Some(r) = reason {
                        self.events.push(now, Event::SupervisorPermitWithdrawn(r));
                        self.release_permit(now);
                    } else if now >= until {
                        // No sequence in the whole window (the hardware's
                        // own permit-duration cap is longer). Recorded, not
                        // a fault: the main controller reports the shock not
                        // delivered, and the permit is spent for this arming.
                        self.events.push(now, Event::SupervisorPermitUnused);
                        self.release_permit(now);
                    }
                }
            }
        } else if fresh && claim == Some(RescueState::Delivering) {
            let result = if self.permit_used {
                Err(PermitRefusal::AlreadyUsed)
            } else if self.dry_pulse_blocks {
                Err(PermitRefusal::DryRunPulse)
            } else {
                self.check_permit(now, fresh, voltage, pads, cancel).and(
                    if status == SequenceStatus::Idle {
                        Ok(())
                    } else {
                        Err(PermitRefusal::SequenceNotIdle)
                    },
                )
            };
            match result {
                Ok(()) => {
                    self.permit_until =
                        Some(Millis(now.0.saturating_add(self.config.permit_window_ms)));
                    self.permit_used = true;
                    self.permit_given_at = Some(now);
                    self.seq = Some(SequenceWatch {
                        plan: self.last_status.map_or(Volts(0), |s| s.planned_voltage),
                        started: false,
                        ended: None,
                        released_at: None,
                        judged: false,
                    });
                    self.shock_check = None;
                    // The voltage falls fast through the pulse while the
                    // main controller's claim is up to a heartbeat old: do
                    // not compare the two until that is over (bounded).
                    let c = &self.config;
                    let suspend = c
                        .permit_window_ms
                        .saturating_add(c.sequence_end_timeout_ms)
                        .saturating_add(c.post_shock_settle_ms)
                        .saturating_add(c.heartbeat_timeout_ms);
                    self.disagree_suspended_until = Some(Millis(now.0.saturating_add(suspend)));
                    self.events.push(now, Event::SupervisorPermitted);
                }
                Err(reason) => {
                    // Finding F-5: right after a permit, the main controller's
                    // "delivering" can still be arriving in delayed status
                    // messages after the shock has gone. That is not a second
                    // request, so it is not recorded as a refusal until the
                    // claim has outlasted the permit window and a heartbeat
                    // timeout.
                    let grace = self
                        .config
                        .permit_window_ms
                        .saturating_add(self.config.heartbeat_timeout_ms);
                    let echo_of_used_permit = reason == PermitRefusal::AlreadyUsed
                        && self.permit_given_at.is_some_and(|t| now.since(t) <= grace);
                    if !echo_of_used_permit && self.last_refusal != Some(reason) {
                        self.last_refusal = Some(reason);
                        self.events.push(now, Event::SupervisorRefused(reason));
                    }
                }
            }
        }
        if self.power_up_ready(now) {
            self.decide_real_test_permit(now, fresh, claim, test_request, voltage, pads, status);
        }
        // FW-11 (c): `DRY_RUN` high only while a real self-test permit
        // (T-1…T-5) is given, or (FW5-5) for the RB-4 pulse; low before any
        // rescue permit.
        hw.set_dry_run(self.real_test_until.is_some() || self.dry_pulse_since.is_some());
        if settled {
            self.decide_test_permit(now, fresh, claim, test_request, voltage);
        }
        // FW-16 (T-12): a bridge injection line is high only while this
        // controller is itself giving the TEST permit, the main asks for it
        // in a fresh self-test message, nothing is latched, and its own
        // reading is under the test-permit limit. Every other tick (link
        // lost, any other request, a rescue) all three are driven low; the
        // lines also default low (pull-downs on 13) if this controller
        // resets.
        self.injecting = match test_request {
            TestRequest::TestPermitInject(line)
                if fresh
                    && claim == Some(RescueState::SelfTest)
                    && self.test_permit_until.is_some()
                    && self.fault.is_none()
                    && voltage < self.config.test_permit_max_voltage =>
            {
                Some(line)
            }
            _ => None,
        };
        hw.set_bridge_injection(self.injecting);
        if settled {
            self.run_level(hw, now, fresh, claim, test_request, voltage);
            if self.level_step == LevelStep::Idle {
                self.run_ovp(hw, now, fresh, claim, test_request, voltage);
            }
        } else {
            hw.set_ovp_test(false);
            hw.set_ovp_reset(false);
        }

        // Lower the permit before letting go of the hold.
        hw.set_permit(self.permit_until.is_some() || self.real_test_until.is_some());
        hw.set_test_permit(self.test_permit_until.is_some());
        hw.set_discharge_hold(self.holding);

        // The supervisor's own voice: on for any latched fault, and if the
        // main controller has never been heard from at all.
        let never_heard = self.last_status_at.is_none()
            && now.since(self.started_at) > self.config.self_test_link_wait_ms;
        self.alarm = self.fault.is_some() || never_heard;
        hw.set_fault_alarm(self.alarm);

        self.send_report_if_due(hw, now, voltage);
    }

    /// FW5-3: at least [`crate::config::SUPERVISOR_PERMIT_DELAY_MS`] since
    /// this controller came up (its first tick: 3V3_SUP up).
    fn power_up_settled(&self, now: Millis) -> bool {
        self.started && now.since(self.started_at) >= crate::config::SUPERVISOR_PERMIT_DELAY_MS
    }

    /// FW5-5 (rev 0.5, K-2): RB-4's `DRY_RUN` pulse. Raised on a NEW
    /// [`TestRequest::DryRunPulse`] in a fresh self-test message, only with
    /// nothing latched and no permit, test permit or real test permit given;
    /// lowered after [`crate::readback::DRY_RUN_PULSE_MS`] (≤ 50 ms), or at
    /// once when the request goes, the claim leaves the self-test or the
    /// link goes stale. While it is high with the own reading at or above
    /// `[limits] empty_reading` (50 V), no permit and no test permit.
    fn dry_run_pulse(
        &mut self,
        now: Millis,
        fresh: bool,
        claim: Option<RescueState>,
        test_request: TestRequest,
        voltage: Volts,
    ) {
        let wanted = fresh
            && claim == Some(RescueState::SelfTest)
            && test_request == TestRequest::DryRunPulse;
        if let Some(t) = self.dry_pulse_since {
            if !wanted || self.fault.is_some() || now.since(t) >= crate::readback::DRY_RUN_PULSE_MS
            {
                self.dry_pulse_since = None;
            }
        } else if wanted
            && self.dry_pulse_cleared
            && self.fault.is_none()
            && self.permit_until.is_none()
            && self.test_permit_until.is_none()
            && self.real_test_until.is_none()
        {
            self.dry_pulse_since = Some(now);
            self.dry_pulse_cleared = false;
        }
        if !wanted {
            self.dry_pulse_cleared = true;
        }
        let empty = aed_types::fig::volts(aed_types::figures::limits::empty_reading::NOM);
        self.dry_pulse_blocks = self.dry_pulse_since.is_some() && voltage.0 >= empty.0;
    }

    /// FW5-5: the RB-4 `DRY_RUN` pulse is high now.
    #[must_use]
    pub const fn dry_run_pulse_high(&self) -> bool {
        self.dry_pulse_since.is_some()
    }

    /// FW5-3: settled, and `CHILD_V_OK` checked: a permit may be given.
    fn power_up_ready(&self, now: Millis) -> bool {
        self.power_up_settled(now) && self.child_gate_checked
    }

    /// FW5-3: once after power-up, `CHILD_V_OK` against the own reading:
    /// high below the child gate's lowest point, low above its highest
    /// (`[limits] child_delivery_gate`, 1,235.0–1,267.6 V; the supervisor's
    /// own lag-corrected reading at the gate, 1,243.4–1,259.1 V, lies inside
    /// it). With the reading inside the band there is no verdict yet; no
    /// permit is possible there (both charge windows lie outside it). Only
    /// no earlier than [`crate::config::SUPERVISOR_CHILD_V_OK_CHECK_DELAY_MS`]
    /// after power-up; "must read low" only on a steady reading
    /// ([`crate::config::SUPERVISOR_READING_STEADY_MS`]).
    fn check_child_gate_at_power_up(
        &mut self,
        hw: &mut impl SupervisorHardware,
        now: Millis,
        voltage: Volts,
    ) {
        use aed_types::figures::limits::child_delivery_gate as gate;
        if self.child_gate_checked
            || self.fault.is_some()
            || self.ovp_test_running()
            || now.since(self.started_at) < crate::config::SUPERVISOR_CHILD_V_OK_CHECK_DELAY_MS
        {
            return;
        }
        let v = f64::from(voltage.0);
        // A capacitor left charged at power-up is being emptied (no hold
        // yet): the reading lags the falling capacitor by 13.5 ms (≈ 80 V at
        // the dump's rate), so "above the gate" on the reading is not
        // "above the gate" on the comparator. Wait until it stops falling,
        // or reads below the gate (finding R5-F2). "Steady": no fall of more
        // than 2 V (resolution and the 1 V rounding) for a whole reading lag.
        let reference = match self.child_gate_ref {
            Some((t, r)) if voltage.0.saturating_add(2) >= r.0 => (t, r),
            _ => (now, voltage),
        };
        self.child_gate_ref = Some(reference);
        let steady = now.since(reference.0) >= crate::config::SUPERVISOR_READING_STEADY_MS;
        let ok = hw.child_v_ok();
        let agrees = if v < gate::MIN {
            Some(ok)
        } else if v > gate::MAX && steady {
            Some(!ok)
        } else {
            None
        };
        match agrees {
            Some(true) => self.child_gate_checked = true,
            Some(false) => self.latch(now, SupervisorFault::ChildGateWrongAtPowerUp),
            None => {}
        }
    }

    fn release_permit(&mut self, now: Millis) {
        self.permit_until = None;
        if let Some(w) = self.seq.as_mut() {
            w.released_at.get_or_insert(now);
        }
    }

    /// Follow the hardware's sequence status: note when a permitted
    /// sequence starts and ends, give the verdict from its own voltage
    /// reading once it has settled, and latch a fault for a sequence it
    /// never permitted.
    fn watch_sequence(&mut self, now: Millis, status: SequenceStatus, voltage: Volts) {
        let c = self.config;
        // How long after a permit (or test permit) is released a sequence
        // may still show: a start racing the release, then the pulse.
        let grace = c
            .sequence_start_timeout_ms
            .saturating_add(c.sequence_end_timeout_ms);
        let test_window = self.test_permit_until.is_some()
            || self.real_test_until.is_some()
            || self
                .test_permit_released_at
                .is_some_and(|t| now.since(t) <= grace)
            || self
                .real_test_released_at
                .is_some_and(|t| now.since(t) <= grace);
        let Some(mut w) = self.seq else {
            if status == SequenceStatus::Active && !test_window {
                self.latch(now, SupervisorFault::SequenceWithoutPermit);
            }
            return;
        };
        if status.started() && !w.started {
            w.started = true;
            self.events.push(now, Event::SupervisorSequenceStarted);
        }
        if let SequenceStatus::Ended(end) = status {
            if w.ended.is_none() {
                w.ended = Some((now, end));
                self.events.push(now, Event::SupervisorSequenceEnded(end));
            }
        }
        if let Some((at, end)) = w.ended {
            if !w.judged && now.since(at) >= c.post_shock_settle_ms {
                w.judged = true;
                let check = match end {
                    SequenceEnd::Completed => c.check_shock_residual(voltage, w.plan),
                    SequenceEnd::TimeCapTripped
                    | SequenceEnd::OverCurrentTripped
                    | SequenceEnd::PhaseCapTripped
                    | SequenceEnd::HardwareFault => ShockCheck::HardwareTrip,
                };
                self.shock_check = Some(check);
                self.events.push(now, Event::SupervisorShockCheck(check));
                match check {
                    ShockCheck::Implausible => self.latch(now, SupervisorFault::ShockImplausible),
                    ShockCheck::HardwareTrip => self.latch(now, SupervisorFault::SequenceTripped),
                    ShockCheck::Delivered | ShockCheck::NotDelivered => {}
                }
            }
        }
        // The watch ends once the verdict is given and the hardware is back
        // at rest, or, if the sequence never started, once the release is
        // past the grace time. A sequence that starts after that was never
        // permitted.
        let over = match (w.started, w.released_at) {
            (true, _) => w.judged && status == SequenceStatus::Idle,
            (false, Some(r)) => now.since(r) > grace,
            (false, None) => false,
        };
        let bounded = w.released_at.is_some_and(|r| {
            now.since(r)
                > grace
                    .saturating_add(c.post_shock_settle_ms)
                    .saturating_add(c.heartbeat_timeout_ms)
        }) && (!w.started || w.judged);
        self.seq = if over || bounded { None } else { Some(w) };
    }

    /// Give, keep or withdraw the self-test's test permit (D-61).
    fn decide_test_permit(
        &mut self,
        now: Millis,
        fresh: bool,
        claim: Option<RescueState>,
        test_request: TestRequest,
        voltage: Volts,
    ) {
        let c = self.config;
        if claim != Some(RescueState::SelfTest) {
            // A new self-test gets a fresh allowance.
            self.test_permits_given = 0;
            self.last_test_refusal = None;
        }
        let wanted = fresh && test_request.wants_test_permit();
        if let Some(until) = self.test_permit_until {
            let expired = now >= until;
            if !wanted
                || expired
                || self.fault.is_some()
                || voltage >= c.test_permit_max_voltage
                || self.permit_until.is_some()
                || self.real_test_until.is_some()
            {
                if expired && wanted {
                    self.events.push(now, Event::SupervisorTestPermitExpired);
                }
                self.test_permit_until = None;
                self.test_permit_released_at = Some(now);
            }
        } else if wanted && self.test_request_cleared && !self.dry_pulse_blocks {
            let refusal = if self.fault.is_some() {
                Some(TestPermitRefusal::Faulted)
            } else if voltage >= c.test_permit_max_voltage {
                Some(TestPermitRefusal::VoltageTooHigh)
            } else if self.test_permits_given >= c.test_permits_per_self_test {
                Some(TestPermitRefusal::TooMany)
            } else {
                None
            };
            match refusal {
                None => {
                    self.test_permit_until =
                        Some(Millis(now.0.saturating_add(c.test_permit_window_ms)));
                    self.test_permits_given = self.test_permits_given.saturating_add(1);
                    self.test_request_cleared = false;
                    self.last_test_refusal = None;
                    self.events.push(now, Event::SupervisorTestPermitted);
                }
                Some(r) => {
                    if self.last_test_refusal != Some(r) {
                        self.last_test_refusal = Some(r);
                        self.events.push(now, Event::SupervisorTestPermitRefused(r));
                    }
                }
            }
        }
        if !test_request.wants_test_permit() {
            // One grant per request: the main controller must stop asking
            // before it can be given another.
            self.test_request_cleared = true;
        }
    }

    /// Give, keep or withdraw the REAL permit for one self-test step (D-62,
    /// change order FW-16). Given only while the main controller reports
    /// its self-test and asks for it, with BOTH readings counting as empty
    /// ([`Config::reads_empty`]: below 50 V even with the sensor's full
    /// allowed error), the charger reported off, and, for the dry run, its
    /// own pad reading open; at most [`Config::real_test_permit_ms`], one
    /// grant per request, a bounded number per self-test. Withdrawn at once
    /// if any condition fails while it is up (before the hardware latches a
    /// sequence; once latched withdrawal has no effect, D-59, and the dry
    /// run lasts 2.5 ms into open pads).
    #[allow(clippy::too_many_arguments)]
    fn decide_real_test_permit(
        &mut self,
        now: Millis,
        fresh: bool,
        claim: Option<RescueState>,
        test_request: TestRequest,
        voltage: Volts,
        pads: Ohms,
        status: SequenceStatus,
    ) {
        let c = self.config;
        if claim != Some(RescueState::SelfTest) {
            self.real_tests_given = 0;
        }
        let dry = test_request == TestRequest::RealPermitDryRun;
        let wanted = fresh && (test_request == TestRequest::RealPermit || dry);
        // FW-11 (a): the supervisor's OWN "empty" (raw < 40 V and the
        // main's report < 50 V), written apart from the main's rule.
        let own = crate::supervisor_checks::tap_mv(voltage);
        let empty_both = self.last_status.is_some_and(|s| {
            crate::supervisor_checks::empty(own, s.capacitor_voltage) && !s.charger_on
        });
        let safe = self.fault.is_none() && empty_both && (!dry || pads.0 > PAD_SENSE_MAX_OHMS.0);
        let _ = c;
        if let Some(until) = self.real_test_until {
            let ended = status.locked_out();
            let running = status == SequenceStatus::Active;
            if !wanted || ended || (dry && running) || (!running && (now >= until || !safe)) {
                if wanted && !safe && !ended {
                    self.events
                        .push(now, Event::SupervisorRealTestPermitRefused);
                }
                self.real_test_until = None;
                self.real_test_released_at = Some(now);
            }
        } else if wanted && self.real_request_cleared {
            if safe
                && !self.dry_pulse_blocks
                && self.real_tests_given < c.real_test_permits_per_self_test
                && self.permit_until.is_none()
                && self.test_permit_until.is_none()
            {
                self.real_test_until = Some(Millis(now.0.saturating_add(c.real_test_permit_ms)));
                self.real_tests_given = self.real_tests_given.saturating_add(1);
                self.real_request_cleared = false;
                self.real_refusal_noted = false;
                self.events.push(now, Event::SupervisorRealTestPermitted);
            } else if !self.real_refusal_noted {
                self.real_refusal_noted = true;
                self.events
                    .push(now, Event::SupervisorRealTestPermitRefused);
            }
        }
        if !(test_request == TestRequest::RealPermit || dry) {
            self.real_request_cleared = true;
        }
    }

    /// Pass 4 (task 6): this controller's half of the weekly level test.
    ///
    /// * T-11 ([`TestRequest::LevelWatch`]): on the way up `CHILD_V_OK` must
    ///   fall at its OWN lag-corrected reading inside `[limits]
    ///   child_delivery_gate_t11_reading`.
    /// * T-6 ([`TestRequest::OvpLevel`]): `OVP_RST` and `OVP_TEST` up (only
    ///   with its own reading below the window), the trip judged on its own
    ///   lag-corrected reading against `[limits] ovp_test_trip`, `OVP_TEST`
    ///   low, the latch must hold, reset once both readings are empty after
    ///   the trip, then it must read clear.
    ///
    /// The main only charges, releases and re-holds and checks that the four
    /// holds were forced; neither controller judges the other's levels. A
    /// request that changes, a stale link or a self-test claim that ends
    /// lowers `OVP_TEST` and `OVP_RST` at once; a latch left tripped is then
    /// `run_ovp`'s, as a real trip (not ready until a self-test passes).
    #[allow(clippy::too_many_lines)]
    fn run_level(
        &mut self,
        hw: &mut impl SupervisorHardware,
        now: Millis,
        fresh: bool,
        claim: Option<RescueState>,
        test_request: TestRequest,
        voltage: Volts,
    ) {
        use crate::level_tests::{inside, rounded, LevelFailure as F};
        use crate::link::LevelReport as R;
        use aed_types::figures as f;
        let c = self.config;
        let in_test = fresh && claim == Some(RescueState::SelfTest) && self.fault.is_none();
        let watching = in_test && test_request == TestRequest::LevelWatch;
        let ovp_asked = in_test && test_request == TestRequest::OvpLevel;
        let asked = watching || ovp_asked;
        if asked && !self.level_request_seen {
            // A new request: fresh verdicts and a fresh rate.
            self.level = R::Idle;
            self.level_rate = crate::level_tests::RateMeter::new();
        }
        self.level_request_seen = asked;
        if asked {
            self.level_rate.feed(now, voltage);
        }
        let corr = self
            .level_rate
            .corrected(voltage, f::sensors::supervisor_reading_lag::MAX);
        let tripped = hw.ovp_tripped();
        let child_v_ok = hw.child_v_ok();
        let mut lines = |test: bool, reset: bool| {
            hw.set_ovp_test(test);
            hw.set_ovp_reset(reset);
        };
        // T-11 on the way up.
        if watching && self.level == R::Idle {
            let band = (
                f::limits::child_delivery_gate_t11_reading::MIN,
                f::limits::child_delivery_gate_t11_reading::MAX,
            );
            if !child_v_ok {
                self.level = if inside(corr, band) {
                    R::GatePass
                } else {
                    R::GateFail(F::ChildGateOutOfWindow(rounded(corr)))
                };
            }
            // A gate that never falls is the main's verdict: it sees the
            // adult stop come with no `GatePass` from here.
        }
        if self.level_step != LevelStep::Idle && !ovp_asked {
            // Aborted (or the main moved on): both lines low now.
            lines(false, false);
            self.level_step = LevelStep::Idle;
            return;
        }
        let band = (f::limits::ovp_test_trip::MIN, f::limits::ovp_test_trip::MAX);
        let fail = |s: &mut Self, f: F| {
            s.level = R::OvpFail(f);
            s.level_step = LevelStep::Idle;
        };
        match self.level_step {
            LevelStep::Idle => {
                // FW5-8: `OVP_RST` rises at the re-hold (the main asks for
                // the level test once its path is held again) and is held
                // high through the trip (C-3).
                if ovp_asked && self.level == R::Idle && !tripped {
                    lines(false, true);
                    self.level_step = LevelStep::ResetHeld(now);
                }
            }
            LevelStep::ResetHeld(since) => {
                // `OVP_TEST` only ≥ 20 ms after `OVP_RST` rose, and only with
                // the own reading below the window (≤ 1,456 V). The main
                // raises `CHG_RUN` on the `OvpArmed` report, so later still.
                if now.since(since) >= OVP_TEST_AFTER_RESET_MS
                    && f64::from(voltage.0) < band.0 - LEVEL_ARM_BELOW_V
                {
                    lines(true, true);
                    self.level = R::OvpArmed;
                    self.level_step = LevelStep::Armed(now);
                } else if now.since(since) > c.charge_time_limit_ms {
                    lines(false, false);
                    fail(self, F::TimedOut);
                } else {
                    lines(false, true);
                }
            }
            LevelStep::Armed(since) => {
                if tripped {
                    // FW5-8: `OVP_RST` stays high until `OVP_TEST` is low.
                    lines(true, true);
                    if inside(corr, band) {
                        self.level = R::OvpTripped;
                        self.level_step = LevelStep::Tripped(now);
                        self.ovp_trip_seen_at = Some(now);
                    } else {
                        lines(false, false);
                        fail(self, F::OvpTripOutOfWindow(rounded(corr)));
                    }
                } else if corr > band.1 + LEVEL_OVERRUN_V
                    || now.since(since) > c.charge_time_limit_ms
                {
                    lines(false, false);
                    fail(self, F::OvpDidNotTrip);
                }
            }
            LevelStep::Tripped(at) => {
                if now.since(at) >= LEVEL_TEST_LOW_AFTER_MS {
                    // `OVP_TEST` low first ...
                    lines(false, true);
                    self.level_step = LevelStep::TestLow(now);
                }
            }
            LevelStep::TestLow(_) => {
                // ... then `OVP_RST` low (one step later).
                lines(false, false);
                self.level_step = LevelStep::Latched(now);
            }
            LevelStep::Latched(at) => {
                if !tripped {
                    fail(self, F::OvpDidNotLatch);
                } else if now.since(at) >= OVP_TEST_HOLD_MS {
                    self.level_step = LevelStep::WaitEmpty(now);
                }
            }
            LevelStep::WaitEmpty(at) => {
                let main_empty = self
                    .last_status
                    .is_some_and(|s| c.reads_empty(s.capacitor_voltage));
                if main_empty && c.reads_empty(voltage) {
                    if self.ovp_empty_since.is_none() {
                        self.ovp_empty_since = Some(now);
                    }
                } else {
                    self.ovp_empty_since = None;
                }
                let settled = self
                    .ovp_empty_since
                    .is_some_and(|e| now.since(e) >= OVP_RESET_EMPTY_MS);
                if settled {
                    lines(false, true);
                    self.level_step = LevelStep::Reset(now);
                } else if now.since(at) > c.disarm_time_limit_ms.saturating_mul(3) {
                    fail(self, F::TimedOut);
                }
            }
            LevelStep::Reset(at) => {
                if now.since(at) >= OVP_RESET_PULSE_MS {
                    lines(false, false);
                    self.level_step = LevelStep::Check(now);
                }
            }
            LevelStep::Check(at) => {
                if now.since(at) >= 2 {
                    if tripped {
                        fail(self, F::OvpDidNotReset);
                    } else {
                        self.level = R::OvpPass;
                        self.level_step = LevelStep::Idle;
                        self.ovp_trip_seen_at = None;
                    }
                }
            }
        }
    }

    /// The over-voltage latch (I-22): its test (D-62 step T-6) when the
    /// self-test asks, the reset of a latch that powered up tripped, and the
    /// reset after a real trip (FW-17).
    ///
    /// The test, in order: `OVP_RST` held high for [`OVP_RESET_PRE_MS`]
    /// (50 ms), then `OVP_TEST` raised with the reset still high: the latch
    /// must still trip (a shorted coupling capacitor in the reset path would
    /// hold it clear); both lines low, the latch must stay set for
    /// [`OVP_TEST_HOLD_MS`] (the main controller sees all four holds
    /// release); then a reset pulse of [`OVP_RESET_PULSE_MS`] must clear it.
    /// `OVP_TEST` is injected at this controller's own sense-amplifier input,
    /// so its capacitor reading reads full scale meanwhile: the voltage
    /// checks against that reading are suspended only while this step runs
    /// (at most about 90 ms, every stage has its own time limit), and the
    /// step is entered only with both readings proven empty beforehand.
    #[allow(clippy::too_many_lines)]
    fn run_ovp(
        &mut self,
        hw: &mut impl SupervisorHardware,
        now: Millis,
        fresh: bool,
        claim: Option<RescueState>,
        test_request: TestRequest,
        voltage: Volts,
    ) {
        let c = self.config;
        let tripped = hw.ovp_tripped();
        let asked =
            fresh && claim == Some(RescueState::SelfTest) && test_request == TestRequest::OvpTest;
        if !asked {
            self.ovp_request_cleared = true;
        }
        let main_empty = self
            .last_status
            .is_some_and(|s| fresh && c.reads_empty(s.capacitor_voltage));
        let both_empty = main_empty && c.reads_empty(voltage);
        // FW-10: the highest reading of either controller in the last
        // 100 ms, recorded while the latch is clear (so it describes the
        // moment before a trip, not the dump after it).
        let claim_v = self.last_status.map_or(0, |s| s.capacitor_voltage.0);
        if !tripped {
            if let Some(slot) = self.ovp_history.get_mut(self.ovp_history_head) {
                *slot = voltage.0.max(claim_v);
            }
            self.ovp_history_head = (self.ovp_history_head + 1) % OVP_HISTORY_MS;
        }
        let peak_before = self.ovp_history.iter().copied().max().unwrap_or(0);
        let plan = self.last_status.map_or(Volts(0), |s| s.planned_voltage);
        let stop_miss = if c.charged_window_child.contains(plan) {
            c.stop_miss_child
        } else {
            c.stop_miss_adult
        };
        let in_rescue = fresh
            && matches!(
                claim,
                Some(
                    RescueState::AnalysingCharging
                        | RescueState::Charging
                        | RescueState::Countdown
                        | RescueState::Delivering
                )
            );
        let forgivable = c.ovp_rescue_policy == crate::config::OvpRescuePolicy::OneResetPerRescue
            && in_rescue
            && !self.ovp_rescue_reset
            && !self.ovp_reset_done
            && peak_before < stop_miss.0
            && self.fault.is_none();
        if !tripped && self.ovp_step == OvpStep::Idle && self.ovp_reset_at.is_none() {
            self.ovp_seen_clear = true;
            self.ovp_trip_seen_at = None;
        }
        if tripped && self.ovp_trip_seen_at.is_none() {
            self.ovp_trip_seen_at = Some(now);
        }
        if both_empty {
            if self.ovp_empty_since.is_none() {
                self.ovp_empty_since = Some(now);
            }
        } else {
            self.ovp_empty_since = None;
        }
        // Empty on readings taken after the trip (see OVP_RESET_EMPTY_MS).
        let empty_after_trip = match (self.ovp_trip_seen_at, self.ovp_empty_since) {
            (Some(t), Some(e)) => now.since(if e.0 > t.0 { e } else { t }) >= OVP_RESET_EMPTY_MS,
            _ => false,
        };
        let failed = |s: &mut Self, hw: &mut dyn FnMut(bool, bool)| {
            hw(false, false);
            s.ovp_step = OvpStep::Idle;
            s.latch(now, SupervisorFault::OvpTestFailed);
        };
        let mut lines = |test: bool, reset: bool| {
            hw.set_ovp_test(test);
            hw.set_ovp_reset(reset);
        };
        match self.ovp_step {
            OvpStep::Idle => {
                if let Some(at) = self.ovp_reset_at {
                    if now.since(at) >= OVP_RESET_PULSE_MS {
                        lines(false, false);
                        self.ovp_reset_at = None;
                        if self.ovp_reset_is_powerup {
                            self.ovp_powerup_reset_done = true;
                        } else {
                            self.ovp_reset_done = true;
                        }
                        self.ovp_reset_is_powerup = false;
                        self.ovp_step = OvpStep::ResetLow(now);
                        self.events.push(now, Event::SupervisorOvpReset);
                    }
                } else if tripped && !self.ovp_seen_clear {
                    // Powered up tripped (its safe direction): reset it once
                    // both readings are empty; a latch that will not reset
                    // leaves the device not ready. Owner decision D-72
                    // (Q-63 (a), 5 Dec 2026): this clearing has its own
                    // once-only mark and does NOT use up the rescue's one
                    // reset (D-71).
                    if empty_after_trip
                        && !self.ovp_powerup_reset_done
                        && now.0 >= OVP_FIRST_RESET_AFTER_MS
                    {
                        lines(false, true);
                        self.ovp_reset_at = Some(now);
                        self.ovp_reset_is_powerup = true;
                    }
                } else if tripped && (forgivable || self.ovp_rescue_reset && !self.ovp_reset_done) {
                    // FW-10, owner decision D-71 (Q-62, 5 Dec 2026): the
                    // first trip of a rescue with every reading
                    // of the last 100 ms below the stop-miss limit is taken
                    // as spurious. Recorded; the latch has already emptied
                    // the capacitor; reset once both readings are empty.
                    if !self.ovp_rescue_reset {
                        self.ovp_rescue_reset = true;
                        self.events
                            .push(now, Event::SupervisorOvpRescueReset(Volts(peak_before)));
                    }
                    if empty_after_trip {
                        lines(false, true);
                        self.ovp_reset_at = Some(now);
                    }
                } else if tripped {
                    // A real trip (FW-17): latched and recorded; reset only
                    // once both readings count as empty; not ready until a
                    // self-test passes (the fault stays until power-off).
                    self.latch(now, SupervisorFault::OvpTripped);
                    if !self.ovp_reset_done && empty_after_trip {
                        lines(false, true);
                        self.ovp_reset_at = Some(now);
                    }
                } else if asked && self.ovp_request_cleared && self.fault.is_none() && both_empty {
                    self.ovp_request_cleared = false;
                    self.ovp_test_ok = false;
                    lines(false, true);
                    self.ovp_step = OvpStep::ResetPre(now);
                }
            }
            OvpStep::ResetPre(at) => {
                if now.since(at) >= OVP_RESET_PRE_MS {
                    lines(true, true);
                    self.ovp_step = OvpStep::TestHigh(now);
                }
            }
            OvpStep::TestHigh(at) => {
                if tripped {
                    lines(false, false);
                    self.ovp_step = OvpStep::TestLow(now);
                } else if now.since(at) > 2 {
                    failed(self, &mut lines);
                }
            }
            OvpStep::TestLow(at) => {
                if !tripped {
                    // The latch did not hold once the injection was removed.
                    failed(self, &mut lines);
                } else if now.since(at) >= OVP_TEST_HOLD_MS {
                    lines(false, true);
                    self.ovp_step = OvpStep::ResetHigh(now);
                }
            }
            OvpStep::ResetHigh(at) => {
                if now.since(at) >= OVP_RESET_PULSE_MS {
                    lines(false, false);
                    self.ovp_step = OvpStep::ResetLow(now);
                }
            }
            OvpStep::ResetLow(at) => {
                if !tripped {
                    self.ovp_step = OvpStep::Idle;
                    let any_reset = self.ovp_reset_done || self.ovp_powerup_reset_done;
                    if (!any_reset || self.ovp_seen_clear) && self.fault.is_none() {
                        self.ovp_test_ok = true;
                        self.events.push(now, Event::SupervisorOvpTestPassed);
                    }
                    self.ovp_seen_clear = true;
                } else if now.since(at) > 2 {
                    if self.ovp_seen_clear && self.fault == Some(SupervisorFault::OvpTripped) {
                        self.ovp_step = OvpStep::Idle;
                    } else if self.ovp_seen_clear {
                        failed(self, &mut lines);
                    } else {
                        // A latch that powered up tripped and will not reset.
                        self.ovp_step = OvpStep::Idle;
                        self.latch(now, SupervisorFault::OvpTripped);
                    }
                }
            }
        }
        if !asked && claim != Some(RescueState::SelfTest) {
            self.ovp_test_ok = false;
        }
    }

    /// True while the over-voltage latch test drives `OVP_TEST` and so
    /// this controller's own reading is not a capacitor reading (bounded:
    /// see [`Supervisor::run_ovp`]).
    #[must_use]
    pub fn ovp_test_running(&self) -> bool {
        matches!(
            self.ovp_step,
            OvpStep::ResetPre(_)
                | OvpStep::TestHigh(_)
                | OvpStep::TestLow(_)
                | OvpStep::ResetHigh(_)
        ) || (matches!(self.ovp_step, OvpStep::ResetLow(_))
            && !(self.ovp_reset_done || self.ovp_powerup_reset_done))
    }

    fn on_status(&mut self, status: MainStatus, now: Millis) {
        if !armed(status.state) {
            // The arming (if any) is over: the next one gets a fresh permit.
            self.permit_used = false;
            self.permit_given_at = None;
            self.last_refusal = None;
            self.countdown_since = None;
        } else if status.state == RescueState::Countdown {
            if self.countdown_since.is_none() {
                self.countdown_since = Some(now);
            }
        } else if status.state != RescueState::Delivering {
            // Charging, or analysing and charging: not counting down.
            self.countdown_since = None;
        }
        // FW-11 (b): the main's safety constants must be ours.
        if status.constants_crc != self.config.safety_constants_crc() {
            self.latch(now, SupervisorFault::ConstantsMismatch);
        }
        self.last_status = Some(status);
        self.last_status_at = Some(now);
    }

    fn latch(&mut self, now: Millis, fault: SupervisorFault) {
        if self.fault.is_none() {
            self.fault = Some(fault);
            self.events.push(now, Event::SupervisorFaultLatched(fault));
        }
    }

    /// The supervisor's OWN firmware over-voltage limit for the plan the
    /// main last reported (FW5-12, K-28: 1,197 V reading for a child plan,
    /// 2,024 V otherwise since figures issue 6; the main keeps 1,205 / 2,030 V).
    fn ov_limit(&self) -> Volts {
        self.config.supervisor_overvoltage_limit_for_plan(
            self.last_status.map_or(Volts(0), |s| s.planned_voltage),
        )
    }

    fn check_heartbeat(&mut self, now: Millis, fresh: bool) {
        if self.last_status_at.is_some() && !fresh {
            self.latch(now, SupervisorFault::HeartbeatLost);
        }
    }

    fn check_latched_faults(&mut self, now: Millis, fresh: bool, voltage: Volts) {
        self.check_heartbeat(now, fresh);
        if voltage > self.ov_limit() {
            self.latch(now, SupervisorFault::Overvoltage);
        }
        if !self.config.reads_empty(voltage) {
            let since = *self.charged_since.get_or_insert(now);
            if now.since(since) > self.config.max_charged_ms {
                self.latch(now, SupervisorFault::ChargedTooLong);
            }
        } else {
            self.charged_since = None;
        }
        // Compare readings only while the capacitor is meant to be held (it
        // changes slowly then). While emptying, it falls too fast for a
        // heartbeat-old claim to be comparable.
        let claim = self.last_status.map(|s| s.capacitor_voltage);
        // The main controller says it is emptying: the voltage falls too fast
        // for its claim to be comparable (bounded by the emptying limit).
        if self.last_status.is_some_and(|s| s.emptying) {
            self.emptying_claim_since.get_or_insert(now);
        } else {
            self.emptying_claim_since = None;
        }
        let emptying = self
            .emptying_claim_since
            .is_some_and(|t| now.since(t) <= self.config.disarm_time_limit_ms);
        let suspended = emptying || self.disagree_suspended_until.is_some_and(|t| now < t);
        match claim {
            Some(claimed) if self.holding && fresh && !suspended => {
                if self.config.readings_agree(voltage, claimed) {
                    self.disagree_since = None;
                } else {
                    let since = *self.disagree_since.get_or_insert(now);
                    if now.since(since) > self.config.disagreement_persist_ms {
                        self.latch(now, SupervisorFault::VoltageDisagreement);
                    }
                }
            }
            _ => self.disagree_since = None,
        }
    }

    /// Read the supervisor's own temperature sensor and decide whether to
    /// hold charging back for heat (see the module notes).
    fn check_temperature(&mut self, hw: &mut impl SupervisorHardware, now: Millis, fresh: bool) {
        let c = &self.config;
        let reading = hw
            .temperature()
            .filter(|t| *t >= c.temp_plausible_min && *t <= c.temp_plausible_max);
        self.own_temp = reading;
        let Some(t) = reading else {
            self.too_hot = false;
            self.note_temp_ignored(now, Some(TempIgnored::SensorFailed));
            return;
        };
        let limit = if self.too_hot {
            c.supervisor_temp_limit.minus(c.heat_hysteresis)
        } else {
            c.supervisor_temp_limit
        };
        let over = t > limit;
        let main_claim = self
            .last_status
            .filter(|_| fresh)
            .and_then(|s| s.temperature);
        let plausible = main_claim.is_none_or(|m| t.minus(m) <= c.temp_max_gradient);
        let was = self.too_hot;
        self.too_hot = over && plausible;
        if self.too_hot && !was {
            self.events.push(now, Event::SupervisorTooHot(t));
        }
        self.note_temp_ignored(
            now,
            (over && !plausible).then_some(TempIgnored::DisagreesWithMain),
        );
    }

    fn note_temp_ignored(&mut self, now: Millis, why: Option<TempIgnored>) {
        if why.is_some() && why != self.temp_ignored {
            if let Some(w) = why {
                self.events.push(now, Event::SupervisorTempIgnored(w));
            }
        }
        self.temp_ignored = why;
    }

    fn check_permit(
        &self,
        now: Millis,
        fresh: bool,
        voltage: Volts,
        pads: Ohms,
        cancel: bool,
    ) -> Result<(), PermitRefusal> {
        if self.fault.is_some() {
            return Err(PermitRefusal::Faulted);
        }
        if !self.power_up_ready(now) {
            return Err(PermitRefusal::PoweringUp);
        }
        let Some(status) = self.last_status.filter(|_| fresh) else {
            return Err(PermitRefusal::HeartbeatStale);
        };
        if cancel {
            return Err(PermitRefusal::CancelPressed);
        }
        if self.too_hot {
            return Err(PermitRefusal::TooHot);
        }
        let counted = self
            .countdown_since
            .is_some_and(|since| now.since(since) >= self.config.countdown_ms);
        if !counted {
            return Err(PermitRefusal::CountdownTooShort);
        }
        if !self.holding {
            return Err(PermitRefusal::NotHolding);
        }
        if voltage > self.ov_limit() {
            return Err(PermitRefusal::Overvoltage);
        }
        // FW-11 (a): the supervisor's OWN predicates (supervisor_checks),
        // in millivolts at its tap, written apart from the main's.
        let own = crate::supervisor_checks::tap_mv(voltage);
        if !crate::supervisor_checks::agree(own, status.capacitor_voltage) {
            return Err(PermitRefusal::VoltageDisagreesWithMain);
        }
        // FW-4 (D-68): the mode's charge window on its OWN reading
        // (1,953 ± 73 V adult, 1,139 ± 53 V child).
        if !crate::supervisor_checks::at_plan(own, status.planned_voltage) {
            return Err(PermitRefusal::VoltageNotAtPlan);
        }
        if !in_shock_range(pads) {
            return Err(PermitRefusal::PadsOutOfRange);
        }
        Ok(())
    }

    fn send_report_if_due(&mut self, hw: &mut impl SupervisorHardware, now: Millis, v: Volts) {
        let flags = (
            self.permit_until.is_some() || self.real_test_until.is_some(),
            self.holding,
            self.fault,
            self.too_hot,
            self.test_permit_until.is_some(),
            self.shock_check,
            self.injecting,
            self.level,
        );
        let due = self
            .last_report_at
            .is_none_or(|t| now.since(t) >= self.config.heartbeat_period_ms);
        if due || flags != self.last_report_flags {
            self.report_sequence = self.report_sequence.wrapping_add(1);
            hw.send_report(&SupervisorReport {
                sequence: self.report_sequence,
                fault: self.fault,
                permit: flags.0,
                holding: flags.1,
                capacitor_voltage: v,
                too_hot: self.too_hot,
                temperature: self.own_temp,
                test_permit: flags.4,
                shock_check: self.shock_check,
                ovp_test_ok: self.ovp_test_ok,
                ovp_rescue_reset: self.ovp_rescue_reset,
                constants_crc: self.config.safety_constants_crc(),
                injecting: self.injecting,
                level: self.level,
            });
            self.last_report_at = Some(now);
            self.last_report_flags = flags;
        }
    }
}
