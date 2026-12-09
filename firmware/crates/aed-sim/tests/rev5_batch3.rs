// SPDX-License-Identifier: GPL-3.0-or-later
//! Design revision 0.5, firmware batch 3 (firmware/REV5_NOTES.md §R5-3):
//! FW5-6 (the low-voltage bridge test: the accepted floor and the charge-stop
//! overshoot bound), FW5-7 (relay rule P-7, K-25, and "current after the
//! end"), FW5-8 (the T-6 timing rule of K-26) and FW5-10 (sheet 12's leg
//! lockouts, K-29 form, in the plant).
//!
//! SIMULATION ONLY: a hand-written model of a circuit that has not been
//! built. Every hardware number comes from `aed_types::figures` unless a
//! comment says it is not a table key (those are figure requests).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::too_many_lines,
    clippy::float_cmp,
    clippy::indexing_slicing,
    clippy::assertions_on_constants,
    clippy::manual_range_contains,
    missing_docs
)]

use std::cell::RefCell;
use std::rc::Rc;

use aed_core::config::bridge_test_floor_from_figures;
use aed_core::level_tests::{LevelFailure, LevelProgress, WeeklyLevelTest};
use aed_core::selftest::{LinkSnapshot, LOW_CHARGE_OVERSHOOT_V};
use aed_core::sequencer::SequencerJob;
use aed_core::supervisor::{OVP_RESET_EMPTY_MS, OVP_TEST_AFTER_RESET_MS};
use aed_core::{
    Config, FaultKind, MainHardware, MainStatus, RescueState, SelfTest, SelfTestFailure,
    SelfTestProgress, Supervisor, TestRequest,
};
use aed_rhythm::synth::{Rhythm, Synth};
use aed_sim::hw::{MainView, SupervisorView};
use aed_sim::{Corner, Fault, FigureCorners, Plant, PlantConfig, Scenario, ShockEnd, Simulation};
use aed_types::figures as f;
use aed_types::{Ohms, PatientMode, ShockPlan, ShockPlanner, Volts};
use aed_waveform::{BtePlanner, WaveformConfig};

const CORNERS: [Corner; 3] = [Corner::Low, Corner::Nominal, Corner::High];

// ----- a two-controller bench for the self-test and the weekly level test ---

struct Bench {
    plant: Rc<RefCell<Plant>>,
    main: MainView,
    sup: SupervisorView,
    supervisor: Supervisor,
    link: Option<LinkSnapshot>,
    seq: u32,
}

impl Bench {
    fn new(config: PlantConfig, seed: u32) -> Self {
        let plant = Rc::new(RefCell::new(Plant::new(
            config,
            Synth::new(Rhythm::Asystole, 1),
            seed,
        )));
        Bench {
            main: MainView::new(plant.clone()),
            sup: SupervisorView::new(plant.clone()),
            supervisor: Supervisor::new(config.firmware).unwrap(),
            plant,
            link: None,
            seq: 0,
        }
    }

    fn tick(&mut self, request: TestRequest, charging: bool, planned: Volts, emptying: bool) {
        let _ = self.plant.borrow_mut().step();
        if let Some(r) = self.main.supervisor_report() {
            self.link = Some(LinkSnapshot {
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
            emptying,
            charger_on: charging,
            constants_crc: self.supervisor.config().safety_constants_crc(),
        });
        self.supervisor.tick(&mut self.sup);
    }
}

/// The daily self-test (it includes the low-voltage bridge test, FW-14) on
/// a plant; `watch` sees the plant every ms.
fn daily(
    config: PlantConfig,
    seed: u32,
    tweak: impl Fn(&mut Plant),
    mut watch: impl FnMut(&Plant),
) -> Result<(), SelfTestFailure> {
    let mut b = Bench::new(config, seed);
    tweak(&mut b.plant.borrow_mut());
    for _ in 0..200 {
        b.tick(TestRequest::None, false, Volts(0), false);
    }
    let mut st = SelfTest::periodic(config.firmware, Volts(400));
    for _ in 0..30_000 {
        if let SelfTestProgress::Finished(r) = st.step(&mut b.main, b.link) {
            return r.map(|_| ());
        }
        let planned = if st.is_charging() {
            st.test_voltage()
        } else {
            Volts(0)
        };
        b.tick(st.test_request(), st.is_charging(), planned, false);
        watch(&b.plant.borrow());
    }
    panic!("self-test did not finish");
}

// ----- FW5-6: the low-voltage bridge test ------------------------------------

/// R5-F1 answered: at the firmware's floor (24 V reading) a healthy unit
/// always reads at least `current_present` on `I_SHOCK` with the main's
/// reading high by its full error, the test load at its top, the bridge's
/// internal resistance at its top and `I_SHOCK` low by its offset-plus-noise
/// requirement (20 mA). At issue 4–5's 18 V it did not (historical, typed
/// below). With the reading's 3 V noise added too the floor would be 27 V,
/// above what the bleed-back leaves at the low sensor corner after the
/// re-hold's droop (finding R5-F14). [CALC]
///
/// Figures issue 6 (review 4 U-5): the table's `bridge_test_reading` min IS
/// the firmware's floor (24 V), `internal_resistance` has a max (5.2 Ω,
/// used here; batch 3 used the nominal 5 Ω because the table had no max),
/// and the charger-off reading noise the single-sample floor relies on is
/// `main_reading_noise_charger_off` (≤ 0.2 V): the floor must still clear
/// the threshold with that noise taken off the reading.
#[test]
fn fw5_6_at_the_floor_a_healthy_unit_always_clears_current_present() {
    use f::sensors as fs;
    /// Issue 4–5's `bridge_test_reading` min, volts. HISTORICAL (finding
    /// R5-F1); the table has said 24 V since issue 6.
    const ISSUE_5_FLOOR_V: f64 = 18.0;
    let c = Config::default();
    let floor = bridge_test_floor_from_figures();
    assert_eq!(floor, 24.0);
    assert_eq!(floor, f::bridge::bridge_test_reading::MIN);
    assert_eq!(f64::from(c.bridge_test_min_reading.0), floor);
    let worst_ma = |reading: f64, noise: f64| {
        let true_v =
            (reading - fs::main_error_abs::MAX - noise) / (1.0 + fs::main_error_pct::MAX / 100.0);
        let ohms = f::bridge::test_load::MAX + f::bridge::internal_resistance::MAX;
        true_v / ohms * 1_000.0 - f::thresholds::bridge::i_shock_offset_noise_low::MAX
    };
    let at_floor = worst_ma(floor, 0.0);
    let below = worst_ma(floor - 1.0, 0.0);
    let old = worst_ma(ISSUE_5_FLOOR_V, 0.0);
    let quiet = worst_ma(floor, fs::main_reading_noise_charger_off::MAX);
    let noisy = worst_ma(floor, fs::main_reading_noise_allowed::MAX);
    println!(
        "worst I_SHOCK reading: {at_floor:.1} mA at {floor} V ({quiet:.1} mA with {} V charger-off noise), {below:.1} mA at {} V, {old:.1} mA at issue 5's 18 V; {noisy:.1} mA at {floor} V with 3 V of reading noise (threshold {} mA) [CALC]",
        fs::main_reading_noise_charger_off::MAX,
        floor - 1.0,
        f::thresholds::bridge::current_present::NOM
    );
    assert!(at_floor >= f::thresholds::bridge::current_present::NOM);
    assert!(quiet >= f::thresholds::bridge::current_present::NOM);
    assert!(below < f::thresholds::bridge::current_present::NOM);
    assert!(old < f::thresholds::bridge::current_present::NOM);
    // U-5's open point, kept visible: the floor does not hold with the
    // charging noise allowance on the same sample (K-42).
    assert!(noisy < f::thresholds::bridge::current_present::NOM);
    // The window is not empty: the bleed-back ends at or below the target
    // less the noise (28 V), above the floor, and below the max.
    assert!(c.bridge_test_min_reading.0 < c.bridge_test_reading.0 - 3);
    assert!(c.bridge_test_reading <= c.bridge_test_max_reading);
}

/// A healthy unit passes the bridge test at every corner the plant has for
/// it: every figure low / nominal / high, the test load at either end, the
/// `I_SHOCK` offset at ±20 mA, both readings' noise 0 or the table's
/// allowance (`main_reading_noise_allowed`, `supervisor_reading_noise_allowed`,
/// 3 V each; three
/// seeds): every switch check reads current present. A healthy unit whose reading lands below the floor after
/// the bleed-back tops up and settles again instead of failing. [SIM]
#[test]
fn fw5_6_a_healthy_unit_passes_the_bridge_test_at_every_corner() {
    let off = f::thresholds::bridge::i_shock_offset_noise_low::MAX / 1_000.0;
    let mut runs = 0;
    for corner in CORNERS {
        for load in [Corner::Low, Corner::High] {
            for sign in [-1.0, 1.0] {
                for (noise, seed) in [(0.0, 1), (1.0, 1), (1.0, 2), (1.0, 3)] {
                    let mut cfg = PlantConfig::default().with_figures(FigureCorners {
                        test_load: load,
                        ..FigureCorners::all(corner)
                    });
                    cfg.i_shock_offset_a = sign * off;
                    let cfg = cfg.with_reading_noise_allowed(noise);
                    let r = daily(cfg, seed, |_| {}, |_| {});
                    runs += 1;
                    assert_eq!(
                        r,
                        Ok(()),
                        "{corner:?} load {load:?} offset {sign} noise {noise} seed {seed}"
                    );
                }
            }
        }
    }
    println!("{runs} healthy daily self-tests pass (SIMULATED)");
}

/// The charge stop of the bridge-test charge stays inside the table's bound
/// (2 ms × `rate_low_voltage` max + `cycle_overshoot_low_voltage`, 10.33 V):
/// the true voltage after the firmware lowers `CHG_RUN` rises by no more,
/// at every corner (the fast charger is the low `charge_time` corner,
/// 4,840 V/s). [SIM; the plant's charger stops in the step after the
/// decision and has no last-cycle overshoot, so it shows 0 V here: this
/// checks the firmware's side only.] Measured from the decision, not from
/// the target: the decision's reading lags (finding R5-F12).
#[test]
fn fw5_6_the_charge_stop_overshoot_stays_inside_the_tables_bound() {
    let bound = LOW_CHARGE_OVERSHOOT_V;
    assert!((bound - 10.33).abs() < 0.01, "{bound}");
    for corner in CORNERS {
        let cfg = PlantConfig::default().with_figures(FigureCorners::all(corner));
        // (true V when CHG_RUN fell, highest true V before the next charge).
        let mut was_on = false;
        let mut prev_v = 0.0;
        let mut stop_at: Option<f64> = None;
        let mut worst: f64 = 0.0;
        let mut peak: f64 = 0.0;
        let mut stops = 0;
        let mut highest: f64 = 0.0;
        let mut permit_above_true_max = false;
        let r = daily(
            cfg,
            1,
            |_| {},
            |p| {
                let on = p.charger_target.is_some();
                permit_above_true_max |=
                    p.test_permit && p.cap_v > f::bridge::bridge_test_true::MAX;
                if was_on && !on && p.cap_v < 100.0 {
                    // The true voltage when the firmware decided (the end of
                    // the last step with `CHG_RUN` high).
                    stop_at = Some(prev_v);
                    peak = p.cap_v;
                    stops += 1;
                }
                prev_v = p.cap_v;
                if let Some(s) = stop_at {
                    if on {
                        worst = worst.max(peak - s);
                        stop_at = None;
                    } else {
                        peak = peak.max(p.cap_v);
                        highest = highest.max(peak);
                    }
                }
                was_on = on;
            },
        );
        if let Some(s) = stop_at {
            worst = worst.max(peak - s);
        }
        println!("{corner:?}: {stops} low-voltage stop(s), overshoot after CHG_RUN fell {worst:.2} V (bound {bound:.2} V), highest true voltage {highest:.1} V (SIMULATED)");
        assert_eq!(r, Ok(()), "{corner:?}");
        assert!(stops >= 1, "{corner:?}");
        // The reading's lag lets the true voltage run past the target (to
        // ≈ 63 V at the fast corner, finding R5-F12); the bleed-back brings
        // it down before any test permit: never a permit above
        // `bridge_test_true` max (39 V).
        assert!(!permit_above_true_max, "{corner:?}");
        assert!(worst <= bound, "{corner:?}: {worst:.2} V");
    }
}

/// A charger that keeps running after `CHG_RUN` falls on the bridge-test
/// charge (stuck on) never gets a bridge test: the self-test fails and no
/// test permit is given. In the plant the hardware's `HOLD_OK` gate stops
/// it while the main bleeds back and it restarts (after its start delay)
/// once the path is re-held; the re-hold watch ([`REHOLD_WATCH_MS`] in
/// `selftest.rs`) sees the rise before the permit is asked for. Before
/// batch 3 the permit was given and only `LOWV_OK` kept the test rail down
/// (`TestRailDidNotRise`; finding R5-F13). [SIM]
#[test]
fn fw5_6_a_charger_that_runs_on_after_the_low_voltage_stop_fails_the_test() {
    let cfg = PlantConfig::default().with_figures(FigureCorners::all(Corner::Nominal));
    let mut permit = false;
    let mut b = Bench::new(cfg, 1);
    for _ in 0..200 {
        b.tick(TestRequest::None, false, Volts(0), false);
    }
    let mut st = SelfTest::periodic(cfg.firmware, Volts(400));
    let mut was_on = false;
    let mut r = None;
    for _ in 0..30_000 {
        if let SelfTestProgress::Finished(x) = st.step(&mut b.main, b.link) {
            r = Some(x.map(|_| ()));
            break;
        }
        let planned = if st.is_charging() {
            st.test_voltage()
        } else {
            Volts(0)
        };
        b.tick(st.test_request(), st.is_charging(), planned, false);
        let mut p = b.plant.borrow_mut();
        let on = p.charger_target.is_some();
        if was_on && !on && p.cap_v < 100.0 && !p.has_fault(Fault::ChargerStuckOn) {
            p.inject(Fault::ChargerStuckOn);
        }
        was_on = on;
        permit |= p.test_permit && p.has_fault(Fault::ChargerStuckOn);
    }
    let r = r.expect("self-test did not finish");
    println!("charger runs on after the low-voltage stop: {r:?} (SIMULATED)");
    assert_eq!(r, Err(SelfTestFailure::Overvoltage));
    assert!(!permit, "a test permit was given");
}

// ----- FW5-7: relay rule P-7 and "current after the end" --------------------

fn vf_scenario(name: &str) -> Scenario {
    let mut s = Scenario::base(name, "rev 0.5 batch 3");
    s.pad_ohms = 80.0;
    s.rhythm = Rhythm::coarse_vf();
    // The rhythm stays shockable: a further shock would be advised.
    s.after_shock = vec![Some(Rhythm::coarse_vf())];
    s.duration_ms = 60_000;
    s
}

/// 1.5 A keeps flowing for 20 ms after the end of a rescue shock (two
/// failed switches): the board layer's P-7 records "current after the end";
/// the rescue releases its hold at once, the supervisor follows, no further
/// shock, fault (not ready), CPR guidance. A healthy unit never reports it.
#[test]
fn fw5_7_current_after_the_end_faults_the_rescue_and_no_further_shock() {
    for corner in CORNERS {
        let mut s = vf_scenario("fw5-7");
        s.plant = PlantConfig::default().with_figures(FigureCorners::all(corner));
        let mut sim = Simulation::new(&s).unwrap();
        sim.plant().borrow_mut().residual_current = Some((1.5, 20));
        let mut seen_at = None;
        let mut released_at = None;
        while sim.now() < s.duration_ms {
            sim.step();
            let p = sim.plant().borrow();
            if p.current_after_end && seen_at.is_none() {
                seen_at = Some(sim.now());
            }
            if seen_at.is_some() && released_at.is_none() && !p.main_hold && !p.supervisor_hold {
                released_at = Some(sim.now());
            }
        }
        let r = sim.into_result();
        let seen = seen_at.expect("not reported");
        let released = released_at.expect("holds not released");
        println!(
            "{corner:?}: current after the end seen at {seen} ms, both holds released at {released} ms; {} shock(s), {:?} (SIMULATED)",
            r.shocks.len(),
            r.final_fault
        );
        assert_eq!(r.shocks.len(), 1, "{corner:?}: a further shock");
        assert_eq!(
            r.final_fault,
            Some(FaultKind::CurrentAfterEnd),
            "{corner:?}"
        );
        assert_eq!(r.final_state, RescueState::Fault, "{corner:?}");
        assert!(released.saturating_sub(seen) <= 10, "{corner:?}");
        assert!(r
            .prompts
            .iter()
            .any(|(_, p)| *p == aed_core::Prompt::DeviceFaultContinueCpr));
    }
    // A healthy unit: no report, no fault.
    let s = vf_scenario("fw5-7-healthy");
    let r = Simulation::new(&s).unwrap().run();
    assert_eq!(r.final_fault, None);
    assert!(!r.shocks.is_empty());
}

// ----- FW5-8: T-6 timing ------------------------------------------------------

/// What the weekly level test did with the two latch lines, ms.
#[derive(Debug, Default)]
struct OvpTrace {
    rst_rise: Vec<u32>,
    rst_fall: Vec<u32>,
    test_rise: Vec<u32>,
    test_fall: Vec<u32>,
    /// `CHG_RUN` rises.
    chg_rise: Vec<u32>,
    trip: Option<u32>,
    /// `OVP_RST` high time (ms) at the trip.
    rst_high_at_trip: Option<u32>,
    /// ms both readings had read empty, without a break, at each `OVP_RST` rise.
    empty_for_at_rst: Vec<u32>,
}

fn weekly(corner: Corner, tweak: impl Fn(&mut Plant)) -> (Result<(), LevelFailure>, OvpTrace) {
    let cfg = PlantConfig::default().with_figures(FigureCorners::all(corner));
    let c = Config::default();
    let full = BtePlanner::new(WaveformConfig::default())
        .unwrap()
        .plan(PatientMode::Adult, Ohms(80))
        .map(|pl| pl.charge_voltage)
        .unwrap();
    let mut b = Bench::new(cfg, 1);
    tweak(&mut b.plant.borrow_mut());
    let mut t = WeeklyLevelTest::new();
    let mut tr = OvpTrace::default();
    let (mut rst, mut test, mut chg, mut latched) = (false, false, false, false);
    let mut rst_since = 0_u32;
    let mut empty_since: Option<u32> = None;
    for i in 0..60_000_u32 {
        if i >= 200 {
            if let LevelProgress::Finished(r) = t.step(&c, &mut b.main, b.link) {
                return (r, tr);
            }
        }
        let req = if i >= 200 {
            t.test_request()
        } else {
            TestRequest::None
        };
        let planned = if t.is_charging() { full } else { Volts(0) };
        b.tick(req, t.is_charging(), planned, t.emptying());
        let p = b.plant.borrow();
        let now = p.now_ms;
        let both_empty = c.reads_empty(p.main_volts()) && c.reads_empty(p.supervisor_volts());
        if both_empty {
            empty_since.get_or_insert(now);
        } else {
            empty_since = None;
        }
        if p.ovp_reset && !rst {
            tr.rst_rise.push(now);
            rst_since = now;
            tr.empty_for_at_rst
                .push(empty_since.map_or(0, |e| now.saturating_sub(e)));
        }
        if !p.ovp_reset && rst {
            tr.rst_fall.push(now);
        }
        if p.ovp_test && !test {
            tr.test_rise.push(now);
        }
        if !p.ovp_test && test {
            tr.test_fall.push(now);
        }
        let on = p.charger_target.is_some();
        if on && !chg {
            tr.chg_rise.push(now);
        }
        if p.ovp_latched && !latched && tr.trip.is_none() {
            tr.trip = Some(now);
            tr.rst_high_at_trip = p.ovp_reset.then(|| now.saturating_sub(rst_since));
        }
        (rst, test, chg, latched) = (p.ovp_reset, p.ovp_test, on, p.ovp_latched);
    }
    panic!("weekly level test never finished");
}

/// K-26's timing rule on a healthy unit at every corner: `OVP_RST` rises at
/// the re-hold; `OVP_TEST` and the main's `CHG_RUN` rise at least 20 ms later
/// (after the coupling's decay); `OVP_RST` is high through the trip, the
/// coupling's decay long over (the latch is not held clear); `OVP_RST` falls
/// only after `OVP_TEST` has fallen; the reset edge afterwards comes only
/// once both readings have read empty for `OVP_RESET_EMPTY_MS`. [SIM]
#[test]
fn fw5_8_t6_line_order_and_timing_on_a_healthy_unit() {
    let decay_max_ms = aed_sim::HwTiming::LATEST.ovp_reset_coupling_us / 1_000;
    assert!(OVP_TEST_AFTER_RESET_MS > decay_max_ms);
    // Since figures issue 6 (review 4 N-5, K-48) both come from the table:
    // the plant's decay is `ovp_rst_coupling_decay` (7.9–14 ms; typed as
    // 8 / 11 / 14 ms before) and the firmware's wait `ovp_test_after_reset`.
    use aed_types::fig::us_of_ms;
    assert_eq!(
        aed_sim::HwTiming::EARLIEST.ovp_reset_coupling_us,
        us_of_ms(f::limits::ovp_rst_coupling_decay::MIN)
    );
    assert_eq!(
        aed_sim::HwTiming::LATEST.ovp_reset_coupling_us,
        us_of_ms(f::limits::ovp_rst_coupling_decay::MAX)
    );
    assert_eq!(
        f64::from(OVP_TEST_AFTER_RESET_MS),
        f::limits::ovp_test_after_reset::MIN
    );
    assert!(f64::from(OVP_TEST_AFTER_RESET_MS) > f::limits::ovp_rst_coupling_decay::MAX);
    for corner in CORNERS {
        let (r, tr) = weekly(corner, |_| {});
        println!("{corner:?}: {r:?} {tr:?} (SIMULATED)");
        assert_eq!(r, Ok(()), "{corner:?}");
        let rise = *tr.rst_rise.first().expect("OVP_RST never rose");
        let test_rise = *tr.test_rise.first().expect("OVP_TEST never rose");
        assert!(test_rise >= rise + OVP_TEST_AFTER_RESET_MS, "{corner:?}");
        // The charge after the re-hold (the last CHG_RUN rise before the trip).
        let trip = tr.trip.expect("no trip");
        let chg = tr
            .chg_rise
            .iter()
            .copied()
            .filter(|&t| t >= rise && t <= trip)
            .min()
            .expect("no charge after OVP_RST");
        assert!(
            chg >= rise + OVP_TEST_AFTER_RESET_MS,
            "{corner:?}: CHG_RUN at {chg}, OVP_RST at {rise}"
        );
        // Held high through the trip, the coupling's decay over.
        let held = tr.rst_high_at_trip.expect("OVP_RST not high at the trip");
        assert!(held >= decay_max_ms, "{corner:?}: {held} ms");
        // OVP_RST falls only after OVP_TEST.
        let test_fall = *tr.test_fall.first().unwrap();
        let rst_fall = *tr.rst_fall.first().unwrap();
        assert!(rst_fall > test_fall, "{corner:?}");
        // The reset edge afterwards: both readings empty long enough.
        assert_eq!(tr.rst_rise.len(), 2, "{corner:?}: {:?}", tr.rst_rise);
        assert!(tr.rst_rise[1] > rst_fall);
        assert!(
            tr.empty_for_at_rst[1] >= OVP_RESET_EMPTY_MS,
            "{corner:?}: empty for {} ms",
            tr.empty_for_at_rst[1]
        );
    }
}

/// With the reset coupling capacitor shorted, `OVP_RST` held high holds the
/// latch clear and T-6 fails "did not trip", at every corner. [SIM]
#[test]
fn fw5_8_a_shorted_reset_coupling_is_still_caught() {
    for corner in CORNERS {
        let (r, tr) = weekly(corner, |p| p.inject(Fault::OvpResetCouplingShorted));
        assert_eq!(r, Err(LevelFailure::OvpDidNotTrip), "{corner:?}");
        assert!(tr.trip.is_none());
    }
}

/// Why the 20 ms: in the plant a healthy coupling holds the latch clear
/// while its edge decays (8–14 ms, typed: not a table key). A trip demanded
/// 5 ms after `OVP_RST` rose waits for the decay; 20 ms after, it trips at
/// once. [SIM, model of §V5.8]
#[test]
fn fw5_8_a_trip_inside_the_coupling_decay_is_held_off_and_after_20_ms_is_not() {
    for corner in CORNERS {
        let decay_ms = match corner {
            Corner::Low => aed_sim::HwTiming::EARLIEST,
            Corner::Nominal => aed_sim::HwTiming::NOMINAL,
            Corner::High => aed_sim::HwTiming::LATEST,
        }
        .ovp_reset_coupling_us
            / 1_000;
        for (after_ms, held_off) in [(5_u32, true), (OVP_TEST_AFTER_RESET_MS, false)] {
            let cfg = PlantConfig::default().with_figures(FigureCorners::all(corner));
            let mut p = Plant::new(cfg, Synth::new(Rhythm::Asystole, 1), 1);
            p.main_hold = true;
            p.supervisor_hold = true;
            for _ in 0..60 {
                let _ = p.step();
            }
            // Above the OVP_TEST trip, below the real one.
            p.cap_v = f::limits::ovp_test_trip::MAX + 40.0;
            p.ovp_reset = true;
            for _ in 0..after_ms {
                let _ = p.step();
            }
            p.ovp_test = true;
            let _ = p.step();
            let at_once = p.ovp_latched;
            let mut ms = 1;
            while !p.ovp_latched && ms < 50 {
                let _ = p.step();
                ms += 1;
            }
            println!(
                "{corner:?}: OVP_TEST {after_ms} ms after OVP_RST: trips at once {at_once}, after {ms} ms (SIMULATED)"
            );
            assert!(p.ovp_latched, "{corner:?}: never tripped");
            assert_eq!(!at_once, held_off, "{corner:?} {after_ms} ms");
            if held_off {
                assert!(after_ms + ms >= decay_ms, "{corner:?}");
            }
        }
    }
}

// ----- FW5-10: sheet 12's leg lockouts in the plant ----------------------------

fn plan(mode: PatientMode, ohms: u16) -> ShockPlan {
    BtePlanner::new(WaveformConfig::default())
        .unwrap()
        .plan(mode, Ohms(ohms))
        .unwrap()
}

/// The firmware's inter-phase gap (500 µs) stays at or above the hardware's
/// shortest (`interphase_gap_min`, 364 µs) in every plan.
#[test]
fn fw5_10_the_interphase_gap_stays_above_the_hardwares_minimum() {
    for mode in [PatientMode::Adult, PatientMode::Child] {
        for ohms in [25_u16, 50, 80, 120, 175] {
            let p = plan(mode, ohms);
            assert!(
                f64::from(p.interphase.0) >= f::timing::sequencer::interphase_gap_min::MIN,
                "{mode:?} {ohms} Ω: {} µs",
                p.interphase.0
            );
        }
    }
}

/// A rescue shock through the board layer's sequencer on a bare plant in
/// 1 µs steps, the hardware at `corner`, the idle detectors clearing in
/// `clear_us`. Returns the record and the plan.
fn shock_with_idle_clear(corner: Corner, clear_us: f64) -> (aed_sim::ShockRecord, ShockPlan) {
    let pl = plan(PatientMode::Adult, 80);
    let mut cfg = PlantConfig::default().with_figures(FigureCorners::all(corner));
    cfg.shock_step_us = 1;
    cfg.hw.idle_clear_us = clear_us;
    let mut p = Plant::new(cfg, Synth::new(Rhythm::Asystole, 1), 1);
    p.pad_ohms = Some(80.0);
    p.main_hold = true;
    p.supervisor_hold = true;
    for _ in 0..40 {
        let _ = p.step();
    }
    p.cap_v = f64::from(pl.charge_voltage.0);
    p.set_coil_supply(true);
    for _ in 0..300 {
        let _ = p.step();
    }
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
    for _ in 0..50 {
        let _ = p.step();
    }
    (*p.shocks.last().expect("no shock"), pl)
}

/// WP-D's finding, in the plant: with the lockout at its minimum (the low
/// timing corner) idle detectors that clear within the requirement keep
/// phase 2; detectors that clear later than the lockout lose it (the idle
/// paths arm while they still read phase 1's current: fault latch, sequence
/// ended as a hardware fault). At the top of the lockout a detector at 60 µs
/// still passes. Also: `DONE` comes `done_after_phase2_end` after the
/// phase-2 enable. [SIM, 1 µs steps] Figures issue 6 (review 4 U-1): lockout
/// 34.9–71.4 µs, requirement 33 µs, so the cases are 33 / 36 µs at the low
/// corner and 60 / 73 µs at the high (issue 5: 39.0–62.3 µs, 36 / 40 and
/// 60 / 64 µs). Same meaning: the requirement keeps phase 2, one step past
/// the lockout loses it.
#[test]
fn fw5_10_an_idle_detector_clearing_inside_the_lockout_keeps_phase_2_and_a_later_one_loses_it() {
    use f::timing::sequencer as ts;
    let req = ts::idle_clear_requirement::MAX;
    for (corner, lockout) in [
        (Corner::Low, ts::leg_lockout::MIN),
        (Corner::High, ts::leg_lockout::MAX),
    ] {
        let keep = if corner == Corner::Low { req } else { 60.0 };
        let lose = lockout.ceil() + 1.0;
        let (ok, pl) = shock_with_idle_clear(corner, keep);
        let (lost, _) = shock_with_idle_clear(corner, lose);
        println!(
            "{corner:?} (lockout {lockout} µs): clear {keep} µs → {:?} {:.1} J; clear {lose} µs → {:?} {:.1} J (SIMULATED)",
            ok.end, ok.integrated_j, lost.end, lost.integrated_j
        );
        assert_eq!(ok.end, ShockEnd::Completed, "{corner:?}");
        assert_eq!(lost.end, ShockEnd::HardwareFault, "{corner:?}");
        assert!(
            lost.integrated_j < ok.integrated_j * 0.95,
            "{corner:?}: phase 2 not lost"
        );
        // DONE after the phase-2 enable fell: the sequence ran the planned
        // phases plus the lead-to-latch offset; what remains is DONE's delay.
        let planned_us = u64::from(pl.phase1.0 + pl.interphase.0 + pl.phase2.0);
        let ran = ok.end_us - ok.start_us;
        let extra = ran as f64 - planned_us as f64;
        println!("{corner:?}: DONE {extra:.0} µs after the planned end (SIMULATED)");
        assert!(
            extra >= ts::done_after_phase2_end::MIN - 2.0
                && extra <= ts::done_after_phase2_end::MAX + 2.0,
            "{corner:?}: {extra} µs"
        );
    }
}

/// The requirement has margin at every timing corner: the requirement
/// (33 µs since figures issue 6; 36 µs before) is below the lockout's
/// minimum (34.9 µs with the gates' maximum leakage), and a healthy detector (the
/// table's `idle_clear` band) keeps phase 2 at every corner. [SIM]
#[test]
fn fw5_10_healthy_idle_detectors_keep_phase_2_at_every_corner() {
    use f::timing::sequencer as ts;
    assert!(ts::idle_clear_requirement::MAX < ts::leg_lockout::MIN);
    for corner in CORNERS {
        let clear = corner.pick(
            ts::idle_clear::MIN,
            ts::idle_clear::NOM,
            ts::idle_clear::MAX,
        );
        let (s, _) = shock_with_idle_clear(corner, clear);
        assert_eq!(s.end, ShockEnd::Completed, "{corner:?}");
    }
}

// ----- K-48 (review 4 N-5): figures the table now holds ----------------------

/// Figures issue 6 added keys for the figures the firmware and the plant
/// used to type (figure requests R5-6, R5-7, R5-11; review 4 N-5, U-7):
/// each now comes from `aed_types::figures`, at the value it was typed at.
#[test]
fn k48_the_firmware_and_the_plant_take_the_issue_6_figures_they_used_to_type() {
    use aed_core::readback::DRY_RUN_PULSE_MAX_MS;
    use aed_core::supervisor::OVP_FIRST_RESET_AFTER_MS;
    use aed_types::fig;
    // Firmware (supervisor and readback).
    assert_eq!(
        OVP_FIRST_RESET_AFTER_MS,
        fig::ms_up(f::limits::ovp_first_reset_delay::MIN)
    );
    assert_eq!(OVP_FIRST_RESET_AFTER_MS, 10);
    assert_eq!(
        OVP_TEST_AFTER_RESET_MS,
        fig::ms_up(f::limits::ovp_test_after_reset::MIN)
    );
    assert_eq!(OVP_TEST_AFTER_RESET_MS, 20);
    assert_eq!(
        f64::from(DRY_RUN_PULSE_MAX_MS),
        f::timing::powerup::dry_run_pulse_max::MAX
    );
    assert_eq!(DRY_RUN_PULSE_MAX_MS, 50);
    // Plant: the reset coupling's decay (was 8 / 11 / 14 ms), the 5V0_SYS
    // ramp (was 3 ms), each reading's noise allowance.
    let decay = f::limits::ovp_rst_coupling_decay::MIN..=f::limits::ovp_rst_coupling_decay::MAX;
    for t in [
        aed_sim::HwTiming::EARLIEST,
        aed_sim::HwTiming::NOMINAL,
        aed_sim::HwTiming::LATEST,
    ] {
        assert!(decay.contains(&(f64::from(t.ovp_reset_coupling_us) / 1_000.0)));
    }
    let p = PlantConfig::default();
    assert_eq!(
        p.rail_5v0_up_ms,
        fig::ms_up(f::timing::powerup::rail_5v0_ramp::NOM)
    );
    assert_eq!(p.rail_5v0_up_ms, 3);
    assert_eq!(
        (p.voltage_noise_v, p.supervisor_voltage_noise_v),
        (0.0, 0.0)
    );
    let n = p.with_reading_noise_allowed(1.0);
    assert_eq!(
        n.voltage_noise_v,
        f::sensors::main_reading_noise_allowed::MAX
    );
    assert_eq!(
        n.supervisor_voltage_noise_v,
        f::sensors::supervisor_reading_noise_allowed::MAX
    );
}
