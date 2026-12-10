// SPDX-License-Identifier: GPL-3.0-or-later
//! Owner decision Q-65, option (b) (9 December 2026; design gap K-40,
//! fourth review U-3): the weekly full check needs the adult/child switch in
//! ADULT. A device stored in CHILD puts the weekly check off (not a fault),
//! stays ready on its daily checks and asks for the switch to be set to
//! adult; 14 days after the weekly check was due it shows "not ready"
//! (weekly check overdue: service needed); setting the switch to adult runs
//! it, and a pass clears everything.
//!
//! SIMULATION ONLY: weeks of standby on the simulated device (`aed-sim`
//! plant, real `aed_core::Standby`, `PeriodicTestRun` and `Supervisor`).
//! Says nothing about a real device.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    missing_docs
)]

use aed_core::readiness::Reason;
use aed_core::schedule::Deferral;
use aed_core::{NotReadyReason, PeriodicTest, Readiness};
use aed_sim::standby::{run, Change, StandbyResult, StandbyScenario, DAY_S};
use aed_types::PatientMode;

const HOUR: u32 = 3_600;
/// The first weekly check runs at 0 s (the first wake), so the next is due
/// at day 7.
const WEEKLY_DUE: u32 = 7 * DAY_S;
/// 14 days (Q-65) after it was due.
const LIMIT: u32 = WEEKLY_DUE + 14 * DAY_S;

/// The switch moves to CHILD on day 1 and, if `adult_at` is given, back to
/// ADULT then.
fn stored_in_child(days: u32, adult_at: Option<u32>) -> StandbyResult {
    let mut s = StandbyScenario::quiet(days);
    s.changes.push((DAY_S, Change::Switch(PatientMode::Child)));
    if let Some(t) = adult_at {
        s.changes.push((t, Change::Switch(PatientMode::Adult)));
    }
    let r = run(&s).unwrap();
    assert!(r.violations.is_empty(), "{:?}", r.violations);
    r
}

fn weekly_runs(r: &StandbyResult) -> Vec<u32> {
    r.tests
        .iter()
        .filter(|t| t.test == PeriodicTest::Full)
        .map(|t| t.at_s)
        .collect()
}

#[test]
fn in_child_the_weekly_check_is_put_off_and_the_device_stays_ready_with_the_prompt() {
    let r = stored_in_child(12, None);
    assert_eq!(weekly_runs(&r), vec![0], "no weekly check in CHILD");
    assert_eq!(r.counters.full_failed, 0, "putting it off is not a fault");
    assert_eq!(r.counters.full_energy_cycles, 1, "no wasted full charges");
    // Every wake from the weekly due time on: put off for CHILD, ready,
    // with the prompt.
    let after: Vec<_> = r
        .decisions
        .iter()
        .filter(|(t, _)| *t >= WEEKLY_DUE)
        .collect();
    assert!(!after.is_empty());
    for (t, d) in after {
        assert_eq!(
            d.tests.deferred,
            Some((PeriodicTest::Full, Deferral::SwitchInChild)),
            "at {t} s"
        );
        assert!(d.readiness.is_ready(), "at {t} s: {:?}", d.readiness);
        assert!(
            d.readiness
                .reasons
                .contains(Reason::WeeklyCheckNeedsAdultSwitch),
            "at {t} s"
        );
    }
    // Before the weekly check fell due there was no prompt.
    let before = r.decision_at(WEEKLY_DUE - 1).unwrap();
    assert!(!before
        .readiness
        .reasons
        .contains(Reason::WeeklyCheckNeedsAdultSwitch));
    assert_eq!(r.readiness_at(12 * DAY_S - 1), Some(Readiness::Ready));
}

#[test]
fn in_child_the_daily_checks_still_run_and_pass() {
    let r = stored_in_child(12, None);
    let daily: Vec<_> = r
        .tests
        .iter()
        .filter(|t| t.test == PeriodicTest::Daily)
        .collect();
    assert_eq!(daily.len(), 11, "one a day, days 1 to 11");
    assert!(daily.iter().all(|t| t.outcome.result.is_ok()));
    assert_eq!(r.counters.missed_daily, 0);
}

#[test]
fn setting_the_switch_to_adult_runs_the_weekly_check_and_clears_the_prompt() {
    let adult_at = 10 * DAY_S + 5 * HOUR;
    let r = stored_in_child(14, Some(adult_at));
    let weekly = weekly_runs(&r);
    assert_eq!(weekly, vec![0, adult_at], "runs at the first wake in ADULT");
    let run = r.tests.iter().find(|t| t.at_s == adult_at).unwrap();
    assert!(run.outcome.result.is_ok(), "{:?}", run.outcome.result);
    let d = r.decision_at(adult_at + 1).unwrap();
    assert!(!d
        .readiness
        .reasons
        .contains(Reason::WeeklyCheckNeedsAdultSwitch));
    assert_eq!(r.readiness_at(adult_at), Some(Readiness::Ready));
    assert_eq!(r.counters.full_passed, 2);
    // The next one stays on the weekly grid (the schedule counts from when
    // a test was due, not when it ran, unless it ran a whole week late).
    assert_eq!(r.schedule.full_due_s(), 2 * WEEKLY_DUE);
}

#[test]
fn fourteen_days_in_child_after_the_weekly_check_was_due_gives_service_needed() {
    let r = stored_in_child(23, None);
    // Just under the limit: still ready (every wake up to and at it, after
    // the first one, which is before any test has run).
    for (t, d) in r.decisions.iter().filter(|(t, _)| *t > 0 && *t <= LIMIT) {
        assert!(d.readiness.is_ready(), "at {t} s: {:?}", d.readiness);
    }
    let last_ready = r
        .decisions
        .iter()
        .filter(|(t, _)| *t <= LIMIT)
        .map(|(t, _)| *t)
        .max()
        .unwrap();
    assert!(
        LIMIT - last_ready <= HOUR,
        "a wake within the hour before the limit"
    );
    // Past it: not ready, weekly check overdue, prompt still shown.
    let (t, d) = r
        .decisions
        .iter()
        .find(|(t, _)| *t > LIMIT)
        .copied()
        .unwrap();
    assert!(t - LIMIT <= HOUR, "seen within the hour");
    assert!(!d.readiness.is_ready());
    assert!(d.readiness.reasons.contains(Reason::SelfTestOverdue));
    assert!(d
        .readiness
        .reasons
        .contains(Reason::WeeklyCheckNeedsAdultSwitch));
    assert_eq!(
        r.readiness_at(23 * DAY_S - 1),
        Some(Readiness::NotReady(NotReadyReason::Overdue(
            PeriodicTest::Full
        )))
    );
    assert_eq!(r.counters.missed_full, 1);
    assert_eq!(r.counters.full_failed, 0);
}

#[test]
fn a_pass_after_service_needed_clears_it() {
    let adult_at = 23 * DAY_S;
    let r = stored_in_child(25, Some(adult_at));
    assert!(!r.decision_at(adult_at - 1).unwrap().readiness.is_ready());
    let run = r.tests.iter().find(|t| t.at_s == adult_at).unwrap();
    assert_eq!(run.test, PeriodicTest::Full);
    assert!(run.outcome.result.is_ok());
    assert_eq!(r.readiness_at(adult_at), Some(Readiness::Ready));
    let d = r.decision_at(adult_at + HOUR).unwrap();
    assert!(d.readiness.is_ready());
    assert!(d.readiness.reasons.is_empty(), "{:?}", d.readiness.reasons);
}
