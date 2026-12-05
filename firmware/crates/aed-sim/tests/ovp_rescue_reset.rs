// SPDX-License-Identifier: GPL-3.0-or-later
//! Owner decisions D-71 (Q-62: one recorded reset of the over-voltage latch
//! per rescue, under the FW-10 conditions) and D-72 (Q-63 (a): clearing a
//! latch that powered up tripped does NOT use up that one rescue reset).
//!
//! SIMULATION ONLY. A spurious trip is made by setting the plant's latch
//! during the countdown (as DS-10); a real trip by ramping the capacitor
//! past the latch's trip at 2 V/ms, as a charger that will not stop would.
#![allow(clippy::unwrap_used, clippy::panic, missing_docs)]

use aed_core::{Config, Event, RescueState, SupervisorFault};
use aed_rhythm::synth::Rhythm;
use aed_sim::{Fault, PlantConfig, RunResult, Scenario, Simulation};

fn scenario(powers_up_tripped: bool) -> Scenario {
    let mut s = Scenario::base("ovp-rescue-reset", "D-71 / D-72");
    s.pad_ohms = 80.0;
    s.rhythm = Rhythm::coarse_vf();
    s.after_shock = vec![None; 4];
    s.plant = PlantConfig {
        ovp_powers_up_tripped: powers_up_tripped,
        ..PlantConfig::default()
    };
    s.duration_ms = 70_000;
    s
}

/// Run with `trips` spurious latch trips, each 1 s into a countdown.
/// Returns the result, the rescue-reset events and the reset pulses.
fn run(s: &Scenario, trips: u32, tweak: impl Fn(&mut aed_sim::Plant)) -> (RunResult, usize, u32) {
    let mut sim = Simulation::with_config(s, Config::default()).unwrap();
    tweak(&mut sim.plant().borrow_mut());
    let mut made = 0;
    let mut since = None;
    while sim.now() < s.duration_ms {
        sim.step();
        if sim.rescue().state() == RescueState::Countdown {
            let t = *since.get_or_insert(sim.now());
            if sim.now() == t + 1_000 && made < trips {
                made += 1;
                sim.plant().borrow_mut().ovp_latched = true;
            }
        } else {
            since = None;
        }
    }
    assert_eq!(made, trips, "not every trip could be made");
    let rescue_resets = sim
        .supervisor()
        .events()
        .iter()
        .filter(|e| matches!(e.event, Event::SupervisorOvpRescueReset(_)))
        .count();
    let edges = sim.plant().borrow().ovp_reset_edges;
    (sim.into_result(), rescue_resets, edges)
}

/// (1) D-72: powered up tripped, cleared at switch-on, then one spurious
/// trip in the rescue: the one rescue reset is still there; a shock follows.
#[test]
fn a_latch_cleared_at_switch_on_leaves_the_rescue_reset_and_a_shock_follows() {
    let (r, rescue_resets, edges) = run(&scenario(true), 1, |_| {});
    assert_eq!(rescue_resets, 1);
    assert_eq!(edges, 2, "one switch-on clearing and one rescue reset");
    assert_eq!(
        r.shocks.len(),
        1,
        "fault {:?} / {:?}",
        r.final_fault,
        r.supervisor_fault
    );
    assert!(r.final_fault.is_none() && r.supervisor_fault.is_none());
}

/// (2) As (1), then a second spurious trip: latched, CPR guidance, no
/// further reset.
#[test]
fn after_the_switch_on_clearing_a_second_rescue_trip_stays_latched() {
    let (r, rescue_resets, edges) = run(&scenario(true), 2, |_| {});
    assert_eq!(rescue_resets, 1);
    assert_eq!(r.supervisor_fault, Some(SupervisorFault::OvpTripped));
    assert!(r.final_fault.is_some(), "CPR guidance expected");
    // Switch-on clearing, the one rescue reset, and at most the FW-17 reset
    // of the second (latched) trip once empty: never more.
    assert!(edges <= 3, "{edges} reset pulses");
    assert!(r.shocks.is_empty(), "no shock after the second trip");
}

/// (3) Powered up tripped and the latch will not clear: not ready (no
/// shock, CPR guidance), and the power-up path pulses `OVP_RST` once only.
#[test]
fn a_latch_that_will_not_clear_at_switch_on_leaves_the_device_not_ready_with_one_pulse() {
    let (r, rescue_resets, edges) = run(&scenario(true), 0, |p| p.inject(Fault::OvpResetDead));
    assert!(r.shocks.is_empty());
    assert!(r.final_fault.is_some());
    assert_eq!(r.supervisor_fault, Some(SupervisorFault::OvpTripped));
    assert_eq!(rescue_resets, 0);
    assert_eq!(edges, 1, "{edges} reset pulses at switch-on");
}

/// (4) Powered up clear; a real over-voltage (the capacitor driven past the
/// latch's trip with both readings following it above the stop-miss limit):
/// latched, no rescue reset, no shock.
#[test]
fn a_real_trip_in_a_rescue_stays_latched_with_no_rescue_reset() {
    let s = scenario(false);
    let mut sim = Simulation::with_config(&s, Config::default()).unwrap();
    let mut since = None;
    let mut ramping = false;
    while sim.now() < s.duration_ms {
        sim.step();
        if sim.rescue().state() == RescueState::Countdown && since.is_none() {
            since = Some(sim.now());
            ramping = true;
        }
        if ramping {
            let mut p = sim.plant().borrow_mut();
            if p.ovp_latched || p.cap_v > 2_150.0 {
                ramping = false;
            } else {
                p.cap_v += 2.0;
            }
        }
    }
    let rescue_resets = sim
        .supervisor()
        .events()
        .iter()
        .filter(|e| matches!(e.event, Event::SupervisorOvpRescueReset(_)))
        .count();
    let r = sim.into_result();
    assert!(since.is_some());
    assert_eq!(rescue_resets, 0);
    assert!(r.shocks.is_empty());
    assert!(r.supervisor_fault.is_some(), "a latched fault");
}
