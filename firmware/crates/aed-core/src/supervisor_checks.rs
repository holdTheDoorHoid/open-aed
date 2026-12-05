// SPDX-License-Identifier: GPL-3.0-or-later
//! The supervisor's OWN voltage predicates (change order FW-11 (a), review
//! S-6): "empty", "agree" and "at plan", written separately from
//! [`crate::Config::reads_empty`], [`crate::Config::readings_agree`] and
//! [`crate::Config::in_charge_window`] so that one mistake in the main
//! controller's arithmetic is not repeated in the controller that is meant
//! to catch it.
//!
//! Differences on purpose:
//!
//! * it works in whole **millivolts at its own divider tap** (what its
//!   converter reads), not in capacitor volts;
//! * its thresholds are its own: "empty" is its raw reading below **40 V**
//!   AND the main's report below **50 V** (the main's rule adds the sensor
//!   allowance to its own reading instead);
//! * "agree" uses 2 % of the higher reading + 24 V (the same tolerance the
//!   design names, written as one sum, not as twice one sensor's
//!   allowance);
//! * "at plan" uses the window figures directly (system-figures.toml
//!   `[windows.*]`), converted to the tap.
//!
//! Only the conversion from the tap to capacitor volts uses the divider
//! ratio (`[sensors] supervisor_ratio`).

use aed_types::figures as f;
use aed_types::Volts;

/// The supervisor's divider ratio as a fraction (numerator / denominator),
/// from `[sensors] supervisor_ratio` (1,001.0).
const RATIO_X1000: u64 = (f::sensors::supervisor_ratio::NOM * 1_000.0) as u64;

/// Capacitor volts to millivolts at the supervisor's tap (rounded down).
#[must_use]
pub fn tap_mv(v: Volts) -> u32 {
    let mv = u64::from(v.0) * 1_000_000 / RATIO_X1000;
    u32::try_from(mv).unwrap_or(u32::MAX)
}

/// Its own "empty" threshold at the tap: 40 V of capacitor voltage.
const EMPTY_OWN_V: u16 = 40;
/// The main's report must also be below this, volts.
const EMPTY_MAIN_V: u16 = 50;

/// FW-11 (a): the capacitor is empty for the supervisor when its own raw
/// reading is below 40 V and the main's last report is below 50 V.
#[must_use]
pub fn empty(own_tap_mv: u32, main_report: Volts) -> bool {
    own_tap_mv < tap_mv(Volts(EMPTY_OWN_V)) && main_report.0 < EMPTY_MAIN_V
}

/// FW-11 (a): the two readings agree within 2 % of the higher plus 24 V
/// (computed at the tap).
#[must_use]
pub fn agree(own_tap_mv: u32, main_report: Volts) -> bool {
    let main_mv = tap_mv(main_report);
    let hi = own_tap_mv.max(main_mv);
    let lo = own_tap_mv.min(main_mv);
    let budget = hi / 50 + tap_mv(Volts(24));
    hi - lo <= budget
}

/// FW-11 (a): the own reading is inside the charge window for a planned
/// voltage (adult `[windows.adult]`, child `[windows.child]`; any other
/// plan: never).
#[must_use]
pub fn at_plan(own_tap_mv: u32, plan: Volts) -> bool {
    let window = |centre: f64, half: f64| {
        let lo = tap_mv(Volts((centre - half) as u16));
        let hi = tap_mv(Volts((centre + half) as u16));
        (lo, hi)
    };
    let adult = window(
        f::windows::adult::at_plan_centre_reading::NOM,
        f::windows::adult::at_plan_halfwidth_reading::NOM,
    );
    let child = window(
        f::windows::child::at_plan_centre_reading::NOM,
        f::windows::child::at_plan_halfwidth_reading::NOM,
    );
    let plan_mv = tap_mv(plan);
    let inside = |(lo, hi): (u32, u32), x: u32| (lo..=hi).contains(&x);
    if inside(adult, plan_mv) {
        inside(adult, own_tap_mv)
    } else if inside(child, plan_mv) {
        inside(child, own_tap_mv)
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tap_conversion_uses_the_supervisor_ratio() {
        // 2,002 V at 1:1,001 is 2,000 mV at the tap.
        assert_eq!(tap_mv(Volts(2_002)), 2_000);
        assert_eq!(tap_mv(Volts(0)), 0);
    }

    #[test]
    fn empty_needs_both_its_own_40_v_and_the_mains_50_v() {
        assert!(empty(tap_mv(Volts(39)), Volts(49)));
        assert!(!empty(tap_mv(Volts(40)), Volts(10)));
        assert!(!empty(tap_mv(Volts(0)), Volts(50)));
        // A dead supervisor sensor (0 mV) does not make a charged capacitor
        // "empty" while the main reports it charged.
        assert!(!empty(0, Volts(1_950)));
    }

    #[test]
    fn agreement_covers_the_in_spec_difference_and_rejects_a_dead_sensor() {
        // Two in-spec sensors at opposite edges at the top of the adult stop
        // band (1,993.5 V): 1,993.5 × 1.01 + 7 and × 0.99 − 7: 53.9 V apart.
        let own = tap_mv(Volts(2_020));
        assert!(agree(own, Volts(1_967)));
        // 64 V apart at about 2,000 V: just inside 2 % + 24 V (64 V).
        assert!(agree(tap_mv(Volts(2_020)), Volts(1_957)));
        assert!(!agree(tap_mv(Volts(2_020)), Volts(1_940)));
        assert!(!agree(0, Volts(400)));
    }

    #[test]
    fn at_plan_uses_each_modes_window_and_refuses_an_unknown_plan() {
        assert!(at_plan(tap_mv(Volts(1_953)), Volts(1_950)));
        assert!(at_plan(tap_mv(Volts(1_882)), Volts(1_950)));
        assert!(!at_plan(tap_mv(Volts(1_870)), Volts(1_950)));
        assert!(!at_plan(tap_mv(Volts(2_030)), Volts(1_950)));
        assert!(at_plan(tap_mv(Volts(1_139)), Volts(1_150)));
        assert!(!at_plan(tap_mv(Volts(1_200)), Volts(1_150)));
        // A child charge at the adult stop is never "at plan" for a child.
        assert!(!at_plan(tap_mv(Volts(1_973)), Volts(1_150)));
        assert!(!at_plan(tap_mv(Volts(400)), Volts(400)));
    }
}
