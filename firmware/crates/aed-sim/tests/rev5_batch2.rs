// SPDX-License-Identifier: GPL-3.0-or-later
//! Design revision 0.5, firmware batch 2 (firmware/REV5_NOTES.md §R5-2):
//! figures issue 5 (`[timing.powerup]`), FW5-2 (the three readback inputs
//! and the plant's model of sheet 09 and U944), FW5-4 (the readback checks
//! RB-1, RB-2, RB-4, RB-5, RB-6 of HARDWARE_DESIGN v0.5.1 §B14.6) and FW5-5
//! (the supervisor's `DRY_RUN` pulse for RB-4), against the simulated device.
//! FW5-11 with issue 5's four-element bank is in `does_it_shock.rs` (DS-12).
//!
//! Two layers of evidence:
//!
//! 1. **Each single fault** that §B14.6 and WP-D's SIM-D2
//!    (`hardware/aed-main/sim/rev5-wpd/out/summary.txt`) say a check finds is
//!    put into the plant's logic model of sheet 09, the plant is set to each
//!    check's conditions, and the firmware's own check function judges the
//!    lines: the set of checks that find it must be exactly SIM-D2's.
//! 2. **The checks in place**: switch-on (RB-1), a charge (RB-2), the daily
//!    T-10 (RB-4 with the supervisor's pulse), the weekly charge (RB-5) and a
//!    rescue (RB-6) each find a fault end to end, and a healthy unit passes
//!    them all at the low, nominal and high corner of every figure.
//!
//! SIMULATION ONLY: a hand-written model of a circuit that has not been
//! built. Every hardware number comes from `aed_types::figures`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    clippy::assertions_on_constants,
    clippy::too_many_lines,
    missing_docs
)]

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use aed_core::config::{
    MAIN_CHG_RUN_DELAY_MS, SUPERVISOR_CHILD_V_OK_CHECK_DELAY_MS, SUPERVISOR_PERMIT_DELAY_MS,
};
use aed_core::hal::{InputPull, PERMIT_GATE_INPUTS};
use aed_core::level_tests::LevelFailure;
use aed_core::readback::{self as rb, ReadbackCheck, ReadbackFailure};
use aed_core::{
    Config, FaultKind, PeriodicOutcome, PeriodicTest, PeriodicTestRun, RescueState,
    SelfTestFailure, Supervisor,
};
use aed_rhythm::synth::{Rhythm, Synth};
use aed_sim::hw::{MainView, SupervisorView};
use aed_sim::{Corner, FigureCorners, Net09, Plant, PlantConfig, Scenario, Simulation};
use aed_types::figures as f;
use aed_types::{Ohms, PatientMode, ShockPlanner, Volts};
use aed_waveform::{BtePlanner, WaveformConfig};

const CORNERS: [Corner; 3] = [Corner::Low, Corner::Nominal, Corner::High];

// ----- figures issue 5 -----------------------------------------------------

#[test]
fn issue_5_power_up_waits_come_from_the_table() {
    use f::timing::powerup as pu;
    assert_eq!(
        f64::from(SUPERVISOR_PERMIT_DELAY_MS),
        pu::supervisor_permit_delay::MIN
    );
    assert_eq!(
        f64::from(SUPERVISOR_CHILD_V_OK_CHECK_DELAY_MS),
        pu::supervisor_child_v_ok_check_delay::MIN
    );
    assert_eq!(
        f64::from(MAIN_CHG_RUN_DELAY_MS),
        pu::main_chg_run_delay::MIN
    );
    // The check is made after the false-OK window, and the main's wait
    // covers the stop readbacks' invalid time after the rail.
    assert!(f64::from(SUPERVISOR_CHILD_V_OK_CHECK_DELAY_MS) > pu::child_v_ok_powerup_window::MAX);
    assert!(f64::from(MAIN_CHG_RUN_DELAY_MS) > pu::stop_readback_valid_after_5v0::MAX);
    // Issue 6's leg lockout (as drawn, with the Schmitt inputs' maximum
    // leakage, review 4 U-1) starts at 34.9 µs; the firmware's 500 µs
    // inter-phase gap still clears `interphase_gap_min`.
    assert!((f::timing::sequencer::leg_lockout::MIN - 34.9).abs() < 1e-9);
    assert!(500.0 >= f::timing::sequencer::interphase_gap_min::MIN);
}

/// FW5-3 as amended (issue 5): `CHG_RUN` is counted from 5V0_SYS GOOD, not
/// from the main's first tick. A slow rail (25 ms) moves the first charge;
/// a rail that never comes up never lets the charger run, and the switch-on
/// self-test says so (RB-1).
#[test]
fn fw5_3_chg_run_is_counted_from_5v0_sys_good() {
    let mut s = vf_scenario("fw5-3-slow-rail");
    s.plant.rail_5v0_up_ms = 25;
    let mut sim = Simulation::new(&s).unwrap();
    let mut first_chg = None;
    while sim.now() < 3_000 {
        sim.step();
        if sim.plant().borrow().charger_target.is_some() {
            first_chg.get_or_insert(sim.now());
        }
    }
    let chg = first_chg.expect("never charged");
    println!("rail good at 25 ms: first CHG_RUN at {chg} ms (SIMULATED)");
    assert!(chg >= 25 + MAIN_CHG_RUN_DELAY_MS, "CHG_RUN at {chg} ms");

    let s = vf_scenario("fw5-3-no-rail");
    let sim = Simulation::new(&s).unwrap();
    sim.plant().borrow_mut().rail_5v0_off = true;
    let mut sim = sim;
    let mut charged = false;
    while sim.now() < s.duration_ms {
        sim.step();
        charged |= sim.plant().borrow().charger_target.is_some();
    }
    let r = sim.into_result();
    assert!(!charged, "CHG_RUN raised with 5V0_SYS off");
    assert!(r.shocks.is_empty());
    assert!(
        matches!(
            r.final_fault,
            Some(FaultKind::SelfTest(SelfTestFailure::Readback(
                ReadbackFailure::Rb1(_)
            )))
        ),
        "{:?}",
        r.final_fault
    );
}

// ----- FW5-2: the inputs and the plant's U944 -------------------------------

#[test]
fn fw5_2_the_readbacks_are_plain_gpio_inputs_on_pe8_pe10_pe12() {
    let want = [
        ("CHILD_OK_RB_N", 8, 59),
        ("DRY_OK_RB_N", 10, 63),
        ("LOWV_OK", 12, 65),
    ];
    for (pin, (net, n, pkg)) in PERMIT_GATE_INPUTS.iter().zip(want) {
        assert_eq!(pin.net, net);
        assert_eq!((pin.port, pin.pin, pin.package_pin), ('E', n, pkg));
        // Never AF1 (TIM1 complementary outputs), never any alternate
        // function. Internal pull: since K-44 (review 4 N-1) the two open-
        // drain readbacks take the internal pull-up in parallel with
        // R436 / R437; `LOWV_OK` (push-pull, default R949 on 09) none.
        assert_eq!(pin.alternate_function, None, "{net}");
        let pull = if n == 12 {
            InputPull::None
        } else {
            InputPull::Up
        };
        assert_eq!(pin.internal_pull, pull, "{net}");
    }
}

fn plant_at(corner: Corner) -> Plant {
    let cfg = PlantConfig::default().with_figures(FigureCorners::all(corner));
    let mut p = Plant::new(cfg, Synth::new(Rhythm::Asystole, 1), 1);
    for _ in 0..10 {
        let _ = p.step();
    }
    p
}

/// U944 is inverting open drain on 5V0_SYS: with the rail off or the part
/// dead both lines read high ("blocking"), never "passing".
#[test]
fn fw5_2_a_dead_or_unpowered_readback_reads_blocking() {
    let cfg = PlantConfig::default();
    let p = Plant::new(cfg, Synth::new(Rhythm::Asystole, 1), 1);
    assert!(!p.rail_5v0_up());
    let g = p.permit_gates();
    assert!(g.child_ok_rb_n && g.dry_ok_rb_n && g.lowv_ok, "{g:?}");
    let mut p = plant_at(Corner::Nominal);
    let g = p.permit_gates();
    assert!(
        !g.child_ok_rb_n && !g.dry_ok_rb_n && g.lowv_ok,
        "healthy, empty: {g:?}"
    );
    p.u944_dead = true;
    let g = p.permit_gates();
    assert!(g.child_ok_rb_n && g.dry_ok_rb_n, "U944 dead: {g:?}");
    p.u944_dead = false;
    p.rail_5v0_off = true;
    let g = p.permit_gates();
    assert!(g.child_ok_rb_n && g.dry_ok_rb_n, "5V0_SYS off: {g:?}");
    assert!(!p.sw2a_gates_pass(), "5V0_SYS off must block the permit");
}

// ----- FW5-4 layer 1: every single fault against every check ---------------

/// One single fault of SIM-D2, as the plant can hold it.
#[derive(Clone, Copy)]
enum Inject {
    Net(Net09, bool),
    /// Several nets at their pulls (a rail-off of the supervisor's rail).
    Nets(&'static [(Net09, bool)]),
    U944Dead,
    ChildRbStuck(bool),
    DryRbStuck(bool),
    Rail5v0Off,
    /// K-44 (review 4 N-1): R436 (`CHILD_OK_RB_N`, `true`) or R437
    /// (`DRY_OK_RB_N`, `false`) open.
    PullUpOpen(bool),
}

fn apply(p: &mut Plant, i: Inject) {
    match i {
        Inject::Net(n, l) => p.force_net09(n, Some(l)),
        Inject::Nets(list) => {
            for (n, l) in list {
                p.force_net09(*n, Some(*l));
            }
        }
        Inject::U944Dead => p.u944_dead = true,
        Inject::ChildRbStuck(l) => p.readback_stuck.0 = Some(l),
        Inject::DryRbStuck(l) => p.readback_stuck.1 = Some(l),
        Inject::Rail5v0Off => p.rail_5v0_off = true,
        Inject::PullUpOpen(true) => p.readback_pullup_open.0 = true,
        Inject::PullUpOpen(false) => p.readback_pullup_open.1 = true,
    }
}

/// SIM-D2's single faults whose `found_by` names a readback check, with
/// those checks (the "low rails" corner; the high and mixed corners give the
/// same sets). Faults that SIM-D2 reduces to the same net level are listed
/// once per SIM-D2 row anyway, so the table can be read against the file.
fn sim_d2_faults() -> Vec<(&'static str, Inject, &'static [&'static str])> {
    use Inject as I;
    use Net09 as N;
    const SUP_OFF: &[(Net09, bool)] = &[(Net09::ChildVOk, false), (Net09::DryRun, false)];
    vec![
        (
            "stuck MODE_CHILD_N L (MC_ADULT low)",
            I::Net(N::McAdult, false),
            &["RB-5", "RB-6"],
        ),
        (
            "stuck CHILD_V_OK L",
            I::Net(N::ChildVOk, false),
            &["RB-1", "RB-6"],
        ),
        (
            "open CHILD_V_OK",
            I::Net(N::ChildVOk, N::ChildVOk.default_level()),
            &["RB-1", "RB-6"],
        ),
        (
            "pull_short CHILD_V_OK",
            I::Net(N::ChildVOk, false),
            &["RB-1", "RB-6"],
        ),
        (
            "stuck DRY_RUN H",
            I::Net(N::DryRun, true),
            &["RB-4", "RB-6"],
        ),
        ("stuck DRY_RUN L", I::Net(N::DryRun, false), &["RB-4"]),
        (
            "open DRY_RUN",
            I::Net(N::DryRun, N::DryRun.default_level()),
            &["RB-4"],
        ),
        ("pull_short DRY_RUN", I::Net(N::DryRun, false), &["RB-4"]),
        (
            "stuck LOWV_OK H",
            I::Net(N::LowvOk, true),
            &["RB-2", "RB-4"],
        ),
        (
            "stuck LOWV_OK L",
            I::Net(N::LowvOk, false),
            &["RB-1", "RB-2"],
        ),
        (
            "open LOWV_OK",
            I::Net(N::LowvOk, N::LowvOk.default_level()),
            &["RB-1", "RB-2"],
        ),
        (
            "stuck MC_ADULT L",
            I::Net(N::McAdult, false),
            &["RB-5", "RB-6"],
        ),
        (
            "stuck CHILD_OK L",
            I::Net(N::ChildOk, false),
            &["RB-1", "RB-5", "RB-6"],
        ),
        (
            "open CHILD_OK",
            I::Net(N::ChildOk, N::ChildOk.default_level()),
            &["RB-1", "RB-5", "RB-6"],
        ),
        (
            "pull_short CHILD_OK",
            I::Net(N::ChildOk, false),
            &["RB-1", "RB-5", "RB-6"],
        ),
        (
            "dead U940",
            I::Net(N::ChildOk, N::ChildOk.default_level()),
            &["RB-1", "RB-5", "RB-6"],
        ),
        ("stuck DRY_N H", I::Net(N::DryN, true), &["RB-4"]),
        ("stuck DRY_N L", I::Net(N::DryN, false), &["RB-4", "RB-6"]),
        (
            "open DRY_N",
            I::Net(N::DryN, N::DryN.default_level()),
            &["RB-4"],
        ),
        ("pull_short DRY_N", I::Net(N::DryN, true), &["RB-4"]),
        (
            "dead U941",
            I::Net(N::DryN, N::DryN.default_level()),
            &["RB-4"],
        ),
        ("stuck DRY_OK H", I::Net(N::DryOk, true), &["RB-4"]),
        (
            "stuck DRY_OK L",
            I::Net(N::DryOk, false),
            &["RB-1", "RB-4", "RB-6"],
        ),
        (
            "open DRY_OK",
            I::Net(N::DryOk, N::DryOk.default_level()),
            &["RB-1", "RB-4", "RB-6"],
        ),
        (
            "pull_short DRY_OK",
            I::Net(N::DryOk, false),
            &["RB-1", "RB-4", "RB-6"],
        ),
        (
            "dead U942",
            I::Net(N::DryOk, N::DryOk.default_level()),
            &["RB-1", "RB-4", "RB-6"],
        ),
        ("dead U944", I::U944Dead, &["RB-1", "RB-4", "RB-5", "RB-6"]),
        (
            "stuck CHILD_OK_RB_N H",
            I::ChildRbStuck(true),
            &["RB-1", "RB-5", "RB-6"],
        ),
        (
            "stuck DRY_OK_RB_N H",
            I::DryRbStuck(true),
            &["RB-1", "RB-4", "RB-6"],
        ),
        ("stuck DRY_OK_RB_N L", I::DryRbStuck(false), &["RB-4"]),
        (
            "rail_off 3V3_SUP (its nets at their pulls)",
            I::Nets(SUP_OFF),
            &["RB-1", "RB-4", "RB-6"],
        ),
        (
            "rail_off 5V0_SYS",
            I::Rail5v0Off,
            &["RB-1", "RB-4", "RB-5", "RB-6"],
        ),
    ]
}

/// The main's reading of `true_v` with its sensor at `err` (−1, 0, +1 of its
/// full allowed error and noise, D-28 and `main_reading_noise_allowed`).
fn main_reading(true_v: f64, err: f64) -> Volts {
    let pct = f::sensors::main_error_pct::MAX / 100.0;
    let abs = f::sensors::main_error_abs::MAX + f::sensors::main_reading_noise_allowed::MAX;
    let r = true_v * (1.0 + err * pct) + err * abs;
    Volts(r.round().max(0.0) as u16)
}

/// Every check whose verdict on the plant's lines is a failure, with the
/// plant (at `corner`, fault `i`) at each check's conditions (§B14.6;
/// SIM-D2's RB scenarios).
fn found_by(corner: Corner, i: Option<Inject>) -> BTreeSet<&'static str> {
    found_by_all(corner, i.as_slice(), true)
}

/// As [`found_by`], with every fault in `faults` at once, and the main's
/// internal pull-ups on PE8 / PE10 on (as `PERMIT_GATE_INPUTS` sets them,
/// K-44) or off.
fn found_by_all(
    corner: Corner,
    faults: &[Inject],
    internal_pullups: bool,
) -> BTreeSet<&'static str> {
    let mut found = BTreeSet::new();
    let lines = |mode: PatientMode, cap: f64, dry: bool| {
        let mut p = plant_at(corner);
        p.mode = mode;
        p.cap_v = cap;
        p.dry_run = dry;
        if !internal_pullups {
            p.readback_internal_pullup = (false, false);
        }
        for i in faults {
            apply(&mut p, *i);
        }
        p.permit_gates()
    };
    // RB-1: switch-on, empty, `DRY_RUN` low, either position.
    for mode in [PatientMode::Adult, PatientMode::Child] {
        if rb::rb1(lines(mode, 0.0, false)).is_err() {
            found.insert("RB-1");
        }
    }
    // RB-2: charged (400 V) then emptied.
    if rb::rb2_charged(lines(PatientMode::Adult, 400.0, false)).is_err()
        || rb::rb2_emptied(lines(PatientMode::Adult, 0.0, false)).is_err()
    {
        found.insert("RB-2");
    }
    // RB-4: in the T-10 charge (≈ 349 V adult), no permit: `DRY_RUN` low,
    // high (the pulse), low.
    let low = lines(PatientMode::Adult, 349.0, false);
    let high = lines(PatientMode::Adult, 349.0, true);
    if rb::rb4_passes(low, ReadbackFailure::Rb4BlockingBeforePulse).is_err()
        || rb::rb4_during_pulse(high).is_err()
    {
        found.insert("RB-4");
    }
    // RB-5: ADULT, weekly charge above the child gate (1,300 V).
    if rb::rb5(lines(PatientMode::Adult, 1_300.0, false)).is_err() {
        found.insert("RB-5");
    }
    // RB-6: adult at 1,950 V, child at 1,151 V.
    for (mode, v) in [(PatientMode::Adult, 1_950.0), (PatientMode::Child, 1_151.0)] {
        if rb::rb6(lines(mode, v, false), mode, main_reading(v, 0.0)).is_err() {
            found.insert("RB-6");
        }
    }
    found
}

#[test]
fn fw5_4_every_single_fault_is_found_by_exactly_the_checks_sim_d2_names() {
    let mut mismatches = Vec::new();
    for corner in CORNERS {
        assert!(
            found_by(corner, None).is_empty(),
            "{corner:?}: healthy unit fails"
        );
        for (name, i, named) in sim_d2_faults() {
            let got = found_by(corner, Some(i));
            let want: BTreeSet<&str> = named.iter().copied().collect();
            println!("{corner:?} {name}: found by {got:?} (SIM-D2: {want:?}) (SIMULATED)");
            if got != want {
                mismatches.push(format!("{corner:?} {name}: {got:?}, SIM-D2 {want:?}"));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

/// K-44 (review 4 N-1): a readback pull-up open (R436 or R437) leaves its
/// line floating whenever U944 lets go. With the main's internal pull-up on
/// PE8 / PE10 (`PERMIT_GATE_INPUTS`, ≈ 40 kΩ [BK]) the line still reads
/// "blocking", so that single fault is benign: alone it changes no check's
/// verdict, and with any SIM-D2 fault beside it every check still finds
/// exactly what it finds without it. Without the internal pull-up (the plant
/// models a floating line as reading "passing", the adverse case) a
/// blocking gate behind the open resistor is no longer seen by the checks
/// that look for it (RB-5 / RB-6 for the child gate): what the pull-up
/// protects against. [SIM, line-level model of sheet 04 / 09]
#[test]
fn k44_an_open_readback_pull_up_still_reads_blocking_with_the_internal_pull_up() {
    use aed_core::hal::InputPull;
    assert_eq!(PERMIT_GATE_INPUTS[0].internal_pull, InputPull::Up);
    assert_eq!(PERMIT_GATE_INPUTS[1].internal_pull, InputPull::Up);
    let mut mismatches = Vec::new();
    for corner in CORNERS {
        // The line itself: gate blocking (U944 dead), each resistor open.
        for child in [true, false] {
            let mut p = plant_at(corner);
            p.u944_dead = true;
            apply(&mut p, Inject::PullUpOpen(child));
            let g = p.permit_gates();
            assert!(
                g.child_ok_rb_n && g.dry_ok_rb_n,
                "{corner:?} R43{} open, U944 dead, internal pull-up on: {g:?}",
                if child { 6 } else { 7 }
            );
            p.readback_internal_pullup = (false, false);
            let g = p.permit_gates();
            let floating = if child {
                g.child_ok_rb_n
            } else {
                g.dry_ok_rb_n
            };
            assert!(!floating, "{corner:?}: the model's float reads passing");
            // A passing gate still reads passing with the resistor open.
            let mut p = plant_at(corner);
            apply(&mut p, Inject::PullUpOpen(child));
            let g = p.permit_gates();
            assert!(!g.child_ok_rb_n && !g.dry_ok_rb_n, "{corner:?}: {g:?}");
        }
        // Alone: benign.
        for child in [true, false] {
            let got = found_by_all(corner, &[Inject::PullUpOpen(child)], true);
            assert!(got.is_empty(), "{corner:?} pull-up open alone: {got:?}");
        }
        // With every SIM-D2 fault: the same checks find it.
        for (name, i, named) in sim_d2_faults() {
            let want: BTreeSet<&str> = named.iter().copied().collect();
            for child in [true, false] {
                let got = found_by_all(corner, &[i, Inject::PullUpOpen(child)], true);
                if got != want {
                    mismatches.push(format!(
                        "{corner:?} {name} + R43{} open: {got:?}, alone {want:?}",
                        if child { 6 } else { 7 }
                    ));
                }
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    // Without the internal pull-up: the child gate stuck blocking behind an
    // open R436 escapes RB-5 and RB-6.
    let stuck_blocking = Inject::Net(Net09::ChildOk, false);
    let with = found_by_all(
        Corner::Nominal,
        &[stuck_blocking, Inject::PullUpOpen(true)],
        true,
    );
    let without = found_by_all(
        Corner::Nominal,
        &[stuck_blocking, Inject::PullUpOpen(true)],
        false,
    );
    println!(
        "CHILD_OK stuck low + R436 open: found by {with:?} with the internal pull-up, {without:?} without (SIMULATED)"
    );
    assert!(with.contains("RB-5") && with.contains("RB-6"));
    assert!(!without.contains("RB-5") && !without.contains("RB-6"));
}

/// A healthy unit never fails any check, at the low, nominal and high
/// corner of every figure the lines depend on (`lowv_ok`, the child gate on
/// the supervisor's chain) and with the main's reading anywhere in its
/// allowed error and noise, across the whole voltage range (every 0.25 V
/// from 0 to 2,300 V): each check is applied wherever its reading
/// condition holds.
#[test]
fn fw5_4_a_healthy_unit_never_fails_a_check_at_any_corner_or_voltage() {
    let mut failures = Vec::new();
    for corner in CORNERS {
        let mut p = plant_at(corner);
        for step in 0..=9_200_u32 {
            let v = f64::from(step) * 0.25;
            p.cap_v = v;
            for mode in [PatientMode::Adult, PatientMode::Child] {
                p.mode = mode;
                p.dry_run = false;
                let g = p.permit_gates();
                p.dry_run = true;
                let g_pulse = p.permit_gates();
                p.dry_run = false;
                for err in [-1.0, 0.0, 1.0] {
                    let r = main_reading(v, err);
                    let mut bad = |what: &str, res: Result<(), ReadbackFailure>| {
                        if let Err(e) = res {
                            failures.push(format!(
                                "{corner:?} {mode:?} {v:.2} V true, reading {} V: {what} {e:?}",
                                r.0
                            ));
                        }
                    };
                    if r.0 <= rb::LOWV_CERTAINLY_HIGH_BELOW.0 {
                        bad("RB-1", rb::rb1(g));
                        bad("RB-2 emptied", rb::rb2_emptied(g));
                    }
                    if r.0 >= rb::LOWV_CERTAINLY_LOW_ABOVE.0 {
                        bad("RB-2 charged", rb::rb2_charged(g));
                        bad(
                            "RB-4 before/after",
                            rb::rb4_passes(g, ReadbackFailure::Rb4BlockingBeforePulse),
                        );
                        bad("RB-4 pulse", rb::rb4_during_pulse(g_pulse));
                    }
                    if mode == PatientMode::Adult {
                        bad("RB-5", rb::rb5(g));
                    }
                    bad("RB-6", rb::rb6(g, mode, r));
                }
            }
            if failures.len() > 20 {
                break;
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ----- FW5-4 layer 2: the checks in place ------------------------------------

fn vf_scenario(name: &str) -> Scenario {
    let mut s = Scenario::base(name, "rev 0.5 batch 2");
    s.pad_ohms = 80.0;
    s.rhythm = Rhythm::coarse_vf();
    s.after_shock = vec![Some(Rhythm::sinus(75.0))];
    s.duration_ms = 45_000;
    s
}

fn readback_fault(k: Option<FaultKind>) -> Option<ReadbackFailure> {
    match k? {
        FaultKind::GateReadback(f) | FaultKind::SelfTest(SelfTestFailure::Readback(f)) => Some(f),
        FaultKind::SelfTest(SelfTestFailure::Level(LevelFailure::Readback(f))) => Some(f),
        _ => None,
    }
}

/// RB-1 at switch-on finds each fault that shows with the capacitor empty;
/// no shock, CPR guidance.
#[test]
fn fw5_4_rb1_at_switch_on_finds_its_faults() {
    let cases: [(&str, Inject); 5] = [
        ("CHILD_OK stuck low", Inject::Net(Net09::ChildOk, false)),
        ("DRY_OK stuck low", Inject::Net(Net09::DryOk, false)),
        ("U944 dead", Inject::U944Dead),
        ("LOWV_OK stuck low", Inject::Net(Net09::LowvOk, false)),
        ("CHILD_OK_RB_N stuck high", Inject::ChildRbStuck(true)),
    ];
    for (name, i) in cases {
        let s = vf_scenario(name);
        let sim = Simulation::new(&s).unwrap();
        apply(&mut sim.plant().borrow_mut(), i);
        let r = sim.run();
        println!("RB-1 {name}: {:?} (SIMULATED)", r.final_fault);
        assert!(r.shocks.is_empty(), "{name}: shocked");
        let f = readback_fault(r.final_fault);
        assert_eq!(
            f.map(ReadbackFailure::check),
            Some(ReadbackCheck::Rb1),
            "{name}: {f:?}"
        );
        assert!(
            r.prompts
                .iter()
                .any(|(_, p)| *p == aed_core::Prompt::DeviceFaultContinueCpr),
            "{name}"
        );
    }
}

/// RB-6 before the rescue's shock request: a gate that would refuse the
/// permit, failing after the switch-on self-test, is reported as a fault at
/// once (CPR guidance) instead of a silently refused shock.
#[test]
fn fw5_4_rb6_before_the_shock_request_finds_a_blocking_gate() {
    let cases: [(&str, PatientMode, Inject); 4] = [
        (
            "MC_ADULT stuck low, adult",
            PatientMode::Adult,
            Inject::Net(Net09::McAdult, false),
        ),
        (
            "DRY_N stuck low",
            PatientMode::Adult,
            Inject::Net(Net09::DryN, false),
        ),
        (
            "CHILD_OK stuck low, child",
            PatientMode::Child,
            Inject::Net(Net09::ChildOk, false),
        ),
        (
            "DRY_OK_RB_N stuck high",
            PatientMode::Adult,
            Inject::DryRbStuck(true),
        ),
    ];
    for (name, mode, i) in cases {
        let mut s = vf_scenario(name);
        s.mode = mode;
        let mut sim = Simulation::new(&s).unwrap();
        while sim.rescue().state() == RescueState::SelfTest && sim.now() < 30_000 {
            sim.step();
        }
        apply(&mut sim.plant().borrow_mut(), i);
        while sim.now() < s.duration_ms {
            sim.step();
        }
        let r = sim.into_result();
        println!("RB-6 {name}: {:?} (SIMULATED)", r.final_fault);
        assert!(r.shocks.is_empty(), "{name}: shocked");
        assert!(
            matches!(
                r.final_fault,
                Some(FaultKind::GateReadback(ReadbackFailure::Rb6(_)))
            ),
            "{name}: {:?}",
            r.final_fault
        );
    }
}

/// RB-2 in a rescue charge: `LOWV_OK` stuck high (the S-6 guard on the dry
/// run lost) is found as soon as the reading passes 68 V.
#[test]
fn fw5_4_rb2_in_a_charge_finds_lowv_ok_stuck_high() {
    let s = vf_scenario("rb2-lowv-stuck-high");
    let sim = Simulation::new(&s).unwrap();
    sim.plant()
        .borrow_mut()
        .force_net09(Net09::LowvOk, Some(true));
    let r = sim.run();
    println!("RB-2 LOWV_OK stuck high: {:?} (SIMULATED)", r.final_fault);
    assert!(r.shocks.is_empty());
    assert_eq!(
        r.final_fault,
        Some(FaultKind::GateReadback(
            ReadbackFailure::Rb2LowvHighWhenCharged
        ))
    );
}

fn full_voltage() -> Volts {
    BtePlanner::new(WaveformConfig::default())
        .unwrap()
        .plan(PatientMode::Adult, Ohms(80))
        .unwrap()
        .charge_voltage
}

/// One periodic test on a fresh simulated device with both controllers'
/// firmware; `tweak` is called every ms before the plant steps (to inject a
/// fault, at once or at a chosen moment; it must be idempotent). Also returns the
/// longest `DRY_RUN` high time with the capacitor charged (ms), the number of
/// such pulses, and whether a permit or test permit
/// was ever up together with `DRY_RUN` high and the capacitor at or above
/// 50 V (FW5-5).
fn periodic(
    corner: Corner,
    test: PeriodicTest,
    tweak: impl Fn(&mut Plant),
) -> (PeriodicOutcome, u32, bool, usize) {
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
    let (mut longest, mut run, mut overlap, mut pulses) = (0_u32, 0_u32, false, 0_usize);
    let mut was_high = false;
    for _ in 0..120_000_u32 {
        if let Some(o) = job.step(&mut main) {
            return (o, longest, overlap, pulses);
        }
        tweak(&mut p.borrow_mut());
        let _ = p.borrow_mut().step();
        sup.tick(&mut sv);
        let b = p.borrow();
        // Only with the capacitor charged: the real-permit steps T-1…T-5
        // raise `DRY_RUN` too, with the capacitor empty (FW-11 c).
        if b.dry_run && b.cap_v >= 50.0 {
            run += 1;
            longest = longest.max(run);
            if !was_high {
                pulses += 1;
            }
            overlap |= (b.permit || b.test_permit) && b.cap_v >= 50.0;
        } else {
            run = 0;
        }
        was_high = b.dry_run;
    }
    panic!("periodic test never finished");
}

/// RB-4 in the daily T-10 charge: the dry-run gate absent (U941 output
/// stuck high, `DRY_N` H) and the readback stuck "passing" are found by the
/// pulse; U942's output stuck high too. The supervisor's pulse is at most
/// 50 ms and no permit is up during it (FW5-5).
#[test]
fn fw5_4_rb4_in_the_daily_t10_finds_an_absent_dry_run_gate() {
    let cases: [(&str, Inject); 3] = [
        (
            "DRY_N stuck high (U941 dead high)",
            Inject::Net(Net09::DryN, true),
        ),
        ("DRY_OK stuck high", Inject::Net(Net09::DryOk, true)),
        ("DRY_OK_RB_N stuck low", Inject::DryRbStuck(false)),
    ];
    for (name, i) in cases {
        let (o, longest, overlap, _) =
            periodic(Corner::Nominal, PeriodicTest::Daily, |p| apply(p, i));
        println!(
            "RB-4 {name}: {:?}, longest DRY_RUN {longest} ms (SIMULATED)",
            o.result
        );
        assert_eq!(
            o.result,
            Err(SelfTestFailure::Level(LevelFailure::Readback(
                ReadbackFailure::Rb4PassesDuringPulse
            ))),
            "{name}"
        );
        assert!(o.capacitor_confirmed_empty, "{name}");
        assert!(longest <= rb::DRY_RUN_PULSE_MAX_MS, "{name}: {longest} ms");
        assert!(!overlap, "{name}: permit during the pulse");
    }
}

/// RB-5 in the weekly full charge: `MC_ADULT` stuck low (no adult shock
/// would ever be permitted) is found after `CHILD_V_OK` falls.
#[test]
fn fw5_4_rb5_in_the_weekly_charge_finds_mc_adult_stuck_low() {
    let (o, ..) = periodic(Corner::Nominal, PeriodicTest::Full, |p| {
        p.force_net09(Net09::McAdult, Some(false));
    });
    println!("RB-5 MC_ADULT stuck low: {:?} (SIMULATED)", o.result);
    assert_eq!(
        o.result,
        Err(SelfTestFailure::Level(LevelFailure::Readback(
            ReadbackFailure::Rb5ChildBlocking
        )))
    );
    assert!(o.capacitor_confirmed_empty);
}

/// RB-2 in a periodic test: `LOWV_OK` stuck LOW is found when the
/// capacitor is emptied after a charge. Injected at the start of the T-10
/// charge: from the start of a test it is found first by the interlock
/// steps (`TestRailDidNotRise`: the test rail needs `LOWV_OK`), and at
/// switch-on by RB-1, as SIM-D2 says ("RB-1+RB-2, T-2").
#[test]
fn fw5_4_rb2_finds_lowv_ok_stuck_low_after_a_periodic_charge() {
    let (o, ..) = periodic(Corner::Nominal, PeriodicTest::Daily, |p| {
        if p.charger_test {
            p.force_net09(Net09::LowvOk, Some(false));
        }
    });
    println!("RB-2 LOWV_OK stuck low: {:?} (SIMULATED)", o.result);
    assert_eq!(
        o.result,
        Err(SelfTestFailure::Readback(
            ReadbackFailure::Rb2LowvLowWhenEmptied
        ))
    );
}

/// A healthy unit passes every check in place at the low, nominal and high
/// corner of every figure: the switch-on self-test and an adult and a child
/// rescue shock (RB-1, RB-2, RB-6), the daily test (RB-2, RB-4 with exactly
/// one pulse of at most 50 ms and no permit during it) and the weekly test
/// (RB-2, RB-4, RB-5).
#[test]
fn fw5_4_a_healthy_unit_passes_every_check_in_place_at_every_corner() {
    for corner in CORNERS {
        for mode in [PatientMode::Adult, PatientMode::Child] {
            let mut s = vf_scenario("healthy");
            s.mode = mode;
            s.plant = PlantConfig::default().with_figures(FigureCorners::all(corner));
            let r = Simulation::new(&s).unwrap().run();
            println!(
                "{corner:?} {mode:?} rescue: {} shock(s), fault {:?} (SIMULATED)",
                r.shocks.len(),
                r.final_fault
            );
            assert_eq!(r.final_fault, None, "{corner:?} {mode:?}");
            assert_eq!(r.shocks.len(), 1, "{corner:?} {mode:?}");
        }
        for test in [PeriodicTest::Daily, PeriodicTest::Full] {
            let (o, longest, overlap, pulses) = periodic(corner, test, |_| {});
            println!(
                "{corner:?} {test:?}: {:?}, DRY_RUN pulses {pulses}, longest {longest} ms (SIMULATED)",
                o.result
            );
            assert!(o.result.is_ok(), "{corner:?} {test:?}: {:?}", o.result);
            assert!(longest <= rb::DRY_RUN_PULSE_MAX_MS);
            assert!(!overlap);
        }
    }
}
