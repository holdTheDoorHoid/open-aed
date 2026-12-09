// SPDX-License-Identifier: GPL-3.0-or-later
//! The simulated physical world: storage capacitor, charger, internal
//! discharge load, output bridge, patient, pads, cancel button, battery and
//! the message wire between the two controllers.
//!
//! Both controllers see this one plant, each through its own view
//! ([`crate::hw::MainView`] and [`crate::hw::SupervisorView`]) with its own
//! sensors and its own clock. Nothing a controller does reaches the other
//! controller except through the plant's physics or the message wire.
//!
//! **The shock is a process in time, not an event** (D-59, review R-1).
//! While anything in the shock path is moving, the plant steps in
//! [`PlantConfig::shock_step_us`] (10 µs) instead of 1 ms: the interlock
//! rail rising, the patient relay's contacts breaking, travelling and
//! bouncing, both front ends reading open while the pads are off them, the
//! sequence latch ([`aed_core::interlock::Latch`]), each phase discharging
//! the capacitor continuously into the patient (the same exponential as the
//! aed-waveform model, integrated step by step), the hardware time cap and
//! over-current trip, the relay returning, the front ends recovering, the
//! lockout, and the permit-duration cap. The consent lines are sampled at
//! every step: withdrawn before the latch, nothing happens; after it, the
//! pulse completes.
//!
//! SIMULATION ONLY. Every electrical figure is a model figure from simple
//! arithmetic. See the crate README for what is not modelled.

use std::collections::VecDeque;

use aed_core::interlock::{
    charger_may_run, discharge_path_active, Latch, LatchInputs, LatchTiming,
};
use aed_core::sequencer::{
    Sequencer, SequencerJob, SequencerLines, SequencerOutputs, SequencerTiming,
};
use aed_core::{
    BatteryStatus, BridgeInjection, BridgeMonitor, BridgeTestOutcome, BridgeTestResult,
    BridgeTestStep, Config, HoldReadback, MainStatus, PadCartridge, Prompt, RelayPosition,
    SequenceEnd, SequenceStatus, SupervisorReport,
};
use aed_rhythm::synth::{Rhythm, Synth, Xorshift32};
use aed_types::figures as f;
use aed_types::{fig, EcgSample, ImpedanceSample, PatientMode, ShockPlan, Volts};
use aed_waveform::{discharge, DischargeResult, WaveformConfig};

/// A sensor with a gain error, an offset error and an optional stuck-at fault.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SensorModel {
    /// Multiplies the true value (1.0 means no gain error).
    pub gain: f64,
    /// Added after the gain, in the sensor's unit.
    pub offset: f64,
    /// If set, the sensor reads this value whatever the truth is.
    pub stuck_at: Option<f64>,
}

impl SensorModel {
    /// A perfect sensor.
    #[must_use]
    pub const fn ideal() -> Self {
        SensorModel {
            gain: 1.0,
            offset: 0.0,
            stuck_at: None,
        }
    }

    /// What the sensor reports for a true value.
    #[must_use]
    pub fn read(&self, truth: f64) -> f64 {
        self.stuck_at.unwrap_or(truth * self.gain + self.offset)
    }
}

impl Default for SensorModel {
    fn default() -> Self {
        Self::ideal()
    }
}

/// The hardware timings and thresholds of design revision 0.3 that the
/// firmware relies on, for ONE simulated unit. Each has a tolerance band;
/// [`HwTiming::NOMINAL`], [`HwTiming::EARLIEST`] (every figure at the low
/// end), [`HwTiming::LATEST`] (high end) and [`HwTiming::ADVERSE`] (the
/// worst unit for a legitimate sequence: every delay the firmware waits on
/// at its longest, every window that limits the firmware at its shortest).
/// A firmware wait shorter than the hardware's worst case shows up as a
/// refused start in a test at the corner where it matters (the class of bug
/// integration issue I-9 found).
///
/// Sources, all SIMULATED or CALCULATED, none measured:
/// `hardware/aed-main/sim/logic-relay/notes.md` (LR) §1.1–§1.3 and §3.2,
/// `sim/rev3/notes.md` (R3) §2, `docs/HARDWARE_DESIGN.md` v0.3 §B13.3 and
/// the change order `capture-notes/rev3-changes.md` (C-2, E-1, G-3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HwTiming {
    /// `RAIL_READY` after the rail reads armed, µs. 21.56–26.67 ms (LR §1.3).
    pub rail_ready_us: u32,
    /// The relay-transferred timer `XFER` after the rest contact last left
    /// rest, µs. 10.42–12.17 ms (LR §1.3; restarts on a bounce with D-14).
    pub xfer_us: u32,
    /// The coil start window after `K_EN`, µs: a sequence may start only
    /// inside it. 43.40–51.20 ms (LR §1.3).
    pub coil_window_us: u32,
    /// The coil cap after `K_EN`, µs: the coil drive is cut then.
    /// 83.65–96.38 ms (LR §1.3).
    pub coil_cap_us: u32,
    /// The test-relay timer `BTOK` after `BTEST_EN`, µs. 4.74–5.52 ms with
    /// change D-16 (LR §1.3).
    pub btok_us: u32,
    /// The permit detector keeps "consent" this long after the supervisor's
    /// clock stops, µs (and a single edge or pulse gives up to this much).
    /// ≤ 7.50 ms with change D-1 (LR §1.2).
    pub permit_dropout_us: u32,
    /// The coil reservoir is full this long after `K_SUPPLY_EN`, µs.
    /// 74–99 ms (LR §3.2).
    pub reservoir_fill_us: u32,
    /// Relay contacts transfer this long after `K_EN` with the reservoir
    /// full, µs. 15.9 ms in every battery case (LR §3.2, relay mechanics
    /// estimated).
    pub relay_transfer_us: u32,
    /// ... and with the reservoir NOT yet full (no pre-charge), µs.
    /// 23.7–31.8 ms (LR §3.1).
    pub relay_transfer_slow_us: u32,
    /// A discharge path reads "held" this long after its hold clock starts,
    /// µs. 19.2–32.9 ms (R3 §2).
    pub hold_engage_us: u32,
    /// ... and "not held" this long after the clock stops (low), µs.
    /// 1.4–22.2 ms (R3 §2).
    pub hold_release_us: u32,
    /// The supervisor-side over-voltage latch trips at this capacitor
    /// voltage, V. 2,073–2,142 V (change C-2, calculated).
    pub ovp_trip_v: f64,
    /// `OVP_RST` must stay high at least this long to reset the latch, µs.
    /// About 100 µs through the 220 Ω series resistor (controller capture).
    pub ovp_reset_min_us: u32,
    /// The charger delivers nothing for this long after it is (re)started,
    /// µs (WP-E C7: ≥ 15 ms allowed by the firmware).
    pub charger_start_us: u32,
    /// The charger's own last-resort primary-side trip, V: it ends the
    /// charge and reports `CHG_DONE_N`. 2,116–2,316 V (change E-1).
    pub charger_trip_v: f64,
    /// FW5-1 (figures issue 4, firmware R-3): `SEQ_HOLD` falls this long
    /// after `DONE`, µs (`[timing.sequencer] seq_hold_off_after_done`,
    /// 13.5–16.2 ms; was typed as 15 ms).
    pub seq_hold_off_us: u32,
    /// FW5-10 (K-29 form, figures issue 5): sheet 12's leg lockout
    /// (`LA_OFF10` / `LB_OFF10`) after a low-side enable falls, µs
    /// (`[timing.sequencer] leg_lockout`, 34.9–71.4 µs since figures issue
    /// 6, with the gates' maximum input leakage; issue 5 39.0–62.3 µs). It holds off the
    /// opposite high side's turn-on, the arming of both idle paths and P1D.
    pub leg_lockout_us: f64,
    /// FW5-10: `DONE` (and `SEQ_DONE_*_N`, `SEQ_ACT_*_N` going inactive)
    /// after the phase-2 enable falls, µs (`[timing.sequencer]
    /// done_after_phase2_end`, 34.9–71.6 µs since issue 6; no `nom`: the
    /// middle).
    pub done_after_phase2_us: f64,
    /// FW5-10: both idle detectors read "no current" this long after the
    /// shunt current they saw has ended, µs (`[timing.sequencer] idle_clear`,
    /// 1.5–7.0 µs, SIM-G5). Tests set it up to and past
    /// `idle_clear_requirement` (33 µs since issue 6; 36 µs before) to show
    /// the lockout's margin.
    pub idle_clear_us: f64,
    /// FW5-8 (K-26): after `OVP_RST` rises, its coupling capacitor holds the
    /// latch clear (a healthy reset is one edge that decays) for this long,
    /// µs: `[limits] ovp_rst_coupling_decay` (figures issue 6, figure
    /// request R5-11; 7.9–14 ms, the middle for the nominal unit; typed as
    /// 8 / 11 / 14 ms before issue 6). With the coupling
    /// capacitor shorted ([`Fault::OvpResetCouplingShorted`]) the latch is
    /// held clear for as long as `OVP_RST` is high.
    pub ovp_reset_coupling_us: u32,
}

/// µs of a figure given in ms.
const fn us(ms: f64) -> u32 {
    fig::us_of_ms(ms)
}

use f::timing::rescue as tr;
use f::timing::sequencer as ts;

impl HwTiming {
    // Since revision 0.4 every figure here that `system-figures.toml` holds
    // is taken from it (change order FW-1). Figures the table does NOT hold
    // are marked "not in the table" and keep their revision 0.3 values;
    // firmware/REV4_NOTES.md lists them as figures the table should give.
    // Where the table gives only min and max, the nominal unit uses the
    // middle of the band.

    /// The nominal unit.
    pub const NOMINAL: HwTiming = HwTiming {
        rail_ready_us: us(ts::rail_ready::NOM),
        xfer_us: us(fig::mid(ts::xfer_after_rest::MIN, ts::xfer_after_rest::MAX)),
        coil_window_us: us(fig::mid(
            ts::coil_start_window::MIN,
            ts::coil_start_window::MAX,
        )),
        coil_cap_us: us(fig::mid(ts::coil_cap::MIN, ts::coil_cap::MAX)),
        btok_us: us(ts::btok::NOM),
        permit_dropout_us: us(ts::detector_collapse::NOM),
        reservoir_fill_us: us(ts::reservoir_fill::NOM),
        relay_transfer_us: us(ts::relay_transfer::NOM),
        relay_transfer_slow_us: us(ts::relay_transfer_slow::NOM),
        // Not in the table (issue 2 lists hold min/nom as not established):
        // rev 0.3 R3 §2 low ends, middle of the band for the nominal.
        hold_engage_us: us(fig::mid(19.2, tr::hold_held_from_cold::MAX)),
        hold_release_us: 1_700,
        ovp_trip_v: f::limits::ovp_latch::NOM,
        // ≈ 0.1 ms through R518 (source text of `[limits] ovp_reset_pulse`).
        ovp_reset_min_us: 100,
        charger_start_us: us(f::charger::time::start_delay::NOM),
        charger_trip_v: f::limits::primary_trip::NOM,
        seq_hold_off_us: us(ts::seq_hold_off_after_done::NOM),
        leg_lockout_us: ts::leg_lockout::NOM,
        done_after_phase2_us: fig::mid(
            ts::done_after_phase2_end::MIN,
            ts::done_after_phase2_end::MAX,
        ),
        idle_clear_us: ts::idle_clear::NOM,
        ovp_reset_coupling_us: us(fig::mid(
            f::limits::ovp_rst_coupling_decay::MIN,
            f::limits::ovp_rst_coupling_decay::MAX,
        )),
    };
    /// Every figure at the low end of its band.
    pub const EARLIEST: HwTiming = HwTiming {
        rail_ready_us: us(ts::rail_ready::MIN),
        xfer_us: us(ts::xfer_after_rest::MIN),
        coil_window_us: us(ts::coil_start_window::MIN),
        coil_cap_us: us(ts::coil_cap::MIN),
        btok_us: us(ts::btok::MIN),
        permit_dropout_us: us(ts::detector_collapse::MIN),
        reservoir_fill_us: us(ts::reservoir_fill::MIN),
        relay_transfer_us: us(ts::relay_transfer::MIN),
        relay_transfer_slow_us: us(ts::relay_transfer_slow::MIN),
        hold_engage_us: 19_200, // min not in the table (rev 0.3 R3 §2)
        hold_release_us: 1_400, // min not in the table (rev 0.3 R3 §2)
        ovp_trip_v: f::limits::ovp_latch::MIN,
        ovp_reset_min_us: 100,
        charger_start_us: 5_000, // min not in the table
        charger_trip_v: f::limits::primary_trip::MIN,
        seq_hold_off_us: us(ts::seq_hold_off_after_done::MIN),
        leg_lockout_us: ts::leg_lockout::MIN,
        done_after_phase2_us: ts::done_after_phase2_end::MIN,
        idle_clear_us: ts::idle_clear::MIN,
        ovp_reset_coupling_us: us(f::limits::ovp_rst_coupling_decay::MIN),
    };
    /// Every figure at the high end of its band.
    pub const LATEST: HwTiming = HwTiming {
        rail_ready_us: us(ts::rail_ready::MAX),
        xfer_us: us(ts::xfer_after_rest::MAX),
        coil_window_us: us(ts::coil_start_window::MAX),
        coil_cap_us: us(ts::coil_cap::MAX),
        btok_us: us(ts::btok::MAX),
        permit_dropout_us: us(ts::detector_collapse::MAX),
        reservoir_fill_us: us(ts::reservoir_fill::MAX),
        relay_transfer_us: us(ts::relay_transfer::MAX),
        relay_transfer_slow_us: us(ts::relay_transfer_slow::MAX),
        hold_engage_us: us(tr::hold_held_from_cold::MAX),
        hold_release_us: us(tr::hold_not_held::MAX),
        ovp_trip_v: f::limits::ovp_latch::MAX,
        ovp_reset_min_us: 100,
        charger_start_us: us(f::charger::time::start_delay::MAX),
        charger_trip_v: f::limits::primary_trip::MAX,
        seq_hold_off_us: us(ts::seq_hold_off_after_done::MAX),
        leg_lockout_us: ts::leg_lockout::MAX,
        done_after_phase2_us: ts::done_after_phase2_end::MAX,
        idle_clear_us: ts::idle_clear::MAX,
        ovp_reset_coupling_us: us(f::limits::ovp_rst_coupling_decay::MAX),
    };
    /// The worst unit for a legitimate sequence: what the firmware waits
    /// for at its slowest, what limits the firmware at its shortest.
    pub const ADVERSE: HwTiming = HwTiming {
        coil_window_us: HwTiming::EARLIEST.coil_window_us,
        coil_cap_us: HwTiming::EARLIEST.coil_cap_us,
        ovp_trip_v: HwTiming::EARLIEST.ovp_trip_v,
        charger_trip_v: HwTiming::EARLIEST.charger_trip_v,
        // FW5-10: the shortest lockout with the slowest idle detector (the
        // least time for the detectors to clear before the idle paths arm).
        leg_lockout_us: HwTiming::EARLIEST.leg_lockout_us,
        done_after_phase2_us: HwTiming::EARLIEST.done_after_phase2_us,
        ..HwTiming::LATEST
    };
}

/// Which end of a figure's band (system-figures.toml rule 2) a simulated
/// unit takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    /// `min`.
    Low,
    /// `nom` (or the middle of the band where the table gives no `nom`).
    Nominal,
    /// `max`.
    High,
}

impl Corner {
    /// Pick `min`, `nom` or `max`.
    #[must_use]
    pub const fn pick(self, min: f64, nom: f64, max: f64) -> f64 {
        match self {
            Corner::Low => min,
            Corner::Nominal => nom,
            Corner::High => max,
        }
    }
}

/// The corner of every system figure the plant takes from
/// `system-figures.toml` (change order FW-2, HARDWARE_DESIGN §RC.3). Build
/// one with [`FigureCorners::all`] and change single fields for the mixed
/// corners.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FigureCorners {
    /// `[charger.stop] adult` / `child` (and the `_test` stops with them).
    pub charger_stop: Corner,
    /// `[standing_load] tau`: Low = the SHORT time constant (fastest droop).
    pub standing_tau: Corner,
    /// `[capacitor] capacitance`.
    pub capacitance: Corner,
    /// `[charger.time] to_adult`: Low = the fastest charger.
    pub charge_time: Corner,
    /// The main controller's sensor (`[sensors] main_error_*`): Low reads
    /// low by the full error, High reads high.
    pub main_sensor: Corner,
    /// The supervisor's sensor (`[sensors] supervisor_error_*`).
    pub supervisor_sensor: Corner,
    /// Every timing band (`[timing.sequencer]`, `[timing.rescue]`, and the
    /// latch timings): Low = [`HwCorner::Earliest`], High = [`HwCorner::Latest`].
    pub timing: Corner,
    /// `[bridge] test_load` (FW5-1, issue 4: 168–232 Ω [EST]).
    pub test_load: Corner,
}

impl FigureCorners {
    /// Every figure at the same corner.
    #[must_use]
    pub const fn all(c: Corner) -> Self {
        FigureCorners {
            charger_stop: c,
            standing_tau: c,
            capacitance: c,
            charge_time: c,
            main_sensor: c,
            supervisor_sensor: c,
            timing: c,
            test_load: c,
        }
    }
}

/// A voltage sensor at a corner of the D-28 error (1 % + 7 V).
/// Amperes as whole milliamperes for a board-layer reading (saturating).
fn milliamps(a: f64) -> u16 {
    (a * 1000.0).round().clamp(0.0, f64::from(u16::MAX)) as u16
}

fn sensor_at(c: Corner, pct: f64, abs: f64) -> SensorModel {
    let (gain, offset) = match c {
        Corner::Low => (1.0 - pct / 100.0, -abs),
        Corner::Nominal => (1.0, 0.0),
        Corner::High => (1.0 + pct / 100.0, abs),
    };
    SensorModel {
        gain,
        offset,
        stuck_at: None,
    }
}

/// A unit at one corner of the tolerance bands (see [`HwTiming`] and
/// [`LatchTiming`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HwCorner {
    /// Nominal.
    Nominal,
    /// Every figure at the low end.
    Earliest,
    /// Every figure at the high end.
    Latest,
    /// Worst for a legitimate sequence: delays long, windows and caps short
    /// (the caps at their LOWEST, so they come closest to a planned pulse),
    /// re-arm at its longest.
    Adverse,
}

impl HwCorner {
    /// Every corner.
    pub const ALL: [HwCorner; 4] = [
        HwCorner::Nominal,
        HwCorner::Earliest,
        HwCorner::Latest,
        HwCorner::Adverse,
    ];
}

/// The physical constants and imperfections of the simulated device.
///
/// Every default is a provisional modelling choice, not a measured value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlantConfig {
    /// The shock design (capacitor size, internal resistance, charge voltages).
    pub waveform: WaveformConfig,
    /// Power the charger puts into the capacitor, watts. Default: the power
    /// that charges the nominal capacitor to the nominal adult stop in the
    /// nominal `[charger.time] to_adult` (about 52 W, 3.74 s); see
    /// [`PlantConfig::with_figures`]. A constant-power model.
    pub charger_watts: f64,
    /// Highest current the charger can push at low voltage, amperes. Since
    /// figures issue 4 (FW5-1) from `[charger.stop] rate_low_voltage` × the
    /// capacitance: the nominal ≈ 2,100 V/s [EST] at the nominal and slow
    /// charger corners (the table gives no min), the 4,840 V/s bound at the
    /// fast one (`charge_time` Low). Was a typed 0.5 A.
    pub charger_max_current_a: f64,
    /// Highest voltage the charger circuit can physically reach if its
    /// regulation fails (only used by the "runaway" fault). Default 2,600 V.
    pub charger_runaway_volts: f64,
    /// Resistance of discharge path A (let go by the main controller),
    /// ohms. Default 4,000 Ω, and the same for path B: together 2,000 Ω,
    /// which with 100 µF empties the capacitor with a 0.2 s time constant,
    /// so 1,950 V falls below 50 V in about 0.75 s, as before the split;
    /// one path alone takes twice as long. Model choice (the hardware
    /// design proposes 4.5 kΩ per path, HARDWARE_DESIGN.md §B5.3).
    pub path_a_ohms: f64,
    /// Resistance of discharge path B (let go by the supervisor), ohms.
    pub path_b_ohms: f64,
    /// The TRUE capacitance, µF (`[capacitor] capacitance` at the run's
    /// corner). The planner and the waveform model keep using
    /// `waveform.capacitance_uf` (the design value); this is what the
    /// circuit has.
    pub capacitance_uf: f64,
    /// Time constant of everything always connected across the capacitor
    /// (its own bleed, the board's resistor strings, the held stacks'
    /// leakage and the element's self-discharge), s: `[standing_load] tau`
    /// at the run's corner (199 / 263 / 286 s). Revision 0.3's plant used
    /// 50 MΩ (about 5,000 s), twenty times kinder than the drawing (S-2).
    pub standing_tau_s: f64,
    /// The charger's hardware ADULT stop (D-68), true volts: the charge
    /// ends at this voltage. `[charger.stop] adult` at the run's corner. The
    /// table's high end already includes the 1.5 V overshoot (bands.py).
    pub charger_stop_adult_v: f64,
    /// The CHILD stop, true volts (`[charger.stop] child`).
    pub charger_stop_child_v: f64,
    /// The adult stop with `CHG_TEST` high (`[charger.stop] adult_test`).
    pub charger_stop_adult_test_v: f64,
    /// The child stop with `CHG_TEST` high (`[charger.stop] child_test`).
    pub charger_stop_child_test_v: f64,
    /// The stop comparators' hysteresis, true volts (`[charger.stop]
    /// hysteresis`): a comparator reads "at stop" until the capacitor has
    /// fallen this far below the stop, and the charger (with `CHG_RUN`
    /// still high) restarts only then.
    pub charger_hysteresis_v: f64,
    /// The CHILD comparator's hysteresis, true volts (`[charger.stop]
    /// hysteresis_child`).
    pub charger_hysteresis_child_v: f64,
    /// If true (the default), the charger is switched off in hardware
    /// whenever the discharge path is active: the hardware requirement
    /// `aed_core::interlock::charger_may_run`. Set false only to show what
    /// happens without that rule (finding F-3: a frozen main controller then
    /// leaves the charger feeding the discharge load).
    pub charger_gated_by_discharge: bool,
    /// Delay of each message on the wire between the controllers, ms. Default 1 ms.
    pub link_delay_ms: u32,
    /// Chance that any one message is lost (0.0 to 1.0). Default 0.
    pub link_drop_probability: f64,
    /// Main controller clock error, parts per million (positive runs fast).
    pub main_clock_ppm: i32,
    /// Supervisor clock error, parts per million (positive runs fast).
    pub supervisor_clock_ppm: i32,
    /// Main controller's capacitor-voltage sensor.
    pub main_voltage_sensor: SensorModel,
    /// Supervisor's capacitor-voltage sensor.
    pub supervisor_voltage_sensor: SensorModel,
    /// Main controller's pad-resistance measurement.
    pub main_resistance_sensor: SensorModel,
    /// Supervisor's pad-resistance measurement.
    pub supervisor_resistance_sensor: SensorModel,
    /// What a resistance measurement reads when the pads are off (open circuit), ohms.
    pub open_circuit_reading: u16,
    /// How long the heart-signal input reads flat after a shock while the
    /// front end recovers, ms. Default 1,500 ms (model choice).
    pub post_shock_blanking_ms: u32,
    /// Pad-impedance (compression sensing) front end: random noise, ohms
    /// RMS. Default 5 mΩ, inside the 10 mΩ the detector assumes (aed-cpr
    /// `FrontEndAssumptions`). Model choice.
    pub impedance_noise_ohms: f64,
    /// How long the impedance front end reads saturated after a shock, ms.
    /// Default 300 ms. Model choice, not measured.
    pub impedance_shock_saturation_ms: u32,
    /// After that, the impedance reads this much high and recovers
    /// exponentially (pad polarisation after a shock), ohms. Default 3 Ω.
    /// Model choice, not measured.
    pub impedance_shock_offset_ohms: f64,
    /// Time constant of that recovery, ms. Default 1,500 ms. Model choice.
    pub impedance_shock_recovery_ms: f64,

    // ----- the shock as a process in time (D-59) ---------------------------
    /// Time step while anything in the shock path is moving, µs. Default
    /// 10 µs: phase 1 at 25 Ω has a 3 ms time constant, so each step moves
    /// the capacitor by about 0.3 %. The rest of the simulation steps in 1 ms.
    pub shock_step_us: u32,
    /// The hardware's time cap, permit-duration cap and re-arm time.
    /// Default: the proposed figures ([`LatchTiming::PROPOSED`]).
    pub latch_timing: LatchTiming,
    /// True (default): the hardware latches the sequence at the first
    /// conducting moment (D-59). False: the hardware of the first design
    /// (review R-1), where removing any consent cuts the drive at once,
    /// mid-pulse. Only to demonstrate the old problem.
    pub sequence_latch: bool,
    /// From the rail rising to the relay coil and drivers being powered, µs.
    /// Default 1 ms (HARDWARE_DESIGN.md §B8.4: ≤ 2 ms). Model choice.
    pub rail_rise_us: u32,
    /// The rest contact opens this long before the bridge contact first
    /// closes, µs. Default 1 ms. Model choice; no relay is chosen (D-64).
    pub relay_break_lead_us: u32,
    /// How long the bridge contact bounces after first closing, µs.
    /// Default 1 ms. Model choice.
    pub relay_bounce_us: u32,
    /// From the coil released to the front-end contact closing again, µs.
    /// Default 5 ms (§B8.4: ≤ 10 ms, unverified). Model choice.
    pub relay_return_us: u32,
    /// The over-current trip, amperes. Default 80 A (v0.3 change G-1; band
    /// 74–86 A).
    pub over_current_a: f64,
    /// The fast idle-current comparator, amperes (v0.3 G-3: 2.6–3.5 A).
    pub idle_fast_a: f64,
    /// The slow idle-current comparator, amperes (`[thresholds.bridge]
    /// idle_slow`).
    pub idle_slow_a: f64,
    /// FW-16: the injection level each `BTI_*` network puts on its
    /// comparator's input, volts (`[thresholds.bridge] injection_oc`,
    /// `injection_idle_fast` (table in mV, stored here in V),
    /// `injection_idle_slow`) at the corner. The comparators' thresholds at
    /// those nodes are [`PlantConfig::injection_trip_v`] (issue 4); an
    /// injection below them does not trip; a dead network is modelled with
    /// [`Plant::injection_scale`] = 0.
    pub injection_v: [f64; 3],
    /// FW5-1 (figures issue 4, firmware R-2): each comparator's trip level
    /// at its injection node, volts (`[thresholds.bridge]
    /// oc_trip_injection_node`, `idle_fast_trip_injection_node`,
    /// `idle_slow_trip_injection_node`, table in mV). Taken at the band TOP
    /// at every corner, the injection's worst case: an injection trips its
    /// comparator only at or above this level.
    pub injection_trip_v: [f64; 3],
    /// FW5-1 (figures issue 4, firmware R-4): offset plus noise on `I_SHOCK`
    /// as the main reads it, amperes, added to every bridge-test reading
    /// (the reading cannot go below zero). Default 0; the table's
    /// requirement is `[thresholds.bridge] i_shock_offset_noise_low` (≤ 20 mA).
    pub i_shock_offset_a: f64,
    /// FW5-11 (K-1): the series resistor bank's actual resistance minus the
    /// nominal one the shock model's internal resistance already holds,
    /// ohms. Default 0; one of the four elements open (figures issue 5):
    /// `[bridge] series_resistor_one_open` − `series_resistor` at the same
    /// corner (+1.27 / +1.33 / +1.40 Ω). The planner
    /// does not know it (it keeps its 5 Ω, D-23).
    pub series_resistor_delta_ohms: f64,
    /// The hardware's own limit for the test permit (`LOWV_OK`): the test
    /// rail rises only below this capacitor voltage. `[limits] lowv_ok`
    /// (50.4–57.0 V; nominal 54.6 V).
    pub test_voltage_limit_v: f64,
    /// The bridge test load, ohms. Default 200 Ω (§B14.4).
    pub test_load_ohms: f64,
    /// The design v0.3 hardware timings (see [`HwTiming`]). Default nominal.
    pub hw: HwTiming,
    /// The firmware configuration the main controller's board layer (the
    /// delivery sequencer) runs with. The simulator sets it to the
    /// controllers' configuration.
    pub firmware: Config,
    /// The battery is cold and nearly empty: a full-power capacitor charge
    /// overlapping the coil reservoir's pre-charge browns the rails out
    /// (patient-interface capture: about 3.7 V). Default false.
    pub battery_weak: bool,
    /// The over-voltage latch powers up already tripped (its safe state).
    /// Default false.
    pub ovp_powers_up_tripped: bool,
    /// After the relay returns, both pad-resistance readings read open for
    /// this long while the front ends recover, ms. Default 300 ms (the same
    /// as the impedance saturation). Model choice, not measured.
    pub pad_reading_recovery_ms: u32,
    /// Each controller's voltage converter delivers a new reading every
    /// this many ms (sample and hold). Default 1 (a fresh reading every
    /// step). The review quotes 8 ms for the converter in the hardware
    /// design (AD7171, 125 samples/s).
    pub voltage_sample_ms: u32,
    /// Each controller's pad-resistance reading is refreshed every this many
    /// ms. Default 1. No figure is known for the chosen parts.
    pub pad_sample_ms: u32,
    /// Random noise on the MAIN's capacitor-voltage reading, volts PEAK
    /// (uniform, independent per sample; issue 3 allows 3 V peak, `[sensors]
    /// main_reading_noise_allowed`). Default 0.
    pub voltage_noise_v: f64,
    /// Random noise on the SUPERVISOR's capacitor-voltage reading, volts
    /// PEAK (uniform, independent per sample and of the main's; figures
    /// issue 6 allows `[sensors] supervisor_reading_noise_allowed`, 3 V;
    /// review 4 U-7). Default 0. Before issue 6 the plant applied
    /// [`PlantConfig::voltage_noise_v`] to both readings; set both with
    /// [`PlantConfig::with_reading_noise_allowed`].
    pub supervisor_voltage_noise_v: f64,
    /// The child delivery gate `CHILD_V_OK`, as the SUPERVISOR's own
    /// instantaneous reading at its threshold (`[limits]
    /// child_delivery_gate_t11_reading` at the run's corner: the gate sits on
    /// the supervisor's chain, so string and reference cancel).
    pub child_gate_reading: f64,
    /// The over-voltage latch's trip with `OVP_TEST` high, as the
    /// SUPERVISOR's own instantaneous reading (`[limits] ovp_test_trip`; the
    /// string ratio cancels, so it is a reading level).
    pub ovp_test_trip_reading: f64,
    /// `LOWV_OK`: the capacitor is below this, true volts (`[limits] lowv_ok`).
    pub lowv_ok_v: f64,
    /// The main's reading lags the capacitor by this, µs. FW5-9 (K-21,
    /// figures issue 4): `[sensors] main_reading_lag_calc` (4.5 ms: the tap
    /// filter plus the ADS1220's filter at ≥ 1,000 SPS), no longer the 5 ms
    /// requirement `main_reading_lag`. Interpolated between the 1 ms
    /// samples of the history.
    pub main_lag_us: u32,
    /// The supervisor's reading lags the capacitor by this, ms
    /// (`supervisor_reading_lag`, 13.5 ms, whole ms).
    pub supervisor_lag_ms: u32,
    /// Offset of the sampling grid, ms (to sweep where the samples fall
    /// relative to a shock).
    pub sample_phase_ms: u32,
    /// Half-period of a toggling consent line or phase timer fault, µs.
    /// Default 500 µs (a 1 kHz square wave).
    pub toggle_half_period_us: u32,
    /// FW5-2 / FW5-3: 5V0_SYS is good this long after the plant starts
    /// (the main raises `EN_5V0` at its first tick), ms. Default: `[timing.
    /// powerup] rail_5v0_ramp` (figures issue 6, figure request R5-7: the
    /// drawn TPS62130 soft start, 2.35 ms), rounded up to 3 ms. Before it,
    /// U944 and the gates on 5V0_SYS are
    /// unpowered (both readbacks read "blocking") and the charger cannot run.
    pub rail_5v0_up_ms: u32,
}

/// FW5-2: the nets of sheet 09's two permit gates (WP-D SIM-D2's model,
/// `hardware/aed-main/sim/rev5-wpd/gate09.py`), for forcing a single fault.
/// An open net, a dead driver and a shorted pull resistor all leave the net
/// at its pull's level (its drawn default), so each fault is "this net reads
/// this level".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Net09 {
    /// `CHILD_V_OK` (sheet 08 U805; R981 100 kΩ to GND).
    ChildVOk,
    /// `DRY_RUN` (supervisor; R982 100 kΩ to GND).
    DryRun,
    /// `LOWV_OK` (sheet 07 U703; R949 100 kΩ to GND).
    LowvOk,
    /// `MC_ADULT` (U939 from `MODE_CHILD_N`; R983 100 kΩ to 3V3_MAIN).
    McAdult,
    /// `CHILD_OK` = `MC_ADULT` OR `CHILD_V_OK` (U940; R984 47 kΩ to GND).
    ChildOk,
    /// `DRY_N` = NOT `DRY_RUN` (U941; R985 100 kΩ to 5V0_SYS).
    DryN,
    /// `DRY_OK` = `DRY_N` OR `LOWV_OK` (U942; R986 47 kΩ to GND).
    DryOk,
}

impl Net09 {
    /// Every net, in order.
    pub const ALL: [Net09; 7] = [
        Net09::ChildVOk,
        Net09::DryRun,
        Net09::LowvOk,
        Net09::McAdult,
        Net09::ChildOk,
        Net09::DryN,
        Net09::DryOk,
    ];

    /// The level the net takes with its driver gone (open, dead driver or
    /// pull resistor shorted): its pull, as drawn.
    #[must_use]
    pub const fn default_level(self) -> bool {
        matches!(self, Net09::McAdult | Net09::DryN)
    }

    const fn index(self) -> usize {
        match self {
            Net09::ChildVOk => 0,
            Net09::DryRun => 1,
            Net09::LowvOk => 2,
            Net09::McAdult => 3,
            Net09::ChildOk => 4,
            Net09::DryN => 5,
            Net09::DryOk => 6,
        }
    }
}

impl PlantConfig {
    /// This configuration with the hardware at `corner` of its bands.
    #[must_use]
    pub fn at_corner(self, corner: HwCorner) -> Self {
        let (hw, latch) = match corner {
            HwCorner::Nominal => (HwTiming::NOMINAL, LatchTiming::PROPOSED),
            HwCorner::Earliest => (HwTiming::EARLIEST, LatchTiming::EARLIEST),
            HwCorner::Latest => (HwTiming::LATEST, LatchTiming::LATEST),
            HwCorner::Adverse => (
                HwTiming::ADVERSE,
                LatchTiming {
                    rearm_us: LatchTiming::LATEST.rearm_us,
                    ..LatchTiming::EARLIEST
                },
            ),
        };
        PlantConfig {
            hw,
            latch_timing: latch,
            ..self
        }
    }
}

impl PlantConfig {
    /// This configuration with each controller's voltage reading carrying
    /// `scale` times the table's allowed peak noise: the main's `[sensors]
    /// main_reading_noise_allowed` and the supervisor's `[sensors]
    /// supervisor_reading_noise_allowed` (figures issue 6, review 4 U-7).
    /// `scale` 1 is the allowance; 0 is no noise.
    #[must_use]
    pub fn with_reading_noise_allowed(self, scale: f64) -> Self {
        PlantConfig {
            voltage_noise_v: scale * f::sensors::main_reading_noise_allowed::MAX,
            supervisor_voltage_noise_v: scale * f::sensors::supervisor_reading_noise_allowed::MAX,
            ..self
        }
    }

    /// This configuration with every system figure the plant takes from
    /// `system-figures.toml` at the corners given (FW-2, §RC.3).
    #[must_use]
    pub fn with_figures(self, c: FigureCorners) -> Self {
        let stop = |min, nom, max| c.charger_stop.pick(min, nom, max);
        use f::charger::stop as cs;
        let cap = f::capacitor::capacitance::MIN;
        let cap_uf = c.capacitance.pick(
            cap,
            f::capacitor::capacitance::NOM,
            f::capacitor::capacitance::MAX,
        );
        let t = &f::standing_load::tau::MIN;
        let tau = c
            .standing_tau
            .pick(*t, f::standing_load::tau::NOM, f::standing_load::tau::MAX);
        // Constant power that charges this capacitor to this stop in the
        // corner's charge time.
        let to_adult = c.charge_time.pick(
            f::charger::time::to_adult::MIN,
            f::charger::time::to_adult::NOM,
            f::charger::time::to_adult::MAX,
        );
        let adult = stop(cs::adult::MIN, cs::adult::NOM, cs::adult::MAX);
        let watts = 0.5 * cap_uf * 1e-6 * adult * adult / to_adult;
        let base = PlantConfig {
            capacitance_uf: cap_uf,
            standing_tau_s: tau,
            charger_stop_adult_v: adult,
            charger_stop_child_v: stop(cs::child::MIN, cs::child::NOM, cs::child::MAX),
            charger_stop_adult_test_v: stop(
                cs::adult_test::MIN,
                cs::adult_test::NOM,
                cs::adult_test::MAX,
            ),
            charger_stop_child_test_v: stop(
                cs::child_test::MIN,
                cs::child_test::NOM,
                cs::child_test::MAX,
            ),
            charger_hysteresis_v: cs::hysteresis::NOM,
            charger_hysteresis_child_v: cs::hysteresis_child::NOM,
            path_a_ohms: f::discharge::path_resistance::NOM,
            path_b_ohms: f::discharge::path_resistance::NOM,
            charger_watts: watts,
            charger_max_current_a: c.charge_time.pick(
                f::charger::stop::rate_low_voltage::MAX,
                f::charger::stop::rate_low_voltage::NOM,
                f::charger::stop::rate_low_voltage::NOM,
            ) * cap_uf
                * 1e-6,
            test_load_ohms: c.test_load.pick(
                f::bridge::test_load::MIN,
                f::bridge::test_load::NOM,
                f::bridge::test_load::MAX,
            ),
            injection_trip_v: {
                use f::thresholds::bridge as tb;
                [
                    tb::oc_trip_injection_node::MAX / 1_000.0,
                    tb::idle_fast_trip_injection_node::MAX / 1_000.0,
                    tb::idle_slow_trip_injection_node::MAX / 1_000.0,
                ]
            },
            child_gate_reading: stop(
                f::limits::child_delivery_gate_t11_reading::MIN,
                f::limits::child_delivery_gate_t11_reading::NOM,
                f::limits::child_delivery_gate_t11_reading::MAX,
            ),
            ovp_test_trip_reading: stop(
                f::limits::ovp_test_trip::MIN,
                f::limits::ovp_test_trip::NOM,
                f::limits::ovp_test_trip::MAX,
            ),
            lowv_ok_v: stop(
                f::limits::lowv_ok::MIN,
                f::limits::lowv_ok::NOM,
                f::limits::lowv_ok::MAX,
            ),
            injection_v: {
                use f::thresholds::bridge as tb;
                let pick = |min: f64, max: f64| c.charger_stop.pick(min, fig::mid(min, max), max);
                [
                    pick(tb::injection_oc::MIN, tb::injection_oc::MAX),
                    pick(tb::injection_idle_fast::MIN, tb::injection_idle_fast::MAX) / 1_000.0,
                    pick(tb::injection_idle_slow::MIN, tb::injection_idle_slow::MAX),
                ]
            },
            main_voltage_sensor: sensor_at(
                c.main_sensor,
                f::sensors::main_error_pct::MAX,
                f::sensors::main_error_abs::MAX,
            ),
            supervisor_voltage_sensor: sensor_at(
                c.supervisor_sensor,
                f::sensors::supervisor_error_pct::MAX,
                f::sensors::supervisor_error_abs::MAX,
            ),
            ..self
        };
        base.at_corner(match c.timing {
            Corner::Low => HwCorner::Earliest,
            Corner::Nominal => HwCorner::Nominal,
            Corner::High => HwCorner::Latest,
        })
    }
}

impl Default for PlantConfig {
    fn default() -> Self {
        let defaults = PlantConfig {
            waveform: WaveformConfig::default(),
            charger_watts: 0.0,
            charger_max_current_a: 0.0,
            charger_runaway_volts: 2_600.0,
            path_a_ohms: 4_000.0,
            path_b_ohms: 4_000.0,
            capacitance_uf: 0.0,
            standing_tau_s: 0.0,
            charger_stop_adult_v: 0.0,
            charger_stop_child_v: 0.0,
            charger_stop_adult_test_v: 0.0,
            charger_stop_child_test_v: 0.0,
            charger_hysteresis_v: 0.0,
            charger_hysteresis_child_v: 0.0,
            charger_gated_by_discharge: true,
            link_delay_ms: 1,
            link_drop_probability: 0.0,
            main_clock_ppm: 0,
            supervisor_clock_ppm: 0,
            main_voltage_sensor: SensorModel::ideal(),
            supervisor_voltage_sensor: SensorModel::ideal(),
            main_resistance_sensor: SensorModel::ideal(),
            supervisor_resistance_sensor: SensorModel::ideal(),
            open_circuit_reading: 10_000,
            post_shock_blanking_ms: 1_500,
            impedance_noise_ohms: 0.005,
            impedance_shock_saturation_ms: 300,
            impedance_shock_offset_ohms: 3.0,
            impedance_shock_recovery_ms: 1_500.0,
            shock_step_us: 10,
            latch_timing: LatchTiming::PROPOSED,
            sequence_latch: true,
            rail_rise_us: 1_000,
            relay_break_lead_us: 1_000,
            relay_bounce_us: 1_000,
            relay_return_us: 5_000,
            over_current_a: f::thresholds::bridge::overcurrent::NOM,
            idle_fast_a: f::thresholds::bridge::idle_fast::NOM,
            idle_slow_a: f::thresholds::bridge::idle_slow::NOM,
            injection_v: [0.0; 3],
            injection_trip_v: [0.0; 3],
            i_shock_offset_a: 0.0,
            series_resistor_delta_ohms: 0.0,
            test_voltage_limit_v: f::limits::lowv_ok::NOM,
            test_load_ohms: f::bridge::test_load::NOM,
            hw: HwTiming::NOMINAL,
            firmware: Config::default(),
            battery_weak: false,
            ovp_powers_up_tripped: false,
            pad_reading_recovery_ms: 300,
            voltage_sample_ms: 1,
            pad_sample_ms: 1,
            sample_phase_ms: 0,
            voltage_noise_v: 0.0,
            supervisor_voltage_noise_v: 0.0,
            child_gate_reading: 0.0,
            ovp_test_trip_reading: 0.0,
            lowv_ok_v: 0.0,
            main_lag_us: fig::us_of_ms(f::sensors::main_reading_lag_calc::MAX),
            supervisor_lag_ms: fig::ms(f::sensors::supervisor_reading_lag::MAX),
            toggle_half_period_us: 500,
            rail_5v0_up_ms: fig::ms_up(f::timing::powerup::rail_5v0_ramp::NOM),
        };
        defaults.with_figures(FigureCorners::all(Corner::Nominal))
    }
}

/// A fault the simulator can switch on at a chosen moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fault {
    /// The main controller's voltage sensor reads 20 % high.
    MainVoltageSensorWrong,
    /// The supervisor's voltage sensor reads 20 % low.
    SupervisorVoltageSensorWrong,
    /// The charger cannot get above 60 % of the voltage asked for.
    ChargerWeak,
    /// Revision 0.4: the charger's stop never acts (an open element in its
    /// sense string, or a comparator stuck "below"): it charges while
    /// `CHG_RUN` is high until its last-resort trip (DS-9).
    ChargerRunaway,
    /// The internal discharge load is disconnected: the capacitor only
    /// empties through its slow leakage.
    DischargeStuck,
    /// The main controller stops running (no more ticks, no more heart-signal
    /// samples). Its outputs stay as they were last set.
    MainFreeze,
    /// The wire between the controllers stops carrying messages, both ways.
    LinkDrop,
    /// The pads come off the patient (and the responder does not put them back).
    PadsOff,
    /// Someone holds the cancel control for one second.
    CancelPressed,
    /// The cancel control sticks down and stays pressed (both controllers
    /// see it). Decision D-31: this must be reported as a stuck button.
    CancelStuck,
    /// The battery is suddenly flat: the power monitor says so and the charger stops.
    BatteryDepleted,
    /// The output bridge does not fire when told to, and reports nothing.
    BridgeFailsToFire,
    /// The pad-impedance channel used for compression sensing stops
    /// delivering samples. Not in [`Fault::ALL`], so that the random
    /// campaign's choices are the same as before compression sensing; it
    /// has its own scenario and tests.
    ImpedanceChannelLost,
    // The shock-path faults below (D-59, D-61) are not in `Fault::ALL`
    // either, so the campaign's random choices stay comparable with the
    // runs before them; each has its own tests.
    /// The patient relay does not move when its coil is powered.
    RelayFailsToTransfer,
    /// The patient relay does not come back from the bridge.
    RelayFailsToReturn,
    /// The patient relay is four times slower than its model times.
    RelaySlow,
    /// The main controller's phase timer is stuck: phase 1 never ends.
    MainTimerStuck,
    /// The phase timer keeps toggling phase 1 on and off (a timer left
    /// running by a frozen core, review R-4).
    MainTimerToggling,
    /// The output is shorted: the over-current trip must end the sequence.
    OutputShort,
    /// The request line is stuck on, whatever the main controller does.
    RequestStuckOn,
    /// The permit line is stuck on, whatever the supervisor does.
    PermitStuckOn,
    /// The request line toggles while the main controller holds it up.
    RequestToggling,
    /// The permit line toggles while the supervisor holds it up.
    PermitToggling,
    // ----- design revision 0.3 hardware elements (not in `Fault::ALL`) ----
    /// One short pulse on the permit line (a glitch, or the supervisor's
    /// own power-up): the detector gives up to 7.5 ms of consent (LR §1.2).
    PermitGlitch,
    /// The lead gate (`HA_ON50`/`LB_LOCK`) is stuck "pass": a low side
    /// starts without its high-side lead (B14.5 T-4).
    LeadGateStuck,
    /// The relay's rest (aux) contact reads "left rest" all the time.
    AuxContactStuckOpen,
    /// The relay coil supply (`K_SUPPLY_EN` path) is dead.
    CoilSupplyDead,
    /// The fast idle-current comparator is stuck "tripped" (v0.3 G-3).
    IdleFastStuckTripped,
    /// The fast idle-current comparator is stuck "not tripped".
    IdleFastStuckClear,
    /// A low-side switch is shorted (fault 16, R-14).
    LowSideShorted,
    /// The low-side driver supply monitor `LSD_OK` is stuck low.
    LsdOkStuckLow,
    /// `LSD_OK` stuck high (hidden: returns to v0.2 behaviour).
    LsdOkStuckHigh,
    /// The low-side driver supply (MGJ2) fails.
    LowSideSupplyFails,
    /// The sequence hold (SW5 / `SEQ_HOLD`) is dead: withdrawal of consent
    /// during a sequence cuts it (the truncation D-59 removed).
    SeqHoldDead,
    /// The over-voltage comparator never trips.
    OvpComparatorDead,
    /// The over-voltage latch feedback is open: it trips only while the
    /// condition lasts.
    OvpLatchOpen,
    /// The reset switch Q801 is shorted: the latch cannot be set (a test
    /// injection reads 0.12 V, no trip).
    OvpResetSwitchShorted,
    /// The reset path's coupling capacitor C812 is shorted: `OVP_RST` held
    /// high holds the latch clear (level reset, not edge).
    OvpResetCouplingShorted,
    /// The latch cannot be reset at all.
    OvpResetDead,
    /// A discharge path's "held" sensor stuck reading "held" (0 = A1,
    /// 1 = A2, 2 = B1, 3 = B2).
    HoldSensorStuckHeld(u8),
    /// A "held" sensor stuck reading "not held".
    HoldSensorStuckNotHeld(u8),
    /// The charger stops delivering without saying so, until restarted
    /// (WP-E C7).
    ChargerSilentStop,
    /// The charger ignores the set point and charges until its own
    /// last-resort primary-side trip, which ends the charge with
    /// `CHG_DONE_N`.
    ChargerOvershoot,
    /// The charger's own trip fires far too early (1,500 V), with
    /// `CHG_DONE_N`: below the plan it looks like a stall but for that line.
    ChargerTripsEarly,
    /// The charger keeps charging when commanded off (only the discharge
    /// gating stops it).
    ChargerStuckOn,
    /// The main controller's voltage sensor reads 10 % low.
    MainVoltageSensorLow,
}

impl Fault {
    /// Every fault, in a fixed order.
    pub const ALL: [Fault; 12] = [
        Fault::MainVoltageSensorWrong,
        Fault::SupervisorVoltageSensorWrong,
        Fault::ChargerWeak,
        Fault::ChargerRunaway,
        Fault::DischargeStuck,
        Fault::MainFreeze,
        Fault::LinkDrop,
        Fault::PadsOff,
        Fault::CancelPressed,
        Fault::CancelStuck,
        Fault::BatteryDepleted,
        Fault::BridgeFailsToFire,
    ];

    /// A short plain-English description.
    #[must_use]
    pub const fn describe(self) -> &'static str {
        match self {
            Fault::MainVoltageSensorWrong => "main controller's voltage sensor reads 20% high",
            Fault::SupervisorVoltageSensorWrong => "supervisor's voltage sensor reads 20% low",
            Fault::ChargerWeak => "charger cannot reach its target (stalls at 60%)",
            Fault::ChargerRunaway => "charger runs away past its target",
            Fault::DischargeStuck => "internal discharge path stuck open (will not empty)",
            Fault::MainFreeze => "main controller freezes",
            Fault::LinkDrop => "message wire between the controllers drops",
            Fault::PadsOff => "pads fall off the patient",
            Fault::CancelPressed => "cancel control pressed",
            Fault::CancelStuck => "cancel control stuck down",
            Fault::BatteryDepleted => "battery suddenly depleted",
            Fault::BridgeFailsToFire => "output bridge fails to fire",
            Fault::ImpedanceChannelLost => "compression-sensing (impedance) channel stops",
            Fault::RelayFailsToTransfer => "patient relay does not move to the bridge",
            Fault::RelayFailsToReturn => "patient relay does not return to the front ends",
            Fault::RelaySlow => "patient relay four times slower than modelled",
            Fault::MainTimerStuck => "phase timer stuck in phase 1",
            Fault::MainTimerToggling => "phase timer keeps toggling",
            Fault::OutputShort => "output shorted (over-current)",
            Fault::RequestStuckOn => "request line stuck on",
            Fault::PermitStuckOn => "permit line stuck on",
            Fault::RequestToggling => "request line toggling",
            Fault::PermitToggling => "permit line toggling",
            Fault::PermitGlitch => "one short pulse on the permit line",
            Fault::LeadGateStuck => "lead gate stuck pass",
            Fault::AuxContactStuckOpen => "relay rest contact reads left-rest",
            Fault::CoilSupplyDead => "relay coil supply dead",
            Fault::IdleFastStuckTripped => "fast idle comparator stuck tripped",
            Fault::IdleFastStuckClear => "fast idle comparator stuck clear",
            Fault::LowSideShorted => "low-side switch shorted",
            Fault::LsdOkStuckLow => "LSD_OK stuck low",
            Fault::LsdOkStuckHigh => "LSD_OK stuck high",
            Fault::LowSideSupplyFails => "low-side driver supply fails",
            Fault::SeqHoldDead => "sequence hold dead",
            Fault::OvpComparatorDead => "over-voltage comparator dead",
            Fault::OvpLatchOpen => "over-voltage latch feedback open",
            Fault::OvpResetSwitchShorted => "over-voltage reset switch shorted",
            Fault::OvpResetCouplingShorted => "over-voltage reset coupling capacitor shorted",
            Fault::OvpResetDead => "over-voltage latch will not reset",
            Fault::HoldSensorStuckHeld(_) => "held sensor stuck held",
            Fault::HoldSensorStuckNotHeld(_) => "held sensor stuck not held",
            Fault::ChargerSilentStop => "charger stops silently",
            Fault::ChargerOvershoot => "charger overshoots to its own trip",
            Fault::ChargerTripsEarly => "charger's own trip fires early",
            Fault::ChargerStuckOn => "charger stuck on",
            Fault::MainVoltageSensorLow => "main controller's voltage sensor reads 10% low",
        }
    }

    /// The command-line name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Fault::MainVoltageSensorWrong => "main-voltage-sensor",
            Fault::SupervisorVoltageSensorWrong => "supervisor-voltage-sensor",
            Fault::ChargerWeak => "charger-weak",
            Fault::ChargerRunaway => "charger-runaway",
            Fault::DischargeStuck => "discharge-stuck",
            Fault::MainFreeze => "main-freeze",
            Fault::LinkDrop => "link-drop",
            Fault::PadsOff => "pads-off",
            Fault::CancelPressed => "cancel",
            Fault::CancelStuck => "cancel-stuck",
            Fault::BatteryDepleted => "battery-depleted",
            Fault::BridgeFailsToFire => "bridge-fails",
            Fault::ImpedanceChannelLost => "impedance-lost",
            Fault::RelayFailsToTransfer => "relay-no-transfer",
            Fault::RelayFailsToReturn => "relay-no-return",
            Fault::RelaySlow => "relay-slow",
            Fault::MainTimerStuck => "timer-stuck",
            Fault::MainTimerToggling => "timer-toggling",
            Fault::OutputShort => "output-short",
            Fault::RequestStuckOn => "request-stuck",
            Fault::PermitStuckOn => "permit-stuck",
            Fault::RequestToggling => "request-toggling",
            Fault::PermitToggling => "permit-toggling",
            Fault::PermitGlitch => "permit-glitch",
            Fault::LeadGateStuck => "lead-gate-stuck",
            Fault::AuxContactStuckOpen => "aux-contact-open",
            Fault::CoilSupplyDead => "coil-supply-dead",
            Fault::IdleFastStuckTripped => "idle-fast-tripped",
            Fault::IdleFastStuckClear => "idle-fast-clear",
            Fault::LowSideShorted => "low-side-shorted",
            Fault::LsdOkStuckLow => "lsd-ok-low",
            Fault::LsdOkStuckHigh => "lsd-ok-high",
            Fault::LowSideSupplyFails => "low-side-supply-fails",
            Fault::SeqHoldDead => "seq-hold-dead",
            Fault::OvpComparatorDead => "ovp-comparator-dead",
            Fault::OvpLatchOpen => "ovp-latch-open",
            Fault::OvpResetSwitchShorted => "ovp-reset-switch-shorted",
            Fault::OvpResetCouplingShorted => "ovp-reset-coupling-shorted",
            Fault::OvpResetDead => "ovp-reset-dead",
            Fault::HoldSensorStuckHeld(_) => "held-sensor-stuck-held",
            Fault::HoldSensorStuckNotHeld(_) => "held-sensor-stuck-not-held",
            Fault::ChargerSilentStop => "charger-silent-stop",
            Fault::ChargerOvershoot => "charger-overshoot",
            Fault::ChargerTripsEarly => "charger-trips-early",
            Fault::ChargerStuckOn => "charger-stuck-on",
            Fault::MainVoltageSensorLow => "main-voltage-sensor-low",
        }
    }
}

/// A consent line, for forcing one low at a chosen instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentLine {
    /// The main controller's request.
    Request,
    /// The supervisor's permit (and test permit).
    Permit,
}

/// True if a scripted rhythm is one a shock is meant for (ground truth).
/// Any ventricular fibrillation (coarse or fine) or ventricular tachycardia.
#[must_use]
pub fn rhythm_is_shockable(r: Rhythm) -> bool {
    matches!(
        r,
        Rhythm::VentricularFibrillation { .. } | Rhythm::VentricularTachycardia { .. }
    )
}

/// A plain-English name for a rhythm.
#[must_use]
pub fn rhythm_name(r: Rhythm) -> String {
    match r {
        Rhythm::Sinus { bpm, .. } => format!("normal rhythm {bpm:.0}/min"),
        Rhythm::VentricularFibrillation { amplitude_uv } => {
            if amplitude_uv < 200.0 {
                format!("fine VF ({amplitude_uv:.0} µV)")
            } else {
                format!("VF ({amplitude_uv:.0} µV)")
            }
        }
        Rhythm::VentricularTachycardia { bpm, .. } => format!("VT {bpm:.0}/min"),
        Rhythm::Asystole => "asystole (flatline)".to_string(),
    }
}

/// How a sequence ended in the plant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShockEnd {
    /// The last phase ended normally.
    Completed,
    /// The hardware time cap cut it.
    TimeCap,
    /// The over-current trip cut it.
    OverCurrent,
    /// A per-phase cap cut it (D-63).
    PhaseCap,
    /// Another hardware fault latch ended it (idle current, supply).
    HardwareFault,
    /// Only with [`PlantConfig::sequence_latch`] off (the first design): a
    /// consent was removed mid-pulse and the drive was cut there.
    ConsentCut,
}

/// One shock sequence the bridge ran, computed step by step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShockRecord {
    /// When it started (the first conducting moment), simulation ms.
    pub at_ms: u32,
    /// When it started, simulation µs.
    pub start_us: u64,
    /// When it ended, simulation µs.
    pub end_us: u64,
    /// When the interlock rail rose (both consents present), simulation µs.
    pub rail_us: u64,
    /// When the main controller last raised its request, simulation µs.
    pub request_us: Option<u64>,
    /// The plan the main controller loaded.
    pub plan: ShockPlan,
    /// The true capacitor voltage when it started.
    pub capacitor_v: f64,
    /// The true pad resistance at the start, or `None` if the pads were off.
    pub patient_ohms: Option<f64>,
    /// The aed-waveform model's result for the plan from the true starting
    /// voltage: what the shock SHOULD deliver (None if the pads were off).
    pub result: Option<DischargeResult>,
    /// Energy actually delivered to the patient, integrated step by step, J.
    pub integrated_j: f64,
    /// Highest patient current actually reached, A.
    pub integrated_peak_a: f64,
    /// Highest current in the output wherever it went (into a short too), A.
    pub output_peak_a: f64,
    /// The true capacitor voltage when it ended.
    pub final_v: f64,
    /// How it ended.
    pub end: ShockEnd,
    /// The rhythm the patient actually had at the start.
    pub rhythm: Rhythm,
    /// When that rhythm started (simulation time, ms).
    pub rhythm_since_ms: u32,
    /// Whether the cancel control was pressed at the start.
    pub cancel_pressed: bool,
}

impl ShockRecord {
    /// Energy delivered to the patient, joules (integrated, model).
    #[must_use]
    pub fn delivered_j(&self) -> f64 {
        self.integrated_j
    }
    /// What the plan should have delivered from the true starting voltage,
    /// joules (aed-waveform model; 0 with the pads off).
    #[must_use]
    pub fn planned_j(&self) -> f64 {
        self.result.map_or(0.0, |r| r.patient_energy_j)
    }
    /// Highest patient current, amperes.
    #[must_use]
    pub fn peak_a(&self) -> f64 {
        self.integrated_peak_a
    }
    /// Voltage left on the capacitor after the shock.
    #[must_use]
    pub fn residual_v(&self) -> f64 {
        self.final_v
    }
    /// How long the pulse ran, first conducting moment to end, µs.
    #[must_use]
    pub fn duration_us(&self) -> u64 {
        self.end_us.saturating_sub(self.start_us)
    }
    /// From both consents present (rail up) to the energy delivered, µs.
    #[must_use]
    pub fn consent_to_delivered_us(&self) -> u64 {
        self.end_us.saturating_sub(self.rail_us)
    }
    /// From the main controller's request to the energy delivered, µs.
    #[must_use]
    pub fn request_to_delivered_us(&self) -> Option<u64> {
        self.request_us.map(|t| self.end_us.saturating_sub(t))
    }
}

/// A self-test sequence into the internal test load (D-61).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TestSequenceRecord {
    /// Start, simulation µs.
    pub start_us: u64,
    /// End, simulation µs.
    pub end_us: u64,
    /// How it ended.
    pub end: ShockEnd,
    /// Energy into the test load, J.
    pub load_j: f64,
}

/// The patient relay's contacts.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Relay {
    coil: bool,
    /// µs since the coil last changed.
    since_us: u32,
    front_closed: bool,
    bridge_closed: bool,
    /// µs the contacts have been on the bridge without a break.
    bridge_stable_us: u32,
    /// Transfer time chosen when the coil was energised (None: no supply,
    /// the relay does not move).
    transfer_us: Option<u32>,
}

/// One discharge path's hold (the charge pump holding its MOSFET stack off)
/// with the v0.3 engage and release times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PathHold {
    /// The path is held off (not discharging).
    pub held: bool,
    /// µs the command has differed from `held`.
    pending_us: u32,
}

impl PathHold {
    fn step(&mut self, command: bool, engage_us: u32, release_us: u32, dt_us: u32) {
        if command == self.held {
            self.pending_us = 0;
            return;
        }
        self.pending_us = self.pending_us.saturating_add(dt_us);
        let need = if command { engage_us } else { release_us };
        if self.pending_us >= need {
            self.held = command;
            self.pending_us = 0;
        }
    }
}

/// The sheet-12 state that lives only while the rail is up (power-on reset
/// of every sequencer latch when it rises, §B13.1 step 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Sheet12 {
    k_en_since_us: Option<u64>,
    k_was_rest: bool,
    coil_cap_expired: bool,
    left_rest_since_us: Option<u64>,
    btest_since_us: Option<u64>,
    ha_on_us: u32,
    fault: bool,
    /// The high-side kill latch (rev 0.3 D-7): set by an over-current or
    /// idle-current fault, removes both high-side gates at once.
    killed: bool,
    done_at_us: Option<u64>,
    /// FW5-10: the low-side enables as last stepped, and when each last
    /// fell (the start of the leg lockout it clocks), µs.
    lb_on: bool,
    la_on: bool,
    lb_off_at_us: Option<u64>,
    la_off_at_us: Option<u64>,
}

/// FW5-10: one idle detector's output after the shunt current it saw has
/// ended: it keeps reading "current" for [`HwTiming::idle_clear_us`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct IdleDetector {
    /// The current was at or above the threshold in the last step.
    above: bool,
    /// When the current fell below the threshold (start of that step), µs.
    ended_at_us: Option<u64>,
}

impl IdleDetector {
    /// Step with this step's shunt current at or above the threshold; true
    /// while the output still reads "current" from a current that has ended.
    fn lingering(&mut self, above: bool, t_us: u64, dt_us: u32, clear_us: f64) -> bool {
        if above {
            self.above = true;
            self.ended_at_us = None;
            return false;
        }
        if self.above {
            self.above = false;
            self.ended_at_us = Some(t_us.saturating_sub(u64::from(dt_us)));
        }
        match self.ended_at_us {
            Some(e) if (t_us.saturating_sub(e) as f64) < clear_us => true,
            _ => {
                self.ended_at_us = None;
                false
            }
        }
    }
}

/// The sequence the timer is running.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Running {
    t_us: u32,
    record: ShockRecord,
    test: bool,
    load_j: f64,
}

/// Something physical that happened in one plant step, for the timeline.
#[derive(Debug, Clone, PartialEq)]
pub enum PlantEvent {
    /// A shock sequence ended (the record is complete).
    Shock(Box<ShockRecord>),
    /// The interlock rail rose.
    RailUp {
        /// Under a test permit.
        test: bool,
    },
    /// A sequence started (the latch was set).
    SequenceStarted,
    /// The patient relay reached the bridge and settled.
    RelayOnBridge,
    /// The patient relay is back on the front ends.
    RelayBack,
    /// The rail dropped before any sequence started.
    RailDropped,
    /// The hardware's permit-duration cap removed the rail.
    PermitCapTripped,
    /// The bridge was allowed to fire but the injected fault stopped it.
    BridgeDidNotFire,
    /// The patient's rhythm changed.
    RhythmChanged(Rhythm),
}

/// The physical world.
#[derive(Debug)]
pub struct Plant {
    /// The constants in use.
    pub config: PlantConfig,
    /// Simulation time, ms.
    pub now_ms: u32,
    /// True capacitor voltage.
    pub cap_v: f64,
    /// Highest true capacitor voltage seen.
    pub max_cap_v: f64,
    /// Main controller's hold on the discharge path.
    pub main_hold: bool,
    /// Supervisor's hold on the discharge path.
    pub supervisor_hold: bool,
    /// Charger target set by the main controller.
    pub charger_target: Option<Volts>,
    /// The shock request line, with the loaded plan.
    pub request: Option<ShockPlan>,
    /// The request line raised with no sequence loaded (self-test probes).
    pub request_bare: bool,
    /// When the request was last raised, µs.
    pub request_raised_us: Option<u64>,
    /// The supervisor's permit line.
    pub permit: bool,
    /// The supervisor's test permit line (D-61).
    pub test_permit: bool,
    /// The sequence logic (D-59).
    pub latch: Latch,
    /// For a sweep: force this consent line low from this instant (µs) on.
    pub consent_cut: Option<(ConsentLine, u64)>,
    /// A bridge test step that fails, and how (D-61 tests).
    pub bridge_switch_fault: Option<(BridgeTestStep, BridgeTestOutcome)>,
    /// What the adult/child switch's second contact reads, if it differs
    /// from [`Plant::mode`] (D-60).
    pub mode_ceiling: Option<aed_types::PatientMode>,
    /// Every self-test sequence into the internal test load.
    pub test_sequences: Vec<TestSequenceRecord>,
    /// Discharge path A failed open.
    pub path_a_open: bool,
    /// Discharge path B failed open.
    pub path_b_open: bool,
    /// True pad resistance, `None` when the pads are not on the patient.
    pub pad_ohms: Option<f64>,
    /// The cancel control is held down until this time (exclusive), if set.
    pub cancel_until_ms: Option<u32>,
    /// The adult/child switch.
    pub mode: aed_types::PatientMode,
    /// The battery as the power monitor reports it.
    pub battery: BatteryStatus,
    /// The pad set plugged into the device.
    pub cartridge: PadCartridge,
    /// The ready indicator.
    pub ready: bool,
    /// The supervisor's own fault alarm (buzzer and light).
    pub supervisor_alarm: bool,
    /// The responder is doing chest compressions now.
    pub compressing: bool,
    /// Compression artifact size, microvolts peak to peak.
    pub compression_uv: f64,
    /// Compression rate, per minute. Default 110.
    pub compression_per_min: f64,
    /// Change in pad impedance from one compression, ohms peak to peak.
    /// Default 1.5 Ω: the median of 1.1 to 1.7 Ω reported for out-of-hospital
    /// compressions through pads (Alonso et al., CinC 2013;40:803); the
    /// Paris recordings have a median of about 2.6 Ω.
    pub compression_ohms: f64,
    /// Someone is giving breaths (bag and mask) every 6 s.
    pub ventilating: bool,
    /// Change in pad impedance from one breath, ohms. Default 0.8 Ω. Model
    /// choice (no verified figure; breaths are of the same order as
    /// compressions but go in over about 1 s).
    pub ventilation_ohms: f64,
    /// Change in pad impedance from each heartbeat while the heart is
    /// beating (normal rhythm), ohms. Default 0.05 Ω: the cardiac component
    /// "rarely exceeding 100 mΩ" (Urteaga et al., Entropy 2021;23:847).
    pub cardiac_ohms: f64,
    /// Someone is pressing on the chest (a touch, not compressions) until
    /// this time, if set.
    pub touch_until_ms: Option<u32>,
    /// Change in pad impedance from such a touch, ohms. Default 1.0 Ω (a
    /// firm press; a light touch changes too little to see). Model choice.
    pub touch_ohms: f64,
    /// Ground truth: since when a responder's hands have been on the chest
    /// (compressing or touching), `None` while they are off.
    pub hands_on_since: Option<u32>,
    /// Faults switched on so far.
    pub faults: Vec<Fault>,
    /// Every prompt the main controller gave, with the time.
    pub prompts: Vec<(u32, Prompt)>,
    /// Number of metronome beats.
    pub metronome_beats: u32,
    /// Every shock the bridge fired.
    pub shocks: Vec<ShockRecord>,
    /// Status messages on the wire to the supervisor (arrival time, message).
    pub to_supervisor: VecDeque<(u32, MainStatus)>,
    /// Reports on the wire to the main controller (arrival time, report).
    pub to_main: VecDeque<(u32, SupervisorReport)>,
    /// Messages lost on the wire.
    pub messages_dropped: u32,
    /// Energy the charger has put into the capacitor, joules (model). This
    /// is what the battery pays for, before charger losses (not modelled).
    pub charger_energy_j: f64,
    /// Energy burned off in the internal discharge load, joules (model):
    /// charges emptied without a shock, what is left after each shock, and
    /// the self-test charge. This is the heat cost inside the device.
    pub dump_energy_j: f64,
    /// The patient's current rhythm.
    pub rhythm: Rhythm,
    /// When the current rhythm started.
    pub rhythm_since_ms: u32,
    /// Rhythm after the first, second, ... shock (None: unchanged).
    pub after_shock: Vec<Option<Rhythm>>,
    synth: Synth,
    rng: Xorshift32,
    imp_rng: Xorshift32,
    /// Noise on the two capacitor-voltage readings (review 3 T-7).
    v_rng: Xorshift32,
    blank_until_ms: u32,
    compression_phase: f64,
    cardiac_phase: f64,
    touch_started_ms: u32,
    last_shock_ms: Option<u32>,
    events: Vec<PlantEvent>,
    bridge_fail_reported: bool,
    relay: Relay,
    prev_cmd_lb: bool,
    sheet12: Sheet12,
    /// FW5-10: the fast and slow idle detectors' recovery after a phase.
    idle_detectors: [IdleDetector; 2],
    /// FW5-7 (K-25): the board layer's relay rule P-7 found `I_SHOCK` ≥ 1 A
    /// at `SEQ_DONE_M_N` + 2 ms ("current after the end"). Kept until the
    /// next sequencer job is loaded; read by the main through
    /// `MainHardware::current_after_end`.
    pub current_after_end: bool,
    /// The main controller's delivery sequencer (its board layer, D-59).
    pub sequencer: Option<Sequencer>,
    /// Its outputs at the last step.
    pub seq_out: SequencerOutputs,
    /// `K_SUPPLY_EN` (FW-12).
    pub coil_supply: bool,
    coil_supply_since_us: Option<u64>,
    /// Relay operations started with the coil reservoir not yet full.
    pub relay_slow_starts: u32,
    /// ms in which the coil reservoir's pre-charge overlapped a full-power
    /// capacitor charge (patient-interface capture).
    pub supply_overlap_ms: u32,
    /// ms in which that overlap browned the rails out (weak battery).
    pub brownout_ms: u32,
    /// The two discharge paths' holds.
    pub path_holds: (PathHold, PathHold),
    /// `OVP_TEST`, `OVP_RST` lines and the latch.
    pub ovp_test: bool,
    /// `OVP_RST`.
    pub ovp_reset: bool,
    ovp_reset_high_us: u32,
    ovp_reset_used: bool,
    /// The over-voltage latch (`OVP_TRIP`).
    pub ovp_latched: bool,
    /// Times the latch was reset by an `OVP_RST` pulse.
    pub ovp_resets: u32,
    /// Rising edges on `OVP_RST` (every reset pulse the supervisor gave,
    /// whether or not it cleared the latch).
    pub ovp_reset_edges: u32,
    /// The charger has ended a charge by its own trip (`CHG_DONE_N`).
    pub charger_done: bool,
    /// `CHG_TEST` (v0.4): both stops act at their `_test` voltages.
    pub charger_test: bool,
    /// The output current in the last fine step, A (`I_SHOCK`, P-7).
    pub last_current_a: f64,
    /// `OUT_A_TAP` as capacitor-side volts (FW-16).
    pub out_a_v: f64,
    /// FW-11 (c): the supervisor's `DRY_RUN` output.
    pub dry_run: bool,
    /// Fault: `DRY_RUN` stuck at this level whatever the supervisor drives.
    pub dry_run_stuck: Option<bool>,
    /// Fault: the child delivery comparator stuck "OK" (`CHILD_V_OK` high).
    pub child_gate_stuck_ok: bool,
    /// Fault: the child delivery gate's threshold scaled by this (1.0 = as drawn).
    pub child_gate_scale: f64,
    /// Fault: the over-voltage latch's test-mode trip level scaled by this.
    pub ovp_test_scale: f64,
    /// Fault: `CHG_TEST` stuck at this level whatever the main drives.
    pub chg_test_stuck: Option<bool>,
    /// Task 5 (P-7): current that keeps flowing through the shunt (and the
    /// pads) for this many ms after the sequence ends, A (two failed
    /// switches; WP-D §12.4 R1).
    pub residual_current: Option<(f64, u32)>,
    /// The largest shunt current at which the patient relay's bridge
    /// contact opened, A (0 = always opened with no current).
    pub relay_break_current_a: f64,
    /// µs the coil was held past done + 1 ms only by `IDLE_ANY` (`K_HOLD`).
    pub coil_held_by_idle_us: u64,
    /// FW-16: the `BTI_*` line the supervisor drives high (at most one).
    pub bti: Option<BridgeInjection>,
    /// FW-16: ms in which the supervisor drove any `BTI_*` line high.
    pub bti_high_ms: u32,
    /// Fault: this `BTI_*` line stuck high whatever the supervisor drives.
    pub bti_stuck_high: Option<BridgeInjection>,
    /// Fault: this protection comparator (0 over-current, 1 fast idle,
    /// 2 slow idle) never reports a trip, real or injected (the "path dead").
    pub protection_stuck_clear: [bool; 3],
    /// Fault: this injection AND gate (sheet 13 U1321–U1323) stuck high: it
    /// injects whatever `TEST_MODE` says.
    pub injection_gate_stuck_high: [bool; 3],
    /// Fault: injection level scaled by this (0 = network open).
    pub injection_scale: [f64; 3],
    /// Fault (FW5-3): the adult / child charger stop comparator reads "at
    /// stop" (`CHG_STOP_A_N` / `CHG_STOP_C_N` low) whatever the voltage:
    /// stuck, or powered up wrong with no power-on reset (TLV9031 rev H).
    pub stop_stuck_at_stop: (bool, bool),
    /// Fault (FW5-2): this net of sheet 09 reads this level whatever its
    /// driver does (see [`Net09`]); set with [`Plant::force_net09`].
    gate09_forced: [Option<bool>; 7],
    /// Fault (FW5-2): U944 dead or unsoldered (both readbacks high).
    pub u944_dead: bool,
    /// Fault (FW5-2): `CHILD_OK_RB_N` / `DRY_OK_RB_N` stuck at this level
    /// (U944 output or the line on sheet 04).
    pub readback_stuck: (Option<bool>, Option<bool>),
    /// Fault (K-44, review 4 N-1): the board's pull-up R436 (`CHILD_OK_RB_N`)
    /// / R437 (`DRY_OK_RB_N`) open.
    pub readback_pullup_open: (bool, bool),
    /// The main's internal pull-ups on PE8 / PE10, as the board layer sets
    /// them from [`aed_core::hal::PERMIT_GATE_INPUTS`] (K-44: on). A test may
    /// turn them off to show what they protect against.
    pub readback_internal_pullup: (bool, bool),
    /// Fault (FW5-2): 5V0_SYS never comes up (or has failed).
    pub rail_5v0_off: bool,
    /// Fault: the high-side kill latch (sheet 12) does not act; the high
    /// side then follows `CMD_HA` until the normal turn-off order.
    pub kill_latch_dead: bool,
    /// Fault: `I_SHOCK` reads zero whatever flows (FW-14).
    pub current_sense_dead: bool,
    /// True capacitor voltage of the last 32 ms, newest first (reading lag).
    v_history: VecDeque<f64>,
    /// The adult stop comparator reads "at stop" (`CHG_STOP_A_N` low).
    pub stop_adult_low: bool,
    /// The child stop comparator reads "at stop" (`CHG_STOP_C_N` low).
    pub stop_child_low: bool,
    charger_on_since_us: Option<u64>,
    charger_off_since_us: Option<u64>,
    charger_silent: bool,
    /// Charger restarts seen (off ≥ 2 ms then on).
    pub charger_restarts: u32,
    permit_last_high_us: Option<u64>,
    test_last_high_us: Option<u64>,
    permit_glitch_at_us: Option<u64>,
    /// Battery load pulses (start ms) the board layer ran (FW-19).
    pub battery_load_pulses: Vec<u32>,
    running: Option<Running>,
    rail_since_us: Option<u64>,
    relay_back_ms: Option<u32>,
    held_v: (f64, f64),
    held_ohms: (Option<f64>, Option<f64>),
    /// The device's inside temperature and its six sensors (D-48).
    pub thermal: crate::thermal::Thermal,
    /// The electronics are on (they warm the inside); true in a rescue.
    pub electronics_on: bool,
    heat_accounted_j: (f64, f64),
}

impl Plant {
    /// A new plant: capacitor empty, pads off, `rhythm` playing.
    #[must_use]
    pub fn new(config: PlantConfig, synth: Synth, seed: u32) -> Self {
        let rhythm = synth.rhythm();
        Plant {
            config,
            now_ms: 0,
            cap_v: 0.0,
            max_cap_v: 0.0,
            main_hold: false,
            supervisor_hold: false,
            charger_target: None,
            request: None,
            request_bare: false,
            request_raised_us: None,
            permit: false,
            test_permit: false,
            latch: Latch::IDLE,
            consent_cut: None,
            bridge_switch_fault: None,
            mode_ceiling: None,
            test_sequences: Vec::new(),
            path_a_open: false,
            path_b_open: false,
            pad_ohms: None,
            cancel_until_ms: None,
            mode: aed_types::PatientMode::Adult,
            battery: BatteryStatus::Good,
            cartridge: PadCartridge::Ok,
            ready: false,
            supervisor_alarm: false,
            compressing: false,
            compression_uv: 1_500.0,
            compression_per_min: 110.0,
            compression_ohms: 1.5,
            ventilating: false,
            ventilation_ohms: 0.8,
            cardiac_ohms: 0.05,
            touch_until_ms: None,
            touch_ohms: 1.0,
            hands_on_since: None,
            faults: Vec::new(),
            prompts: Vec::new(),
            metronome_beats: 0,
            shocks: Vec::new(),
            to_supervisor: VecDeque::new(),
            to_main: VecDeque::new(),
            messages_dropped: 0,
            charger_energy_j: 0.0,
            dump_energy_j: 0.0,
            rhythm,
            rhythm_since_ms: 0,
            after_shock: Vec::new(),
            synth,
            rng: Xorshift32::new(seed ^ 0x5eed_1234),
            imp_rng: Xorshift32::new(seed ^ 0x1a2b_3c4d),
            v_rng: Xorshift32::new(seed ^ 0x0b0b_7e57),
            blank_until_ms: 0,
            compression_phase: 0.0,
            cardiac_phase: 0.0,
            touch_started_ms: 0,
            last_shock_ms: None,
            events: Vec::new(),
            bridge_fail_reported: false,
            relay: Relay {
                coil: false,
                since_us: 0,
                front_closed: true,
                bridge_closed: false,
                bridge_stable_us: 0,
                transfer_us: None,
            },
            prev_cmd_lb: false,
            sheet12: Sheet12::default(),
            idle_detectors: [IdleDetector::default(); 2],
            current_after_end: false,
            sequencer: None,
            seq_out: SequencerOutputs::default(),
            coil_supply: false,
            coil_supply_since_us: None,
            relay_slow_starts: 0,
            supply_overlap_ms: 0,
            brownout_ms: 0,
            path_holds: (PathHold::default(), PathHold::default()),
            ovp_test: false,
            ovp_reset: false,
            ovp_reset_high_us: 0,
            ovp_reset_used: false,
            ovp_latched: config.ovp_powers_up_tripped,
            ovp_resets: 0,
            ovp_reset_edges: 0,
            charger_done: false,
            charger_test: false,
            last_current_a: 0.0,
            out_a_v: 0.0,
            dry_run: false,
            dry_run_stuck: None,
            child_gate_stuck_ok: false,
            child_gate_scale: 1.0,
            ovp_test_scale: 1.0,
            chg_test_stuck: None,
            residual_current: None,
            relay_break_current_a: 0.0,
            coil_held_by_idle_us: 0,
            bti: None,
            bti_high_ms: 0,
            bti_stuck_high: None,
            protection_stuck_clear: [false; 3],
            injection_gate_stuck_high: [false; 3],
            injection_scale: [1.0; 3],
            stop_stuck_at_stop: (false, false),
            gate09_forced: [None; 7],
            u944_dead: false,
            readback_stuck: (None, None),
            readback_pullup_open: (false, false),
            readback_internal_pullup: (
                aed_core::hal::PERMIT_GATE_INPUTS[0].internal_pull == aed_core::hal::InputPull::Up,
                aed_core::hal::PERMIT_GATE_INPUTS[1].internal_pull == aed_core::hal::InputPull::Up,
            ),
            rail_5v0_off: false,
            kill_latch_dead: false,
            current_sense_dead: false,
            v_history: VecDeque::new(),
            stop_adult_low: false,
            stop_child_low: false,
            charger_on_since_us: None,
            charger_off_since_us: None,
            charger_silent: false,
            charger_restarts: 0,
            permit_last_high_us: None,
            test_last_high_us: None,
            permit_glitch_at_us: None,
            battery_load_pulses: Vec::new(),
            running: None,
            rail_since_us: None,
            relay_back_ms: None,
            held_v: (0.0, 0.0),
            held_ohms: (None, None),
            thermal: crate::thermal::Thermal::at(20.0),
            electronics_on: true,
            heat_accounted_j: (0.0, 0.0),
        }
    }

    /// True if this fault has been switched on.
    #[must_use]
    pub fn has_fault(&self, f: Fault) -> bool {
        self.faults.contains(&f)
    }

    /// The TRUE capacitance in farads ([`PlantConfig::capacitance_uf`]).
    fn farads(&self) -> f64 {
        self.config.capacitance_uf * 1e-6
    }

    /// The stop voltages the comparators act at now (adult, child), true volts.
    fn stop_thresholds(&self) -> (f64, f64) {
        if self.chg_test_stuck.unwrap_or(self.charger_test) {
            (
                self.config.charger_stop_adult_test_v,
                self.config.charger_stop_child_test_v,
            )
        } else {
            (
                self.config.charger_stop_adult_v,
                self.config.charger_stop_child_v,
            )
        }
    }

    /// The charger's selection (pole B of the mode switch, D-60): the child
    /// stop is in the chain only in the child position.
    fn child_stop_selected(&self) -> bool {
        self.mode_ceiling.unwrap_or(self.mode) == PatientMode::Child
    }

    /// The comparators of the selected mode hold the charger off now.
    fn held_at_stop(&self) -> bool {
        self.stop_adult_low || (self.child_stop_selected() && self.stop_child_low)
    }

    /// Update the two stop comparators from the true voltage (with their
    /// hysteresis). A charger whose stop never acts (fault) reads "below"
    /// for ever.
    fn step_stop_comparators(&mut self) {
        let never =
            self.has_fault(Fault::ChargerRunaway) || self.has_fault(Fault::ChargerOvershoot);
        let (a, c) = self.stop_thresholds();
        let update = |low: bool, th: f64, h: f64, v: f64| {
            if v >= th {
                true
            } else if v < th - h {
                false
            } else {
                low
            }
        };
        let (ha, hc) = (
            self.config.charger_hysteresis_v,
            self.config.charger_hysteresis_child_v,
        );
        self.stop_adult_low =
            self.stop_stuck_at_stop.0 || (!never && update(self.stop_adult_low, a, ha, self.cap_v));
        self.stop_child_low =
            self.stop_stuck_at_stop.1 || (!never && update(self.stop_child_low, c, hc, self.cap_v));
    }

    /// True while the discharge path is emptying the capacitor.
    #[must_use]
    pub fn discharge_active(&self) -> bool {
        discharge_path_active(self.path_holds.0.held, self.path_holds.1.held)
    }

    /// The four "held" sensors as the main controller reads them (v0.3).
    #[must_use]
    pub fn hold_readback(&self) -> HoldReadback {
        let sense = |i: u8, held: bool| {
            if self.has_fault(Fault::HoldSensorStuckHeld(i)) {
                true
            } else if self.has_fault(Fault::HoldSensorStuckNotHeld(i)) {
                false
            } else {
                held
            }
        };
        let (a, b) = (self.path_holds.0.held, self.path_holds.1.held);
        HoldReadback {
            a1: sense(0, a),
            a2: sense(1, a),
            b1: sense(2, b),
            b2: sense(3, b),
        }
    }

    /// `K_SUPPLY_EN` (FW-12): the coil reservoir starts filling.
    pub fn set_coil_supply(&mut self, on: bool) {
        if on && !self.coil_supply {
            self.coil_supply_since_us = Some(self.now_us());
        } else if !on {
            self.coil_supply_since_us = None;
        }
        self.coil_supply = on;
    }

    /// The main controller asks for a sequence (the board layer loads the
    /// delivery sequencer).
    pub fn load_sequencer(&mut self, job: SequencerJob) {
        if self.sequencer.is_some_and(|s| s.job == job) {
            return;
        }
        let timing = SequencerTiming::from_config(&self.config.firmware);
        self.sequencer = Some(Sequencer::new(job, timing));
        self.current_after_end = false;
    }

    /// The fixed plan of the dry shock-mode run (D-62 T-5).
    #[must_use]
    pub const fn dry_run_plan() -> ShockPlan {
        ShockPlan {
            charge_voltage: Volts(0),
            phase1: aed_types::Micros(1_000),
            interphase: aed_types::Micros(500),
            phase2: aed_types::Micros(1_000),
            expected_energy: aed_types::Decijoules(0),
        }
    }

    /// The board layer's battery load test (FW-19): a pulse of at most
    /// `battery_load_pulse_max_ms`, never repeated within
    /// `battery_load_min_interval_ms`. Returns the battery status.
    pub fn battery_load_test(&mut self) -> BatteryStatus {
        let gap = self.config.firmware.battery_load_min_interval_ms;
        let now = self.now_ms;
        if self
            .battery_load_pulses
            .last()
            .is_none_or(|t| now.saturating_sub(*t) >= gap)
        {
            self.battery_load_pulses.push(now);
        }
        self.battery
    }

    /// True if the charger is physically able to run now: it is switched on,
    /// the battery can power it and, unless the hardware rule is switched off
    /// for a test, the discharge path is not active.
    #[must_use]
    pub fn charger_running(&self) -> bool {
        let stuck = self.has_fault(Fault::ChargerStuckOn);
        let on = (self.charger_target.is_some() || stuck)
            && self.rail_5v0_up()
            && self.battery != BatteryStatus::Depleted
            && !self.charger_done
            && (stuck || !self.held_at_stop());
        if self.config.charger_gated_by_discharge {
            charger_may_run(on, self.discharge_active())
        } else {
            on
        }
    }

    /// True while the cancel control is held.
    #[must_use]
    pub fn cancel_pressed(&self) -> bool {
        self.cancel_until_ms
            .is_some_and(|until| self.now_ms < until)
    }

    /// Hold the cancel control down for `hold_ms` from now.
    pub fn press_cancel(&mut self, hold_ms: u32) {
        self.cancel_until_ms = Some(self.now_ms.saturating_add(hold_ms));
    }

    /// Change the patient's rhythm now.
    pub fn set_rhythm(&mut self, r: Rhythm) {
        self.synth.set_rhythm(r);
        self.rhythm = r;
        self.rhythm_since_ms = self.now_ms;
        self.events.push(PlantEvent::RhythmChanged(r));
    }

    /// Switch on a fault now.
    pub fn inject(&mut self, f: Fault) {
        if !self.faults.contains(&f) {
            self.faults.push(f);
        }
        match f {
            Fault::MainVoltageSensorWrong => self.config.main_voltage_sensor.gain = 1.2,
            Fault::SupervisorVoltageSensorWrong => {
                self.config.supervisor_voltage_sensor.gain = 0.8;
            }
            Fault::PadsOff => self.pad_ohms = None,
            Fault::MainVoltageSensorLow => self.config.main_voltage_sensor.gain = 0.9,
            Fault::ChargerSilentStop => self.charger_silent = true,
            Fault::PermitGlitch => self.permit_glitch_at_us = Some(self.now_us()),
            Fault::CancelPressed => self.press_cancel(1_000),
            Fault::CancelStuck => self.press_cancel(u32::MAX),
            Fault::BatteryDepleted => self.battery = BatteryStatus::Depleted,
            Fault::ChargerWeak
            | Fault::ChargerRunaway
            | Fault::DischargeStuck
            | Fault::MainFreeze
            | Fault::LinkDrop
            | Fault::BridgeFailsToFire
            | Fault::ImpedanceChannelLost
            | Fault::RelayFailsToTransfer
            | Fault::RelayFailsToReturn
            | Fault::RelaySlow
            | Fault::MainTimerStuck
            | Fault::MainTimerToggling
            | Fault::OutputShort
            | Fault::RequestStuckOn
            | Fault::PermitStuckOn
            | Fault::RequestToggling
            | Fault::PermitToggling
            | Fault::LeadGateStuck
            | Fault::AuxContactStuckOpen
            | Fault::CoilSupplyDead
            | Fault::IdleFastStuckTripped
            | Fault::IdleFastStuckClear
            | Fault::LowSideShorted
            | Fault::LsdOkStuckLow
            | Fault::LsdOkStuckHigh
            | Fault::LowSideSupplyFails
            | Fault::SeqHoldDead
            | Fault::OvpComparatorDead
            | Fault::OvpLatchOpen
            | Fault::OvpResetSwitchShorted
            | Fault::OvpResetCouplingShorted
            | Fault::OvpResetDead
            | Fault::HoldSensorStuckHeld(_)
            | Fault::HoldSensorStuckNotHeld(_)
            | Fault::ChargerOvershoot
            | Fault::ChargerTripsEarly
            | Fault::ChargerStuckOn => {}
        }
    }

    /// Clock reading for a controller with this drift.
    fn clock(&self, ppm: i32) -> aed_types::Millis {
        let t = f64::from(self.now_ms) * (1.0 + f64::from(ppm) * 1e-6);
        // Non-negative and far below u32::MAX for any sensible run; `as` saturates.
        aed_types::Millis(t.max(0.0) as u32)
    }

    /// The main controller's clock.
    #[must_use]
    pub fn main_clock(&self) -> aed_types::Millis {
        self.clock(self.config.main_clock_ppm)
    }

    /// The supervisor's clock.
    #[must_use]
    pub fn supervisor_clock(&self) -> aed_types::Millis {
        self.clock(self.config.supervisor_clock_ppm)
    }

    /// A voltage reading through a sensor, rounded and kept in range, of
    /// the true voltage now.
    #[must_use]
    pub fn read_volts(&self, sensor: SensorModel) -> Volts {
        Self::volts_of(sensor, self.cap_v)
    }

    fn volts_of(sensor: SensorModel, v: f64) -> Volts {
        let v = sensor.read(v).round().clamp(0.0, f64::from(u16::MAX));
        // Clamped into the u16 range above.
        Volts(v as u16)
    }

    /// The main controller's voltage reading (its converter's latest sample).
    #[must_use]
    pub fn main_volts(&self) -> Volts {
        Self::volts_of(self.config.main_voltage_sensor, self.held_v.0)
    }

    /// The supervisor's voltage reading (its converter's latest sample).
    #[must_use]
    pub fn supervisor_volts(&self) -> Volts {
        // v0.4.1 (WP-C DEP-C2): `OVP_TEST` lowers the latch's threshold
        // through R818; it no longer drives the supervisor's reading to full
        // scale (the v0.3 injection), so the reading stays true.
        Self::volts_of(self.config.supervisor_voltage_sensor, self.held_v.1)
    }

    /// The true pad resistance as the front ends can see it now: `None`
    /// (open) with the pads off, while the relay has them away from the
    /// front ends, or while the front ends recover after it returns.
    #[must_use]
    pub fn front_end_ohms(&self) -> Option<f64> {
        let recovering = self
            .relay_back_ms
            .is_some_and(|t| self.now_ms < t.saturating_add(self.config.pad_reading_recovery_ms));
        if !self.relay.front_closed || recovering {
            None
        } else {
            self.pad_ohms
        }
    }

    /// True while the pads are connected to the front ends (relay at rest).
    #[must_use]
    pub fn pads_on_front_ends(&self) -> bool {
        self.relay.front_closed
    }

    /// A pad-resistance reading through a sensor, of what the front ends
    /// see now.
    #[must_use]
    pub fn read_ohms(&self, sensor: SensorModel) -> aed_types::Ohms {
        Self::ohms_of(
            sensor,
            self.front_end_ohms(),
            self.config.open_circuit_reading,
        )
    }

    fn ohms_of(sensor: SensorModel, r: Option<f64>, open: u16) -> aed_types::Ohms {
        let v = match r {
            Some(r) => sensor.read(r),
            None => f64::from(open),
        };
        let v = v.round().clamp(0.0, f64::from(u16::MAX));
        // Clamped into the u16 range above.
        aed_types::Ohms(v as u16)
    }

    /// The main controller's pad reading (latest sample).
    #[must_use]
    pub fn main_ohms(&self) -> aed_types::Ohms {
        Self::ohms_of(
            self.config.main_resistance_sensor,
            self.held_ohms.0,
            self.config.open_circuit_reading,
        )
    }

    /// The supervisor's pad reading (latest sample).
    #[must_use]
    pub fn supervisor_ohms(&self) -> aed_types::Ohms {
        Self::ohms_of(
            self.config.supervisor_resistance_sensor,
            self.held_ohms.1,
            self.config.open_circuit_reading,
        )
    }

    /// The patient relay's position sense.
    #[must_use]
    pub fn relay_position(&self) -> RelayPosition {
        if self.relay.front_closed && !self.has_fault(Fault::AuxContactStuckOpen) {
            RelayPosition::FrontEnds
        } else if self.relay.bridge_closed {
            RelayPosition::Bridge
        } else {
            RelayPosition::Between
        }
    }

    /// The test-load current a bridge test step would see now, mA (FW-14).
    #[must_use]
    pub fn test_current_ma(&self) -> u16 {
        let ri = self.bridge_internal_ohms();
        let a = self.cap_v / (self.config.test_load_ohms + ri);
        (a * 1000.0).round().clamp(0.0, f64::from(u16::MAX)) as u16
    }

    /// One bridge test step (D-61), see [`Plant::bridge_test_step`].
    #[must_use]
    pub fn bridge_test_outcome(&self, step: BridgeTestStep) -> BridgeTestOutcome {
        self.bridge_test_step(step).outcome
    }

    /// A bridge switch is open (does not conduct when commanded on).
    fn switch_open(&self, s: BridgeTestStep) -> bool {
        self.bridge_switch_fault == Some((s, BridgeTestOutcome::DoesNotTurnOn))
    }

    /// A bridge switch is shorted ([`Fault::LowSideShorted`] is taken to be
    /// leg B's low side).
    fn switch_shorted(&self, s: BridgeTestStep) -> bool {
        self.bridge_switch_fault == Some((s, BridgeTestOutcome::DoesNotTurnOff))
            || (s == BridgeTestStep::LowSideB && self.has_fault(Fault::LowSideShorted))
    }

    /// `I_SHOCK` through the test load at the capacitor's present voltage,
    /// A, as the board layer reads it (zero with the sense dead).
    fn test_load_current_a(&self) -> f64 {
        if self.current_sense_dead {
            return 0.0;
        }
        let true_a = self.cap_v / (self.config.test_load_ohms + self.bridge_internal_ohms());
        (true_a + self.config.i_shock_offset_a).max(0.0)
    }

    /// The bridge's internal resistance in the circuit: the shock model's
    /// (which holds the nominal series resistor) plus
    /// [`PlantConfig::series_resistor_delta_ohms`] (FW5-11).
    fn bridge_internal_ohms(&self) -> f64 {
        self.config.waveform.internal_ohms + self.config.series_resistor_delta_ohms
    }

    /// One bridge test step (D-61): only with the test rail up and no
    /// sequence running. FW-14: the board layer turns the switch under test
    /// on with its partner across the test load (low side A with high side
    /// B, low side B with high side A) and reads `I_SHOCK`, then off with the
    /// partner still on and reads it again. The currents are those of the
    /// capacitor's present voltage into the test load; the few hundred µs
    /// of conduction are not taken from the capacitor (plant limit).
    #[must_use]
    pub fn bridge_test_step(&self, step: BridgeTestStep) -> BridgeTestResult {
        if !(self.latch.status == SequenceStatus::Armed && self.latch.test)
            || self.bridge_switch_fault == Some((step, BridgeTestOutcome::Refused))
        {
            return BridgeTestResult {
                outcome: BridgeTestOutcome::Refused,
                measurement: 0,
                off_ma: 0,
            };
        }
        let partner = match step {
            BridgeTestStep::LowSideA => BridgeTestStep::HighSideB,
            BridgeTestStep::LowSideB => BridgeTestStep::HighSideA,
            BridgeTestStep::HighSideA => BridgeTestStep::LowSideB,
            BridgeTestStep::HighSideB => BridgeTestStep::LowSideA,
        };
        let i = self.test_load_current_a();
        let on = !self.switch_open(step) && !self.switch_open(partner);
        let off = self.switch_shorted(step) && !self.switch_open(partner);
        BridgeTestResult {
            outcome: BridgeTestOutcome::Pass,
            measurement: if on { milliamps(i) } else { 0 },
            off_ma: if off { milliamps(i) } else { 0 },
        }
    }

    /// FW-16 (sheet 13 G-3): the injection on comparator `ch` (0 over-
    /// current, 1 fast idle, 2 slow idle) is present: its `BTI_*` line is
    /// high (driven or stuck) AND `TEST_MODE` is high (the AND gate), or the
    /// gate is stuck high; and the network delivers a level.
    fn injecting(&self, ch: usize) -> bool {
        let line = BridgeInjection::ALL.get(ch).copied();
        let high = line.is_some() && (self.bti == line || self.bti_stuck_high == line);
        let test_mode = self.latch.test && self.latch.rail_up();
        let gated = (high && test_mode) || self.injection_gate_stuck_high.get(ch) == Some(&true);
        let level = self.config.injection_v.get(ch).copied().unwrap_or(0.0)
            * self.injection_scale.get(ch).copied().unwrap_or(0.0);
        let trip = self.config.injection_trip_v.get(ch).copied().unwrap_or(0.0);
        gated && level > 0.0 && level >= trip
    }

    /// Protection comparator `ch` reports a trip: a real condition or an
    /// injection, unless the comparator is stuck clear.
    fn comparator_trips(&self, ch: usize, real: bool) -> bool {
        let stuck_clear = self.protection_stuck_clear.get(ch) == Some(&true)
            || (ch == 1 && self.has_fault(Fault::IdleFastStuckClear));
        !stuck_clear && (real || self.injecting(ch))
    }

    /// FW-16 / FW-14: `BR_FAULT_N`, `I_SHOCK` and `OUT_A_TAP` as the main
    /// controller reads them. `OUT_A_TAP` is the capacitor's voltage while
    /// high side A's gate is on (the kill latch removes it at once, sheet 12
    /// rev 0.3 D-7) and zero otherwise; the output's own leakage and the
    /// divider's error are not modelled.
    #[must_use]
    pub fn bridge_monitor(&self) -> BridgeMonitor {
        let fault = self.sheet12.fault
            || matches!(self.latch.status, SequenceStatus::Ended(e) if e != SequenceEnd::Completed);
        BridgeMonitor {
            fault,
            current_ma: if self.current_sense_dead {
                0
            } else {
                milliamps(self.last_current_a)
            },
            out_a: Volts(self.out_a_v.round().clamp(0.0, f64::from(u16::MAX)) as u16),
        }
    }

    /// Put a message on a wire, unless the wire is down or it is randomly lost.
    fn wire_accepts(&mut self) -> bool {
        if self.has_fault(Fault::LinkDrop) {
            self.messages_dropped = self.messages_dropped.saturating_add(1);
            return false;
        }
        let p = self.config.link_drop_probability;
        if p > 0.0 && f64::from(self.rng.next_unit()) < p {
            self.messages_dropped = self.messages_dropped.saturating_add(1);
            return false;
        }
        true
    }

    /// The main controller sends a status message.
    pub fn send_to_supervisor(&mut self, status: MainStatus) {
        if self.wire_accepts() {
            let at = self.now_ms.saturating_add(self.config.link_delay_ms);
            self.to_supervisor.push_back((at, status));
        }
    }

    /// The supervisor sends a report.
    pub fn send_to_main(&mut self, report: SupervisorReport) {
        if self.wire_accepts() {
            let at = self.now_ms.saturating_add(self.config.link_delay_ms);
            self.to_main.push_back((at, report));
        }
    }

    /// The newest status message that has arrived, if any (older ones are discarded).
    pub fn receive_at_supervisor(&mut self) -> Option<MainStatus> {
        let now = self.now_ms;
        let mut latest = None;
        while self.to_supervisor.front().is_some_and(|(at, _)| *at <= now) {
            latest = self.to_supervisor.pop_front().map(|(_, m)| m);
        }
        latest
    }

    /// The newest supervisor report that has arrived, if any.
    pub fn receive_at_main(&mut self) -> Option<SupervisorReport> {
        let now = self.now_ms;
        let mut latest = None;
        while self.to_main.front().is_some_and(|(at, _)| *at <= now) {
            latest = self.to_main.pop_front().map(|(_, m)| m);
        }
        latest
    }

    /// The highest voltage the charger will drive towards right now, if it is running.
    fn charger_limit(&self) -> Option<f64> {
        let stuck = self.has_fault(Fault::ChargerStuckOn);
        // v0.4 (D-68): the charger has no set point the firmware gives it;
        // it runs while `CHG_RUN` is high until its selected hardware stop.
        let (adult, child) = self.stop_thresholds();
        let target = match self.charger_target {
            Some(_) if self.child_stop_selected() => child.min(adult),
            Some(_) => adult,
            None if stuck => self.config.charger_runaway_volts,
            None => return None,
        };
        if self.battery == BatteryStatus::Depleted {
            return None;
        }
        if !self.charger_running() || self.charger_silent {
            return None;
        }
        let started = self.charger_on_since_us.is_some_and(|t| {
            self.now_us().saturating_sub(t) >= u64::from(self.config.hw.charger_start_us)
        });
        if !started && !stuck {
            return None;
        }
        if self.has_fault(Fault::ChargerOvershoot)
            || self.has_fault(Fault::ChargerTripsEarly)
            || self.has_fault(Fault::ChargerRunaway)
        {
            Some(self.config.charger_runaway_volts)
        } else if self.has_fault(Fault::ChargerWeak) {
            Some(target * 0.6)
        } else {
            Some(target)
        }
    }

    /// Simulation time now, µs.
    #[must_use]
    pub fn now_us(&self) -> u64 {
        u64::from(self.now_ms) * 1_000
    }

    /// True while anything in the shock path is moving or could move: the
    /// plant then steps in [`PlantConfig::shock_step_us`].
    fn shock_path_busy(&self) -> bool {
        self.latch.status != SequenceStatus::Idle
            || self.relay.coil
            || !self.relay.front_closed
            || self.relay.bridge_closed
            || self.request.is_some()
            || self.request_bare
            || self.permit
            || self.test_permit
            || self.has_fault(Fault::RequestStuckOn)
            || self.has_fault(Fault::PermitStuckOn)
            || self.sequencer.is_some()
            || self.ovp_test
            || self.ovp_reset
            || self
                .permit_last_high_us
                .is_some_and(|t| self.now_us().saturating_sub(t) < 20_000)
            || self
                .test_last_high_us
                .is_some_and(|t| self.now_us().saturating_sub(t) < 20_000)
            || self.permit_glitch_at_us.is_some()
    }

    /// Advance the physics by one millisecond. Returns what happened.
    pub fn step(&mut self) -> Vec<PlantEvent> {
        let start_us = self.now_us();
        self.now_ms = self.now_ms.saturating_add(1);
        if self.bti.is_some() {
            self.bti_high_ms = self.bti_high_ms.saturating_add(1);
        }
        let dt = 1e-3;
        let c = self.farads();

        // Charger enable edges (FW-18): a restart (off ≥ 2 ms, then on)
        // clears a silent stop; its own trip is cleared by switching off.
        let now_us = start_us;
        if self.charger_target.is_some() {
            if self.charger_on_since_us.is_none() {
                let off_long = self
                    .charger_off_since_us
                    .is_some_and(|t| now_us.saturating_sub(t) >= 2_000);
                if off_long && self.charger_silent {
                    self.charger_silent = false;
                }
                if self.charger_off_since_us.is_some() {
                    self.charger_restarts = self.charger_restarts.saturating_add(1);
                }
                self.charger_on_since_us = Some(now_us);
            }
            self.charger_off_since_us = None;
        } else {
            self.charger_on_since_us = None;
            self.charger_off_since_us.get_or_insert(now_us);
            self.charger_done = false;
        }
        let trip_v = if self.has_fault(Fault::ChargerTripsEarly) {
            1_500.0
        } else {
            self.config.hw.charger_trip_v
        };
        // The coil reservoir's pre-charge against a full-power charge.
        let filling = self.coil_supply
            && self.coil_supply_since_us.is_some_and(|t| {
                now_us.saturating_sub(t) < u64::from(self.config.hw.reservoir_fill_us)
            });
        let full_power = self.charger_limit().is_some_and(|l| self.cap_v < l - 1.0);
        if filling && full_power {
            self.supply_overlap_ms = self.supply_overlap_ms.saturating_add(1);
            if self.config.battery_weak {
                self.brownout_ms = self.brownout_ms.saturating_add(1);
            }
        }
        // Charger: constant power, current-limited at low voltage, stops at
        // its hardware stop (the comparators then hold it off until the
        // capacitor has fallen by their hysteresis).
        self.step_stop_comparators();
        if let Some(limit) = self.charger_limit() {
            if self.cap_v < limit {
                let i = (self.config.charger_watts / self.cap_v.max(1.0))
                    .min(self.config.charger_max_current_a);
                let before = self.cap_v;
                self.cap_v = (self.cap_v + i * dt / c).min(limit);
                self.charger_energy_j += 0.5 * c * (self.cap_v * self.cap_v - before * before);
            }
            if self.cap_v >= trip_v {
                // The last-resort primary-side trip ends the charge (E-1).
                self.charger_done = true;
            }
        }
        self.step_stop_comparators();
        // The discharge paths, the bleed, the interlock, the relay and the
        // bridge: in fine steps while the shock path is busy.
        let (n, step_us) = if self.shock_path_busy() {
            let step = self.config.shock_step_us.clamp(1, 1_000);
            (1_000 / step, step)
        } else {
            (1, 1_000)
        };
        for k in 1..=n {
            self.substep(step_us, start_us + u64::from(k * step_us));
        }
        if self.cap_v < 0.01 {
            self.cap_v = 0.0;
        }
        self.max_cap_v = self.max_cap_v.max(self.cap_v);
        self.sample_sensors();
        // Heat: what was burned in the load stays inside, and the charger's
        // own losses (thermal model, parts study §4).
        let (charged, dumped) = self.heat_accounted_j;
        let heat = (self.dump_energy_j - dumped)
            + (self.charger_energy_j - charged) * self.thermal.config.charger_loss_per_j;
        self.heat_accounted_j = (self.charger_energy_j, self.dump_energy_j);
        self.thermal.step(dt, heat, self.electronics_on);
        std::mem::take(&mut self.events)
    }

    /// The true voltage `us` ago, interpolated between the 1 ms samples
    /// (FW5-9: the main's lag is 4.5 ms).
    fn lagged_us(&self, us: u32) -> f64 {
        let whole = us / 1_000;
        let frac = f64::from(us % 1_000) / 1_000.0;
        let a = self.lagged(whole);
        if frac == 0.0 {
            return a;
        }
        let b = self.lagged(whole.saturating_add(1));
        a + (b - a) * frac
    }

    /// The true voltage `ms` ago (reading lag; the history holds 32 ms).
    fn lagged(&self, ms: u32) -> f64 {
        let i = usize::try_from(ms).unwrap_or(0);
        self.v_history
            .get(i)
            .or_else(|| self.v_history.back())
            .copied()
            .unwrap_or(self.cap_v)
    }

    /// `CHILD_V_OK`: high while the capacitor is below the child gate.
    #[must_use]
    pub fn child_v_ok(&self) -> bool {
        if let Some(l) = self.forced(Net09::ChildVOk) {
            return l;
        }
        self.child_gate_stuck_ok
            || self.config.supervisor_voltage_sensor.read(self.cap_v)
                < self.config.child_gate_reading * self.child_gate_scale
    }

    /// `DRY_RUN` as the lines carry it (faults applied).
    #[must_use]
    pub fn dry_run_line(&self) -> bool {
        self.forced(Net09::DryRun)
            .unwrap_or_else(|| self.dry_run_stuck.unwrap_or(self.dry_run))
    }

    /// FW5-2: force one net of sheet 09 to a level (a single fault), or
    /// `None` to clear it.
    pub fn force_net09(&mut self, net: Net09, level: Option<bool>) {
        if let Some(slot) = self.gate09_forced.get_mut(net.index()) {
            *slot = level;
        }
    }

    fn forced(&self, net: Net09) -> Option<bool> {
        self.gate09_forced.get(net.index()).copied().flatten()
    }

    /// FW5-3: 5V0_SYS is up (see [`PlantConfig::rail_5v0_up_ms`]).
    #[must_use]
    pub fn rail_5v0_up(&self) -> bool {
        !self.rail_5v0_off && self.now_ms >= self.config.rail_5v0_up_ms
    }

    /// `LOWV_OK` (sheet 07 U703 on 3V3_MAIN): high while the capacitor is
    /// below `[limits] lowv_ok` (faults applied).
    #[must_use]
    pub fn lowv_ok_line(&self) -> bool {
        self.forced(Net09::LowvOk)
            .unwrap_or(self.cap_v < self.config.lowv_ok_v)
    }

    /// Sheet 09's nets `(MC_ADULT, CHILD_OK, DRY_N, DRY_OK)` (WP-D SIM-D2's
    /// logic; U940–U942 on 5V0_SYS, so with the rail off their outputs are
    /// at their pulls: `CHILD_OK`, `DRY_OK` low, `DRY_N` low with its
    /// pull-up's rail).
    #[must_use]
    pub fn gate09_nets(&self) -> (bool, bool, bool, bool) {
        let mc_adult = self
            .forced(Net09::McAdult)
            .unwrap_or(self.mode == PatientMode::Adult);
        let rail = self.rail_5v0_up();
        let child_ok = self
            .forced(Net09::ChildOk)
            .unwrap_or(rail && (mc_adult || self.child_v_ok()));
        let dry_n = self
            .forced(Net09::DryN)
            .unwrap_or(rail && !self.dry_run_line());
        let dry_ok = self
            .forced(Net09::DryOk)
            .unwrap_or(rail && (dry_n || self.lowv_ok_line()));
        (mc_adult, child_ok, dry_n, dry_ok)
    }

    /// Sheet 09's gates on the real permit (WP-D notes §12):
    /// SW2A_EN = PERMIT_OK · (MC_ADULT OR CHILD_V_OK) · (NOT DRY_RUN OR LOWV_OK).
    #[must_use]
    pub fn sw2a_gates_pass(&self) -> bool {
        let (_, child_ok, _, dry_ok) = self.gate09_nets();
        child_ok && dry_ok
    }

    /// FW5-2: the three readback lines at the main (PE8, PE10, PE12). U944
    /// (inverting open drain on 5V0_SYS) pulls a line low while its gate
    /// passes; dead or unpowered it lets R436/R437 pull it high. K-44: with
    /// the board's pull-up open the main's internal pull-up still pulls it
    /// high; with neither the line FLOATS, modelled as the adverse reading,
    /// low ("passing") (a floating CMOS input can read either).
    #[must_use]
    pub fn permit_gates(&self) -> aed_core::PermitGateReadback {
        let (_, child_ok, _, dry_ok) = self.gate09_nets();
        let driving = self.rail_5v0_up() && !self.u944_dead;
        let line = |sinks: bool, board_open: bool, internal: bool| {
            if sinks {
                false
            } else {
                !board_open || internal
            }
        };
        aed_core::PermitGateReadback {
            child_ok_rb_n: self.readback_stuck.0.unwrap_or(line(
                driving && child_ok,
                self.readback_pullup_open.0,
                self.readback_internal_pullup.0,
            )),
            dry_ok_rb_n: self.readback_stuck.1.unwrap_or(line(
                driving && dry_ok,
                self.readback_pullup_open.1,
                self.readback_internal_pullup.1,
            )),
            lowv_ok: self.lowv_ok_line(),
        }
    }

    /// The converters take a new sample on their grid.
    fn sample_sensors(&mut self) {
        self.v_history.push_front(self.cap_v);
        self.v_history.truncate(32);
        let t = self.now_ms.wrapping_add(self.config.sample_phase_ms);
        if t.is_multiple_of(self.config.voltage_sample_ms.max(1)) {
            let (sm, ss) = (
                self.config.voltage_noise_v,
                self.config.supervisor_voltage_noise_v,
            );
            let (m, v) = (
                self.lagged_us(self.config.main_lag_us),
                self.lagged(self.config.supervisor_lag_ms),
            );
            self.held_v = if sm > 0.0 || ss > 0.0 {
                (
                    m + sm * (2.0 * f64::from(self.v_rng.next_unit()) - 1.0),
                    v + ss * (2.0 * f64::from(self.v_rng.next_unit()) - 1.0),
                )
            } else {
                (m, v)
            };
        }
        if t.is_multiple_of(self.config.pad_sample_ms.max(1)) {
            let r = self.front_end_ohms();
            self.held_ohms = (r, r);
        }
    }

    /// The level of a toggling line at `t_us`.
    fn toggle_high(&self, t_us: u64) -> bool {
        let half = u64::from(self.config.toggle_half_period_us.max(1));
        (t_us / half).is_multiple_of(2)
    }

    /// The consent lines as the hardware sees them at `t_us`, faults applied.
    fn lines(&self, t_us: u64) -> (bool, bool, bool) {
        let cut = |line: ConsentLine| {
            self.consent_cut
                .is_some_and(|(l, at)| l == line && t_us >= at)
        };
        let mut request = self.request.is_some() || self.request_bare;
        if self.has_fault(Fault::RequestToggling) && request {
            request = self.toggle_high(t_us);
        }
        if self.has_fault(Fault::RequestStuckOn) {
            request = true;
        }
        if cut(ConsentLine::Request) {
            request = false;
        }
        let mut permit = self.permit && self.sw2a_gates_pass();
        if self.has_fault(Fault::PermitToggling) && permit {
            permit = self.toggle_high(t_us);
        }
        if self.has_fault(Fault::PermitStuckOn) {
            permit = true;
        }
        if cut(ConsentLine::Permit) {
            permit = false;
        }
        let test = self.test_permit && !cut(ConsentLine::Permit);
        (request, permit, test)
    }

    /// Advance the fast parts of the plant by `dt_us`, ending at `t_us`.
    #[allow(clippy::too_many_lines)]
    fn substep(&mut self, dt_us: u32, t_us: u64) {
        let dt = f64::from(dt_us) * 1e-6;
        let c = self.farads();
        // Discharge paths (unless stuck), then the slow leakage, always.
        self.step_ovp(dt_us);
        let hw = self.config.hw;
        let forced = self.ovp_latched;
        self.path_holds.0.step(
            self.main_hold && !forced,
            hw.hold_engage_us,
            hw.hold_release_us,
            dt_us,
        );
        self.path_holds.1.step(
            self.supervisor_hold && !forced,
            hw.hold_engage_us,
            hw.hold_release_us,
            dt_us,
        );
        let stuck = self.has_fault(Fault::DischargeStuck);
        let mut g = 0.0;
        if !self.path_holds.0.held && !stuck && !self.path_a_open {
            g += 1.0 / self.config.path_a_ohms;
        }
        if !self.path_holds.1.held && !stuck && !self.path_b_open {
            g += 1.0 / self.config.path_b_ohms;
        }
        if g > 0.0 {
            let before = self.cap_v;
            self.cap_v *= (-dt * g / c).exp();
            self.dump_energy_j += 0.5 * c * (before * before - self.cap_v * self.cap_v);
        }
        // The standing load (FW-2): `[standing_load] tau` at the corner.
        self.cap_v *= (-dt / self.config.standing_tau_s).exp();

        // The consent lines; the two permit detectors hold consent for
        // their drop-out time after the clock stops (LR §1.2).
        let (request, permit_line, test_line) = self.lines(t_us);
        let hw = self.config.hw;
        let glitch = self
            .permit_glitch_at_us
            .is_some_and(|g| t_us.saturating_sub(g) < 50);
        if permit_line || glitch {
            self.permit_last_high_us = Some(t_us);
        }
        if test_line {
            self.test_last_high_us = Some(t_us);
        }
        if self
            .permit_glitch_at_us
            .is_some_and(|g| t_us.saturating_sub(g) >= 50)
        {
            self.permit_glitch_at_us = None;
        }
        let held = |last: Option<u64>| {
            last.is_some_and(|t| t_us.saturating_sub(t) <= u64::from(hw.permit_dropout_us))
        };
        let permit = permit_line || held(self.permit_last_high_us);
        let test_permit = test_line || held(self.test_last_high_us);

        let status = self.latch.status;
        let rail_age = self.rail_since_us.map_or(0, |t| t_us.saturating_sub(t));
        let rail_up = self.latch.rail_up();
        let armed_line = rail_up && rail_age >= u64::from(self.config.rail_rise_us);
        let rdy = rail_up && rail_age >= u64::from(hw.rail_ready_us);
        let at_rest = self.relay.front_closed && !self.has_fault(Fault::AuxContactStuckOpen);

        // The main controller's board layer: the delivery sequencer, run by
        // its timer (stops if the main controller freezes).
        let frozen = self.has_fault(Fault::MainFreeze);
        // A request raised on the plant directly (bare-plant tests) loads
        // the board layer's sequencer as `MainView::request_shock` does.
        if self.sequencer.is_none() && !frozen {
            if let Some(p) = self.request {
                let job = if p.charge_voltage.0 == 0 {
                    SequencerJob::Test(p)
                } else {
                    SequencerJob::Shock(p)
                };
                self.load_sequencer(job);
            } else if self.request_bare {
                self.load_sequencer(SequencerJob::RailOnly);
            }
        }
        let main_empty = self.config.firmware.reads_empty(self.main_volts());
        if let (Some(seq), false) = (self.sequencer.as_mut(), frozen) {
            seq.step(
                SequencerLines {
                    armed: armed_line,
                    relay_at_rest: at_rest,
                    reads_empty: main_empty,
                    seq_active: self.latch.status == SequenceStatus::Active,
                    current_below_1a: self.last_current_a < 1.0,
                },
                dt_us,
            );
            self.seq_out = seq.outputs();
            self.current_after_end |= seq.current_after_end;
        } else if self.sequencer.is_none() {
            self.seq_out = SequencerOutputs::default();
        }
        let mut out = self.seq_out;
        if status == SequenceStatus::Active && !self.latch.test {
            if self.has_fault(Fault::MainTimerStuck) {
                out.cmd_ha = true;
                out.cmd_lb = true;
                out.cmd_la = false;
            } else if self.has_fault(Fault::MainTimerToggling) {
                out.cmd_ha = true;
                out.cmd_lb = self.toggle_high(t_us);
            }
        }

        // Sheet 12 (§B13.3): coil enable, relay-transferred, coil window,
        // coil cap, test relay, lead, rail and idle monitors.
        let test = self.latch.test;
        let done_1ms = self
            .sheet12
            .done_at_us
            .is_some_and(|d| t_us.saturating_sub(d) >= 1_000);
        // Rev 0.4 D-5 (sheet 12 U1278): `K_HOLD` = `RUN_D1M` OR `IDLE_ANY`:
        // past done + 1 ms the coil stays on while either idle comparator
        // sees shunt current (fast ≥ `idle_fast`, slow ≥ `idle_slow`); it
        // never overrides `RELAY_CMD` or the coil cap. `IDLE_ANY` is the
        // comparators' OR, not gated by the low sides. The current is the
        // previous fine step's (10 µs; the drawn path is ≈ 3 µs).
        let i_prev = self.last_current_a;
        // Pass 4: the sequence hold (`SEQ_HOLD`, SW5) keeps `BRIDGE_5V` and so
        // sheet 12 powered for `seq_hold_off_after_done` after the end (§B13.2); the coil logic
        // runs on it. (Before pass 4 the plant cut the coil at the end.)
        let rail_powered =
            rail_up || (matches!(status, SequenceStatus::Ended(_)) && self.rail_since_us.is_some());
        let rdy_coil = rail_powered && rail_age >= u64::from(hw.rail_ready_us);
        let idle_any = rdy_coil
            && (self.has_fault(Fault::IdleFastStuckTripped)
                || self.comparator_trips(1, i_prev >= self.config.idle_fast_a)
                || self.comparator_trips(2, i_prev >= self.config.idle_slow_a));
        let k_hold = !done_1ms || idle_any;
        let k_en = out.relay_cmd && rdy_coil && !test && !self.sheet12.coil_cap_expired && k_hold;
        if k_en && done_1ms && idle_any {
            self.coil_held_by_idle_us = self.coil_held_by_idle_us.saturating_add(u64::from(dt_us));
        }
        match (k_en, self.sheet12.k_en_since_us) {
            (true, None) => {
                self.sheet12.k_en_since_us = Some(t_us);
                self.sheet12.k_was_rest = at_rest;
                let full = self
                    .coil_supply_since_us
                    .is_some_and(|c| t_us.saturating_sub(c) >= u64::from(hw.reservoir_fill_us));
                self.relay.transfer_us =
                    if !self.coil_supply || self.has_fault(Fault::CoilSupplyDead) {
                        None
                    } else if full {
                        Some(hw.relay_transfer_us)
                    } else {
                        self.relay_slow_starts = self.relay_slow_starts.saturating_add(1);
                        Some(hw.relay_transfer_slow_us)
                    };
            }
            (true, Some(since)) => {
                if t_us.saturating_sub(since) >= u64::from(hw.coil_cap_us) {
                    self.sheet12.coil_cap_expired = true;
                }
            }
            (false, Some(_)) => self.sheet12.k_en_since_us = None,
            (false, None) => {}
        }
        let k_en_age = self.sheet12.k_en_since_us.map(|t| t_us.saturating_sub(t));
        if at_rest {
            self.sheet12.left_rest_since_us = None;
        } else if rail_up {
            self.sheet12.left_rest_since_us.get_or_insert(t_us);
        }
        let xfer = self.sheet12.k_was_rest
            && self
                .sheet12
                .left_rest_since_us
                .is_some_and(|l| t_us.saturating_sub(l) >= u64::from(hw.xfer_us));
        let window = k_en_age.is_some_and(|a| a <= u64::from(hw.coil_window_us));
        let btest = out.btest_cmd && test && rail_up;
        if btest {
            self.sheet12.btest_since_us.get_or_insert(t_us);
        } else {
            self.sheet12.btest_since_us = None;
        }
        let btok = self
            .sheet12
            .btest_since_us
            .is_some_and(|b| t_us.saturating_sub(b) >= u64::from(hw.btok_us));
        self.sheet12.ha_on_us = if out.cmd_ha {
            self.sheet12.ha_on_us.saturating_add(dt_us)
        } else {
            0
        };
        let lead_ok = self.sheet12.ha_on_us >= 50 || self.has_fault(Fault::LeadGateStuck);
        let lsd_ok = !self.has_fault(Fault::LsdOkStuckLow)
            && (!self.has_fault(Fault::LowSideSupplyFails)
                || self.has_fault(Fault::LsdOkStuckHigh));
        // Idle current: a high side on with no low side enabled.
        let ri = self.bridge_internal_ohms();
        let idle_a = if self.has_fault(Fault::LowSideShorted) && (out.cmd_ha || out.cmd_hb) && rdy {
            self.cap_v / ri.max(0.1)
        } else {
            0.0
        };
        // FW5-10 (K-29 form, sheet 12 as drawn): the leg lockouts. When a
        // low-side enable falls, `LB_OFF10` / `LA_OFF10` hold off for
        // `leg_lockout` the opposite high side's turn-on, the arming of BOTH
        // idle paths and P1D (after phase 1) or `DONE` (after phase 2, by
        // `done_after_phase2_end`). The edge is taken at the start of the
        // step in which the enable is first low.
        let step_start = t_us.saturating_sub(u64::from(dt_us));
        if self.sheet12.lb_on && !out.cmd_lb {
            self.sheet12.lb_off_at_us = Some(step_start);
        }
        if self.sheet12.la_on && !out.cmd_la {
            self.sheet12.la_off_at_us = Some(step_start);
        }
        self.sheet12.lb_on = out.cmd_lb;
        self.sheet12.la_on = out.cmd_la;
        let elapsed = |at: Option<u64>| at.map(|a| t_us.saturating_sub(a) as f64);
        let locked = |at: Option<u64>| elapsed(at).is_some_and(|e| e < hw.leg_lockout_us);
        let lb_lock = locked(self.sheet12.lb_off_at_us);
        let la_lock = locked(self.sheet12.la_off_at_us);
        // `HB` may turn on only after `LB_OFF10`; `HA` only after `LA_OFF10`.
        let hb_enabled = !lb_lock;
        let ha_enabled = !la_lock;
        let done_ready =
            elapsed(self.sheet12.la_off_at_us).is_some_and(|e| e >= hw.done_after_phase2_us);
        // FW-16: the three comparators also see their `BTI_*` injection,
        // which reaches them only in test mode (sheet 13 AND gates); the
        // idle comparators act only with no low side commanded and, since
        // FW5-10, only once the leg lockout of the last low side is over.
        let no_low_side = !(out.cmd_la || out.cmd_lb);
        let idle_armed = no_low_side && !lb_lock && !la_lock;
        let start_ok = rdy
            && lsd_ok
            && lead_ok
            && if test {
                at_rest && btok
            } else {
                xfer && window && self.relay.bridge_closed
            };

        // The phase command the gates pass: phase 1 (`G_LB`) until it has
        // ended once, then only phase 2 (`G_LA`, after the gap). A second
        // `CMD_LB` is ignored (§B13.3 rule 1).
        // The start latches on the RISING edge of `CMD_LB` only, with every
        // start condition met at that edge (§B13.1 step 8): a command that
        // comes too early is refused, not delayed into a shortened pulse.
        let lb_edge = out.cmd_lb && !self.prev_cmd_lb;
        self.prev_cmd_lb = out.cmd_lb;
        if self.sequencer.is_some_and(|q| {
            matches!(
                q.state,
                aed_core::sequencer::SequencerState::Done
                    | aed_core::sequencer::SequencerState::Aborted(_)
            )
        }) && self.request.is_none()
            && !self.request_bare
        {
            self.sequencer = None;
        }
        let (drive, in_phase2) = match status {
            SequenceStatus::Armed => (lb_edge, false),
            SequenceStatus::Active if !self.latch.phase1_done => (out.cmd_lb, false),
            SequenceStatus::Active => (
                out.cmd_la && out.cmd_hb && hb_enabled && !out.cmd_ha,
                out.cmd_la,
            ),
            _ => (false, false),
        };
        // FW5-10: P1D (phase 1 over, its cap no longer applies) waits for
        // `LB_OFF10`, so the latch sees phase 1's drive until the lockout ends.
        let latch_drive = match status {
            SequenceStatus::Active if !self.latch.phase1_done => drive || lb_lock,
            _ => drive,
        };
        let killed = self.sheet12.killed;
        let conducting = match status {
            SequenceStatus::Active if !self.latch.phase1_done => {
                drive && out.cmd_ha && ha_enabled && !killed
            }
            SequenceStatus::Active => drive && !killed,
            _ => false,
        };
        // `OUT_A_TAP`: high side A's gate on (rail up, `CMD_HA`, not killed)
        // with no low side A on.
        self.out_a_v = if rail_up && out.cmd_ha && !killed && !out.cmd_la {
            self.cap_v
        } else {
            0.0
        };
        // FW5-10: `DONE` follows the end of the phase-2 enable by
        // `done_after_phase2_end` (it was immediate before).
        let phases_done = status == SequenceStatus::Active
            && self.latch.phase2_us.is_some()
            && !out.cmd_la
            && done_ready;
        // The load the bridge would drive this step, and the current.
        let load = self.running.and_then(|r| self.load_ohms(&r));
        let residual = match (status, self.sheet12.done_at_us, self.residual_current) {
            (SequenceStatus::Ended(_), Some(d), Some((amps, ms)))
                if t_us.saturating_sub(d) < u64::from(ms) * 1_000 =>
            {
                amps
            }
            _ => 0.0,
        };
        let current = match load {
            Some(rl) if conducting => self.cap_v / (rl + ri),
            _ => residual,
        };
        self.last_current_a = current;
        // The idle comparators (moved after the current, FW5-10): each
        // detector keeps reading "current" for `idle_clear` after the shunt
        // current it saw has ended (`IdleDetector`); with the idle paths
        // armed (no low side, lockout over) a detector still reading trips
        // the fault latch (phase 2 lost after phase 1, a fault after phase 2).
        let clear_us = hw.idle_clear_us;
        let fast_lingers = self.idle_detectors[0].lingering(
            current >= self.config.idle_fast_a,
            t_us,
            dt_us,
            clear_us,
        );
        let slow_lingers = self.idle_detectors[1].lingering(
            current >= self.config.idle_slow_a,
            t_us,
            dt_us,
            clear_us,
        );
        let idle_trip = rdy
            && (self.has_fault(Fault::IdleFastStuckTripped)
                || (idle_armed
                    && (self
                        .comparator_trips(1, idle_a >= self.config.idle_fast_a || fast_lingers)
                        || self.comparator_trips(
                            2,
                            idle_a >= self.config.idle_slow_a || slow_lingers,
                        ))));
        if idle_trip || (rail_up && !lsd_ok && status == SequenceStatus::Active) {
            self.sheet12.fault = true;
        }
        // Sheet 12: an over-current (real or injected) sets the fault latch
        // too (FLT_PRE includes OC_F) and, with any idle fault, the kill
        // latch (OCI = OC_F OR IDLE_F, with RDY).
        let oc_trip = rdy && self.comparator_trips(0, current > self.config.over_current_a);
        if oc_trip {
            self.sheet12.fault = true;
        }
        if rdy && (oc_trip || idle_trip) && !self.kill_latch_dead {
            self.sheet12.killed = true;
        }
        let inputs = LatchInputs {
            request,
            permit,
            test_permit,
            discharge_active: !self.hold_readback().all_held(),
            below_test_voltage: self.lowv_ok_line(),
            relay_on_bridge: self.relay_position() == RelayPosition::Bridge,
            drive: latch_drive && !(self.has_fault(Fault::BridgeFailsToFire) && !test),
            phases_done,
            over_current: oc_trip,
            in_phase2,
            hardware_fault: self.sheet12.fault,
            start_blocked: !start_ok,
        };
        if status == SequenceStatus::Armed
            && start_ok
            && drive
            && self.has_fault(Fault::BridgeFailsToFire)
            && !test
            && !self.bridge_fail_reported
        {
            self.bridge_fail_reported = true;
            self.events.push(PlantEvent::BridgeDidNotFire);
        }
        let mut next = self.latch.step(inputs, self.config.latch_timing, dt_us);
        // The first design (review R-1), or a dead sequence hold (SW5): consent
        // is continuous power; losing it mid-pulse cuts the drive there.
        let no_hold = !self.config.sequence_latch || (self.has_fault(Fault::SeqHoldDead) && !test);
        let consent_cut = no_hold
            && status == SequenceStatus::Active
            && next.status == SequenceStatus::Active
            && Latch::consent(&inputs).is_none();
        if consent_cut {
            next = Latch::IDLE;
        }
        self.latch = next;
        let plan = self
            .request
            .or_else(|| match self.sequencer.map(|q| q.job) {
                Some(SequencerJob::DryRun(p) | SequencerJob::Shock(p) | SequencerJob::Test(p)) => {
                    Some(p)
                }
                _ => None,
            });

        match (status, self.latch.status) {
            (SequenceStatus::Idle, SequenceStatus::Armed) => {
                self.rail_since_us = Some(t_us);
                self.sheet12 = Sheet12::default();
                self.events.push(PlantEvent::RailUp {
                    test: self.latch.test,
                });
            }
            (SequenceStatus::Armed, SequenceStatus::Idle) => {
                self.rail_since_us = None;
                self.events.push(PlantEvent::RailDropped);
            }
            (SequenceStatus::Armed, SequenceStatus::LockedOut) => {
                self.rail_since_us = None;
                self.events.push(PlantEvent::PermitCapTripped);
            }
            (SequenceStatus::Armed, SequenceStatus::Active) => {
                self.start_sequence(t_us, plan);
            }
            (SequenceStatus::Active, SequenceStatus::Active) => {
                // The pulse: the capacitor discharges into the load, exactly
                // exponentially over this step.
                let short = self.has_fault(Fault::OutputShort);
                if let (Some(rl), true, Some(r)) = (load, conducting, self.running.as_mut()) {
                    let tau = c * (rl + ri);
                    let before = self.cap_v;
                    self.cap_v *= (-dt / tau).exp();
                    let taken = 0.5 * c * (before * before - self.cap_v * self.cap_v);
                    let share = rl / (rl + ri);
                    if r.test {
                        r.load_j += taken * share;
                    } else if short {
                        r.record.output_peak_a = r.record.output_peak_a.max(current);
                        self.dump_energy_j += taken;
                    } else {
                        r.record.integrated_j += taken * share;
                        r.record.integrated_peak_a = r.record.integrated_peak_a.max(current);
                        r.record.output_peak_a = r.record.output_peak_a.max(current);
                    }
                }
                if let Some(r) = self.running.as_mut() {
                    r.t_us = r.t_us.saturating_add(dt_us);
                }
            }
            (SequenceStatus::Active, SequenceStatus::Ended(end)) => {
                let end = match end {
                    SequenceEnd::Completed => ShockEnd::Completed,
                    SequenceEnd::TimeCapTripped => ShockEnd::TimeCap,
                    SequenceEnd::OverCurrentTripped => ShockEnd::OverCurrent,
                    SequenceEnd::PhaseCapTripped => ShockEnd::PhaseCap,
                    SequenceEnd::HardwareFault => ShockEnd::HardwareFault,
                };
                if end == ShockEnd::OverCurrent {
                    if let Some(r) = self.running.as_mut() {
                        r.record.output_peak_a = r.record.output_peak_a.max(current);
                    }
                }
                self.finish_sequence(t_us, end);
                self.sheet12.done_at_us = Some(t_us);
            }
            (SequenceStatus::Active, SequenceStatus::Idle) if consent_cut => {
                self.finish_sequence(t_us, ShockEnd::ConsentCut);
                self.rail_since_us = None;
            }
            _ => {}
        }
        // SEQ_HOLD keeps the rail (and the coil, until done + 1 ms) up for
        // `seq_hold_off_after_done` after the end (FW5-1; was a typed
        // 15 ms); then it falls (the latch is locked out).
        if let (SequenceStatus::Ended(_), Some(d)) = (self.latch.status, self.sheet12.done_at_us) {
            if t_us.saturating_sub(d) >= u64::from(hw.seq_hold_off_us) {
                self.rail_since_us = None;
            }
        }
        let coil = k_en && rail_powered && !self.latch.test;
        let bridge_was_closed = self.relay.bridge_closed;
        self.step_relay(coil, dt_us);
        if bridge_was_closed && !self.relay.bridge_closed {
            self.relay_break_current_a = self.relay_break_current_a.max(current);
        }
    }

    /// The hardware over-voltage latch (v0.3 C-2 … C-4, I-22): trips at its
    /// threshold on the supervisor's chain or on `OVP_TEST`; latched until
    /// a rising `OVP_RST` edge held at least the reset minimum; while set it
    /// forces both discharge paths open.
    fn step_ovp(&mut self, dt_us: u32) {
        if self.ovp_reset {
            if self.ovp_reset_high_us == 0 {
                self.ovp_reset_edges = self.ovp_reset_edges.saturating_add(1);
            }
            self.ovp_reset_high_us = self.ovp_reset_high_us.saturating_add(dt_us);
        } else {
            self.ovp_reset_high_us = 0;
            self.ovp_reset_used = false;
        }
        // FW5-8 (K-26): a healthy reset coupling turns a held-high `OVP_RST`
        // into one edge: the reset input stays asserted while the edge
        // decays (`ovp_reset_coupling_us`), so a trip demanded then is held
        // off (the reset itself is the edge rule above); shorted, it holds
        // the latch clear for as long as `OVP_RST` is high.
        let coupling = self.ovp_reset
            && self.ovp_reset_high_us < self.config.hw.ovp_reset_coupling_us
            && !self.has_fault(Fault::OvpResetDead);
        let level_clear = self.ovp_reset && self.has_fault(Fault::OvpResetCouplingShorted);
        if self.ovp_reset
            && !self.ovp_reset_used
            && self.ovp_reset_high_us >= self.config.hw.ovp_reset_min_us
            && !self.has_fault(Fault::OvpResetDead)
        {
            self.ovp_reset_used = true;
            if self.ovp_latched {
                self.ovp_resets = self.ovp_resets.saturating_add(1);
            }
            self.ovp_latched = false;
        }
        if level_clear && !self.has_fault(Fault::OvpResetDead) {
            self.ovp_latched = false;
        }
        let blocked = self.has_fault(Fault::OvpResetSwitchShorted) || level_clear || coupling;
        // v0.4.1 (WP-C DEP-C2): `OVP_TEST` lowers the latch's threshold to
        // `[limits] ovp_test_trip`, a level on the supervisor's own chain.
        let over = self.cap_v >= self.config.hw.ovp_trip_v;
        let test_trip = self.ovp_test
            && self.config.supervisor_voltage_sensor.read(self.cap_v)
                >= self.config.ovp_test_trip_reading * self.ovp_test_scale;
        let trip = (over || test_trip) && !blocked && !self.has_fault(Fault::OvpComparatorDead);
        if self.has_fault(Fault::OvpLatchOpen) {
            self.ovp_latched = trip;
        } else if trip {
            self.ovp_latched = true;
        }
    }

    /// True if the timer for this run is stuck in phase 1.
    fn timer_stuck_for(&self, r: &Running) -> bool {
        !r.test && self.has_fault(Fault::MainTimerStuck)
    }

    /// The resistance the bridge drives in this run, if anything conducts.
    fn load_ohms(&self, r: &Running) -> Option<f64> {
        if r.test {
            return Some(self.config.test_load_ohms);
        }
        if !self.relay.bridge_closed {
            return None;
        }
        if self.has_fault(Fault::OutputShort) {
            return Some(0.1);
        }
        self.pad_ohms
    }

    fn start_sequence(&mut self, t_us: u64, plan: Option<ShockPlan>) {
        let Some(plan) = plan else {
            return;
        };
        let actual = ShockPlan {
            // Clamped into the u16 range.
            charge_voltage: Volts(self.cap_v.round().clamp(0.0, f64::from(u16::MAX)) as u16),
            ..plan
        };
        let test = self.latch.test;
        let result = if test {
            None
        } else {
            self.pad_ohms
                .and_then(|r| discharge(&actual, r, &self.config.waveform))
        };
        let record = ShockRecord {
            at_ms: self.now_ms,
            start_us: t_us,
            end_us: t_us,
            rail_us: self.rail_since_us.unwrap_or(t_us),
            request_us: self.request_raised_us,
            plan,
            capacitor_v: self.cap_v,
            patient_ohms: self.pad_ohms,
            result,
            integrated_j: 0.0,
            integrated_peak_a: 0.0,
            output_peak_a: 0.0,
            final_v: self.cap_v,
            end: ShockEnd::Completed,
            rhythm: self.rhythm,
            rhythm_since_ms: self.rhythm_since_ms,
            cancel_pressed: self.cancel_pressed(),
        };
        let _ = self.timer_stuck_for(&Running {
            t_us: 0,
            record,
            test,
            load_j: 0.0,
        });
        self.running = Some(Running {
            t_us: 0,
            record,
            test,
            load_j: 0.0,
        });
        self.events.push(PlantEvent::SequenceStarted);
    }

    fn finish_sequence(&mut self, t_us: u64, end: ShockEnd) {
        let Some(r) = self.running.take() else {
            return;
        };
        if r.test {
            self.test_sequences.push(TestSequenceRecord {
                start_us: r.record.start_us,
                end_us: t_us,
                end,
                load_j: r.load_j,
            });
            return;
        }
        let record = ShockRecord {
            end_us: t_us,
            final_v: self.cap_v,
            end,
            ..r.record
        };
        self.shocks.push(record);
        self.events.push(PlantEvent::Shock(Box::new(record)));
        self.blank_until_ms = self
            .now_ms
            .saturating_add(self.config.post_shock_blanking_ms);
        self.last_shock_ms = Some(self.now_ms);
        // Only a shock that reached the patient can change the rhythm.
        if record.integrated_j > 1.0 {
            let index = self.shocks.iter().filter(|s| s.integrated_j > 1.0).count();
            if let Some(Some(next)) = index
                .checked_sub(1)
                .and_then(|i| self.after_shock.get(i))
                .copied()
            {
                self.set_rhythm(next);
            }
        }
    }

    /// The relay contacts follow the coil with their operate (chosen when
    /// the coil was energised: full reservoir, slow, or no supply), bounce
    /// and release times.
    fn step_relay(&mut self, coil: bool, dt_us: u32) {
        let slow = if self.has_fault(Fault::RelaySlow) {
            4
        } else {
            1
        };
        let no_transfer = self.has_fault(Fault::RelayFailsToTransfer);
        let no_return = self.has_fault(Fault::RelayFailsToReturn);
        let transfer = self.relay.transfer_us.map(|t| t.saturating_mul(slow));
        let break_us = transfer.map(|t| t.saturating_sub(self.config.relay_break_lead_us));
        let (bounce_us, return_us) = (
            self.config.relay_bounce_us,
            self.config.relay_return_us.saturating_mul(slow),
        );
        let r = &mut self.relay;
        if coil == r.coil {
            r.since_us = r.since_us.saturating_add(dt_us);
        } else {
            r.coil = coil;
            r.since_us = 0;
        }
        let was_front = r.front_closed;
        if r.coil {
            if let (false, Some(b), Some(t)) = (no_transfer, break_us, transfer) {
                if r.since_us >= b {
                    r.front_closed = false;
                }
                if r.since_us >= t {
                    let into = r.since_us - t;
                    // Bouncing: open and closed in turn every 250 µs.
                    r.bridge_closed = into >= bounce_us || (into / 250).is_multiple_of(2);
                }
            }
        } else if !(r.front_closed && !r.bridge_closed) && !no_return {
            // Releasing: break the bridge contact first, then make the
            // front-end contact.
            if r.since_us >= 1_000_u32.min(return_us) {
                r.bridge_closed = false;
            }
            if r.since_us >= return_us {
                r.front_closed = true;
            }
        }
        if r.bridge_closed && !r.front_closed {
            r.bridge_stable_us = r.bridge_stable_us.saturating_add(dt_us);
        } else {
            r.bridge_stable_us = 0;
        }
        let front = r.front_closed;
        let stable = r.bridge_stable_us;
        if r.bridge_closed && stable >= 500 && stable.saturating_sub(dt_us) < 500 {
            self.events.push(PlantEvent::RelayOnBridge);
        }
        if front && !was_front {
            self.relay_back_ms = Some(self.now_ms);
            self.events.push(PlantEvent::RelayBack);
        }
    }

    /// The next heart-signal sample as the pads see it (call 250 times a second).
    pub fn ecg_sample(&mut self) -> EcgSample {
        // The heart keeps beating whether or not anyone is looking.
        let heart = f64::from(self.synth.next_uv());
        if self.pad_ohms.is_none() || !self.relay.front_closed {
            // Lead-off: front ends typically rail.
            return EcgSample::MAX;
        }
        if self.now_ms < self.blank_until_ms {
            return 0;
        }
        let mut v = heart;
        if self.compressing {
            // A rounded compression artifact at about 110 per minute, with a
            // little harmonic content and rate wobble.
            let hz = self.compression_per_min / 60.0
                * (1.0 + 0.03 * f64::from(self.rng.next_unit() - 0.5));
            self.compression_phase += std::f64::consts::TAU * hz / 250.0;
            let p = self.compression_phase;
            v += self.compression_uv * 0.5 * (p.sin() + 0.25 * (2.0 * p).sin());
        }
        // Clamped into the i16 range.
        v.round()
            .clamp(f64::from(EcgSample::MIN), f64::from(EcgSample::MAX)) as EcgSample
    }

    /// True while hands are on the chest (ground truth).
    #[must_use]
    pub fn hands_on(&self) -> bool {
        self.compressing || self.touch_until_ms.is_some_and(|t| self.now_ms < t)
    }

    /// Start or stop compressions, keeping the ground truth up to date.
    pub fn set_compressing(&mut self, on: bool) {
        self.compressing = on;
        self.update_hands_on();
    }

    /// Press on the chest (a touch, not a compression) for `ms`.
    pub fn touch(&mut self, ms: u32) {
        self.touch_started_ms = self.now_ms;
        self.touch_until_ms = Some(self.now_ms.saturating_add(ms));
        self.update_hands_on();
    }

    /// Keep [`Plant::hands_on_since`] in step with the truth (call after
    /// anything that changes it, and every step for touches that end).
    pub fn update_hands_on(&mut self) {
        match (self.hands_on(), self.hands_on_since) {
            (true, None) => self.hands_on_since = Some(self.now_ms),
            (false, Some(_)) => self.hands_on_since = None,
            _ => {}
        }
    }

    /// The next pad-impedance sample for compression sensing (call 125 times
    /// a second), or `None` if the channel has failed (no sample at all).
    ///
    /// The model: the patient's pad resistance, plus each compression (a
    /// rounded push over 40 % of the cycle and release over 60 %, in step
    /// with the compression artifact in the heart signal), each breath
    /// (1 s in, 2 s out, every 6 s), each heartbeat of a beating heart (a
    /// short bump), a touch (a press held, with 0.15 s ramps), and noise,
    /// in 1 mΩ steps. Pads off read as an open circuit (out of range).
    /// After a shock the front end is saturated briefly, then reads high
    /// and recovers. SIMULATION ONLY: shapes are cartoons.
    pub fn impedance_sample(&mut self) -> Option<ImpedanceSample> {
        if self.has_fault(Fault::ImpedanceChannelLost) {
            return None;
        }
        let noise = self.config.impedance_noise_ohms * f64::from(self.imp_rng.next_gaussian());
        if !self.relay.front_closed {
            // The pads are on the bridge: the front end sees nothing it can measure.
            return Some(ImpedanceSample::Saturated);
        }
        let Some(base) = self.pad_ohms else {
            let open = f64::from(self.config.open_circuit_reading) * 1000.0;
            return Some(ImpedanceSample::Milliohms(
                open.clamp(0.0, f64::from(u32::MAX)) as u32,
            ));
        };
        let t = f64::from(self.now_ms) / 1000.0;
        let mut z = base + noise;
        if let Some(shock) = self.last_shock_ms {
            let since = self.now_ms.saturating_sub(shock);
            if since < self.config.impedance_shock_saturation_ms {
                return Some(ImpedanceSample::Saturated);
            }
            let after = f64::from(since - self.config.impedance_shock_saturation_ms);
            z += self.config.impedance_shock_offset_ohms
                * (-after / self.config.impedance_shock_recovery_ms).exp();
        }
        if self.compressing {
            let p = (self.compression_phase / std::f64::consts::TAU).rem_euclid(1.0);
            let shape = if p < 0.4 {
                0.5 * (1.0 - (std::f64::consts::PI * p / 0.4).cos())
            } else {
                0.5 * (1.0 + (std::f64::consts::PI * (p - 0.4) / 0.6).cos())
            };
            z += self.compression_ohms * shape;
        }
        if self.ventilating {
            let p = t.rem_euclid(6.0);
            let shape = if p < 1.0 {
                0.5 * (1.0 - (std::f64::consts::PI * p).cos())
            } else if p < 3.0 {
                0.5 * (1.0 + (std::f64::consts::PI * (p - 1.0) / 2.0).cos())
            } else {
                0.0
            };
            z += self.ventilation_ohms * shape;
        }
        if let Rhythm::Sinus { bpm, .. } = self.rhythm {
            self.cardiac_phase = (self.cardiac_phase + f64::from(bpm) / 60.0 / 125.0).fract();
            if self.cardiac_phase < 0.35 {
                z -= self.cardiac_ohms
                    * 0.5
                    * (1.0 - (std::f64::consts::TAU * self.cardiac_phase / 0.35).cos());
            }
        }
        if let Some(until) = self.touch_until_ms {
            let ramp = 150.0;
            let rise =
                (f64::from(self.now_ms.saturating_sub(self.touch_started_ms)) / ramp).min(1.0);
            let fall = if self.now_ms < until {
                1.0
            } else {
                (1.0 - f64::from(self.now_ms - until) / ramp).max(0.0)
            };
            z += self.touch_ohms * rise.min(fall);
        }
        let mohm = (z * 1000.0).round().clamp(0.0, f64::from(u32::MAX));
        Some(ImpedanceSample::Milliohms(mohm as u32))
    }
}
