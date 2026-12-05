// SPDX-License-Identifier: GPL-3.0-or-later
//! Pass 4, task 6: the daily and weekly runs wired into the scheduler's
//! [`PeriodicTestRun`] (self-test with FW-14 and, weekly, FW-16 T-12; then
//! T-10; then, weekly, T-11 and T-6 split between the two controllers), and
//! what an aborted run leaves behind.
//!
//! A run is aborted at the moment each kind of step begins (low-voltage
//! charge, test permit, T-12 injection, a real-permit step with `DRY_RUN`,
//! T-10 with `CHG_TEST`, the weekly full charge, the T-6 release, `OVP_TEST`
//! armed, the latched dump) in three ways: the link is lost in both
//! directions; the main controller resets (its outputs fall to their
//! pull-down defaults and it stays down); the supervisor resets (its
//! outputs fall to their defaults and it restarts at once). Every case must
//! end with the capacitor below 50 V and `OVP_TEST`, `OVP_RST`, `CHG_TEST`,
//! `DRY_RUN`, every `BTI_*`, the permit and the test permit low.
//!
//! SIMULATION ONLY. A controller reset is modelled as its pins going to
//! the contract §5 defaults; brown-out timing and boot time are not.
#![allow(clippy::unwrap_used, clippy::panic, missing_docs)]

use std::cell::RefCell;
use std::rc::Rc;

use aed_core::schedule::{PeriodicOutcome, PeriodicTest, PeriodicTestRun};
use aed_core::{Config, Supervisor};
use aed_rhythm::synth::{Rhythm, Synth};
use aed_sim::hw::{MainView, SupervisorView};
use aed_sim::{Corner, Fault, FigureCorners, Plant, PlantConfig};
use aed_types::{Ohms, PatientMode, ShockPlanner, Volts};
use aed_waveform::{BtePlanner, WaveformConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Abort {
    LinkLost,
    MainReset,
    SupervisorReset,
}

/// The moment to abort at: the first ms at which this holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum When {
    LowCharge,
    TestPermit,
    Injection,
    DryRun,
    ChargerTest,
    FullCharge,
    Release,
    OvpArmed,
    LatchedDump,
}

const WHEN: [When; 9] = [
    When::LowCharge,
    When::TestPermit,
    When::Injection,
    When::DryRun,
    When::ChargerTest,
    When::FullCharge,
    When::Release,
    When::OvpArmed,
    When::LatchedDump,
];

fn reached(w: When, p: &Plant, seen_full: bool) -> bool {
    match w {
        When::LowCharge => p.charger_target.is_some() && p.cap_v > 5.0,
        When::TestPermit => p.test_permit,
        When::Injection => p.bti.is_some(),
        When::DryRun => p.dry_run,
        When::ChargerTest => p.charger_test,
        When::FullCharge => p.cap_v > 1_000.0 && p.charger_target.is_some(),
        When::Release => seen_full && !p.main_hold && p.cap_v > 1_400.0,
        When::OvpArmed => p.ovp_test,
        When::LatchedDump => p.ovp_latched,
    }
}

fn full_voltage() -> Volts {
    BtePlanner::new(WaveformConfig::default())
        .unwrap()
        .plan(PatientMode::Adult, Ohms(80))
        .unwrap()
        .charge_voltage
}

/// Run one periodic test; `abort` at `when` (None: run to the end).
/// Returns the outcome (if the main finished it), whether the abort point
/// was reached, and the plant.
fn run(
    test: PeriodicTest,
    corner: Corner,
    abort: Option<(Abort, When)>,
) -> (Option<PeriodicOutcome>, bool, Rc<RefCell<Plant>>) {
    let cfg = PlantConfig::default().with_figures(FigureCorners::all(corner));
    let c = Config::default();
    let p = Rc::new(RefCell::new(Plant::new(
        cfg,
        Synth::new(Rhythm::Asystole, 1),
        1,
    )));
    let mut main = MainView::new(p.clone());
    let mut sv = SupervisorView::new(p.clone());
    let mut sup = Supervisor::new(c).unwrap();
    let mut job = PeriodicTestRun::new(c, test, full_voltage());
    let (mut main_up, mut fired, mut seen_full) = (true, false, false);
    let mut outcome = None;
    let mut end_at: Option<u32> = None;
    for ms in 0..120_000_u32 {
        {
            let b = p.borrow();
            seen_full |= b.cap_v > 1_900.0;
        }
        if let (Some((kind, when)), false) = (abort, fired) {
            if reached(when, &p.borrow(), seen_full) {
                fired = true;
                let mut b = p.borrow_mut();
                match kind {
                    Abort::LinkLost => b.inject(Fault::LinkDrop),
                    Abort::MainReset => {
                        // Contract §5: every main output has a pull-down.
                        main_up = false;
                        b.main_hold = false;
                        b.charger_target = None;
                        b.charger_test = false;
                        b.request = None;
                        b.request_bare = false;
                        b.sequencer = None;
                        b.set_coil_supply(false);
                    }
                    Abort::SupervisorReset => {
                        sup = Supervisor::new(c).unwrap();
                        b.permit = false;
                        b.test_permit = false;
                        b.ovp_test = false;
                        b.ovp_reset = false;
                        b.dry_run = false;
                        b.bti = None;
                        b.supervisor_hold = false;
                    }
                }
                end_at = Some(ms + 30_000);
            }
        }
        if main_up && outcome.is_none() {
            outcome = job.step(&mut main);
        }
        let _ = p.borrow_mut().step();
        sup.tick(&mut sv);
        if outcome.is_some() && abort.is_none() {
            break;
        }
        if end_at.is_some_and(|e| ms >= e) {
            break;
        }
        if outcome.is_some() && fired && end_at.is_none() {
            break;
        }
        if abort.is_some() && !fired && outcome.is_some() {
            break;
        }
    }
    (outcome, fired, p)
}

fn assert_safe(p: &Plant, tag: &str) {
    assert!(p.cap_v < 50.0, "{tag}: {:.1} V left (SIMULATED)", p.cap_v);
    assert!(!p.ovp_test, "{tag}: OVP_TEST high");
    assert!(!p.ovp_reset, "{tag}: OVP_RST high");
    assert!(!p.charger_test, "{tag}: CHG_TEST high");
    assert!(!p.dry_run, "{tag}: DRY_RUN high");
    assert_eq!(p.bti, None, "{tag}: BTI high");
    assert!(!p.permit && !p.test_permit, "{tag}: a permit left on");
    assert!(p.charger_target.is_none(), "{tag}: charger left on");
}

#[test]
fn the_daily_and_weekly_runs_pass_on_healthy_units_with_every_level_test_wired() {
    for corner in [Corner::Low, Corner::Nominal, Corner::High] {
        for test in [PeriodicTest::Daily, PeriodicTest::Full] {
            let (o, _, p) = run(test, corner, None);
            let o = o.unwrap();
            assert!(o.result.is_ok(), "{corner:?} {test:?}: {:?}", o.result);
            assert!(o.capacitor_confirmed_empty && o.charged);
            let b = p.borrow();
            assert_safe(&b, &format!("{corner:?} {test:?} end"));
            // The weekly run went through T-6 (one latch reset) and T-11;
            // the daily one never armed `OVP_TEST`.
            if test == PeriodicTest::Full {
                assert!(b.ovp_resets >= 1, "{corner:?}: T-6 did not run");
            } else {
                assert_eq!(b.ovp_resets, 0, "{corner:?}");
            }
        }
    }
}

#[test]
fn a_weekly_run_with_a_shifted_latch_level_fails_in_the_scheduler() {
    let cfg_fault = |p: &mut Plant| p.ovp_test_scale = 1.05;
    let (o, _, p) = run_with(PeriodicTest::Full, Corner::Nominal, cfg_fault);
    let o = o.unwrap();
    assert!(
        matches!(
            o.result,
            Err(aed_core::SelfTestFailure::Level(
                aed_core::level_tests::LevelFailure::OvpTripOutOfWindow(_)
                    | aed_core::level_tests::LevelFailure::OvpDidNotTrip
            ))
        ),
        "{:?}",
        o.result
    );
    assert_safe(&p.borrow(), "shifted latch");
}

fn run_with(
    test: PeriodicTest,
    corner: Corner,
    tweak: impl Fn(&mut Plant),
) -> (Option<PeriodicOutcome>, bool, Rc<RefCell<Plant>>) {
    // As `run` with no abort, with the plant tweaked first.
    let cfg = PlantConfig::default().with_figures(FigureCorners::all(corner));
    let c = Config::default();
    let p = Rc::new(RefCell::new(Plant::new(
        cfg,
        Synth::new(Rhythm::Asystole, 1),
        1,
    )));
    tweak(&mut p.borrow_mut());
    let mut main = MainView::new(p.clone());
    let mut sv = SupervisorView::new(p.clone());
    let mut sup = Supervisor::new(c).unwrap();
    let mut job = PeriodicTestRun::new(c, test, full_voltage());
    for _ in 0..120_000_u32 {
        if let Some(o) = job.step(&mut main) {
            // Let the supervisor see the end.
            for _ in 0..500 {
                let _ = p.borrow_mut().step();
                sup.tick(&mut sv);
            }
            return (Some(o), false, p);
        }
        let _ = p.borrow_mut().step();
        sup.tick(&mut sv);
    }
    (None, false, p)
}

#[test]
fn an_aborted_run_always_leaves_the_capacitor_empty_and_every_test_line_low() {
    let mut reached_any = 0;
    for when in WHEN {
        for kind in [Abort::LinkLost, Abort::MainReset, Abort::SupervisorReset] {
            let (_, fired, p) = run(PeriodicTest::Full, Corner::Nominal, Some((kind, when)));
            assert!(fired, "{when:?} never reached in a weekly run");
            reached_any += 1;
            let b = p.borrow();
            assert_safe(&b, &format!("{kind:?} at {when:?}"));
        }
    }
    assert_eq!(reached_any, WHEN.len() * 3);
}
