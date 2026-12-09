// SPDX-License-Identifier: GPL-3.0-or-later
//! Pass 4: FW-14 (the switch and current checks of design §B14.3 at the
//! bridge-test voltage) and FW-16 (T-12, the three bridge injection lines of
//! sheet 13, `BTI_OC`, `BTI_IF`, `BTI_IS`, each gated by `TEST_MODE`, and the
//! sheet-12 fault and kill latches), against the simulated device.
//!
//! SIMULATION ONLY: a hand-written model of a circuit that has not been
//! built. Since figures issue 4 (FW5-1) an injection trips its comparator
//! only at or above the comparator's threshold at the injection node (band
//! top); the protection runs are sampled every 1 ms with 10 µs plant steps.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    missing_docs
)]

use std::cell::RefCell;
use std::rc::Rc;

use aed_core::selftest::LinkSnapshot;
use aed_core::{
    BridgeInjection, BridgeTestOutcome, BridgeTestStep, MainHardware, MainStatus, RescueState,
    SelfTest, SelfTestFailure, SelfTestProgress, Supervisor, TestRequest,
};
use aed_rhythm::synth::{Rhythm, Synth};
use aed_sim::hw::{MainView, SupervisorView};
use aed_sim::{Corner, FigureCorners, Plant, PlantConfig};
use aed_types::Volts;

const CORNERS: [Corner; 3] = [Corner::Low, Corner::Nominal, Corner::High];

struct Bench {
    plant: Rc<RefCell<Plant>>,
    main: MainView,
    sup: SupervisorView,
    supervisor: Supervisor,
    link: Option<LinkSnapshot>,
    seq: u32,
    /// Highest true capacitor voltage while a test permit was given.
    peak_under_test_permit: f64,
}

impl Bench {
    fn new(config: PlantConfig) -> Self {
        let plant = Rc::new(RefCell::new(Plant::new(
            config,
            Synth::new(Rhythm::Asystole, 1),
            1,
        )));
        Bench {
            main: MainView::new(plant.clone()),
            sup: SupervisorView::new(plant.clone()),
            supervisor: Supervisor::new(config.firmware).unwrap(),
            plant,
            link: None,
            seq: 0,
            peak_under_test_permit: 0.0,
        }
    }

    fn tick(&mut self, request: TestRequest, charging: bool, planned: Volts) {
        let _ = self.plant.borrow_mut().step();
        if let Some(r) = self.main.supervisor_report() {
            self.link = Some(aed_core::selftest::LinkSnapshot {
                report: r,
                received_at: self.main.now(),
            });
        }
        self.seq += 1;
        let v = self.main.capacitor_voltage();
        self.main.send_status(&MainStatus {
            sequence: self.seq,
            state: RescueState::SelfTest,
            capacitor_voltage: v,
            planned_voltage: planned,
            armed_for_ms: 0,
            temperature: None,
            test_request: request,
            emptying: false,
            charger_on: charging,
            constants_crc: self.supervisor.config().safety_constants_crc(),
        });
        self.supervisor.tick(&mut self.sup);
        let p = self.plant.borrow();
        if p.test_permit {
            self.peak_under_test_permit = self.peak_under_test_permit.max(p.cap_v);
        }
    }

    fn run(&mut self, st: &mut SelfTest) -> Result<(), SelfTestFailure> {
        for _ in 0..200 {
            self.tick(TestRequest::None, false, Volts(0));
        }
        for _ in 0..30_000 {
            if let SelfTestProgress::Finished(r) = st.step(&mut self.main, self.link) {
                return r.map(|_| ());
            }
            let planned = if st.is_charging() {
                st.test_voltage()
            } else {
                Volts(0)
            };
            self.tick(st.test_request(), st.is_charging(), planned);
        }
        panic!("self-test did not finish");
    }
}

fn config(corner: Corner) -> PlantConfig {
    PlantConfig::default().with_figures(FigureCorners::all(corner))
}

/// The weekly self-test (with T-12) on a plant at `config`, `tweak` applied.
fn weekly(config: PlantConfig, tweak: impl Fn(&mut Plant)) -> (Result<(), SelfTestFailure>, Bench) {
    let mut b = Bench::new(config);
    tweak(&mut b.plant.borrow_mut());
    let mut st = SelfTest::weekly(config.firmware, Volts(400));
    let r = b.run(&mut st);
    (r, b)
}

/// The daily (periodic, no T-12) self-test.
fn daily(config: PlantConfig, tweak: impl Fn(&mut Plant)) -> Result<(), SelfTestFailure> {
    let mut b = Bench::new(config);
    tweak(&mut b.plant.borrow_mut());
    let mut st = SelfTest::periodic(config.firmware, Volts(400));
    b.run(&mut st)
}

const LINES: [BridgeInjection; 3] = BridgeInjection::ALL;

// ----- FW-16 (T-12) -----------------------------------------------------

#[test]
fn t12_passes_on_healthy_units_at_every_corner_and_leaves_every_line_low() {
    for corner in CORNERS {
        let (r, b) = weekly(config(corner), |_| {});
        assert_eq!(r, Ok(()), "{corner:?}");
        let p = b.plant.borrow();
        assert_eq!(p.bti, None, "{corner:?}: an injection line left high");
        assert!(!p.test_permit, "{corner:?}");
        // FW-14: never in test mode above the hardware's own limit.
        assert!(
            b.peak_under_test_permit < p.config.lowv_ok_v,
            "{corner:?}: {:.1} V under the test permit",
            b.peak_under_test_permit
        );
    }
}

#[test]
fn t12_fails_when_a_protection_path_is_dead() {
    for corner in CORNERS {
        for (ch, line) in LINES.iter().enumerate() {
            // The comparator never reports a trip.
            let (r, _) = weekly(config(corner), |p| p.protection_stuck_clear[ch] = true);
            assert_eq!(
                r,
                Err(SelfTestFailure::ProtectionDidNotTrip(*line)),
                "{corner:?} {line:?} comparator dead"
            );
            // The injection network open (no level reaches the comparator).
            let (r, _) = weekly(config(corner), |p| p.injection_scale[ch] = 0.0);
            assert_eq!(
                r,
                Err(SelfTestFailure::ProtectionDidNotTrip(*line)),
                "{corner:?} {line:?} network open"
            );
        }
    }
}

/// The kill latch is proven only by the lead runs (`BTI_IF`, `BTI_IS`):
/// in the phase-1 run the fault latch turns the low side off at once, so
/// the current stops with or without the kill latch and the high side's
/// extra 20–36 µs cannot be seen at a 1 ms sample. The OC run therefore
/// passes with the kill latch dead; the first lead run fails.
#[test]
fn t12_fails_when_the_kill_latch_does_not_act() {
    for corner in CORNERS {
        let (r, _) = weekly(config(corner), |p| p.kill_latch_dead = true);
        assert_eq!(
            r,
            Err(SelfTestFailure::KillLatchDidNotAct(
                BridgeInjection::IdleFast
            )),
            "{corner:?}"
        );
    }
}

#[test]
fn t12_no_injection_run_fails_on_a_stuck_on_injection_gate() {
    for corner in CORNERS {
        for ch in 0..3 {
            let (r, _) = weekly(config(corner), |p| p.injection_gate_stuck_high[ch] = true);
            assert!(r.is_err(), "{corner:?} gate {ch} stuck high passed");
        }
    }
}

#[test]
fn t12_the_supervisor_injects_only_while_it_gives_the_test_permit() {
    // With the supervisor refusing every test permit (none left), no
    // injection line is ever raised and the self-test fails.
    let mut cfg = config(Corner::Nominal);
    cfg.firmware.test_permits_per_self_test = 1;
    let (r, b) = weekly(cfg, |_| {});
    assert!(r.is_err());
    assert_eq!(b.plant.borrow().bti, None);
}

/// A `BTI_*` line stuck high outside test mode in a rescue: the sheet-13
/// AND gate passes nothing without `TEST_MODE`, so once the switch-on
/// self-test is over the rescue shocks exactly as a healthy unit does; the
/// firmware never raises a line in a rescue. (A line already stuck at
/// switch-on is seen by that self-test's test-mode sequences, which trip:
/// the device is then not ready and guides CPR. That is the intended
/// "found at the next self-test" of contract §5.7, shown below too.)
#[test]
fn a_bti_line_stuck_high_has_no_effect_in_a_rescue() {
    use aed_core::RescueState;
    let s = aed_sim::by_name("adult-vf").unwrap();
    let healthy = aed_sim::Simulation::new(&s).unwrap().run();
    assert!(!healthy.shocks.is_empty());
    for line in LINES {
        let mut sim = aed_sim::Simulation::new(&s).unwrap();
        let plant = sim.plant().clone();
        let mut stuck = false;
        while sim.now() < s.duration_ms {
            if !stuck && sim.rescue().state() != RescueState::SelfTest && sim.now() > 100 {
                plant.borrow_mut().bti_stuck_high = Some(line);
                stuck = true;
            }
            sim.step();
        }
        assert!(stuck);
        let r = sim.into_result();
        assert_eq!(r.shocks.len(), healthy.shocks.len(), "{line:?}");
        assert_eq!(r.final_fault, healthy.final_fault, "{line:?}");
        for (a, h) in r.shocks.iter().zip(healthy.shocks.iter()) {
            assert_eq!(a.end, h.end, "{line:?}");
            assert!(
                (a.capacitor_v - h.capacitor_v).abs() < 1.0,
                "{line:?}: {:.1} V vs {:.1} V",
                a.capacitor_v,
                h.capacitor_v
            );
        }
        assert_eq!(
            plant.borrow().bti_high_ms,
            0,
            "{line:?}: the supervisor drove an injection line in the run"
        );
        // Stuck from switch-on: the switch-on self-test trips on it.
        let sim = aed_sim::Simulation::new(&s).unwrap();
        sim.plant().borrow_mut().bti_stuck_high = Some(line);
        let r = sim.run();
        assert!(r.shocks.is_empty(), "{line:?} stuck at switch-on");
        assert!(r.final_fault.is_some(), "{line:?} stuck at switch-on");
    }
}

// ----- FW-14 --------------------------------------------------------------

#[test]
fn fw14_switch_checks_pass_at_every_corner_and_see_real_current() {
    for corner in CORNERS {
        assert_eq!(daily(config(corner), |_| {}), Ok(()), "{corner:?}");
    }
}

#[test]
fn fw14_one_switch_open_or_shorted_fails() {
    for corner in CORNERS {
        for s in BridgeTestStep::ALL {
            let r = daily(config(corner), |p| {
                p.bridge_switch_fault = Some((s, BridgeTestOutcome::DoesNotTurnOn));
            });
            assert!(
                matches!(
                    r,
                    Err(SelfTestFailure::BridgeSwitch(
                        _,
                        BridgeTestOutcome::DoesNotTurnOn
                    ))
                ),
                "{corner:?} {s:?} open: {r:?}"
            );
            let r = daily(config(corner), |p| {
                p.bridge_switch_fault = Some((s, BridgeTestOutcome::DoesNotTurnOff));
            });
            assert_eq!(
                r,
                Err(SelfTestFailure::BridgeSwitch(
                    s,
                    BridgeTestOutcome::DoesNotTurnOff
                )),
                "{corner:?} {s:?} shorted"
            );
        }
    }
}

#[test]
fn fw14_current_sense_dead_fails() {
    for corner in CORNERS {
        let r = daily(config(corner), |p| p.current_sense_dead = true);
        assert_eq!(
            r,
            Err(SelfTestFailure::BridgeSwitch(
                BridgeTestStep::LowSideA,
                BridgeTestOutcome::DoesNotTurnOn
            )),
            "{corner:?}"
        );
    }
}

/// Finding (REV4_NOTES §000): the change order's "charge on the main's
/// reading to 45 V" is refused at the corner where the main reads low and
/// the supervisor high by their full D-28 error (true ≈ 52.5 V: the
/// supervisor reads ≈ 60 V, over its 50 V test-permit limit, and `LOWV_OK`
/// at its lowest trip, 50.4 V, has already fallen). The figures-derived
/// 31 V passes there.
#[test]
fn fw14_the_45_v_target_is_refused_at_the_sensor_corner_and_31_v_is_not() {
    let corner = FigureCorners {
        main_sensor: Corner::Low,
        supervisor_sensor: Corner::High,
        charger_stop: Corner::Low,
        ..FigureCorners::all(Corner::Nominal)
    };
    let base = PlantConfig::default().with_figures(corner);
    assert_eq!(base.firmware.bridge_test_reading, Volts(31));
    assert_eq!(daily(base, |_| {}), Ok(()));
    let mut order = base;
    order.firmware.bridge_test_reading = Volts(45);
    order.firmware.bridge_test_max_reading = Volts(48);
    let r = daily(order, |_| {});
    assert!(r.is_err(), "45 V passed at the corner: {r:?}");
}

// ----- revision 0.5, batch 1 (REV5_NOTES §R5-1) -------------------------------

/// FW5-1 (figures issue 4, R-2): an injection that reaches its comparator
/// below the comparator's threshold at the injection node does not trip it,
/// so T-12 fails (before issue 4 the plant counted any level above zero).
/// Half the lowest injection is under every band top (the margins are
/// 1.37–7.7 ×).
#[test]
fn fw5_1_an_injection_below_the_node_threshold_does_not_trip_t12() {
    for (ch, line) in LINES.iter().enumerate() {
        let (r, _) = weekly(config(Corner::Low), |p| {
            let trip = p.config.injection_trip_v[ch];
            let level = p.config.injection_v[ch];
            p.injection_scale[ch] = 0.9 * trip / level;
        });
        assert_eq!(
            r,
            Err(SelfTestFailure::ProtectionDidNotTrip(*line)),
            "{line:?}: an injection under the threshold tripped"
        );
        // Just at the threshold it trips.
        let (r, _) = weekly(config(Corner::Low), |p| {
            let trip = p.config.injection_trip_v[ch];
            let level = p.config.injection_v[ch];
            p.injection_scale[ch] = 1.001 * trip / level;
        });
        assert_eq!(r, Ok(()), "{line:?} at the threshold");
    }
}

/// FW5-1 (R-4): with an `I_SHOCK` offset at the table's requirement
/// (`i_shock_offset_noise_low`, ±20 mA), FW-14 and T-12 still pass at every
/// corner, and the switch-open fault is still found.
#[test]
fn fw5_1_fw14_holds_with_the_i_shock_offset_at_its_requirement() {
    let off = aed_types::figures::thresholds::bridge::i_shock_offset_noise_low::MAX / 1_000.0;
    for corner in CORNERS {
        for sign in [-1.0, 1.0] {
            let mut c = config(corner);
            c.i_shock_offset_a = sign * off;
            assert_eq!(daily(c, |_| {}), Ok(()), "{corner:?} offset {sign}");
            let r = daily(c, |p| {
                p.bridge_switch_fault =
                    Some((BridgeTestStep::LowSideA, BridgeTestOutcome::DoesNotTurnOn));
            });
            assert!(
                matches!(
                    r,
                    Err(SelfTestFailure::BridgeSwitch(
                        _,
                        BridgeTestOutcome::DoesNotTurnOn
                    ))
                ),
                "{corner:?} offset {sign}: {r:?}"
            );
        }
    }
}

/// FW5-3: a charger stop reading "at stop" with the capacitor empty (a
/// comparator stuck, or powered up wrong with no power-on reset) fails the
/// self-test before its first charge.
#[test]
fn fw5_3_a_stop_reading_at_stop_before_the_self_test_charge_fails_it() {
    for stuck in [(true, false), (false, true)] {
        let r = daily(config(Corner::Nominal), |p| p.stop_stuck_at_stop = stuck);
        assert_eq!(r, Err(SelfTestFailure::ChargerStopsEarly), "{stuck:?}");
    }
}
