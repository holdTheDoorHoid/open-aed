// SPDX-License-Identifier: GPL-3.0-or-later
//! FW5-4 (design revision 0.5, K-2, D-74): the readback checks RB-1, RB-2,
//! RB-4, RB-5 and RB-6 of `docs/HARDWARE_DESIGN.md` §B14.6 on the three
//! inputs of FW5-2 ([`PermitGateReadback`]).
//!
//! **Why.** Sheet 09's two permit gates (`CHILD_OK`, the child delivery gate;
//! `DRY_OK`, the dry-run gate) sit in the real permit's path. Before rev 0.5
//! a gate stuck "blocking" was found only when a rescue shock silently did
//! not happen, and a gate stuck "passing" was never found. The main
//! controller now reads both gates (through U944) and `LOWV_OK`, and checks
//! them at the moments §B14.6 names:
//!
//! | Check | When | Must see |
//! |---|---|---|
//! | RB-1 | switch-on, capacitor empty, 5V0_SYS up | both gates pass, `LOWV_OK` high |
//! | RB-2 | every charge, once the reading is above `LOWV_OK`'s certain-low level; again when emptied below its certain-high level | `LOWV_OK` low, then high |
//! | RB-4 | daily, in the T-10 charge above that level, no permit: `DRY_RUN` low, a ≤ 50 ms `DRY_RUN` pulse from the supervisor, low again | dry-run gate passes, blocks, passes |
//! | RB-5 | weekly full charge in ADULT, after `CHILD_V_OK` fell | child gate still passes |
//! | RB-6 | before every rescue `SHOCK_REQ` | dry-run gate passes; child gate passes (in CHILD: below the child ceiling) |
//!
//! Every failure is "not ready" (periodic tests) or "fault, give CPR" (a
//! rescue), like the other gate faults. The pure checks are here; the
//! moments are in [`crate::selftest`] (RB-1), [`crate::level_tests`] (RB-4,
//! RB-5), [`crate::rescue`] (RB-6) and [`GateMonitor`] (RB-2, run by the
//! rescue and by the periodic test run).
//!
//! SIMULATION ONLY: checked against the plant's logic model of sheet 09
//! (`aed-sim`), which follows WP-D's SIM-D2; nothing has been built.

use crate::hal::PermitGateReadback;
use aed_types::figures as f;
use aed_types::{Millis, PatientMode, Volts};

/// Consecutive samples (one per tick, ≈ 1 ms) a readback verdict needs
/// (`[sensors] main_confirm_samples`, 3: the same confirmation the main
/// uses for its own voltage reading; a firmware choice for digital lines).
pub const CONFIRM_SAMPLES: u8 = f::sensors::main_confirm_samples::NOM as u8;

const fn ceil_v(x: f64) -> u16 {
    let w = x as u16;
    if (w as f64) < x {
        w + 1
    } else {
        w
    }
}

const fn floor_v(x: f64) -> u16 {
    x as u16
}

/// RB-2 / RB-4: at or above this main reading `LOWV_OK` is certainly low,
/// V. §B14.6: `lowv_ok` max × (1 + `main_error_pct`) + `main_error_abs`
/// (57 × 1.01 + 7 = 64.6 V, "≈ 65 V"), plus the reading's allowed peak noise
/// (`[sensors] main_reading_noise_allowed`, 3 V), rounded up: 68 V.
pub const LOWV_CERTAINLY_LOW_ABOVE: Volts = Volts(ceil_v(
    f::limits::lowv_ok::MAX * (1.0 + f::sensors::main_error_pct::MAX / 100.0)
        + f::sensors::main_error_abs::MAX
        + f::sensors::main_reading_noise_allowed::MAX,
));

/// RB-1 / RB-2: at or below this main reading `LOWV_OK` is certainly high,
/// V. §B14.6: `lowv_ok` min × (1 − `main_error_pct`) − `main_error_abs`
/// (50.4 × 0.99 − 7 = 42.9 V, "≈ 43 V"), less the allowed noise (3 V),
/// rounded down: 39 V.
pub const LOWV_CERTAINLY_HIGH_BELOW: Volts = Volts(floor_v(
    f::limits::lowv_ok::MIN * (1.0 - f::sensors::main_error_pct::MAX / 100.0)
        - f::sensors::main_error_abs::MAX
        - f::sensors::main_reading_noise_allowed::MAX,
));

/// RB-6 in CHILD: below this main reading the child gate (`CHILD_V_OK`,
/// `[limits] child_delivery_gate` min 1,235.0 V true) certainly passes,
/// V: 1,235 × 0.99 − 7 − 3 V of noise, rounded down. A child charge never
/// comes near it (the child over-voltage limit is 1,205 V reading).
pub const CHILD_GATE_CERTAINLY_PASSES_BELOW: Volts = Volts(floor_v(
    f::limits::child_delivery_gate::MIN * (1.0 - f::sensors::main_error_pct::MAX / 100.0)
        - f::sensors::main_error_abs::MAX
        - f::sensors::main_reading_noise_allowed::MAX,
));

/// RB-4 / FW5-5: the longest `DRY_RUN` pulse the supervisor may give, ms
/// (§B14.6 and rev5-changes FW5-4/FW5-5: "≤ 50 ms"). From the table since
/// figures issue 6 (figure request R5-6, review 4 N-5, K-48): `[timing.
/// powerup] dry_run_pulse_max` max (50 ms), rounded down.
pub const DRY_RUN_PULSE_MAX_MS: u32 = f::timing::powerup::dry_run_pulse_max::MAX as u32;

/// FW5-5: the `DRY_RUN` pulse the supervisor gives for RB-4, ms (firmware
/// choice: under [`DRY_RUN_PULSE_MAX_MS`] by one 10 ms margin for the
/// supervisor's tick and the link).
pub const DRY_RUN_PULSE_MS: u32 = 40;

/// Which check of §B14.6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadbackCheck {
    /// Switch-on.
    Rb1,
    /// `LOWV_OK` in every charge.
    Rb2,
    /// The dry-run gate in the daily T-10 charge.
    Rb4,
    /// The child gate in the weekly full charge.
    Rb5,
    /// Before every rescue shock request.
    Rb6,
}

/// What a readback check found. Every one is a fault: "not ready" in a
/// periodic test, "fault, give CPR" in a rescue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadbackFailure {
    /// RB-1: at switch-on with the capacitor empty the three lines did not
    /// read (passing, passing, high); as read.
    Rb1(PermitGateReadback),
    /// RB-2: `LOWV_OK` read high with the main's reading above
    /// [`LOWV_CERTAINLY_LOW_ABOVE`] (`LOWV_OK` stuck high: the S-6 guard
    /// on the dry run is lost).
    Rb2LowvHighWhenCharged,
    /// RB-2: after a charge, `LOWV_OK` read low with the reading below
    /// [`LOWV_CERTAINLY_HIGH_BELOW`] (stuck low).
    Rb2LowvLowWhenEmptied,
    /// RB-4, first part: with `DRY_RUN` low the dry-run gate read blocking
    /// (U941 or U942 output stuck low: no rescue shock ever).
    Rb4BlockingBeforePulse,
    /// RB-4, second part: during the supervisor's `DRY_RUN` pulse with the
    /// capacitor charged the gate still read passing (the dry-run gate is
    /// absent: U941/U942 stuck high, `LOWV_OK` stuck high at 09, `DRY_RUN`
    /// not reaching 09, U944 2Y stuck low).
    Rb4PassesDuringPulse,
    /// RB-4, third part: after the pulse the gate did not read passing again.
    Rb4BlockingAfterPulse,
    /// RB-5: after `CHILD_V_OK` fell in the ADULT weekly charge the child
    /// gate read blocking (`MC_ADULT` stuck low: no adult shock ever).
    Rb5ChildBlocking,
    /// RB-6: before a rescue shock request a gate read blocking; as read.
    Rb6(PermitGateReadback),
}

impl ReadbackFailure {
    /// The check that found it.
    #[must_use]
    pub const fn check(self) -> ReadbackCheck {
        match self {
            ReadbackFailure::Rb1(_) => ReadbackCheck::Rb1,
            ReadbackFailure::Rb2LowvHighWhenCharged | ReadbackFailure::Rb2LowvLowWhenEmptied => {
                ReadbackCheck::Rb2
            }
            ReadbackFailure::Rb4BlockingBeforePulse
            | ReadbackFailure::Rb4PassesDuringPulse
            | ReadbackFailure::Rb4BlockingAfterPulse => ReadbackCheck::Rb4,
            ReadbackFailure::Rb5ChildBlocking => ReadbackCheck::Rb5,
            ReadbackFailure::Rb6(_) => ReadbackCheck::Rb6,
        }
    }
}

/// RB-1 on one (confirmed) sample: switch-on, capacitor empty (reading at
/// or below [`LOWV_CERTAINLY_HIGH_BELOW`]), 5V0_SYS up, either position.
///
/// # Errors
/// [`ReadbackFailure::Rb1`] unless both gates pass and `LOWV_OK` is high.
pub const fn rb1(g: PermitGateReadback) -> Result<(), ReadbackFailure> {
    if g.child_passes() && g.dry_passes() && g.lowv_ok {
        Ok(())
    } else {
        Err(ReadbackFailure::Rb1(g))
    }
}

/// RB-2 with the main's reading at or above [`LOWV_CERTAINLY_LOW_ABOVE`].
///
/// # Errors
/// [`ReadbackFailure::Rb2LowvHighWhenCharged`] if `LOWV_OK` reads high.
pub const fn rb2_charged(g: PermitGateReadback) -> Result<(), ReadbackFailure> {
    if g.lowv_ok {
        Err(ReadbackFailure::Rb2LowvHighWhenCharged)
    } else {
        Ok(())
    }
}

/// RB-2 after a charge, with the reading at or below
/// [`LOWV_CERTAINLY_HIGH_BELOW`].
///
/// # Errors
/// [`ReadbackFailure::Rb2LowvLowWhenEmptied`] if `LOWV_OK` reads low.
pub const fn rb2_emptied(g: PermitGateReadback) -> Result<(), ReadbackFailure> {
    if g.lowv_ok {
        Ok(())
    } else {
        Err(ReadbackFailure::Rb2LowvLowWhenEmptied)
    }
}

/// RB-4, first and third parts (`DRY_RUN` low, capacitor charged).
///
/// # Errors
/// `failure` if the dry-run gate reads blocking.
pub const fn rb4_passes(
    g: PermitGateReadback,
    failure: ReadbackFailure,
) -> Result<(), ReadbackFailure> {
    if g.dry_passes() {
        Ok(())
    } else {
        Err(failure)
    }
}

/// RB-4, second part (`DRY_RUN` pulse high, capacitor charged).
///
/// # Errors
/// [`ReadbackFailure::Rb4PassesDuringPulse`] if the gate reads passing.
pub const fn rb4_during_pulse(g: PermitGateReadback) -> Result<(), ReadbackFailure> {
    if g.dry_passes() {
        Err(ReadbackFailure::Rb4PassesDuringPulse)
    } else {
        Ok(())
    }
}

/// RB-5 (ADULT, weekly charge, after `CHILD_V_OK` fell).
///
/// # Errors
/// [`ReadbackFailure::Rb5ChildBlocking`] if the child gate reads blocking.
pub const fn rb5(g: PermitGateReadback) -> Result<(), ReadbackFailure> {
    if g.child_passes() {
        Ok(())
    } else {
        Err(ReadbackFailure::Rb5ChildBlocking)
    }
}

/// RB-6, before a rescue `SHOCK_REQ`: the dry-run gate must pass; in ADULT
/// the child gate too; in CHILD the child gate too while the main's reading
/// is below [`CHILD_GATE_CERTAINLY_PASSES_BELOW`].
///
/// # Errors
/// [`ReadbackFailure::Rb6`] with the lines as read.
pub fn rb6(
    g: PermitGateReadback,
    mode: PatientMode,
    reading: Volts,
) -> Result<(), ReadbackFailure> {
    let child_expected = match mode {
        PatientMode::Adult => true,
        PatientMode::Child => reading.0 < CHILD_GATE_CERTAINLY_PASSES_BELOW.0,
    };
    if g.dry_passes() && (!child_expected || g.child_passes()) {
        Ok(())
    } else {
        Err(ReadbackFailure::Rb6(g))
    }
}

/// The main's watch over the three readback lines, sampled every tick by
/// the rescue and by the periodic test run:
///
/// * **5V0_SYS good (FW5-3).** The first sample in which `DRY_OK_RB_N`
///   reads low: only U944, on 5V0_SYS, can pull it low. `CHG_RUN` is then
///   allowed [`crate::config::MAIN_CHG_RUN_DELAY_MS`] later. A dead U944 or
///   an absent rail never allows a charge (and RB-1 reports it).
/// * **RB-2**, on every sample: see [`rb2_charged`] / [`rb2_emptied`].
/// * The last [`CONFIRM_SAMPLES`] samples, for the checks that need a
///   confirmed reading ([`GateMonitor::confirmed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateMonitor {
    rail_good_at: Option<Millis>,
    last: Option<PermitGateReadback>,
    same: u8,
    /// RB-2: a charge has taken the reading above the certain-low level and
    /// the "high again" half is still due.
    charged: bool,
    rb2_count: u8,
    failure: Option<ReadbackFailure>,
}

impl Default for GateMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl GateMonitor {
    /// A monitor that has seen nothing.
    #[must_use]
    pub const fn new() -> Self {
        GateMonitor {
            rail_good_at: None,
            last: None,
            same: 0,
            charged: false,
            rb2_count: 0,
            failure: None,
        }
    }

    /// One sample: the three lines and the main's reading now.
    pub fn observe(&mut self, g: PermitGateReadback, reading: Volts, now: Millis) {
        if self.rail_good_at.is_none() && g.dry_passes() {
            self.rail_good_at = Some(now);
        }
        if self.last == Some(g) {
            self.same = self.same.saturating_add(1);
        } else {
            self.last = Some(g);
            self.same = 1;
        }
        if self.failure.is_some() {
            return;
        }
        let verdict = if reading.0 >= LOWV_CERTAINLY_LOW_ABOVE.0 {
            let r = rb2_charged(g);
            if r.is_ok() {
                self.charged = true;
            }
            Some(r)
        } else if reading.0 <= LOWV_CERTAINLY_HIGH_BELOW.0 && self.charged {
            let r = rb2_emptied(g);
            if r.is_ok() {
                self.charged = false;
            }
            Some(r)
        } else {
            None
        };
        match verdict {
            Some(Err(e)) => {
                self.rb2_count = self.rb2_count.saturating_add(1);
                if self.rb2_count >= CONFIRM_SAMPLES {
                    self.failure = Some(e);
                }
            }
            _ => self.rb2_count = 0,
        }
    }

    /// 5V0_SYS has been seen good (see the type's documentation).
    #[must_use]
    pub const fn rail_good(&self) -> bool {
        self.rail_good_at.is_some()
    }

    /// FW5-3: `CHG_RUN` may be raised now (at least
    /// [`crate::config::MAIN_CHG_RUN_DELAY_MS`] after 5V0_SYS was seen good).
    #[must_use]
    pub fn chg_run_allowed(&self, now: Millis) -> bool {
        self.rail_good_at
            .is_some_and(|t| now.since(t) >= crate::config::MAIN_CHG_RUN_DELAY_MS)
    }

    /// RB-2's verdict, once it has failed (it stays failed).
    #[must_use]
    pub const fn failure(&self) -> Option<ReadbackFailure> {
        self.failure
    }

    /// The lines if the last [`CONFIRM_SAMPLES`] samples all read the same.
    #[must_use]
    pub fn confirmed(&self) -> Option<PermitGateReadback> {
        self.last.filter(|_| self.same >= CONFIRM_SAMPLES)
    }

    /// The last sample.
    #[must_use]
    pub const fn last(&self) -> Option<PermitGateReadback> {
        self.last
    }
}

/// Counts consecutive samples of one condition (for RB-1, RB-4 and RB-5,
/// which run inside their own procedures).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Confirm {
    ok: u8,
    bad: u8,
}

impl Confirm {
    /// Nothing counted.
    #[must_use]
    pub const fn new() -> Self {
        Confirm { ok: 0, bad: 0 }
    }

    /// Feed one verdict; `Some(result)` once [`CONFIRM_SAMPLES`] in a row
    /// agree.
    pub fn feed(&mut self, r: Result<(), ReadbackFailure>) -> Option<Result<(), ReadbackFailure>> {
        match r {
            Ok(()) => {
                self.bad = 0;
                self.ok = self.ok.saturating_add(1);
                (self.ok >= CONFIRM_SAMPLES).then_some(Ok(()))
            }
            Err(e) => {
                self.ok = 0;
                self.bad = self.bad.saturating_add(1);
                (self.bad >= CONFIRM_SAMPLES).then_some(Err(e))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn g(child_ok_rb_n: bool, dry_ok_rb_n: bool, lowv_ok: bool) -> PermitGateReadback {
        PermitGateReadback {
            child_ok_rb_n,
            dry_ok_rb_n,
            lowv_ok,
        }
    }

    #[test]
    fn the_lowv_levels_are_the_designs_65_and_43_v_widened_by_the_noise() {
        // §B14.6: ≈ 65 V and ≈ 43 V reading; the noise allowance moves them
        // 3 V outwards.
        assert_eq!(LOWV_CERTAINLY_LOW_ABOVE, Volts(68));
        assert_eq!(LOWV_CERTAINLY_HIGH_BELOW, Volts(39));
        assert_eq!(CHILD_GATE_CERTAINLY_PASSES_BELOW, Volts(1_212));
        const { assert!(DRY_RUN_PULSE_MS <= DRY_RUN_PULSE_MAX_MS) };
    }

    #[test]
    fn rb2_needs_low_above_then_high_below_and_confirms() {
        let mut m = GateMonitor::new();
        let mut t = 0;
        let mut feed = |m: &mut GateMonitor, gl: PermitGateReadback, v: u16| {
            t += 1;
            m.observe(gl, Volts(v), Millis(t));
        };
        feed(&mut m, g(false, false, true), 0);
        assert!(m.rail_good());
        // Charged, LOWV_OK low: fine.
        for _ in 0..5 {
            feed(&mut m, g(false, false, false), 400);
        }
        // Emptied but LOWV_OK stays low: two samples are not yet a fault.
        feed(&mut m, g(false, false, false), 10);
        feed(&mut m, g(false, false, false), 10);
        assert_eq!(m.failure(), None);
        feed(&mut m, g(false, false, false), 10);
        assert_eq!(m.failure(), Some(ReadbackFailure::Rb2LowvLowWhenEmptied));

        let mut m = GateMonitor::new();
        for _ in 0..3 {
            feed(&mut m, g(false, false, true), 400);
        }
        assert_eq!(m.failure(), Some(ReadbackFailure::Rb2LowvHighWhenCharged));
    }

    #[test]
    fn a_dead_readback_never_lets_the_charger_run() {
        let mut m = GateMonitor::new();
        for t in 0..100 {
            m.observe(g(true, true, true), Volts(0), Millis(t));
        }
        assert!(!m.rail_good());
        assert!(!m.chg_run_allowed(Millis(100)));
    }

    #[test]
    fn rb6_in_child_ignores_the_child_gate_above_the_ceiling_only() {
        let blocking_child = g(true, false, false);
        assert!(rb6(blocking_child, PatientMode::Child, Volts(1_151)).is_err());
        assert!(rb6(blocking_child, PatientMode::Child, Volts(1_250)).is_ok());
        assert!(rb6(blocking_child, PatientMode::Adult, Volts(1_950)).is_err());
        assert!(rb6(g(false, true, false), PatientMode::Adult, Volts(1_950)).is_err());
        assert!(rb6(g(false, false, false), PatientMode::Adult, Volts(1_950)).is_ok());
    }
}
