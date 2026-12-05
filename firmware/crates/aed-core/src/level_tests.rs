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
//!   readings are empty.
//!
//! Readings lag the capacitor (`[sensors] main_reading_lag`,
//! `supervisor_reading_lag`): every level is judged on the reading plus the
//! measured rate × the lag. Every band comes from `aed_types::figures`.
//!
//! **Limit of this implementation:** [`WeeklyLevelTest`] drives both
//! controllers' hardware in one procedure. In the device the main runs the
//! charge and the supervisor judges its own reading and drives `OVP_TEST` /
//! `OVP_RST`; the link messages that split it are not designed yet.

use crate::config::Config;
use crate::hal::{MainHardware, SupervisorHardware};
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
#[derive(Debug, Clone, Copy, Default)]
struct RateMeter {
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
    fn feed(&mut self, now: Millis, v: Volts) {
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
    fn corrected(&self, v: Volts, lag_ms: f64) -> f64 {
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

fn inside(x: f64, (lo, hi): (f64, f64)) -> bool {
    (lo - JUDGE_ALLOWANCE_V..=hi + JUDGE_ALLOWANCE_V).contains(&x)
}

fn rounded(x: f64) -> u16 {
    aed_types::fig::volts(x).0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum T10State {
    Start,
    Charging(Millis),
    Done,
}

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

    fn finish(&mut self, hw: &mut impl MainHardware, r: Result<(), LevelFailure>) -> LevelProgress {
        hw.set_charger(None);
        hw.set_charger_test(false);
        self.state = T10State::Done;
        LevelProgress::Finished(r)
    }

    /// One step (call every ms).
    pub fn step(&mut self, c: &Config, hw: &mut impl MainHardware) -> LevelProgress {
        let now = hw.now();
        let _ = c;
        match self.state {
            T10State::Start => {
                hw.set_charger_test(true);
                hw.set_charger(Some(Volts(0)));
                self.state = T10State::Charging(now);
                LevelProgress::Running
            }
            T10State::Charging(since) => {
                let v = hw.capacitor_voltage();
                self.rate.feed(now, v);
                let lag = f::sensors::main_reading_lag::MAX;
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
                    return self.finish(hw, r);
                }
                if now.since(since) > T10_TIME_LIMIT_MS {
                    return self.finish(hw, Err(LevelFailure::TimedOut));
                }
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
    Release(Millis),
    Rehold(Millis),
    OvpCharge(Millis),
    Forced(Millis),
    Latched(Millis),
    Empty(Millis),
    ResetPulse(Millis),
    Check(Millis),
    Done,
}

/// The release in T-6 ends at this supervisor reading (§B14.5: "re-hold at
/// ≈ 1,450 V; it settles near 1,400 V"). Firmware choice from that text.
const T6_REHOLD_READING: u16 = 1_450;

/// T-11 and T-6 inside the weekly full-energy charge (both controllers; see
/// the module notes). The capacitor must start empty with the switch in the
/// ADULT position.
#[derive(Debug, Clone, Copy)]
pub struct WeeklyLevelTest {
    state: WeeklyState,
    gate_seen: bool,
    rate: RateMeter,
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
            gate_seen: false,
            rate: RateMeter {
                ring: [(0, 0); RATE_SPAN],
                n: 0,
                rate: 0.0,
            },
        }
    }

    fn finish(
        &mut self,
        main: &mut impl MainHardware,
        sup: &mut impl SupervisorHardware,
        r: Result<(), LevelFailure>,
    ) -> LevelProgress {
        main.set_charger(None);
        sup.set_ovp_test(false);
        sup.set_ovp_reset(false);
        self.state = WeeklyState::Done;
        LevelProgress::Finished(r)
    }

    /// One step (call every ms).
    #[allow(clippy::too_many_lines)]
    pub fn step(
        &mut self,
        c: &Config,
        main: &mut impl MainHardware,
        sup: &mut impl SupervisorHardware,
    ) -> LevelProgress {
        let now = main.now();
        let sv = sup.capacitor_voltage();
        self.rate.feed(now, sv);
        let sup_lag = f::sensors::supervisor_reading_lag::MAX;
        let corr = self.rate.corrected(sv, sup_lag);
        let limit = |since: Millis, ms: u32| now.since(since) > ms;
        match self.state {
            WeeklyState::Start => {
                main.set_discharge_hold(true);
                sup.set_discharge_hold(true);
                self.state = WeeklyState::Hold(now);
                LevelProgress::Running
            }
            WeeklyState::Hold(since) => {
                // Both paths held before the full charge.
                if main.hold_readback().all_held() {
                    main.set_charger(Some(Volts(0)));
                    self.state = WeeklyState::ChargeUp(now);
                } else if limit(since, c.hold_engage_wait_ms.saturating_mul(4)) {
                    return self.finish(main, sup, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            WeeklyState::ChargeUp(since) => {
                if !self.gate_seen && !sup.child_v_ok() {
                    // T-11: `CHILD_V_OK` fell.
                    self.gate_seen = true;
                    let band = (
                        f::limits::child_delivery_gate_t11_reading::MIN,
                        f::limits::child_delivery_gate_t11_reading::MAX,
                    );
                    if !inside(corr, band) {
                        return self.finish(
                            main,
                            sup,
                            Err(LevelFailure::ChildGateOutOfWindow(rounded(corr))),
                        );
                    }
                }
                if main.charger_stops().adult {
                    main.set_charger(None);
                    if !self.gate_seen {
                        return self.finish(main, sup, Err(LevelFailure::ChildGateNeverFell));
                    }
                    let mv = main.capacitor_voltage();
                    if !c.charged_window_adult.contains(mv) {
                        return self.finish(
                            main,
                            sup,
                            Err(LevelFailure::FullChargeOffTarget(mv.0)),
                        );
                    }
                    // Release one path (the main's), as the F-7 one-path dump.
                    main.set_discharge_hold(false);
                    self.state = WeeklyState::Release(now);
                } else if limit(since, c.charge_time_limit_ms) {
                    return self.finish(main, sup, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            WeeklyState::Release(since) => {
                if sv.0 <= T6_REHOLD_READING {
                    main.set_discharge_hold(true);
                    self.state = WeeklyState::Rehold(now);
                } else if limit(since, 5_000) {
                    return self.finish(main, sup, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            WeeklyState::Rehold(since) => {
                if now.since(since) >= c.hold_engage_wait_ms {
                    sup.set_ovp_test(true);
                    main.set_charger(Some(Volts(0)));
                    self.state = WeeklyState::OvpCharge(now);
                }
                LevelProgress::Running
            }
            WeeklyState::OvpCharge(since) => {
                if sup.ovp_tripped() {
                    main.set_charger(None);
                    let band = (f::limits::ovp_test_trip::MIN, f::limits::ovp_test_trip::MAX);
                    if !inside(corr, band) {
                        return self.finish(
                            main,
                            sup,
                            Err(LevelFailure::OvpTripOutOfWindow(rounded(corr))),
                        );
                    }
                    self.state = WeeklyState::Forced(now);
                } else if main.charger_stops().adult
                    || corr > f::limits::ovp_test_trip::MAX + 50.0
                    || limit(since, c.charge_time_limit_ms)
                {
                    return self.finish(main, sup, Err(LevelFailure::OvpDidNotTrip));
                }
                LevelProgress::Running
            }
            WeeklyState::Forced(since) => {
                if main.hold_readback().none_held() {
                    sup.set_ovp_test(false);
                    self.state = WeeklyState::Latched(now);
                } else if limit(since, c.hold_release_wait_ms) {
                    return self.finish(main, sup, Err(LevelFailure::OvpDidNotForce));
                }
                LevelProgress::Running
            }
            WeeklyState::Latched(since) => {
                if !sup.ovp_tripped() {
                    return self.finish(main, sup, Err(LevelFailure::OvpDidNotLatch));
                }
                if now.since(since) >= 5 {
                    self.state = WeeklyState::Empty(now);
                }
                LevelProgress::Running
            }
            WeeklyState::Empty(since) => {
                if c.reads_empty(sv) && c.reads_empty(main.capacitor_voltage()) {
                    sup.set_ovp_reset(true);
                    self.state = WeeklyState::ResetPulse(now);
                } else if limit(since, c.disarm_time_limit_ms.saturating_mul(3)) {
                    return self.finish(main, sup, Err(LevelFailure::TimedOut));
                }
                LevelProgress::Running
            }
            WeeklyState::ResetPulse(since) => {
                if now.since(since) >= crate::supervisor::OVP_RESET_PULSE_MS {
                    sup.set_ovp_reset(false);
                    self.state = WeeklyState::Check(now);
                }
                LevelProgress::Running
            }
            WeeklyState::Check(since) => {
                if now.since(since) < 2 {
                    return LevelProgress::Running;
                }
                let r = if sup.ovp_tripped() {
                    Err(LevelFailure::OvpDidNotReset)
                } else {
                    Ok(())
                };
                self.finish(main, sup, r)
            }
            WeeklyState::Done => LevelProgress::Finished(Err(LevelFailure::TimedOut)),
        }
    }
}
