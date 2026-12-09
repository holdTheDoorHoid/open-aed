// SPDX-License-Identifier: GPL-3.0-or-later
//! Pass 4, task 5: the patient-relay coil held while `IDLE_ANY` is high
//! (sheet 12 rev 0.4 D-5: `K_HOLD` = `RUN_D1M` OR `IDLE_ANY`, never
//! overriding `RELAY_CMD` or the coil cap) and the firmware's relay rule P-7
//! (`RELAY_CMD` held until `SEQ_ACT_M_N` reads done and `I_SHOCK` < 1 A for
//! 2 ms, at most 100 ms) checked against it.
//!
//! SIMULATION ONLY. Residual current after the end of a sequence needs two
//! failed switches; the plant injects it as a fixed current through the
//! shunt and the pads for a set time (`Plant::residual_current`), without
//! taking its energy from the capacitor.
#![allow(clippy::unwrap_used, clippy::panic, missing_docs)]

use aed_core::sequencer::SequencerJob;
use aed_rhythm::synth::{Rhythm, Synth};
use aed_sim::{Corner, FigureCorners, Plant, PlantConfig, ShockEnd};
use aed_types::figures as f;
use aed_types::{Ohms, PatientMode, ShockPlan, ShockPlanner};
use aed_waveform::{BtePlanner, WaveformConfig};

fn plan() -> ShockPlan {
    BtePlanner::new(WaveformConfig::default())
        .unwrap()
        .plan(PatientMode::Adult, Ohms(80))
        .unwrap()
}

fn ready(corner: Corner) -> Plant {
    let cfg = PlantConfig::default().with_figures(FigureCorners::all(corner));
    let mut p = Plant::new(cfg, Synth::new(Rhythm::Asystole, 1), 1);
    p.pad_ohms = Some(80.0);
    p.main_hold = true;
    p.supervisor_hold = true;
    for _ in 0..40 {
        let _ = p.step();
    }
    p.cap_v = f64::from(plan().charge_voltage.0);
    p.set_coil_supply(true);
    for _ in 0..300 {
        let _ = p.step();
    }
    p
}

/// A rescue shock through the board layer's sequencer (P-7 included), as
/// in rev3.rs; consent withdrawn once the hardware has ended it.
fn shock(p: &mut Plant) -> aed_sim::ShockRecord {
    let pl = plan();
    p.request = Some(pl);
    p.request_raised_us = Some(p.now_us());
    p.load_sequencer(SequencerJob::Shock(pl));
    p.permit = true;
    for _ in 0..400 {
        let _ = p.step();
    }
    p.request = None;
    p.sequencer = None;
    p.permit = false;
    for _ in 0..200 {
        let _ = p.step();
    }
    *p.shocks.last().unwrap()
}

#[test]
fn a_normal_shock_never_holds_the_coil_on_idle_current_and_opens_the_relay_cold() {
    for corner in [Corner::Low, Corner::Nominal, Corner::High] {
        let mut p = ready(corner);
        let s = shock(&mut p);
        assert_eq!(s.end, ShockEnd::Completed, "{corner:?}");
        assert_eq!(p.coil_held_by_idle_us, 0, "{corner:?}");
        assert!(
            p.relay_break_current_a < 1e-9,
            "{corner:?}: relay opened under {:.2} A",
            p.relay_break_current_a
        );
    }
}

/// WP-D §12.4 R1: 10 A keeps flowing 5 ms after the planned end (two failed
/// switches). `IDLE_ANY` holds the coil past done + 1 ms; the firmware's
/// P-7 rule holds `RELAY_CMD` (current ≥ 1 A); the relay opens only after
/// the current has stopped.
#[test]
fn ten_amps_after_the_end_holds_the_coil_until_it_stops() {
    for corner in [Corner::Low, Corner::Nominal, Corner::High] {
        let mut p = ready(corner);
        p.residual_current = Some((10.0, 5));
        let _ = shock(&mut p);
        assert!(p.coil_held_by_idle_us > 0, "{corner:?}: coil not held");
        assert!(
            p.relay_break_current_a < 1e-9,
            "{corner:?}: relay opened under {:.2} A",
            p.relay_break_current_a
        );
    }
}

/// The coil hold is bounded: current that never stops cannot hold the coil
/// past the coil cap (`[timing.sequencer] coil_cap`) after `K_EN` first rose,
/// nor past the firmware's 100 ms P-7 limit, nor past the end of the
/// sequence hold's rail.
#[test]
fn current_that_never_stops_cannot_hold_the_coil_past_its_caps() {
    let mut p = ready(Corner::High);
    p.residual_current = Some((10.0, 10_000));
    let _ = shock(&mut p);
    let held_ms = p.coil_held_by_idle_us as f64 / 1e3;
    assert!(
        held_ms <= f::timing::sequencer::coil_cap::MAX,
        "coil held {held_ms:.1} ms past done + 1 ms"
    );
    // In this plant the bound that acts first is the rail itself: the
    // sequence hold keeps sheet 12 powered only `seq_hold_off_after_done`
    // after the end (13.5–16.2 ms; figures issue 4, FW5-1, was a typed
    // 15 ms), well before the coil cap; the relay then opens under the
    // current (reported, REV4_NOTES §000; rule P-7 / K-25 is FW5-7).
    let bound = f::timing::sequencer::seq_hold_off_after_done::MAX;
    assert!(held_ms <= bound, "held {held_ms:.1} ms (bound {bound} ms)");
    println!(
        "coil held {held_ms:.1} ms by idle current past done + 1 ms; relay opened under {:.1} A (SIMULATED)",
        p.relay_break_current_a
    );
}

/// Finding (pass 4): P-7's 1 A release threshold is below the hardware's
/// hold threshold (the fast idle comparator, `[thresholds.bridge]
/// idle_fast` 2.54–3.87 A). Between them the firmware still holds
/// `RELAY_CMD` but `K_HOLD` has already let go at done + 1 ms, so the relay
/// opens under the current. Requirement stated here; it FAILS in this model.
#[test]
#[ignore = "pass-4 finding: residual current between P-7's 1 A and the idle comparator's 2.54-3.87 A opens the relay under current (K_HOLD released, RELAY_CMD still held); design question, REV4_NOTES §000"]
fn current_between_1_a_and_the_idle_threshold_never_opens_the_relay_under_load() {
    let mut p = ready(Corner::Nominal);
    p.residual_current = Some((1.5, 20));
    let _ = shock(&mut p);
    assert!(
        p.relay_break_current_a < 1.0,
        "relay opened under {:.2} A (SIMULATED)",
        p.relay_break_current_a
    );
}
