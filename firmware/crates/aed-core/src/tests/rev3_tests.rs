// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests of the design revision 0.3 firmware rules that do not need the
//! time-resolved plant: the delivery sequencer's waits (FW-1, FW-2, FW-3,
//! FW-7), the per-phase caps in the sequence logic (FW-9, D-63) and the
//! configuration (FW-4 … FW-10). The plant-level tests are in
//! `aed-sim/tests/rev3.rs`.

use crate::config::{Config, ConfigError};
use crate::hal::{SequenceEnd, SequenceStatus};
use crate::interlock::{Latch, LatchInputs, LatchTiming};
use crate::sequencer::{Sequencer, SequencerJob, SequencerLines, SequencerState, SequencerTiming};
use aed_types::{Decijoules, Micros, ShockPlan, Volts};

const DT: u32 = 10;

fn plan() -> ShockPlan {
    ShockPlan {
        charge_voltage: Volts(1_950),
        phase1: Micros(5_000),
        interphase: Micros(500),
        phase2: Micros(3_000),
        expected_energy: Decijoules(1_500),
    }
}

fn lines(armed: bool, at_rest: bool) -> SequencerLines {
    SequencerLines {
        armed,
        relay_at_rest: at_rest,
        reads_empty: true,
        seq_active: true,
        current_below_1a: true,
    }
}

#[test]
fn fw12_cmd_ha_is_dropped_if_the_start_is_not_latched_within_0_2_ms() {
    // S-13: a refused start must not leave the high side on (direct current
    // through the patient). With `SEQ_ACT_M_N` never active, every switch
    // command is off 0.2 ms (+ one step) after `CMD_LB`.
    let t = SequencerTiming::from_config(&super::cfg());
    let mut s = Sequencer::new(SequencerJob::Shock(plan()), t);
    let refused = SequencerLines {
        seq_active: false,
        ..lines(true, true)
    };
    run(&mut s, 30_000, refused);
    run(
        &mut s,
        14_000,
        SequencerLines {
            relay_at_rest: false,
            ..refused
        },
    );
    // Lead (200 µs) then phase 1: still on just after the edge ...
    run(
        &mut s,
        300,
        SequencerLines {
            relay_at_rest: false,
            ..refused
        },
    );
    assert!(s.outputs().cmd_lb && s.outputs().cmd_ha);
    // ... and off once 0.2 ms have passed without the latch.
    run(
        &mut s,
        200,
        SequencerLines {
            relay_at_rest: false,
            ..refused
        },
    );
    assert!(matches!(
        s.state,
        SequencerState::Aborted(crate::sequencer::SequencerAbort::StartNotLatched)
    ));
    let o = s.outputs();
    assert!(!o.cmd_ha && !o.cmd_lb && !o.cmd_hb && !o.cmd_la);
}

fn run(seq: &mut Sequencer, us: u32, l: SequencerLines) {
    for _ in 0..us / DT {
        seq.step(l, DT);
    }
}

#[test]
fn nothing_is_commanded_until_the_rail_has_read_armed_for_the_whole_rail_ready_wait() {
    let t = SequencerTiming::from_config(&super::cfg());
    let mut s = Sequencer::new(SequencerJob::Shock(plan()), t);
    run(&mut s, 29_990, lines(true, true));
    assert!(!s.outputs().relay_cmd, "FW-2: not before 30 ms");
    run(&mut s, 20, lines(true, true));
    assert!(s.outputs().relay_cmd);
    // FW-3: a short armed pulse (≤ 7.5 ms of spurious consent) and a break
    // restart the count.
    let mut s = Sequencer::new(SequencerJob::Shock(plan()), t);
    run(&mut s, 7_500, lines(true, true));
    run(&mut s, 10, lines(false, true));
    run(&mut s, 25_000, lines(true, true));
    assert!(
        !s.outputs().relay_cmd,
        "a broken armed reading restarts the wait"
    );
}

#[test]
fn the_high_side_is_commanded_only_14_ms_after_the_last_sample_at_rest() {
    let t = SequencerTiming::from_config(&super::cfg());
    let mut s = Sequencer::new(SequencerJob::Shock(plan()), t);
    run(&mut s, 30_000, lines(true, true));
    run(&mut s, 2_000, lines(true, true)); // relay still at rest
    run(&mut s, 10_000, lines(true, false)); // left rest
    run(&mut s, 50, lines(true, true)); // a bounce back to rest
    run(&mut s, 13_900, lines(true, false));
    assert!(
        !s.outputs().cmd_ha,
        "FW-1: the count restarts on any sample at rest"
    );
    run(&mut s, 200, lines(true, false));
    assert!(s.outputs().cmd_ha && !s.outputs().cmd_lb, "lead");
    run(&mut s, 300, lines(true, false));
    assert!(s.outputs().cmd_lb, "phase 1 after the lead");
}

#[test]
fn the_start_is_given_up_40_ms_after_the_relay_command() {
    let t = SequencerTiming::from_config(&super::cfg());
    let mut s = Sequencer::new(SequencerJob::Shock(plan()), t);
    run(&mut s, 30_000, lines(true, true));
    run(&mut s, 30_000, lines(true, false));
    // Settled after 14 ms: fine. A relay that leaves rest late is not.
    let mut late = Sequencer::new(SequencerJob::Shock(plan()), t);
    run(&mut late, 30_000, lines(true, true));
    run(&mut late, 30_000, lines(true, true));
    run(&mut late, 20_000, lines(true, false));
    assert!(matches!(late.state, SequencerState::Aborted(_)));
    assert!(late.outputs() == Default::default());
    assert!(s.committed());
}

#[test]
fn in_test_mode_the_switches_wait_7_ms_after_the_test_relay() {
    let t = SequencerTiming::from_config(&super::cfg());
    let mut s = Sequencer::new(SequencerJob::Test(plan()), t);
    run(&mut s, 30_000, lines(true, true));
    assert!(s.outputs().btest_cmd && !s.outputs().relay_cmd);
    run(&mut s, 6_990, lines(true, true));
    assert!(!s.outputs().cmd_ha, "FW-7");
    run(&mut s, 20, lines(true, true));
    assert!(s.outputs().cmd_ha);
}

#[test]
fn a_dry_run_is_abandoned_if_the_main_reading_is_not_empty() {
    let t = SequencerTiming::from_config(&super::cfg());
    let mut s = Sequencer::new(SequencerJob::DryRun(plan()), t);
    run(&mut s, 30_000, lines(true, true));
    run(&mut s, 14_000, lines(true, false));
    let charged = SequencerLines {
        reads_empty: false,
        ..lines(true, false)
    };
    run(&mut s, 100, charged);
    assert!(matches!(s.state, SequencerState::Aborted(_)));
    assert!(!s.outputs().cmd_lb);
}

#[test]
fn each_phase_has_its_own_cap() {
    let t = LatchTiming::PROPOSED;
    let active = Latch {
        status: SequenceStatus::Active,
        ..Latch::IDLE
    };
    // Phase 1 held on: cut at the phase-1 cap.
    let mut l = active;
    let mut us = 0;
    while l.status == SequenceStatus::Active {
        l = l.step(
            LatchInputs {
                drive: true,
                ..LatchInputs::default()
            },
            t,
            DT,
        );
        us += DT;
    }
    assert_eq!(
        l.status,
        SequenceStatus::Ended(SequenceEnd::PhaseCapTripped)
    );
    assert!(
        (t.phase1_cap_us..=t.phase1_cap_us + DT).contains(&us),
        "{us} µs"
    );
    // Phase 1 ends, phase 2 held on: cut at the phase-2 cap from its start.
    let mut l = active;
    for _ in 0..100 {
        l = l.step(
            LatchInputs {
                drive: true,
                ..LatchInputs::default()
            },
            t,
            DT,
        );
    }
    for _ in 0..50 {
        l = l.step(LatchInputs::default(), t, DT);
    }
    let mut p2 = 0;
    while l.status == SequenceStatus::Active {
        l = l.step(
            LatchInputs {
                drive: true,
                in_phase2: true,
                ..LatchInputs::default()
            },
            t,
            DT,
        );
        p2 += DT;
    }
    assert_eq!(
        l.status,
        SequenceStatus::Ended(SequenceEnd::PhaseCapTripped)
    );
    assert!(
        (t.phase2_cap_us..=t.phase2_cap_us + 2 * DT).contains(&p2),
        "{p2} µs"
    );
    // A hardware fault latch ends it, and blocks a start.
    let l = active.step(
        LatchInputs {
            drive: true,
            hardware_fault: true,
            ..LatchInputs::default()
        },
        t,
        DT,
    );
    assert_eq!(l.status, SequenceStatus::Ended(SequenceEnd::HardwareFault));
    let armed = Latch {
        status: SequenceStatus::Armed,
        ..Latch::IDLE
    };
    let consent = LatchInputs {
        request: true,
        permit: true,
        relay_on_bridge: true,
        drive: true,
        ..LatchInputs::default()
    };
    for blocked in [
        LatchInputs {
            start_blocked: true,
            ..consent
        },
        LatchInputs {
            hardware_fault: true,
            ..consent
        },
    ] {
        assert_eq!(armed.step(blocked, t, DT).status, SequenceStatus::Armed);
    }
    assert_eq!(armed.step(consent, t, DT).status, SequenceStatus::Active);
}

#[test]
fn the_caps_bands_are_ordered_and_above_the_firmware_maxima() {
    let (e, n, l) = (
        LatchTiming::EARLIEST,
        LatchTiming::PROPOSED,
        LatchTiming::LATEST,
    );
    for (lo, mid, hi) in [
        (e.time_cap_us, n.time_cap_us, l.time_cap_us),
        (e.phase1_cap_us, n.phase1_cap_us, l.phase1_cap_us),
        (e.phase2_cap_us, n.phase2_cap_us, l.phase2_cap_us),
        (e.permit_cap_us, n.permit_cap_us, l.permit_cap_us),
        (e.rearm_us, n.rearm_us, l.rearm_us),
    ] {
        assert!(lo <= mid && mid <= hi);
    }
    let c = Config::default();
    // FW-5: the supervisor's window ends before the hardware's earliest.
    assert!(c.permit_window_ms * 1_000 < e.permit_cap_us);
    // FW-4: the firmware's re-arm wait covers the latest re-arm plus the
    // permit detector's 7.5 ms drop-out and a tick.
    assert!(c.rearm_wait_ms * 1_000 >= l.rearm_us + 7_500 + 1_000);
    // FW-10: the firmware limit sits below the hardware latch's lowest trip.
    assert!(c.overvoltage_limit < Volts(2_073));
}

#[test]
fn the_configuration_refuses_waits_that_do_not_fit_together() {
    let bad = [
        Config {
            armed_min_ms: 40,
            ..Config::default()
        },
        Config {
            relay_settle_ms: 40,
            ..Config::default()
        },
        Config {
            sequence_start_timeout_ms: 60,
            ..Config::default()
        },
        Config {
            permit_window_ms: 60,
            ..Config::default()
        },
        Config {
            battery_load_pulse_max_ms: 2_000,
            ..Config::default()
        },
    ];
    for c in bad {
        assert_eq!(c.validate(), Err(ConfigError::ShockSequence), "{c:?}");
    }
    assert_eq!(Config::default().validate(), Ok(()));
}

/// A shock sequencer stepped to the first step after its last phase
/// (`RelayHold`), with the hardware still reading active.
fn at_relay_hold() -> Sequencer {
    let t = SequencerTiming::from_config(&super::cfg());
    let mut s = Sequencer::new(SequencerJob::Shock(plan()), t);
    run(&mut s, 30_000, lines(true, true));
    run(&mut s, 14_000, lines(true, false));
    for _ in 0..10_000 {
        if matches!(s.state, SequencerState::RelayHold { .. }) {
            return s;
        }
        s.step(lines(true, false), DT);
    }
    panic!("never reached the relay hold");
}

fn step_until_released(s: &mut Sequencer, l: impl Fn(u32) -> SequencerLines) -> Option<u32> {
    for k in 0..20_000_u32 {
        if !s.outputs().relay_cmd {
            return Some(k * DT);
        }
        s.step(l(k * DT), DT);
    }
    None
}

#[test]
fn p7_relay_cmd_falls_at_done_plus_2_ms_with_no_current() {
    // Relay rule P-7 (rev 0.5, K-25, FW5-7): RELAY_CMD is not dropped at
    // the end of the last phase; it falls at SEQ_DONE + 2 ms with I_SHOCK
    // below 1 A. Done comes 40 µs after the phase-2 enable (leg lockout).
    use crate::sequencer::RELAY_HOLD_AFTER_DONE_US;
    let mut s = at_relay_hold();
    let o = s.outputs();
    assert!(o.relay_cmd && !o.cmd_ha && !o.cmd_hb && !o.cmd_la && !o.cmd_lb);
    let released = step_until_released(&mut s, |t| SequencerLines {
        seq_active: t < 40,
        ..lines(true, false)
    })
    .unwrap();
    // Done read at 40 µs (one step later), released 2 ms after it.
    assert!(
        (40 + RELAY_HOLD_AFTER_DONE_US..=40 + RELAY_HOLD_AFTER_DONE_US + 2 * DT)
            .contains(&released),
        "released {released} µs after the last phase"
    );
    assert_eq!(s.state, SequencerState::Done);
    assert!(!s.current_after_end);
}

#[test]
fn p7_current_at_done_plus_2_ms_is_recorded_and_the_relay_falls_when_it_stops() {
    use crate::sequencer::RELAY_HOLD_AFTER_DONE_US;
    // 10 A until 5 ms after done (two failed switches): recorded at done +
    // 2 ms; RELAY_CMD falls at the earlier of "below 1 A" (5 ms) and 16.2 ms.
    let mut s = at_relay_hold();
    let released = step_until_released(&mut s, |t| SequencerLines {
        seq_active: false,
        current_below_1a: t >= 5_000,
        ..lines(true, false)
    })
    .unwrap();
    assert!(s.current_after_end, "current after the end not recorded");
    assert!(released > RELAY_HOLD_AFTER_DONE_US);
    assert!(
        (5_000..=5_000 + 2 * DT).contains(&released),
        "{released} µs"
    );
}

#[test]
fn p7_current_that_never_stops_releases_at_done_plus_seq_hold_off_max() {
    use crate::sequencer::RELAY_HOLD_MAX_AFTER_DONE_US;
    use aed_types::figures::timing::sequencer as ts;
    assert_eq!(
        RELAY_HOLD_MAX_AFTER_DONE_US,
        aed_types::fig::us_of_ms(ts::seq_hold_off_after_done::MAX)
    );
    let mut s = at_relay_hold();
    let released = step_until_released(&mut s, |_| SequencerLines {
        seq_active: false,
        current_below_1a: false,
        ..lines(true, false)
    })
    .unwrap();
    assert!(s.current_after_end);
    assert!(
        (RELAY_HOLD_MAX_AFTER_DONE_US..=RELAY_HOLD_MAX_AFTER_DONE_US + 2 * DT).contains(&released),
        "{released} µs"
    );
}

#[test]
fn p7_a_done_that_never_comes_cannot_hold_the_relay() {
    // FW5-10: the bounds are counted from the latest moment done should
    // have come (`done_after_phase2_end` max, rounded up to whole µs: 71.6 µs
    // → 72 µs since figures issue 6, review 4 U-1; 62.4 → 63 µs at issue 5).
    use crate::sequencer::{DONE_AFTER_PHASE2_MAX_US, RELAY_HOLD_MAX_AFTER_DONE_US};
    use aed_types::figures::timing::sequencer as ts;
    let table = ts::done_after_phase2_end::MAX;
    assert!(f64::from(DONE_AFTER_PHASE2_MAX_US) >= table);
    assert!(f64::from(DONE_AFTER_PHASE2_MAX_US) < table + 1.0);
    assert_eq!(DONE_AFTER_PHASE2_MAX_US, 72);
    let mut s = at_relay_hold();
    let released = step_until_released(&mut s, |_| lines(true, false)).unwrap();
    let bound = DONE_AFTER_PHASE2_MAX_US + RELAY_HOLD_MAX_AFTER_DONE_US;
    assert!(
        (bound..=bound + 2 * DT).contains(&released),
        "{released} µs"
    );
    // Not "current after the end": done was never read.
    assert!(!s.current_after_end);
}
