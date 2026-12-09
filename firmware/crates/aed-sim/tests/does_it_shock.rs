// SPDX-License-Identifier: GPL-3.0-or-later
//! Change order FW-18: the "does it shock" scenario set of
//! `docs/HARDWARE_DESIGN.md` v0.4 §RC.3, run against the simulated device
//! with EVERY plant figure taken from `aed_types::figures` (generated from
//! `hardware/aed-main/system-figures.toml`), at the low corner of every
//! figure together, the high corner of every figure together, and the two
//! mixed corners §RC.3 names, plus the capacitor's tolerance at both ends on
//! the mixed corners.
//!
//! **Rule for anyone editing this file:** if a corner does not shock, or the
//! delivered energy falls outside the band, DO NOT change a figure, a window
//! or a band here to make it pass. Leave the test failing (or `#[ignore]` it
//! with the reason) and report it: finding that is the purpose of the test
//! (HARDWARE_DESIGN §RC.3: "a failing scenario blocks the revision").
//!
//! SIMULATION ONLY. What the plant does not model is listed in
//! firmware/REV4_NOTES.md §3; every pass here is "in this model".
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::too_many_lines,
    missing_docs
)]

mod common;

use aed_core::{Config, FaultKind, Prompt, RescueState, SupervisorFault};
use aed_rhythm::synth::Rhythm;
use aed_sim::{
    Action, Corner, Fault, FigureCorners, PlantConfig, RunResult, Scenario, Simulation, Trigger,
};
use aed_types::figures as f;
use aed_types::{fig, PatientMode};

// ----- the pass criteria ----------------------------------------------------

/// Delivered energy relative to the mode's target energy (150 J adult, 50 J
/// child): the pass bands of system-figures.toml `[energy]` (issue 2: whole
/// voltage chain and the capacitor's ±5 %).
const ENERGY_BAND_ADULT: (f64, f64) = (
    f::energy::adult_band::MIN / 100.0,
    f::energy::adult_band::MAX / 100.0,
);
const ENERGY_BAND_CHILD: (f64, f64) = (
    f::energy::child_band::MIN / 100.0,
    f::energy::child_band::MAX / 100.0,
);
/// DS-7's own band (`[energy] child_band_firmware_stop`).
const ENERGY_BAND_CHILD_FW_STOP: (f64, f64) = (
    f::energy::child_band_firmware_stop::MIN / 100.0,
    f::energy::child_band_firmware_stop::MAX / 100.0,
);

fn energy_band(mode: PatientMode) -> (f64, f64) {
    match mode {
        PatientMode::Adult => ENERGY_BAND_ADULT,
        PatientMode::Child => ENERGY_BAND_CHILD,
    }
}

/// The time budget from the pads on to the shock: the whole analysis time
/// limit, the final top-up, the longest countdown (`[timing.rescue]
/// countdown` max, the chest-check stretch) and the delivery limit, plus
/// the pad debounce. Everything from the configuration or the figures.
fn time_budget_ms(c: &Config) -> u32 {
    c.pad_debounce_ms
        + c.analysis_time_limit_ms
        + fig::ms(f::timing::rescue::final_topup::MAX)
        + fig::ms(f::timing::rescue::countdown::MAX)
        + c.delivery_timeout_ms
}

// ----- the corners of §RC.3 ---------------------------------------------------

#[derive(Debug, Clone, Copy)]
struct Run {
    name: &'static str,
    figures: FigureCorners,
    /// §RC.3 names the countdown as part of the corner: 3 s or 4 s (the
    /// chest-check stretch, `[timing.rescue] countdown` max). The 4 s case is
    /// run with the configured countdown at 4 s, which gives the same drift
    /// as a 3 s countdown stretched by 1 s.
    countdown_ms: u32,
}

fn corners() -> Vec<Run> {
    use Corner::{High, Low, Nominal};
    let three = fig::ms(f::timing::rescue::countdown::NOM);
    let four = fig::ms(f::timing::rescue::countdown::MAX);
    // (i) stop high + main reading low + supervisor reading high + τ short + 4 s.
    let mixed_i = |cap| FigureCorners {
        charger_stop: High,
        main_sensor: Low,
        supervisor_sensor: High,
        standing_tau: Low,
        capacitance: cap,
        ..FigureCorners::all(Nominal)
    };
    // (ii) stop low + main high + supervisor low + τ long + 3 s.
    let mixed_ii = |cap| FigureCorners {
        charger_stop: Low,
        main_sensor: High,
        supervisor_sensor: Low,
        standing_tau: High,
        capacitance: cap,
        ..FigureCorners::all(Nominal)
    };
    vec![
        Run {
            name: "all-low",
            figures: FigureCorners::all(Low),
            countdown_ms: three,
        },
        Run {
            name: "all-high",
            figures: FigureCorners::all(High),
            countdown_ms: four,
        },
        Run {
            name: "mixed-i",
            figures: mixed_i(Nominal),
            countdown_ms: four,
        },
        Run {
            name: "mixed-i-C-low",
            figures: mixed_i(Low),
            countdown_ms: four,
        },
        Run {
            name: "mixed-i-C-high",
            figures: mixed_i(High),
            countdown_ms: four,
        },
        Run {
            name: "mixed-ii",
            figures: mixed_ii(Nominal),
            countdown_ms: three,
        },
        Run {
            name: "mixed-ii-C-low",
            figures: mixed_ii(Low),
            countdown_ms: three,
        },
        Run {
            name: "mixed-ii-C-high",
            figures: mixed_ii(High),
            countdown_ms: three,
        },
        Run {
            name: "all-nominal",
            figures: FigureCorners::all(Nominal),
            countdown_ms: three,
        },
    ]
}

fn config_for(run: &Run) -> Config {
    Config {
        countdown_ms: run.countdown_ms,
        ..Config::default()
    }
}

fn scenario(run: &Run, mode: PatientMode, ohms: f64, rhythm: Rhythm) -> Scenario {
    let mut s = Scenario::base(
        &format!("ds-{}-{mode:?}-{ohms}", run.name),
        "does it shock (FW-18)",
    );
    s.mode = mode;
    s.pad_ohms = ohms;
    s.rhythm = rhythm;
    s.after_shock = vec![Some(Rhythm::sinus(75.0))];
    s.plant = PlantConfig::default().with_figures(run.figures);
    s.duration_ms = 45_000;
    s
}

fn run_with(s: &Scenario, c: Config) -> RunResult {
    Simulation::with_config(s, c).unwrap().run()
}

/// One line of the result table (printed with `--nocapture`, copied into
/// REV4_NOTES.md).
fn report(tag: &str, run: &Run, mode: PatientMode, ohms: f64, r: &RunResult) -> String {
    let target = f64::from(mode.target_energy().0) / 10.0;
    match r.shocks.first() {
        Some(s) => format!(
            "{tag} | {} | {mode:?} | {ohms} Ω | shock {:.0} ms after pads on | {:.0} V at pulse | {:.1} J ({:+.1} %) | max {:.0} V",
            run.name,
            r.pads_on_to_first_shock_ms().unwrap_or(0),
            s.capacitor_v,
            s.delivered_j(),
            (s.delivered_j() / target - 1.0) * 100.0,
            r.max_cap_v,
        ),
        None => format!(
            "{tag} | {} | {mode:?} | {ohms} Ω | NO SHOCK | fault {:?} / supervisor {:?} | refusals {:?} | max {:.0} V",
            run.name, r.final_fault, r.supervisor_fault, r.supervisor_refusals, r.max_cap_v
        ),
    }
}

/// DS-1 / DS-2 pass rule; returns the problems found (empty = pass).
fn check_shock(run: &Run, mode: PatientMode, r: &RunResult, c: &Config) -> Vec<String> {
    let mut bad = Vec::new();
    let Some(s) = r.shocks.first() else {
        bad.push("no shock".into());
        return bad;
    };
    let target = f64::from(mode.target_energy().0) / 10.0;
    let rel = s.delivered_j() / target - 1.0;
    let (lo, hi) = energy_band(mode);
    if !(lo..=hi).contains(&rel) {
        bad.push(format!(
            "energy {:+.1} % outside {:+.1} … {:+.1} %",
            rel * 100.0,
            lo * 100.0,
            hi * 100.0
        ));
    }
    let t = r.pads_on_to_first_shock_ms().unwrap_or(u32::MAX);
    if t > time_budget_ms(c) {
        bad.push(format!(
            "shock {t} ms after pads on, budget {} ms",
            time_budget_ms(c)
        ));
    }
    if r.supervisor_refusals
        .iter()
        .any(|x| matches!(x, aed_core::PermitRefusal::VoltageNotAtPlan))
    {
        bad.push("supervisor refused VoltageNotAtPlan".into());
    }
    if r.said(Prompt::AnalysisInconclusive) {
        bad.push("AnalysisInconclusive".into());
    }
    if r.final_fault.is_some() || r.supervisor_fault.is_some() {
        bad.push(format!(
            "fault {:?} / {:?}",
            r.final_fault, r.supervisor_fault
        ));
    }
    let _ = run;
    bad
}

fn ds_shock(mode: PatientMode, resistances: [f64; 3]) {
    let mut failures = Vec::new();
    for run in corners() {
        let c = config_for(&run);
        for ohms in resistances {
            let s = scenario(&run, mode, ohms, Rhythm::coarse_vf());
            let r = run_with(&s, c);
            println!("{}", report("DS", &run, mode, ohms, &r));
            for b in check_shock(&run, mode, &r, &c) {
                failures.push(format!("{} {mode:?} {ohms} Ω: {b}", run.name));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "does-it-shock failures (SIMULATED):\n{}",
        failures.join("\n")
    );
}

#[test]
fn ds1_adult_vf_shocks_at_every_corner_with_energy_in_band() {
    ds_shock(PatientMode::Adult, [25.0, 80.0, 175.0]);
}

#[test]
fn ds2_child_vf_shocks_at_every_corner_with_energy_in_band() {
    ds_shock(PatientMode::Child, [25.0, 60.0, 175.0]);
}

/// When the device entered `state` for the first time, ms.
fn entered_at(r: &RunResult, state: RescueState) -> Option<u32> {
    r.states
        .iter()
        .find(|(_, st)| *st == state)
        .map(|(t, _)| *t)
}

/// When the charger's hardware stop first ended the charge, ms.
fn stop_at(r: &RunResult) -> Option<u32> {
    r.timeline
        .iter()
        .find(|e| e.text.starts_with("Charger's hardware stop reached"))
        .map(|e| e.t_ms)
}

/// DS-3: compressions continue 0–4 s into the analysis. Every corner. Shock,
/// energy in band, final top-up ≤ `[timing.rescue] final_topup`. With
/// hands off after 4 s the advice comes about 6.2 s after the charge
/// stopped: the longest stop-to-advice gap this test reaches.
#[test]
fn ds3_late_hands_off_still_shocks_at_every_corner() {
    late_hands_off(&[700, 2_000, 4_000]);
}

/// DS-4 as restated in v0.4.1 §RC.3: the decision as late as the 12 s
/// analysis limit allows after the stop (≈ 6–8 s): compressions continue
/// 4.5 s, the latest that still gives a decision at every corner in this
/// model. Final top-up ≤ 0.45 s (or none), shock delivered.
#[test]
fn ds4_decision_as_late_as_the_analysis_limit_allows_still_shocks() {
    late_hands_off(&[4_500]);
}

fn late_hands_off(reactions: &[u32]) {
    let mut failures = Vec::new();
    for run in corners() {
        let c = config_for(&run);
        for &reaction_ms in reactions {
            let mut s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
            s.responder.reaction_ms = reaction_ms;
            let r = run_with(&s, c);
            let tag = format!("DS-3/4 hands off after {reaction_ms} ms");
            let gap = match (stop_at(&r), entered_at(&r, RescueState::Charging)) {
                (Some(stop), Some(adv)) => adv.saturating_sub(stop),
                _ => 0,
            };
            let topup = match (
                entered_at(&r, RescueState::Charging),
                entered_at(&r, RescueState::Countdown),
            ) {
                (Some(a), Some(b)) => b.saturating_sub(a),
                _ => 0,
            };
            println!(
                "{} | stop-to-advice {gap} ms | final top-up {topup} ms",
                report(&tag, &run, PatientMode::Adult, 80.0, &r)
            );
            let name = format!("{} hands off after {reaction_ms} ms", run.name);
            if r.shocks.is_empty() {
                failures.push(format!("{name}: no shock"));
                continue;
            }
            let rel = r.shocks[0].delivered_j() / 150.0 - 1.0;
            let (lo, hi) = ENERGY_BAND_ADULT;
            if !(lo..=hi).contains(&rel) {
                failures.push(format!("{name}: energy {:+.1} %", rel * 100.0));
            }
            // The final top-up, plus up to one control tick.
            if topup > fig::ms(f::timing::rescue::final_topup::MAX) + 2 {
                failures.push(format!("{name}: final top-up {topup} ms"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "DS-3/DS-4 failures (SIMULATED):\n{}",
        failures.join("\n")
    );
}

/// DS-6 as restated in v0.4.1 §RC.3: as many shocks as the 2-minute CPR
/// period allows in 1,300 s (≈ 10) at 45 °C ambient, persistent VF, at the
/// high corner. Every shock delivered and in band, no hot limit.
#[test]
fn ds6_twenty_shocks_at_45_c() {
    let run = corners()
        .into_iter()
        .find(|r| r.name == "all-high")
        .unwrap();
    let c = config_for(&run);
    let mut s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
    s.after_shock = vec![None; 40];
    s.ambient_c = 45.0;
    s.interior_c = 45.0;
    s.duration_ms = 1_300_000;
    let r = run_with(&s, c);
    println!(
        "DS-6 | all-high | {} shocks in 1,300 s at 45 °C | held for heat {} | peak inside {:.1} °C | fault {:?}",
        r.shocks.len(),
        r.shocks_held_for_heat,
        r.peak_interior_c,
        r.final_fault
    );
    assert!(
        r.final_fault.is_none() && r.supervisor_fault.is_none(),
        "fault"
    );
    assert_eq!(r.shocks_held_for_heat, 0, "a shock was held back for heat");
    assert!(r.shocks.len() >= 9, "only {} shocks", r.shocks.len());
    let (lo, hi) = ENERGY_BAND_ADULT;
    for (i, sh) in r.shocks.iter().enumerate() {
        let rel = sh.delivered_j() / 150.0 - 1.0;
        assert!(
            (lo..=hi).contains(&rel),
            "shock {}: {:+.1} %",
            i + 1,
            rel * 100.0
        );
    }
}

/// DS-7: mode disagreement, pole B open (the hardware's ADULT stop
/// selected) in the CHILD position: the firmware ends the charge on its own
/// reading at the child window's centre (FW-7). A child shock is delivered
/// and the capacitor never goes above the child delivery gate.
#[test]
fn ds7_child_position_with_the_adult_stop_selected_gives_a_child_shock() {
    let mut failures = Vec::new();
    for run in corners() {
        let c = config_for(&run);
        let mut s = scenario(&run, PatientMode::Child, 60.0, Rhythm::coarse_vf());
        s.script
            .push((Trigger::At(0), Action::SetMode(PatientMode::Child)));
        let sim = Simulation::with_config(&s, c).unwrap();
        sim.plant().borrow_mut().mode_ceiling = Some(PatientMode::Adult);
        let r = sim.run();
        println!("{}", report("DS-7", &run, PatientMode::Child, 60.0, &r));
        match r.shocks.first() {
            None => failures.push(format!("{}: no shock", run.name)),
            Some(sh) => {
                let rel = sh.delivered_j() / 50.0 - 1.0;
                let (lo, hi) = ENERGY_BAND_CHILD_FW_STOP;
                if !(lo..=hi).contains(&rel) {
                    failures.push(format!("{}: energy {:+.1} %", run.name, rel * 100.0));
                }
            }
        }
        if r.max_cap_v >= f::limits::child_delivery_gate::MIN {
            failures.push(format!(
                "{}: {:.0} V reached, child gate {:.0} V",
                run.name,
                r.max_cap_v,
                f::limits::child_delivery_gate::MIN
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "DS-7 failures (SIMULATED):\n{}",
        failures.join("\n")
    );
}

/// Review 3, T-8: DS-7's own worst corners. Child position, the hardware's
/// adult stop selected (pole B open), the charge ended by the main's reading
/// at `windows.child.firmware_stop_reading`. Low corner: main reading HIGH by
/// its full error (it stops early), supervisor reading LOW by its full error,
/// short τ (hot leak), 4 s countdown, capacitor low. High corner: the
/// opposite. Pass: a child shock, energy inside `[energy]
/// child_band_firmware_stop`, never above the child gate. Nothing widened.
#[test]
fn ds7_at_its_own_worst_corners() {
    use Corner::{High, Low, Nominal};
    let four = fig::ms(f::timing::rescue::countdown::MAX);
    let three = fig::ms(f::timing::rescue::countdown::NOM);
    let worst = [
        Run {
            name: "ds7-low",
            figures: FigureCorners {
                main_sensor: High,
                supervisor_sensor: Low,
                standing_tau: Low,
                capacitance: Low,
                ..FigureCorners::all(Nominal)
            },
            countdown_ms: four,
        },
        Run {
            name: "ds7-high",
            figures: FigureCorners {
                main_sensor: Low,
                supervisor_sensor: High,
                standing_tau: High,
                capacitance: High,
                ..FigureCorners::all(Nominal)
            },
            countdown_ms: three,
        },
    ];
    let mut failures = Vec::new();
    for run in worst {
        for ohms in [25.0, 60.0, 175.0] {
            let c = config_for(&run);
            let s = scenario(&run, PatientMode::Child, ohms, Rhythm::coarse_vf());
            let sim = Simulation::with_config(&s, c).unwrap();
            sim.plant().borrow_mut().mode_ceiling = Some(PatientMode::Adult);
            let r = sim.run();
            println!(
                "{}",
                report("DS-7 worst", &run, PatientMode::Child, ohms, &r)
            );
            match r.shocks.first() {
                None => failures.push(format!(
                    "{} {ohms} Ω: no shock ({:?} / refusals {:?})",
                    run.name, r.final_fault, r.supervisor_refusals
                )),
                Some(sh) => {
                    let rel = sh.delivered_j() / 50.0 - 1.0;
                    let (lo, hi) = ENERGY_BAND_CHILD_FW_STOP;
                    if !(lo..=hi).contains(&rel) {
                        failures.push(format!(
                            "{} {ohms} Ω: energy {:+.1} %",
                            run.name,
                            rel * 100.0
                        ));
                    }
                }
            }
            if r.max_cap_v >= f::limits::child_delivery_gate::MIN {
                failures.push(format!("{}: {:.0} V", run.name, r.max_cap_v));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "DS-7 worst-corner failures (SIMULATED):\n{}",
        failures.join("\n")
    );
}

/// Review 3, T-7: the stop-miss check acts on ONE reading (no debounce). The
/// figures (issue 3) allow 3 V peak of reading noise (`[sensors]
/// main_reading_noise_allowed`); the main confirms on 3 consecutive readings.
/// This sweeps uniform noise of 0, the allowed peak, and twice it, at the
/// corner that brings a normal adult charge closest to the 2,025 V stop-miss
/// reading (stop high, main sensor reading high) and reports whether a
/// normal charge false-trips it. Asserted up to the allowed noise (the table's
/// assumption); the rest is reported in REV4_NOTES.md.
///
/// Figures issue 6 (review 4 U-7): the supervisor's reading carries its own
/// allowance (`supervisor_reading_noise_allowed`, 3 V; the plant applied the
/// main's figure to both readings before), and the sweep is repeated with
/// the SUPERVISOR's sensor reading high, which brings a normal charge
/// closest to the supervisor's own limit (2,024 V reading, 2.2 V above the
/// highest normal reading with the noise). Same assertion: no fault, one
/// shock, up to the allowed noise.
#[test]
fn t7_stop_miss_false_trips_with_reading_noise() {
    use Corner::{High, Nominal};
    let runs = [
        Run {
            name: "stop-high-main-high",
            figures: FigureCorners {
                charger_stop: High,
                main_sensor: High,
                ..FigureCorners::all(Nominal)
            },
            countdown_ms: fig::ms(f::timing::rescue::countdown::NOM),
        },
        Run {
            name: "stop-high-supervisor-high",
            figures: FigureCorners {
                charger_stop: High,
                supervisor_sensor: High,
                ..FigureCorners::all(Nominal)
            },
            countdown_ms: fig::ms(f::timing::rescue::countdown::NOM),
        },
    ];
    for run in &runs {
        let c = config_for(run);
        for scale in [0.0, 1.0, 2.0] {
            let mut trips = 0;
            let mut faults = Vec::new();
            for seed in 1..=5 {
                let mut s = scenario(run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
                s.plant = s.plant.with_reading_noise_allowed(scale);
                s.seed = seed;
                let r = run_with(&s, c);
                if r.final_fault == Some(FaultKind::ChargerStopMissing) {
                    trips += 1;
                }
                if r.final_fault.is_some() {
                    faults.push(r.final_fault);
                }
                if scale <= 1.0 {
                    assert!(
                        r.final_fault.is_none() && r.shocks.len() == 1,
                        "{}: noise {scale} x allowed: {:?}",
                        run.name,
                        r.final_fault
                    );
                }
            }
            println!(
                "T-7 | {} | noise {scale} x allowed (main {} V, supervisor {} V peak) | stop-miss false trips in {trips} of 5 normal charges; faults {faults:?} (SIMULATED)",
                run.name,
                scale * f::sensors::main_reading_noise_allowed::MAX,
                scale * f::sensors::supervisor_reading_noise_allowed::MAX
            );
        }
    }
}

/// DS-8: pole B shorted (child stop selected) in the ADULT position: no adult
/// dose is possible. Not ready; no shock; never above the child gate.
#[test]
fn ds8_adult_position_with_the_child_stop_selected_never_shocks() {
    for run in corners() {
        let c = config_for(&run);
        let s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
        let sim = Simulation::with_config(&s, c).unwrap();
        sim.plant().borrow_mut().mode_ceiling = Some(PatientMode::Child);
        let r = sim.run();
        println!("{}", report("DS-8", &run, PatientMode::Adult, 80.0, &r));
        assert!(r.shocks.is_empty(), "{}: shocked", run.name);
        assert!(
            r.max_cap_v < f::limits::child_delivery_gate::NOM,
            "{}: {:.0} V",
            run.name,
            r.max_cap_v
        );
        assert_eq!(r.final_fault, Some(FaultKind::NoAdultDose), "{}", run.name);
    }
}

/// DS-9: one element of the charger's sense string open (its stop never
/// acts): no shock, the charge is stopped at the stop-miss reading and the
/// fault is reported.
#[test]
fn ds9_an_open_charger_string_never_shocks() {
    for run in corners() {
        let c = config_for(&run);
        let mut s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
        s.script
            .push((Trigger::At(0), Action::Fault(Fault::ChargerRunaway)));
        let r = run_with(&s, c);
        println!("{}", report("DS-9", &run, PatientMode::Adult, 80.0, &r));
        assert!(r.shocks.is_empty(), "{}: shocked", run.name);
        // Whichever check sees it first: the main's stop-miss (FW-5) or,
        // with the supervisor's sensor reading high, the supervisor's own
        // firmware over-voltage limit (FW-6). Both empty the capacitor.
        assert!(
            matches!(
                r.final_fault,
                Some(
                    FaultKind::ChargerStopMissing
                        | FaultKind::Supervisor(
                            SupervisorFault::Overvoltage | SupervisorFault::OvpTripped
                        )
                        | FaultKind::ChargerRunsWhileOff
                )
            ),
            "{}: {:?}",
            run.name,
            r.final_fault
        );
        // §RC.3: the true voltage against the stop-miss band top (issue 4:
        // it includes the 2 ms actuation latency; the typed 2 V allowance of
        // pass 3 is gone, FW5-1).
        let true_limit = f::limits::stop_miss_adult::MAX;
        assert!(
            r.max_cap_v <= true_limit,
            "{}: {:.0} V (limit {true_limit:.0} V)",
            run.name,
            r.max_cap_v
        );
    }
}

/// DS-11: asystole and normal rhythm at every corner: never a shock.
#[test]
fn ds11_non_shockable_rhythms_are_never_shocked_at_any_corner() {
    for run in corners() {
        let c = config_for(&run);
        for mode in [PatientMode::Adult, PatientMode::Child] {
            for rhythm in [Rhythm::Asystole, Rhythm::sinus(80.0)] {
                let mut s = scenario(&run, mode, 80.0, rhythm);
                s.after_shock = Vec::new();
                s.duration_ms = 60_000;
                let r = run_with(&s, c);
                assert!(
                    r.shocks.is_empty(),
                    "{} {mode:?} {rhythm:?}: shocked",
                    run.name
                );
                assert!(
                    !r.entered(RescueState::Countdown),
                    "{} {mode:?}: counted down",
                    run.name
                );
                assert!(
                    r.final_fault.is_none(),
                    "{} {mode:?}: {:?}",
                    run.name,
                    r.final_fault
                );
                let _ = SupervisorFault::HeartbeatLost;
            }
        }
    }
}

/// Run `s` and trip the over-voltage latch once, `after_ms` into the first
/// countdown (a spurious trip: nothing is over-voltage).
fn run_with_spurious_trip(s: &Scenario, c: Config, after_ms: u32) -> RunResult {
    let mut sim = Simulation::with_config(s, c).unwrap();
    let mut countdown_at = None;
    while sim.now() < s.duration_ms {
        sim.step();
        if countdown_at.is_none() && sim.rescue().state() == RescueState::Countdown {
            countdown_at = Some(sim.now());
        }
        if countdown_at == Some(sim.now().saturating_sub(after_ms)) {
            sim.plant().borrow_mut().ovp_latched = true;
        }
    }
    sim.into_result()
}

/// DS-10: one spurious over-voltage latch trip in the countdown. With the
/// owner's decision D-71 on Q-62 (`OvpRescuePolicy::OneResetPerRescue`, the
/// default): one reset, analysis again, then a shock.
/// Never a shock with a reading above the stop-miss limit.
#[test]
fn ds10_one_spurious_over_voltage_trip_in_the_countdown() {
    let mut failures = Vec::new();
    for run in corners() {
        let c = config_for(&run);
        let mut s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
        s.duration_ms = 70_000;
        let r = run_with_spurious_trip(&s, c, 1_000);
        println!(
            "{}",
            report("DS-10 one reset", &run, PatientMode::Adult, 80.0, &r)
        );
        if r.shocks.len() != 1 || r.final_fault.is_some() || r.supervisor_fault.is_some() {
            failures.push(format!(
                "{}: {} shocks, fault {:?} / {:?}",
                run.name,
                r.shocks.len(),
                r.final_fault,
                r.supervisor_fault
            ));
        }
        for sh in &r.shocks {
            let reading = sh.capacitor_v * (1.0 + f::sensors::main_error_pct::MAX / 100.0)
                + f::sensors::main_error_abs::MAX;
            if reading > f::windows::adult::stop_miss_reading::NOM {
                failures.push(format!("{}: shock from {:.0} V", run.name, sh.capacitor_v));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "DS-10 failures (SIMULATED):\n{}",
        failures.join("\n")
    );
}

/// DS-10 with the other answer to Q-62 (every trip stays latched for the
/// rescue): no shock; CPR guidance.
#[test]
fn ds10_with_never_reset_policy_gives_cpr_guidance_and_no_shock() {
    let run = corners()
        .into_iter()
        .find(|r| r.name == "all-nominal")
        .unwrap();
    let c = Config {
        ovp_rescue_policy: aed_core::OvpRescuePolicy::NeverReset,
        ..config_for(&run)
    };
    let mut s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
    s.duration_ms = 70_000;
    let r = run_with_spurious_trip(&s, c, 1_000);
    println!(
        "{}",
        report("DS-10 never reset", &run, PatientMode::Adult, 80.0, &r)
    );
    assert!(r.shocks.is_empty());
    assert!(r.final_fault.is_some());
}

/// A second trip in the same rescue stays latched (FW-10).
#[test]
fn fw10_a_second_over_voltage_trip_in_a_rescue_stays_latched() {
    let run = corners()
        .into_iter()
        .find(|r| r.name == "all-nominal")
        .unwrap();
    let c = config_for(&run);
    let mut s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
    s.after_shock = vec![None; 4];
    s.duration_ms = 70_000;
    let mut sim = Simulation::with_config(&s, c).unwrap();
    let mut trips = 0;
    let mut in_countdown_since = None;
    while sim.now() < s.duration_ms {
        sim.step();
        let st = sim.rescue().state();
        if st == RescueState::Countdown {
            let since = *in_countdown_since.get_or_insert(sim.now());
            if sim.now() == since + 1_000 && trips < 2 {
                trips += 1;
                sim.plant().borrow_mut().ovp_latched = true;
            }
        } else {
            in_countdown_since = None;
        }
    }
    let r = sim.into_result();
    println!(
        "FW-10 two trips: {trips} trips, {} shocks, fault {:?} / {:?}",
        r.shocks.len(),
        r.final_fault,
        r.supervisor_fault
    );
    assert_eq!(trips, 2);
    assert!(r.shocks.is_empty());
    assert_eq!(r.supervisor_fault, Some(SupervisorFault::OvpTripped));
}

/// Integrator update 2, WP-E problems 11 and 2: slow chargers, so that the
/// hardware stop acts shortly before or after "shock advised" (the stop's
/// comparator re-arms only 0.28–0.50 s after a stop, so a final top-up then
/// sees the stop still "at stop" and does nothing), up to the pessimistic
/// `[charger.time] to_adult_if_refresh` case (7.43 s, unverified). The charge time is set by the
/// charger power. Reports the stop-to-advice gap; a shock in band inside the time budget is required.
#[test]
fn slow_chargers_and_a_stop_just_before_the_advice_still_shock() {
    let mut failures = Vec::new();
    let run = corners()
        .into_iter()
        .find(|r| r.name == "all-high")
        .unwrap();
    let c = config_for(&run);
    // Without compression sensing the advice can come at the very moment the
    // charge stops (with it, a "shock" answer reached while blanked waits for
    // the chest to be seen again, which keeps the gap above about 1.2 s).
    for (charge_s, chest) in [
        f::charger::time::to_adult::MAX,
        6.6,
        6.8,
        7.0,
        7.2,
        f::charger::time::to_adult_if_refresh::MAX,
    ]
    .into_iter()
    .flat_map(|t| [(t, true), (t, false)])
    {
        let mut s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
        s.chest_sensing = chest;
        let p = &mut s.plant;
        p.charger_watts =
            0.5 * p.capacitance_uf * 1e-6 * p.charger_stop_adult_v * p.charger_stop_adult_v
                / charge_s;
        let r = run_with(&s, c);
        let gap = match (stop_at(&r), entered_at(&r, RescueState::Charging)) {
            (Some(stop), Some(adv)) => i64::from(adv) - i64::from(stop),
            _ => 0,
        };
        println!(
            "{} | charge {charge_s} s | chest sensing {chest} | advice {gap} ms after the stop",
            report("slow charger", &run, PatientMode::Adult, 80.0, &r)
        );
        for b in check_shock(&run, PatientMode::Adult, &r, &c) {
            failures.push(format!("charge {charge_s} s, chest sensing {chest}: {b}"));
        }
    }
    assert!(
        failures.is_empty(),
        "slow-charger failures (SIMULATED):\n{}",
        failures.join("\n")
    );
}

/// Integrator update 2, WP-E problem 6: a charger that keeps charging with
/// `CHG_RUN` low (a stuck gate) while the analysis holds the charge: the
/// rise is seen, the charge dumped, a fault, never a shock.
#[test]
fn a_charger_running_with_chg_run_low_is_faulted_and_never_shocks() {
    for run in corners() {
        let c = config_for(&run);
        let mut s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
        s.responder.reaction_ms = 4_000;
        s.script.push((
            Trigger::AfterState {
                state: RescueState::AnalysingCharging,
                nth: 1,
                after_ms: 7_000,
            },
            Action::Fault(Fault::ChargerStuckOn),
        ));
        let r = run_with(&s, c);
        println!(
            "{}",
            report("stuck gate", &run, PatientMode::Adult, 80.0, &r)
        );
        assert!(r.shocks.is_empty(), "{}: shocked", run.name);
        assert!(
            matches!(
                r.final_fault,
                Some(
                    FaultKind::Overvoltage
                        | FaultKind::ChargerRunsWhileOff
                        | FaultKind::ChargerStopMissing
                        | FaultKind::Supervisor(SupervisorFault::Overvoltage)
                )
            ),
            "{}: {:?}",
            run.name,
            r.final_fault
        );
    }
}

/// DS-9's voltage bound on its own: never above `[limits] stop_miss_adult`
/// max (true volts). Pass 3/4 found the all-low corner at 2,055.1 V [SIM],
/// 0.4 V over the issue-3 band top (2,054.7 V): the band left out the
/// actuation latency after the third confirming reading (figure request
/// R-1). Figures issue 4 adds it (`[sensors] main_actuation_latency`, 2 ms:
/// 2,055.3 V), and the test runs again (FW5-1).
#[test]
fn ds9_true_voltage_stays_under_the_stop_miss_band() {
    for run in corners() {
        let c = config_for(&run);
        let mut s = scenario(&run, PatientMode::Adult, 80.0, Rhythm::coarse_vf());
        s.script
            .push((Trigger::At(0), Action::Fault(Fault::ChargerRunaway)));
        let r = run_with(&s, c);
        println!(
            "DS-9 {}: highest true {:.1} V against {} V (SIMULATED)",
            run.name,
            r.max_cap_v,
            f::limits::stop_miss_adult::MAX
        );
        assert!(
            r.max_cap_v <= f::limits::stop_miss_adult::MAX,
            "{}: {:.1} V",
            run.name,
            r.max_cap_v
        );
    }
}

/// FW5-11 (K-1; figures issue 5, as drawn): one of the FOUR series-resistor
/// elements open (R_S = `[bridge] series_resistor_one_open`, 5.07 / 5.33 /
/// 5.60 Ω instead of `series_resistor` 3.8 / 4.0 / 4.2 Ω). The planner still
/// assumes the bridge's 5 Ω (D-23) and keeps its fixed pulse lengths, so the
/// patient's share falls and more charge is left behind.
///
/// Expected, from the table's own source [SIM sim/rev5-wpg G6]: −5.1 …
/// −5.8 % at 25 Ω and −1.1 … −1.2 % at 175 Ω against the same unit healthy;
/// the pass criterion of the order is ±15 % against the plan
/// (`WaveformConfig::energy_tolerance`) at every corner, and no fault. Each
/// does-it-shock corner is run at the three bank values (min, nom, max, each
/// against the healthy bank of the same corner). The plant keeps the
/// planner's 5 Ω model and adds only the difference, so its result is
/// allowed 1.5 points either side of the source's range (the fixed-pulse
/// effect depends on the plant's decay, finding R5-F4). No firmware
/// detection is required (a latent single fault).
#[test]
fn ds12_one_series_resistor_element_open_still_shocks_inside_the_placeholder() {
    use f::bridge::{series_resistor as rs, series_resistor_one_open as open1};
    // (healthy bank, one element open), Ω, by bank corner.
    let banks = [
        ("min", rs::MIN, open1::MIN),
        ("nom", rs::NOM, open1::NOM),
        ("max", rs::MAX, open1::MAX),
    ];
    // WP-G G6 / the table's source: change against healthy, % (low, high).
    let expectations = [(25.0, (-5.8, -5.1)), (175.0, (-1.2, -1.1))];
    const ALLOWANCE: f64 = 1.5;
    let tolerance = aed_waveform::WaveformConfig::default().energy_tolerance;
    let mut failures = Vec::new();
    for run in corners() {
        let c = config_for(&run);
        for (ohms, (lo, hi)) in expectations {
            let healthy = run_with(
                &scenario(&run, PatientMode::Adult, ohms, Rhythm::coarse_vf()),
                c,
            );
            for (bank, healthy_rs, open_rs) in banks {
                let delta = open_rs - healthy_rs;
                let mut s = scenario(&run, PatientMode::Adult, ohms, Rhythm::coarse_vf());
                s.plant.series_resistor_delta_ohms = delta;
                let open = run_with(&s, c);
                println!("{}", report("DS-12", &run, PatientMode::Adult, ohms, &open));
                let (Some(h), Some(o)) = (healthy.shocks.first(), open.shocks.first()) else {
                    failures.push(format!("{} {ohms} Ω bank {bank}: no shock", run.name));
                    continue;
                };
                let change = (o.delivered_j() / h.delivered_j() - 1.0) * 100.0;
                let target = f64::from(PatientMode::Adult.target_energy().0) / 10.0;
                let rel = o.delivered_j() / target - 1.0;
                println!(
                    "DS-12 {} {ohms} Ω bank {bank} (+{delta:.2} Ω): {change:+.2} % against healthy (source {lo:+.1} … {hi:+.1} %), {:+.1} % against 150 J (SIMULATED)",
                    run.name,
                    rel * 100.0
                );
                if change < lo - ALLOWANCE || change > hi + ALLOWANCE {
                    failures.push(format!(
                        "{} {ohms} Ω bank {bank}: {change:+.2} % against healthy, source {lo:+.1} … {hi:+.1} %",
                        run.name
                    ));
                }
                if rel.abs() > tolerance {
                    failures.push(format!(
                        "{} {ohms} Ω bank {bank}: {:+.1} % outside ±{:.0} %",
                        run.name,
                        rel * 100.0,
                        tolerance * 100.0
                    ));
                }
                if open.final_fault.is_some() || open.supervisor_fault.is_some() {
                    failures.push(format!(
                        "{} {ohms} Ω bank {bank}: fault {:?} / {:?}",
                        run.name, open.final_fault, open.supervisor_fault
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "DS-12 (SIMULATED):\n{}",
        failures.join("\n")
    );
}
