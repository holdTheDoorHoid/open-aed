// SPDX-License-Identifier: GPL-3.0-or-later
//! The level self-tests of design v0.4.1 §B14.5 (change order FW-15):
//!
//! * **T-10** ([`ChargerRatioTest`], daily): `CHG_TEST` high, charge; the child
//!   stop (`CHG_STOP_C_N`) must fall and the charge must stop by itself inside
//!   the `[charger.stop] child_test` / `adult_test` bands; above
//!   `test_runaway_reading` the firmware ends the charge itself. Run in the
//!   CHILD position too when the switch is there (then only the child stop
//!   ends it). The rescue's "stops early" check (FW-5) is not part of this
//!   procedure, so it is suspended by construction.
//! * **T-11 and T-6** ([`WeeklyLevelTest`], weekly, inside the full-energy
//!   charge): on the way up `CHILD_V_OK` must fall at the supervisor's
//!   lag-corrected reading inside `child_delivery_gate_t11_reading`; the
//!   charge must reach the adult stop inside the adult window; one path is
//!   released to ≈ 1,450 V and re-held; `OVP_TEST` and `CHG_RUN` are raised;
//!   `OVP_TRIP` must rise at the supervisor's lag-corrected reading inside
//!   `ovp_test_trip`, force all four holds released within 25 ms, stay set
//!   after `OVP_TEST` falls, and clear on an `OVP_RST` edge once both
//!   readings are empty. `OVP_RST` is held high from the re-hold through the
//!   trip, so a shorted reset coupling (a level reset) shows as no trip.
//!
//! Readings lag the capacitor (`[sensors] main_reading_lag_calc` since
//! FW5-9, `supervisor_reading_lag`): every level is judged on the reading plus the
//! measured rate × the lag. Every band comes from `aed_types::figures`.
//!
//! **Pass 4 (task 6):** [`WeeklyLevelTest`] is now only the MAIN's half; the
//! supervisor's half (`OVP_TEST`, `OVP_RST`, `CHILD_V_OK`, both level
//! verdicts on its own reading) is in the supervisor, and the two talk only
//! through [`TestRequest::LevelWatch`], [`TestRequest::OvpLevel`] and
//! [`crate::link::LevelReport`]. These messages are a firmware design, not a
//! hardware document (REV4_NOTES §000 lists the choices).

use crate::config::Config;
use crate::hal::MainHardware;
use crate::link::TestRequest;
use crate::readback::{Confirm, ReadbackFailure};
use crate::selftest::LinkSnapshot;
use aed_types::figures as f;
use aed_types::{Millis, PatientMode, Volts};

/// Why a level test failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelFailure {
    /// T-10: the child stop fell outside its window (reading, V, lag-corrected).
    ChildStopOutOfWindow(u16),
    /// T-10: the charge stopped outside the adult test window.
    AdultStopOutOfWindow(u16),
    /// T-10: the child stop never fell before the charge stopped.
    ChildStopNotSeen,
    /// T-10: the test charge passed `test_runaway_reading` without stopping
    /// (shorted test resistor or FET, `CHG_TEST` stuck low): ended by the
    /// firmware.
    TestChargeDidNotStop,
    /// No stop / no event within the step's time limit.
    TimedOut,
    /// T-11: `CHILD_V_OK` fell outside its window (lag-corrected reading).
    ChildGateOutOfWindow(u16),
    /// T-11: `CHILD_V_OK` never fell before the adult stop.
    ChildGateNeverFell,
    /// The full charge did not stop inside the adult at-plan window.
    FullChargeOffTarget(u16),
    /// T-6: `OVP_TRIP` rose outside its window (lag-corrected reading).
    OvpTripOutOfWindow(u16),
    /// T-6: no trip up to the adult stop.
    OvpDidNotTrip,
    /// T-6: the holds did not all read released within 25 ms of the trip.
    OvpDidNotForce,
    /// T-6: the latch let go when `OVP_TEST` fell.
    OvpDidNotLatch,
    /// T-6: an `OVP_RST` edge did not clear it.
    OvpDidNotReset,
    /// Pass 4: the link to the supervisor was lost (or it reset) mid-test.
    LinkLost,
    /// Pass 4: the weekly full charge did not reach the adult stop in the
    /// charge time limit (reported as the self-test's charge timeout).
    ChargeTimeout,
    /// Pass 4: at the adult stop the two readings did not agree.
    ReadingsDisagree,
    /// FW5-3: before a charge, a charger stop read "at stop" with the
    /// main's reading below the child stop's lowest point.
    StopsReadAtStopBeforeCharge,
    /// FW5-4: a readback check inside a level test failed (RB-4 in T-10,
    /// RB-5 in the weekly full charge).
    Readback(crate::readback::ReadbackFailure),
}

/// Progress of a level test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelProgress {
    /// Still running.
    Running,
    /// Finished.
    Finished(Result<(), LevelFailure>),
}

/// A reading corrected for its lag by the rate measured over the last
/// [`RATE_SPAN`] readings (one per call, about 1 ms apart).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct RateMeter {
    ring: [(u32, u16); RATE_SPAN],
    n: usize,
    /// V per s.
    rate: f64,
}

/// Readings the rate is measured over.
const RATE_SPAN: usize = 20;

/// The judge's allowance for the reading's 1 V resolution and the rate
/// estimate, volts (firmware choice; part of `[sensors]
/// rounding_and_staleness`, whose staleness part a lag-corrected reading
/// does not have).
const JUDGE_ALLOWANCE_V: f64 = 2.0;

impl RateMeter {
    pub(crate) const fn new() -> Self {
        RateMeter {
            ring: [(0, 0); RATE_SPAN],
            n: 0,
            rate: 0.0,
        }
    }

    pub(crate) fn feed(&mut self, now: Millis, v: Volts) {
        let i = self.n % RATE_SPAN;
        if let Some(slot) = self.ring.get_mut(i) {
            *slot = (now.0, v.0);
        }
        self.n = self.n.saturating_add(1);
        if self.n > RATE_SPAN {
            let oldest = self
                .ring
                .get(self.n % RATE_SPAN)
                .copied()
                .unwrap_or((now.0, v.0));
            let dt = now.0.saturating_sub(oldest.0);
            if dt > 0 {
                self.rate = (f64::from(v.0) - f64::from(oldest.1)) * 1_000.0 / f64::from(dt);
            }
        }
    }

    /// `v` plus rate × lag, volts.
    pub(crate) fn corrected(&self, v: Volts, lag_ms: f64) -> f64 {
        f64::from(v.0) + self.rate.max(0.0) * lag_ms / 1_000.0
    }
}

/// A true-volt band widened by one sensor's error (D-28) and the 5 V of
/// rounding and staleness to a reading band.
fn reading_band(min: f64, max: f64) -> (f64, f64) {
    let pct = f::sensors::main_error_pct::MAX / 100.0;
    let abs = f::sensors::main_error_abs::MAX + f::sensors::rounding_and_staleness::MAX;
    (min * (1.0 - pct) - abs, max * (1.0 + pct) + abs)
}

pub(crate) fn inside(x: f64, (lo, hi): (f64, f64)) -> bool {
    (lo - JUDGE_ALLOWANCE_V..=hi + JUDGE_ALLOWANCE_V).contains(&x)
}

pub(crate) fn rounded(x: f64) -> u16 {
    aed_types::fig::volts(x).0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum T10State {
    Start,
    Charging(Millis),
    /// FW5-4 RB-4, first part: charger off at the T-10 stop (≈ 204 or
    /// 349 V), no permit, `DRY_RUN` low: the dry-run gate must pass.
    Rb4Before(Millis, Confirm),
    /// RB-4, second part: the supervisor's `DRY_RUN` pulse is asked for; the
    /// gate must read blocking during it.
    Rb4Pulse(Millis, Confirm),
    /// RB-4, third part: request withdrawn; the gate must pass again.
    Rb4After(Millis, Confirm),
    Done,
}

/// FW5-4 RB-4: the second part must see the gate blocking within this long
/// of asking, ms (the longest pulse the supervisor may give,
/// [`crate::readback::DRY_RUN_PULSE_MAX_MS`]: a pulse that has not shown in
/// that time has not happened, and any later one would be over-long).
const RB4_PULSE_WAIT_MS: u32 = crate::readback::DRY_RUN_PULSE_MAX_MS;

/// T-10, the daily charger ratio test (main controller). The caller holds
/// both discharge paths before it and empties the capacitor after it.
#[derive(Debug, Clone, Copy)]
pub struct ChargerRatioTest {
    state: T10State,
    child_position: bool,
    child_reading: Option<f64>,
    rate: RateMeter,
}

/// Longest a T-10 charge may take, ms (≈ 350 V at the slowest charger takes
/// well under 1 s).
const T10_TIME_LIMIT_MS: u32 = 3_000;

impl ChargerRatioTest {
    /// A T-10 run in the position the switch reports (`patient_mode_ceiling`
    /// selects which stop ends the charge).
    #[must_use]
    pub const fn new(position: PatientMode) -> Self {
        ChargerRatioTest {
            state: T10State::Start,
            child_position: matches!(position, PatientMode::Child),
            child_reading: None,
            rate: RateMeter {
                ring: [(0, 0); RATE_SPAN],
                n: 0,
                rate: 0.0,
            },
        }
    }

    /// True while the test charge runs.
    #[must_use]
    pub const fn is_charging(&self) -> bool {
        matches!(self.state, T10State::Start | T10State::Charging(_))
    }

    /// What T-10 asks of the supervisor now (FW5-5: the `DRY_RUN` pulse of
    /// RB-4).
    #[must_use]
    pub const fn test_request(&self) -> TestRequest {
        match self.state {
            T10State::Rb4Pulse(..) => TestRequest::DryRunPulse,
            _ => TestRequest::None,
        }
    }

    /// Stop now: charger off, `CHG_TEST` low (the caller empties).
    pub fn abort(&mut self, hw: &mut impl MainHardware) {
        let _ = self.finish(hw, Err(LevelFailure::TimedOut));
    }

    fn finish(&mut self, hw: &mut impl MainHardware, r: Result<(), LevelFailure>) -> LevelProgress {
        hw.set_charger(None);
        hw.set_charger_test(false);
        self.state = T10State::Done;
        LevelProgress::Finished(r)
    }

    /// RB-4: the lines, only while the capacitor is certainly above
    /// `LOWV_OK`'s level (otherwise `LOWV_OK` passes the gate whatever
    /// `DRY_RUN` does and the check means nothing).
    fn rb4_sample(hw: &mut impl MainHardware) -> Option<crate::hal::PermitGateReadback> {
        let v = hw.capacitor_voltage();
        (v.0 >= crate::readback::LOWV_CERTAINLY_LOW_ABOVE.0).then(|| hw.permit_gates())
    }

    /// One step (call every ms).
    pub fn step(&mut self, c: &Config, hw: &mut impl MainHardware) -> LevelProgress {
        let now = hw.now();
        let _ = c;
        match self.state {
            T10State::Start => {
                // FW5-3: checked before `CHG_TEST` moves the stops down.
                if c.stops_contradict_reading(hw.charger_stops(), hw.capacitor_voltage()) {
                    return self.finish(hw, Err(LevelFailure::StopsReadAtStopBeforeCharge));
                }
                hw.set_charger_test(true);
                hw.set_charger(Some(Volts(0)));
                self.state = T10State::Charging(now);
                LevelProgress::Running
            }
            T10State::Charging(since) => {
                let v = hw.capacitor_voltage();
                self.rate.feed(now, v);
                // FW5-9: the converter runs at ≥ 1,000 SPS, so the reading
                // lags by `main_reading_lag_calc` (4.5 ms); the 5 ms
                // requirement is a bound, not the lag to correct for.
                let lag = f::sensors::main_reading_lag_calc::MAX;
                let corr = self.rate.corrected(v, lag);
                if f64::from(v.0) > f::charger::stop::test_runaway_reading::NOM {
                    return self.finish(hw, Err(LevelFailure::TestChargeDidNotStop));
                }
                let stops = hw.charger_stops();
                if stops.child && self.child_reading.is_none() {
                    self.child_reading = Some(corr);
                }
                let ended = if self.child_position {
                    stops.child || stops.adult
                } else {
                    stops.adult
                };
                if ended {
                    let child = reading_band(
                        f::charger::stop::child_test::MIN,
                        f::charger::stop::child_test::MAX,
                    );
                    let adult = reading_band(
                        f::charger::stop::adult_test::MIN,
                        f::charger::stop::adult_test::MAX,
                    );
                    let r = match self.child_reading {
                        None => Err(LevelFailure::ChildStopNotSeen),
                        Some(x) if !inside(x, child) => {
                            Err(LevelFailure::ChildStopOutOfWindow(rounded(x)))
                        }
                        Some(_) if !self.child_position && !inside(corr, adult) => {
                            Err(LevelFailure::AdultStopOutOfWindow(rounded(corr)))
                        }
                        Some(_) => Ok(()),
                    };
                    if r.is_err() {
                        return self.finish(hw, r);
                    }
                    // FW5-4 RB-4 (§B14.6): with the capacitor at the T-10
                    // stop, the charger off and no permit.
                    hw.set_charger(None);
                    hw.set_charger_test(false);
                    self.state = T10State::Rb4Before(now, Confirm::new());
                    return LevelProgress::Running;
                }
                if now.since(since) > T10_TIME_LIMIT_MS {
                    return self.finish(hw, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            T10State::Rb4Before(since, mut confirm) => {
                let Some(g) = Self::rb4_sample(hw) else {
                    return self.finish(hw, Err(LevelFailure::TimedOut));
                };
                match confirm.feed(crate::readback::rb4_passes(
                    g,
                    ReadbackFailure::Rb4BlockingBeforePulse,
                )) {
                    Some(Ok(())) => self.state = T10State::Rb4Pulse(now, Confirm::new()),
                    Some(Err(e)) => return self.finish(hw, Err(LevelFailure::Readback(e))),
                    None if now.since(since) > RB4_PULSE_WAIT_MS => {
                        return self.finish(hw, Err(LevelFailure::TimedOut));
                    }
                    None => self.state = T10State::Rb4Before(since, confirm),
                }
                LevelProgress::Running
            }
            T10State::Rb4Pulse(since, mut confirm) => {
                let Some(g) = Self::rb4_sample(hw) else {
                    return self.finish(hw, Err(LevelFailure::TimedOut));
                };
                // Passing is expected until the pulse arrives: only the
                // blocking verdict is confirmed; no pulse in time fails.
                if confirm.feed(crate::readback::rb4_during_pulse(g)) == Some(Ok(())) {
                    self.state = T10State::Rb4After(now, Confirm::new());
                } else if now.since(since) > RB4_PULSE_WAIT_MS {
                    return self.finish(
                        hw,
                        Err(LevelFailure::Readback(
                            ReadbackFailure::Rb4PassesDuringPulse,
                        )),
                    );
                } else {
                    self.state = T10State::Rb4Pulse(since, confirm);
                }
                LevelProgress::Running
            }
            T10State::Rb4After(since, mut confirm) => {
                let Some(g) = Self::rb4_sample(hw) else {
                    return self.finish(hw, Err(LevelFailure::TimedOut));
                };
                let r = crate::readback::rb4_passes(g, ReadbackFailure::Rb4BlockingAfterPulse);
                if confirm.feed(r) == Some(Ok(())) {
                    return self.finish(hw, Ok(()));
                }
                // The pulse may still be running (≤ 50 ms from the ask); the
                // supervisor lowers it on the withdrawn request at its next
                // tick, and on a lost link within a heartbeat timeout.
                if now.since(since) > RB4_PULSE_WAIT_MS.saturating_add(c.heartbeat_timeout_ms) {
                    return self.finish(
                        hw,
                        Err(LevelFailure::Readback(
                            ReadbackFailure::Rb4BlockingAfterPulse,
                        )),
                    );
                }
                self.state = T10State::Rb4After(since, confirm);
                LevelProgress::Running
            }
            T10State::Done => LevelProgress::Finished(Err(LevelFailure::TimedOut)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WeeklyState {
    Start,
    Hold(Millis),
    ChargeUp(Millis),
    GateVerdict(Millis, Volts),
    /// FW5-4 RB-5: after `CHILD_V_OK` fell (T-11 passed), in ADULT, the
    /// child gate must still read passing.
    Rb5(Millis, Confirm),
    Release(Millis),
    Rehold(Millis),
    Arm(Millis),
    OvpCharge(Millis),
    Dump(Millis),
    Done,
}

/// The release in T-6 ends at this main reading (§B14.5: "re-hold at
/// ≈ 1,450 V; it settles near 1,400 V"). Firmware choice from that text;
/// §B14.5 does not say whose reading: the main's, since it is the main that
/// releases and re-holds its own path.
const T6_REHOLD_READING: u16 = 1_450;

/// The MAIN controller's half of the weekly level test (T-11 and T-6 inside
/// the weekly full-energy charge, design §B14.5), pass 4 (task 6). The
/// supervisor's half is in [`crate::supervisor::Supervisor`] (it drives
/// `OVP_TEST` / `OVP_RST`, reads `CHILD_V_OK` and judges both levels on its
/// own reading); the two meet only through the link: this half asks with
/// [`TestRequest::LevelWatch`] / [`TestRequest::OvpLevel`] and reads the
/// verdicts in [`SupervisorReport::level`]. The capacitor must start empty
/// with the switch in the ADULT position; the caller empties it afterwards
/// and on any failure.
#[derive(Debug, Clone, Copy)]
pub struct WeeklyLevelTest {
    state: WeeklyState,
    forced_at: Option<Millis>,
    tripped_seen_at: Option<Millis>,
}

impl Default for WeeklyLevelTest {
    fn default() -> Self {
        Self::new()
    }
}

impl WeeklyLevelTest {
    /// A new run.
    #[must_use]
    pub const fn new() -> Self {
        WeeklyLevelTest {
            state: WeeklyState::Start,
            forced_at: None,
            tripped_seen_at: None,
        }
    }

    /// What this half asks of the supervisor now (put it in every status
    /// message; send one at once when it changes).
    #[must_use]
    pub const fn test_request(&self) -> TestRequest {
        match self.state {
            WeeklyState::ChargeUp(_) | WeeklyState::GateVerdict(..) | WeeklyState::Rb5(..) => {
                TestRequest::LevelWatch
            }
            WeeklyState::Arm(_) | WeeklyState::OvpCharge(_) | WeeklyState::Dump(_) => {
                TestRequest::OvpLevel
            }
            _ => TestRequest::None,
        }
    }

    /// True while the charger is commanded on.
    #[must_use]
    pub const fn is_charging(&self) -> bool {
        matches!(
            self.state,
            WeeklyState::ChargeUp(_) | WeeklyState::OvpCharge(_)
        )
    }

    /// True while the capacitor is being emptied fast (the main's path
    /// released, or both forced by the latch): the supervisor then does not
    /// compare the two readings (bounded on its side).
    #[must_use]
    pub const fn emptying(&self) -> bool {
        matches!(
            self.state,
            WeeklyState::Release(_) | WeeklyState::Rehold(_) | WeeklyState::Dump(_)
        )
    }

    /// Stop now: charger off, the main's path released (the caller then
    /// waits for empty).
    pub fn abort(&mut self, main: &mut impl MainHardware) {
        main.set_charger(None);
        main.set_discharge_hold(false);
        self.state = WeeklyState::Done;
    }

    fn finish(
        &mut self,
        main: &mut impl MainHardware,
        r: Result<(), LevelFailure>,
    ) -> LevelProgress {
        main.set_charger(None);
        if r.is_err() {
            main.set_discharge_hold(false);
        }
        self.state = WeeklyState::Done;
        LevelProgress::Finished(r)
    }

    /// One step (call every ms). `link` is the latest supervisor report.
    #[allow(clippy::too_many_lines)]
    pub fn step(
        &mut self,
        c: &Config,
        main: &mut impl MainHardware,
        link: Option<LinkSnapshot>,
    ) -> LevelProgress {
        use crate::link::LevelReport as R;
        let now = main.now();
        let fresh = link.filter(|l| now.since(l.received_at) <= c.heartbeat_timeout_ms);
        let report_after = |t: Millis| fresh.filter(|l| l.received_at > t).map(|l| l.report);
        let limit = |since: Millis, ms: u32| now.since(since) > ms;
        let started = !matches!(self.state, WeeklyState::Start | WeeklyState::Hold(_));
        if started && fresh.is_none() && self.state != WeeklyState::Done {
            // Link lost (or the supervisor reset): stop and let go at once.
            return self.finish(main, Err(LevelFailure::LinkLost));
        }
        // A supervisor verdict of failure ends the run whatever the step.
        if let Some(R::GateFail(f) | R::OvpFail(f)) = fresh.map(|l| l.report.level) {
            if started {
                return self.finish(main, Err(f));
            }
        }
        match self.state {
            WeeklyState::Start => {
                main.set_charger(None);
                main.set_discharge_hold(true);
                self.state = WeeklyState::Hold(now);
                LevelProgress::Running
            }
            WeeklyState::Hold(since) => {
                if main.hold_readback().all_held() && fresh.is_some_and(|l| l.report.holding) {
                    // FW5-3: the stops before the full charge.
                    if c.stops_contradict_reading(main.charger_stops(), main.capacitor_voltage()) {
                        return self.finish(main, Err(LevelFailure::StopsReadAtStopBeforeCharge));
                    }
                    main.set_charger(Some(Volts(0)));
                    self.state = WeeklyState::ChargeUp(now);
                } else if limit(since, c.self_test_link_wait_ms) {
                    return self.finish(main, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            WeeklyState::ChargeUp(since) => {
                if main.charger_stops().adult {
                    main.set_charger(None);
                    let mv = main.capacitor_voltage();
                    if !c.charged_window_adult.contains(mv) {
                        return self.finish(main, Err(LevelFailure::FullChargeOffTarget(mv.0)));
                    }
                    self.state = WeeklyState::GateVerdict(now, mv);
                } else if limit(since, c.charge_time_limit_ms) {
                    return self.finish(main, Err(LevelFailure::ChargeTimeout));
                }
                LevelProgress::Running
            }
            WeeklyState::GateVerdict(since, mv) => {
                match report_after(since) {
                    Some(r) if r.level == R::GatePass => {
                        if !c.readings_agree(r.capacitor_voltage, mv) {
                            return self.finish(main, Err(LevelFailure::ReadingsDisagree));
                        }
                        self.state = WeeklyState::Rb5(now, Confirm::new());
                    }
                    _ if limit(since, c.self_test_link_wait_ms) => {
                        return self.finish(main, Err(LevelFailure::ChildGateNeverFell));
                    }
                    _ => {}
                }
                LevelProgress::Running
            }
            WeeklyState::Rb5(since, mut confirm) => {
                match confirm.feed(crate::readback::rb5(main.permit_gates())) {
                    Some(Ok(())) => {
                        // Release the main's path, as the F-7 one-path dump.
                        main.set_discharge_hold(false);
                        self.state = WeeklyState::Release(now);
                    }
                    Some(Err(e)) => return self.finish(main, Err(LevelFailure::Readback(e))),
                    None if limit(since, c.self_test_link_wait_ms) => {
                        return self.finish(main, Err(LevelFailure::TimedOut));
                    }
                    None => self.state = WeeklyState::Rb5(since, confirm),
                }
                LevelProgress::Running
            }
            WeeklyState::Release(since) => {
                if main.capacitor_voltage().0 <= T6_REHOLD_READING {
                    main.set_discharge_hold(true);
                    self.state = WeeklyState::Rehold(now);
                } else if limit(since, c.disarm_time_limit_ms) {
                    return self.finish(main, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            WeeklyState::Rehold(since) => {
                if now.since(since) >= c.hold_engage_wait_ms && main.hold_readback().all_held() {
                    self.state = WeeklyState::Arm(now);
                } else if limit(since, c.self_test_link_wait_ms) {
                    return self.finish(main, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            WeeklyState::Arm(since) => {
                if report_after(since).is_some_and(|r| r.level == R::OvpArmed) {
                    main.set_charger(Some(Volts(0)));
                    self.state = WeeklyState::OvpCharge(now);
                } else if limit(since, c.self_test_link_wait_ms) {
                    return self.finish(main, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            WeeklyState::OvpCharge(since) => {
                if main.hold_readback().none_held() {
                    // All four holds forced open by the latch (the hardware
                    // has also stopped the charger: `HOLD_OK` low).
                    main.set_charger(None);
                    self.forced_at.get_or_insert(now);
                }
                if report_after(since).is_some_and(|r| r.level == R::OvpTripped) {
                    self.tripped_seen_at.get_or_insert(now);
                }
                match (self.tripped_seen_at, self.forced_at) {
                    (Some(_), Some(_)) => self.state = WeeklyState::Dump(now),
                    (Some(t), None) if now.since(t) > c.hold_release_wait_ms => {
                        return self.finish(main, Err(LevelFailure::OvpDidNotForce));
                    }
                    (None, _) if main.charger_stops().adult => {
                        return self.finish(main, Err(LevelFailure::OvpDidNotTrip));
                    }
                    (None, _) if limit(since, c.charge_time_limit_ms) => {
                        return self.finish(main, Err(LevelFailure::OvpDidNotTrip));
                    }
                    _ => {}
                }
                LevelProgress::Running
            }
            WeeklyState::Dump(since) => {
                main.set_charger(None);
                let pass = report_after(since).is_some_and(|r| r.level == R::OvpPass);
                if pass
                    && c.reads_empty(main.capacitor_voltage())
                    && main.hold_readback().all_held()
                {
                    return self.finish(main, Ok(()));
                }
                if limit(since, c.disarm_time_limit_ms.saturating_mul(4)) {
                    return self.finish(main, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            WeeklyState::Done => LevelProgress::Finished(Err(LevelFailure::TimedOut)),
        }
    }
}
