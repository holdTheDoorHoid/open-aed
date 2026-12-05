// SPDX-License-Identifier: GPL-3.0-or-later
//! FW-15 (design v0.4.1 §B14.5): T-10 (charger stops with `CHG_TEST`), T-11
//! (child delivery gate level) and T-6 (over-voltage latch level, latch,
//! force, reset) against the simulated device, every level from
//! `aed_types::figures`. Each test PASSES on a healthy unit at the low,
//! nominal and high corner and FAILS for the fault it exists to find.
//!
//! SIMULATION ONLY. The plant's reading lags (5 ms main, 14 ms supervisor)
//! are on, so the lag correction is exercised.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use std::cell::RefCell;
use std::rc::Rc;

use aed_core::level_tests::{ChargerRatioTest, LevelFailure, LevelProgress, WeeklyLevelTest};
use aed_core::Config;
use aed_rhythm::synth::{Rhythm, Synth};
use aed_sim::hw::{MainView, SupervisorView};
use aed_sim::{Corner, Fault, FigureCorners, Plant, PlantConfig};
use aed_types::PatientMode;

const CORNERS: [Corner; 3] = [Corner::Low, Corner::Nominal, Corner::High];

fn plant(corner: Corner, child: bool) -> Rc<RefCell<Plant>> {
    let cfg = PlantConfig::default().with_figures(FigureCorners::all(corner));
    let mut p = Plant::new(cfg, Synth::new(Rhythm::Asystole, 1), 1);
    if child {
        p.mode = PatientMode::Child;
    }
    Rc::new(RefCell::new(p))
}

/// T-10 on a plant with both holds engaged; `tweak` injects the fault.
fn t10(corner: Corner, child: bool, tweak: impl Fn(&mut Plant)) -> Result<(), LevelFailure> {
    let p = plant(corner, child);
    {
        let mut b = p.borrow_mut();
        b.main_hold = true;
        b.supervisor_hold = true;
        tweak(&mut b);
    }
    for _ in 0..60 {
        let _ = p.borrow_mut().step();
    }
    let c = Config::default();
    let mut main = MainView::new(p.clone());
    let pos = if child {
        PatientMode::Child
    } else {
        PatientMode::Adult
    };
    let mut t = ChargerRatioTest::new(pos);
    for _ in 0..5_000 {
        if let LevelProgress::Finished(r) = t.step(&c, &mut main) {
            assert!(
                p.borrow().cap_v < 400.0,
                "T-10 left {:.0} V",
                p.borrow().cap_v
            );
            return r;
        }
        let _ = p.borrow_mut().step();
    }
    panic!("T-10 never finished");
}

#[test]
fn t10_passes_on_healthy_units_in_both_positions_at_every_corner() {
    for corner in CORNERS {
        for child in [false, true] {
            assert_eq!(
                t10(corner, child, |_| {}),
                Ok(()),
                "{corner:?} child {child}"
            );
        }
    }
}

#[test]
fn t10_fails_for_each_fault_it_exists_to_find() {
    // A stop moved OUTSIDE its test band, to a true value that the window
    // must reject even with the main's sensor at the opposite end of its
    // error (1 % + 7 V + 5 V): the adult band's top × 1.08 / bottom × 0.92,
    // the child band's × 1.12 / × 0.86. Smaller shifts can hide inside the
    // sensor error (REV4_NOTES: T-10 resolution).
    use aed_types::figures::charger::stop as cs;
    let shift = |v: f64| move |p: &mut Plant| p.config.charger_stop_adult_test_v = v;
    let shift_c = |v: f64| move |p: &mut Plant| p.config.charger_stop_child_test_v = v;
    for corner in CORNERS {
        assert!(
            t10(corner, false, shift(cs::adult_test::MAX * 1.08)).is_err(),
            "{corner:?}: adult stop above its band passed"
        );
        assert!(
            matches!(
                t10(corner, false, shift(cs::adult_test::MIN * 0.92)),
                Err(LevelFailure::AdultStopOutOfWindow(_))
            ),
            "{corner:?}: adult stop below its band passed"
        );
        assert!(
            matches!(
                t10(corner, false, shift_c(cs::child_test::MAX * 1.12)),
                Err(LevelFailure::ChildStopOutOfWindow(_))
            ),
            "{corner:?}: child stop above its band passed"
        );
        assert!(
            matches!(
                t10(corner, true, shift_c(cs::child_test::MIN * 0.86)),
                Err(LevelFailure::ChildStopOutOfWindow(_))
            ),
            "{corner:?}: child stop below its band passed in the child position"
        );
        // A test charge that does not stop (stop never acts): ended at the
        // 375 V ceiling.
        assert_eq!(
            t10(corner, false, |p| p.inject(Fault::ChargerRunaway)),
            Err(LevelFailure::TestChargeDidNotStop),
            "{corner:?}"
        );
        // `CHG_TEST` stuck low (shorted test FET): the charge heads for the
        // full adult stop and is ended at the ceiling.
        assert_eq!(
            t10(corner, false, |p| p.chg_test_stuck = Some(false)),
            Err(LevelFailure::TestChargeDidNotStop),
            "{corner:?}"
        );
    }
}

/// The weekly level test (T-11 + T-6); `tweak` injects the fault.
fn weekly(corner: Corner, tweak: impl Fn(&mut Plant)) -> Result<(), LevelFailure> {
    let p = plant(corner, false);
    tweak(&mut p.borrow_mut());
    for _ in 0..60 {
        let _ = p.borrow_mut().step();
    }
    let c = Config::default();
    let mut main = MainView::new(p.clone());
    let mut sup = SupervisorView::new(p.clone());
    let mut t = WeeklyLevelTest::new();
    for _ in 0..60_000 {
        if let LevelProgress::Finished(r) = t.step(&c, &mut main, &mut sup) {
            let b = p.borrow();
            println!(
                "weekly {corner:?}: {r:?} at {:.0} V true, latched {}, {} ms, stop {} holds {} {} (SIMULATED)",
                b.cap_v, b.ovp_latched, b.now_ms, b.stop_adult_low, b.main_hold, b.supervisor_hold
            );
            return r;
        }
        let _ = p.borrow_mut().step();
    }
    panic!("weekly level test never finished");
}

#[test]
fn weekly_level_test_passes_on_healthy_units_at_every_corner() {
    for corner in CORNERS {
        assert_eq!(weekly(corner, |_| {}), Ok(()), "{corner:?}");
    }
}

#[test]
fn weekly_level_test_fails_for_each_fault_it_exists_to_find() {
    for corner in CORNERS {
        // T-6: latch trip level shifted ±5 %.
        assert!(
            weekly(corner, |p| p.ovp_test_scale = 1.05).is_err(),
            "{corner:?}: trip +5 % passed"
        );
        assert!(
            weekly(corner, |p| p.ovp_test_scale = 0.95).is_err(),
            "{corner:?}: trip −5 % passed"
        );
        // T-6: a latch that does not latch.
        assert_eq!(
            weekly(corner, |p| p.inject(Fault::OvpLatchOpen)),
            Err(LevelFailure::OvpDidNotLatch),
            "{corner:?}"
        );
        // T-6: a latch that will not reset.
        assert_eq!(
            weekly(corner, |p| p.inject(Fault::OvpResetDead)),
            Err(LevelFailure::OvpDidNotReset),
            "{corner:?}"
        );
        // T-6: a dead comparator never trips.
        assert_eq!(
            weekly(corner, |p| p.inject(Fault::OvpComparatorDead)),
            Err(LevelFailure::OvpDidNotTrip),
            "{corner:?}"
        );
        // T-11: child gate stuck "OK", and threshold +5 %.
        assert_eq!(
            weekly(corner, |p| p.child_gate_stuck_ok = true),
            Err(LevelFailure::ChildGateNeverFell),
            "{corner:?}"
        );
        assert!(
            matches!(
                weekly(corner, |p| p.child_gate_scale = 1.05),
                Err(LevelFailure::ChildGateOutOfWindow(_))
            ),
            "{corner:?}: child gate +5 % passed"
        );
    }
}

/// FW-11 (c): `DRY_RUN` stuck HIGH. In the rescue the main reads it high when
/// the shock is due and faults (`DryRunStuck`) instead of raising a request
/// that the sheet-09 gate would silently refuse. Never a shock.
#[test]
fn dry_run_stuck_high_faults_the_rescue_and_never_shocks() {
    let s = aed_sim::by_name("adult-vf").unwrap();
    let sim = aed_sim::Simulation::new(&s).unwrap();
    sim.plant().borrow_mut().dry_run_stuck = Some(true);
    let r = sim.run();
    assert!(r.shocks.is_empty());
    assert_eq!(r.final_fault, Some(aed_core::FaultKind::DryRunStuck));
}

/// FW-11 (c): `DRY_RUN` stuck LOW: the switch-on self-test finds it at its
/// first real-permit step, the device is not ready (CPR guidance).
#[test]
fn dry_run_stuck_low_fails_the_switch_on_self_test() {
    let s = aed_sim::by_name("adult-vf").unwrap();
    let sim = aed_sim::Simulation::new(&s).unwrap();
    sim.plant().borrow_mut().dry_run_stuck = Some(false);
    let r = sim.run();
    assert!(r.shocks.is_empty());
    assert_eq!(
        r.final_fault,
        Some(aed_core::FaultKind::SelfTest(
            aed_core::SelfTestFailure::DryRunNotRaised
        ))
    );
}

/// Sheet 09's child gate on the real permit: in the CHILD position a charge
/// above `CHILD_V_OK` gets no permit through the hardware even if both
/// controllers permit; in the ADULT position the gate does not apply.
#[test]
fn the_child_gate_blocks_the_permit_above_its_level() {
    let p = plant(Corner::Nominal, true);
    let mut b = p.borrow_mut();
    b.cap_v = 1_300.0;
    assert!(!b.child_v_ok());
    assert!(!b.sw2a_gates_pass());
    b.mode = PatientMode::Adult;
    assert!(b.sw2a_gates_pass());
}
