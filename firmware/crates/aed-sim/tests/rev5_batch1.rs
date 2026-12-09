// SPDX-License-Identifier: GPL-3.0-or-later
//! Design revision 0.5, firmware batch 1 (firmware/REV5_NOTES.md §R5-1):
//! FW5-1 (figures issue 4), FW5-3 (power-up waits, TLV9031 power-on reset
//! withdrawn), FW5-9 (ADS1220 rate, main reading lag) and FW5-12 (the
//! supervisor's own over-voltage limits), against the simulated device.
//! FW5-11 is in `does_it_shock.rs`; the T-12 threshold and `I_SHOCK` offset
//! runs of FW5-1 and the self-test stop check of FW5-3 are in
//! `bridge_protection.rs`.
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
    clippy::manual_range_contains,
    missing_docs
)]

use aed_core::config::{
    bridge_test_floor_from_figures, bridge_test_min_reading_from_figures,
    bridge_test_reading_from_figures, MAIN_CHG_RUN_DELAY_MS, SUPERVISOR_PERMIT_DELAY_MS,
};
use aed_core::{Config, ConfigError, FaultKind, MainAdcSettings, RescueState, SupervisorFault};
use aed_rhythm::synth::{Rhythm, Synth};
use aed_sim::{Corner, FigureCorners, Plant, PlantConfig, Scenario, Simulation};
use aed_types::figures as f;
use aed_types::{fig, Volts};

// ----- FW5-1: figures issue 4 ---------------------------------------------

#[test]
fn fw5_1_the_firmware_takes_the_issue_4_figures_it_used_to_type() {
    let c = Config::default();
    // Low-voltage bridge test (K-24): from the table, not derived here.
    assert_eq!(
        f64::from(c.current_present_ma),
        f::thresholds::bridge::current_present::NOM
    );
    assert_eq!(
        c.bridge_test_reading,
        fig::volts(f::bridge::bridge_test_reading::NOM)
    );
    // Batch 3 (FW5-6, finding R5-F1) replaced issue 4–5's 18 V floor with
    // `bridge_test_floor_from_figures` (24 V); since figures issue 6 (review
    // 4 U-5, R5-9) the table's `bridge_test_reading` min IS that floor, and
    // the firmware takes it from the table; the derivation is the cross-check.
    assert_eq!(
        c.bridge_test_min_reading,
        fig::volts(f::bridge::bridge_test_reading::MIN)
    );
    assert_eq!(
        c.bridge_test_min_reading,
        fig::volts(aed_core::config::bridge_test_floor_from_figures())
    );
    assert_eq!(
        c.bridge_test_max_reading,
        fig::volts(f::bridge::bridge_test_reading::MAX)
    );
    // The current threshold sits at least 2.5 × the I_SHOCK offset + noise
    // requirement above zero (the table's own reasoning).
    assert!(
        f64::from(c.current_present_ma)
            >= 2.5 * f::thresholds::bridge::i_shock_offset_noise_low::MAX
    );

    // The plant: the sequence hold, the charger at low voltage, the test
    // load and the injection-node thresholds at each corner.
    for corner in [Corner::Low, Corner::Nominal, Corner::High] {
        let p = PlantConfig::default().with_figures(FigureCorners::all(corner));
        let ts = f::timing::sequencer::seq_hold_off_after_done::MIN;
        let (lo, hi) = (ts, f::timing::sequencer::seq_hold_off_after_done::MAX);
        let hold_ms = f64::from(p.hw.seq_hold_off_us) / 1_000.0;
        assert!((lo..=hi).contains(&hold_ms), "{corner:?}: {hold_ms}");
        let (tl_lo, tl_hi) = (f::bridge::test_load::MIN, f::bridge::test_load::MAX);
        assert!((tl_lo..=tl_hi).contains(&p.test_load_ohms), "{corner:?}");
        let rate = p.charger_max_current_a / (p.capacitance_uf * 1e-6);
        assert!(
            rate >= f::charger::stop::rate_low_voltage::NOM - 1e-6
                && rate <= f::charger::stop::rate_low_voltage::MAX + 1e-6,
            "{corner:?}: {rate} V/s"
        );
        assert!(
            (p.injection_trip_v[0] * 1_000.0 - f::thresholds::bridge::oc_trip_injection_node::MAX)
                .abs()
                < 1e-9
        );
        assert!(
            (p.injection_trip_v[1] * 1_000.0
                - f::thresholds::bridge::idle_fast_trip_injection_node::MAX)
                .abs()
                < 1e-9
        );
        assert!(
            (p.injection_trip_v[2] * 1_000.0
                - f::thresholds::bridge::idle_slow_trip_injection_node::MAX)
                .abs()
                < 1e-9
        );
        // Every injection reaches its comparator's band top, at every corner.
        for ch in 0..3 {
            assert!(
                p.injection_v[ch] >= p.injection_trip_v[ch],
                "{corner:?} ch {ch}: {} < {}",
                p.injection_v[ch],
                p.injection_trip_v[ch]
            );
        }
    }
    // The fast corner of the charger uses the table's bound.
    let fast = PlantConfig::default().with_figures(FigureCorners::all(Corner::Low));
    let rate = fast.charger_max_current_a / (fast.capacitance_uf * 1e-6);
    assert!((rate - f::charger::stop::rate_low_voltage::MAX).abs() < 1e-6);
}

/// The table's bridge-test readings agree with the derivations from the
/// sensor errors (which stay in the code as the cross-check): the target with
/// pass 4's, the floor (since figures issue 6) with FW5-6's.
#[test]
fn fw5_1_bridge_test_readings_agree_with_the_pass_4_derivation() {
    assert!(
        (bridge_test_reading_from_figures() - f::bridge::bridge_test_reading::NOM).abs() < 1e-9
    );
    assert!((bridge_test_floor_from_figures() - f::bridge::bridge_test_reading::MIN).abs() < 1e-9);
    // Pass 4's floor derivation (50 mA into the NOMINAL test load and
    // internal resistance, no `I_SHOCK` offset) gave issue 4–5's 18 V. It is
    // HISTORICAL: superseded by FW5-6 (R5-F1) and, since issue 6, by the
    // table; it must stay below the floor the firmware now uses.
    assert!((bridge_test_min_reading_from_figures() - 18.0).abs() < 1e-9);
    assert!(bridge_test_min_reading_from_figures() < f::bridge::bridge_test_reading::MIN);
    // The max is the target plus the allowed reading noise.
    assert!(
        (f::bridge::bridge_test_reading::NOM + f::sensors::main_reading_noise_allowed::MAX
            - f::bridge::bridge_test_reading::MAX)
            .abs()
            < 1e-9
    );
    // `bridge_test_true` (16.8–39 V since issue 6): the main's reading at the
    // ends of its error at the accepted readings gives its two ends.
    use f::sensors as fs;
    let true_low = (f::bridge::bridge_test_reading::MIN - fs::main_error_abs::MAX)
        / (1.0 + fs::main_error_pct::MAX / 100.0);
    let true_high = (f::bridge::bridge_test_reading::NOM + fs::main_error_abs::MAX)
        / (1.0 - fs::main_error_pct::MAX / 100.0);
    assert!(true_high <= f::bridge::bridge_test_true::MAX, "{true_high}");
    // The table rounds (24 − 7) / 1.01 = 16.83 V to 16.8 V.
    assert!(
        true_low >= f::bridge::bridge_test_true::MIN
            && true_low - f::bridge::bridge_test_true::MIN < 0.05,
        "{true_low}"
    );
    println!(
        "bridge test: true {true_low:.1}–{true_high:.1} V at readings {}–{} V; table {}–{} V (CALC)",
        f::bridge::bridge_test_reading::MIN,
        f::bridge::bridge_test_reading::NOM,
        f::bridge::bridge_test_true::MIN,
        f::bridge::bridge_test_true::MAX
    );
}

/// Finding R5-F1 (REV5_NOTES §R5-1), HISTORICAL since figures issue 6: the
/// accepted lowest reading of issues 4–5 (18 V) was derived with the NOMINAL
/// test load (200 Ω). With issue 4's test-load band (168–232 Ω) at its top
/// and the main reading high by its full error, 18 V reading drives less
/// than `current_present` (50 mA). Batch 3 (FW5-6) moved the firmware's floor
/// to 24 V and issue 6 put 24 V in the table, so the 18 V is typed here as
/// the old figure: the test records the finding about it, which still holds
/// (with issue 6's `internal_resistance` max the current is lower still).
#[test]
fn fw5_1_finding_the_18_v_floor_at_the_test_load_top_gives_under_50_ma() {
    /// Issues 4–5's `[bridge] bridge_test_reading` min, volts (HISTORICAL).
    const ISSUE_5_FLOOR_V: f64 = 18.0;
    use f::sensors as fs;
    let true_v =
        (ISSUE_5_FLOOR_V - fs::main_error_abs::MAX) / (1.0 + fs::main_error_pct::MAX / 100.0);
    let ohms = f::bridge::test_load::MAX + f::bridge::internal_resistance::NOM;
    let ma = true_v / ohms * 1_000.0;
    println!(
        "18 V reading (issue 5), main reading high: {true_v:.2} V true into {ohms} Ω = {ma:.1} mA (threshold {} mA) [CALC]",
        f::thresholds::bridge::current_present::NOM
    );
    assert!(ma < f::thresholds::bridge::current_present::NOM);
    // The table no longer accepts it.
    assert!(ISSUE_5_FLOOR_V < f::bridge::bridge_test_reading::MIN);
}

// ----- FW5-9: ADS1220 rate and the main reading lag --------------------------

#[test]
fn fw5_9_the_main_converter_runs_continuously_at_the_tables_rate() {
    let s = MainAdcSettings::FIRMWARE;
    assert!(s.continuous);
    assert!(f64::from(s.data_rate_sps) >= f::sensors::main_adc_data_rate::MIN);
    // One fresh conversion for every control-loop sample.
    assert!(f64::from(s.period_us()) <= f::sensors::main_sample_period::NOM * 1_000.0);
    // DR = 110 (1,000 SPS), normal mode, continuous: 0b1100_0100.
    assert_eq!(s.config1(), Some(0xC4));
    // A slower rate is not what the firmware writes, and an unknown one is refused.
    let slow = MainAdcSettings {
        data_rate_sps: 600,
        continuous: true,
    };
    assert!(f64::from(slow.data_rate_sps) < f::sensors::main_adc_data_rate::MIN);
    assert_eq!(
        MainAdcSettings {
            data_rate_sps: 999,
            continuous: true
        }
        .config1(),
        None
    );
    // The calculated lag meets the 5 ms requirement the bands were built on.
    assert!(f::sensors::main_reading_lag_calc::MAX <= f::sensors::main_reading_lag::MAX);
}

/// The plant's main reading follows a 10 V/ms ramp 4.5 ms behind
/// (`main_reading_lag_calc`), not 5 ms.
#[test]
fn fw5_9_the_plants_main_reading_lags_by_the_calculated_4_5_ms() {
    let config = PlantConfig::default();
    assert_eq!(
        config.main_lag_us,
        fig::us_of_ms(f::sensors::main_reading_lag_calc::MAX)
    );
    let mut p = Plant::new(config, Synth::new(Rhythm::Asystole, 1), 1);
    let slope = 10.0; // V per ms
    let mut lag_v = 0.0;
    for t in 0..40_u32 {
        p.cap_v = 500.0 + slope * f64::from(t);
        let _ = p.step();
        let true_v = p.cap_v;
        lag_v = true_v - f64::from(p.main_volts().0);
    }
    let lag_ms = lag_v / slope;
    println!("main reading lag on a 10 V/ms ramp: {lag_ms:.2} ms (SIMULATED)");
    assert!(
        (lag_ms - f::sensors::main_reading_lag_calc::MAX).abs() <= 0.15,
        "{lag_ms:.2} ms"
    );
}

// ----- FW5-12: the supervisor's own over-voltage limits ------------------------

#[test]
fn fw5_12_the_supervisor_has_its_own_lower_limits_and_the_main_keeps_its_own() {
    let c = Config::default();
    assert_eq!(
        c.supervisor_overvoltage_limit,
        fig::volts(f::windows::adult::overvoltage_limit_reading_supervisor::NOM)
    );
    assert_eq!(
        c.supervisor_overvoltage_limit_child,
        fig::volts(f::windows::child::overvoltage_limit_reading_supervisor::NOM)
    );
    assert_eq!(
        c.overvoltage_limit,
        fig::volts(f::windows::adult::overvoltage_limit_reading::NOM)
    );
    assert_eq!(
        c.overvoltage_limit_child,
        fig::volts(f::windows::child::overvoltage_limit_reading::NOM)
    );
    // Figures issue 6 (review 4 U-7): 2,024 / 1,197 V reading.
    assert_eq!(c.supervisor_overvoltage_limit, Volts(2_024));
    assert_eq!(c.supervisor_overvoltage_limit_child, Volts(1_197));
    // Child plan → child limit.
    let child_plan = c.charged_window_child.centre;
    assert_eq!(
        c.supervisor_overvoltage_limit_for_plan(child_plan),
        c.supervisor_overvoltage_limit_child
    );
    assert_eq!(
        c.supervisor_overvoltage_limit_for_plan(Volts(1_950)),
        c.supervisor_overvoltage_limit
    );
    // Part of the shared safety constants.
    let other = Config {
        supervisor_overvoltage_limit: Volts(2_026),
        ..c
    };
    assert_ne!(other.safety_constants_crc(), c.safety_constants_crc());
    // Refused: above the main's limit, or inside the charge window.
    let above = Config {
        supervisor_overvoltage_limit: Volts(2_031),
        ..c
    };
    assert_eq!(above.validate(), Err(ConfigError::SupervisorOvLimits));
    let inside = Config {
        supervisor_overvoltage_limit_child: Volts(1_190),
        ..c
    };
    assert_eq!(inside.validate(), Err(ConfigError::SupervisorOvLimits));
    // The band order of K-28 [CALC, the table's own figures]: highest
    // normal reading < supervisor's limit ≤ stop-miss < main's limit, and the
    // true tops of the firmware bands under the next protection.
    assert!(
        f::windows::adult::highest_normal_reading::MAX
            < f::windows::adult::overvoltage_limit_reading_supervisor::NOM
    );
    assert!(f::limits::firmware_ov_adult::MAX < f::limits::ovp_latch::MIN);
    assert!(f::limits::stop_miss_adult::MAX < f::limits::ovp_latch::MIN);
    assert!(
        f::windows::child::highest_normal_reading::MAX
            < f::windows::child::overvoltage_limit_reading_supervisor::NOM
    );
    assert!(f::limits::firmware_ov_child::MAX < f::limits::child_delivery_gate::MIN);
    assert!(f::limits::stop_miss_child::MAX < f::limits::child_delivery_gate::MIN);
    // Figures issue 6 (review 4 U-7): the supervisor's own limits stay above
    // the highest normal reading WITH its reading noise allowance
    // (`supervisor_reading_noise_allowed`, 3 V), so noise alone cannot
    // false-trip a normal charge. [CALC, the table's own figures]
    let sup_noise = f::sensors::supervisor_reading_noise_allowed::MAX;
    assert!(
        f::windows::adult::highest_normal_reading::MAX + sup_noise
            < f::windows::adult::overvoltage_limit_reading_supervisor::NOM
    );
    assert!(
        f::windows::child::highest_normal_reading::MAX + sup_noise
            < f::windows::child::overvoltage_limit_reading_supervisor::NOM
    );
}

// ----- FW5-3: power-up waits ------------------------------------------------

fn vf_scenario(name: &str) -> Scenario {
    let mut s = Scenario::base(name, "FW5-3 power-up");
    s.pad_ohms = 80.0;
    s.rhythm = Rhythm::coarse_vf();
    s.after_shock = vec![Some(Rhythm::sinus(75.0))];
    s.duration_ms = 45_000;
    s
}

/// The first `PERMIT_CLK` / `TEST_PERMIT_CLK` / `OVP_RST` edge and the
/// first `CHG_RUN`, with the latch powered up tripped (so the supervisor
/// has an `OVP_RST` edge to give at switch-on).
#[test]
fn fw5_3_no_permit_test_permit_ovp_rst_or_chg_run_in_the_first_10_ms() {
    // Figures issue 5 `[timing.powerup]` (batch 2 moved these from the
    // typed 10 ms and `ovp_first_reset_delay`).
    assert_eq!(
        f64::from(SUPERVISOR_PERMIT_DELAY_MS),
        f::timing::powerup::supervisor_permit_delay::MIN
    );
    assert_eq!(
        f64::from(MAIN_CHG_RUN_DELAY_MS),
        f::timing::powerup::main_chg_run_delay::MIN
    );
    let mut s = vf_scenario("fw5-3-first-edges");
    s.plant.ovp_powers_up_tripped = true;
    let mut sim = Simulation::new(&s).unwrap();
    let (mut first_rst, mut first_permit, mut first_test, mut first_chg) = (None, None, None, None);
    while sim.now() < 20_000 {
        sim.step();
        let p = sim.plant().borrow();
        let t = sim.now();
        if p.ovp_reset {
            first_rst.get_or_insert(t);
        }
        if p.permit {
            first_permit.get_or_insert(t);
        }
        if p.test_permit {
            first_test.get_or_insert(t);
        }
        if p.charger_target.is_some() {
            first_chg.get_or_insert(t);
        }
    }
    println!(
        "first OVP_RST {first_rst:?} ms, permit {first_permit:?}, test permit {first_test:?}, CHG_RUN {first_chg:?} (SIMULATED)"
    );
    let rst = first_rst.expect("the power-up clearing never came");
    assert!(rst >= SUPERVISOR_PERMIT_DELAY_MS, "OVP_RST at {rst} ms");
    for t in [first_permit, first_test].into_iter().flatten() {
        assert!(t >= SUPERVISOR_PERMIT_DELAY_MS, "permit at {t} ms");
    }
    // Batch 2: counted from 5V0_SYS good (the plant's rail is up
    // `rail_5v0_up_ms` after the start), not from the first tick.
    let chg = first_chg.expect("never charged");
    let rail = s.plant.rail_5v0_up_ms;
    assert!(chg >= rail + MAIN_CHG_RUN_DELAY_MS, "CHG_RUN at {chg} ms");
}

/// A plant whose capacitor keeps its charge at power-up (both discharge
/// paths open), so the supervisor's reading of it is steady.
fn held_at_power_up(name: &str) -> Scenario {
    let mut s = vf_scenario(name);
    s.plant.path_a_ohms = 1e12;
    s.plant.path_b_ohms = 1e12;
    s
}

/// `CHILD_V_OK` powered up reading "OK" with the capacitor above the child
/// ceiling (1,300 V left on it and steady, the comparator stuck there): the
/// supervisor's check before the first permit finds it.
#[test]
fn fw5_3_child_v_ok_high_above_the_ceiling_at_power_up_is_found() {
    let s = held_at_power_up("fw5-3-child-gate-stuck-ok");
    let sim = Simulation::new(&s).unwrap();
    {
        let mut p = sim.plant().borrow_mut();
        p.cap_v = 1_300.0;
        p.child_gate_stuck_ok = true;
    }
    let r = sim.run();
    assert_eq!(
        r.supervisor_fault,
        Some(SupervisorFault::ChildGateWrongAtPowerUp)
    );
    assert!(r.shocks.is_empty(), "shocked");
}

/// `CHILD_V_OK` reading low (blocking) with the capacitor empty: found too.
#[test]
fn fw5_3_child_v_ok_low_with_an_empty_capacitor_is_found() {
    let s = vf_scenario("fw5-3-child-gate-stuck-low");
    let sim = Simulation::new(&s).unwrap();
    sim.plant().borrow_mut().child_gate_scale = 0.0;
    let r = sim.run();
    assert_eq!(
        r.supervisor_fault,
        Some(SupervisorFault::ChildGateWrongAtPowerUp)
    );
    assert!(r.shocks.is_empty());
}

/// A healthy gate with 1,300 V left on the capacitor at power-up (it reads
/// low, as it should): the check passes (whatever else the charged
/// capacitor leads to, it is not this fault).
#[test]
fn fw5_3_a_healthy_child_gate_passes_the_check_at_power_up() {
    // Steady at 1,300 V (the "must read low" branch), and 1,300 V being
    // emptied at power-up (the reading lags the falling capacitor).
    for s in [
        held_at_power_up("fw5-3-child-gate-healthy-held"),
        vf_scenario("fw5-3-child-gate-healthy-dumping"),
    ] {
        let mut sim = Simulation::new(&s).unwrap();
        sim.plant().borrow_mut().cap_v = 1_300.0;
        for _ in 0..200 {
            sim.step();
        }
        let r = sim.into_result();
        assert_ne!(
            r.supervisor_fault,
            Some(SupervisorFault::ChildGateWrongAtPowerUp),
            "{}",
            s.name
        );
    }
    // And from empty, a normal rescue shocks (the whole suite runs this).
    let r = Simulation::new(&vf_scenario("fw5-3-normal")).unwrap().run();
    assert_eq!(r.shocks.len(), 1);
}

/// A charger stop that reads "at stop" (here the child comparator, stuck
/// after the switch-on self-test) while the main's reading is far below it:
/// the rescue's charge is refused before `CHG_RUN` rises (FW5-3, the FW-5
/// check before every charge). Without the check an ADULT charge would not
/// notice (the child stop is out of the chain), and the fault would stay
/// latent until a child rescue.
#[test]
fn fw5_3_a_stop_reading_at_stop_before_a_rescue_charge_is_a_fault() {
    for (adult, child) in [(false, true), (true, false)] {
        let s = vf_scenario("fw5-3-stop-stuck");
        let mut sim = Simulation::new(&s).unwrap();
        while sim.rescue().state() == RescueState::SelfTest && sim.now() < 30_000 {
            sim.step();
        }
        sim.plant().borrow_mut().stop_stuck_at_stop = (adult, child);
        while sim.now() < s.duration_ms {
            sim.step();
        }
        let r = sim.into_result();
        assert!(r.shocks.is_empty(), "({adult}, {child}): shocked");
        assert_eq!(
            r.final_fault,
            Some(FaultKind::ChargerStopsEarly),
            "({adult}, {child})"
        );
    }
}
