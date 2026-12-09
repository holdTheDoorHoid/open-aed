// SPDX-License-Identifier: GPL-3.0-or-later
//! What each controller can see and do, described as two traits.
//!
//! `aed-core` never touches a pin. It asks the hardware for readings and
//! gives it commands through these two traits. The real implementations will
//! live in a board-support layer once a processor is chosen; for now the only
//! implementations are the test mocks in this crate and the simulator.
//!
//! The two traits are deliberately separate. The supervisor has its own
//! clock, its own voltage sensor, its own pad-resistance reading and its own
//! view of the cancel button. It can see nothing the main controller sees
//! except the status message the main controller sends it.
//!
//! **Discharge by default.** The storage capacitor is connected to the
//! internal discharge load unless BOTH controllers are actively holding the
//! discharge path open. Either one letting go empties the capacitor, and the
//! charger cannot run while the discharge path is active (a hardware
//! requirement). See [`crate::interlock`].

use crate::heat::{DeciC, SensorSet};
use crate::link::{MainStatus, SupervisorReport};
use crate::prompts::Prompt;
use aed_types::{Millis, Ohms, PatientMode, ShockPlan, Volts};

/// FW5-9 (K-21): how the main controller runs its capacitor-voltage
/// converter (sheet 07 U701, ADS1220). The board-support layer writes
/// [`MainAdcSettings::config1`] to the converter's configuration register 1
/// at start-up and starts conversions once; the converter then converts
/// continuously, giving one fresh conversion for every 1 ms control-loop
/// sample (`[sensors] main_sample_period`).
///
/// Why: the table's main reading lag (`main_reading_lag_calc`, 4.5 ms) is
/// the tap filter (about 1.5 ms) plus the converter's digital filter
/// settling over 3 conversion periods at 1,000 samples/s or more
/// (`main_adc_data_rate`). At a slower rate the reading would lag the
/// capacitor by more than the 5 ms requirement, and the stop-miss and
/// over-voltage bands (which include that lag) would no longer hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MainAdcSettings {
    /// Conversion rate, samples per second, in the converter's normal
    /// (not duty-cycle, not turbo) mode.
    pub data_rate_sps: u16,
    /// Continuous conversion (not single-shot).
    pub continuous: bool,
}

/// The normal-mode data rates of the ADS1220 in the order of its `DR[2:0]`
/// field. From memory of the ADS1220 data sheet (SBAS501) register map,
/// NOT re-read for this change, like the table's own source for
/// `main_adc_data_rate` [UNVERIFIED].
const ADS1220_NORMAL_RATES_SPS: [u16; 7] = [20, 45, 90, 175, 330, 600, 1_000];

impl MainAdcSettings {
    /// The settings the firmware uses: continuous conversion at the table's
    /// minimum rate (`[sensors] main_adc_data_rate`, 1,000 SPS).
    pub const FIRMWARE: MainAdcSettings = MainAdcSettings {
        data_rate_sps: aed_types::figures::sensors::main_adc_data_rate::MIN as u16,
        continuous: true,
    };

    /// The value of the converter's configuration register 1 for these
    /// settings: `DR[2:0]` in bits 7-5, `MODE[1:0]` = 00 (normal) in bits
    /// 4-3, `CM` (continuous) in bit 2, temperature sensor and burn-out
    /// sources off. `None` if the rate is not one the converter has in
    /// normal mode (layout from memory of SBAS501 [UNVERIFIED]).
    #[must_use]
    pub fn config1(self) -> Option<u8> {
        let dr = ADS1220_NORMAL_RATES_SPS
            .iter()
            .position(|r| *r == self.data_rate_sps)?;
        let dr = u8::try_from(dr).ok()?;
        Some((dr << 5) | if self.continuous { 0b100 } else { 0 })
    }

    /// One conversion period, µs.
    #[must_use]
    pub const fn period_us(self) -> u32 {
        if self.data_rate_sps == 0 {
            return u32::MAX;
        }
        1_000_000 / self.data_rate_sps as u32
    }
}

/// State of the battery as the power monitor reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryStatus {
    /// Enough charge for a full rescue.
    Good,
    /// Low: the device keeps working but says so.
    Low,
    /// Too low to charge the capacitor: a fault.
    Depleted,
}

/// State of the pad set plugged into the device (pads stay plugged in).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadCartridge {
    /// Pads present and within date.
    Ok,
    /// No pads plugged in.
    Missing,
    /// Pads plugged in but past their use-by date.
    Expired,
    /// Pads plugged in that have used up their heat allowance (D-52). The
    /// board reports this when [`crate::Standby::pads_heat_worn`] says so.
    /// Advisory in a rescue, like expired pads.
    HeatWorn,
}

/// What the shock hardware's sequence logic reports (decision D-59). Each
/// controller reads it on its own input; neither relies on the other's view.
///
/// One shock is one **sequence**: both consents present, then the
/// interlock rail rises, the patient relay moves the pads from the
/// measuring front ends to the output bridge, the main controller's timer
/// runs the phases, and at the first conducting moment the hardware latches
/// "sequence active". From then on it completes the planned pulse whatever
/// the request and permit lines do, limited only by a non-retriggerable
/// hardware time cap and the over-current trip. When it ends, drive is
/// removed, the relay returns the pads to the front ends, and the hardware
/// locks out until both consents have been fully removed: one sequence per
/// permit. The rules are written out in [`crate::interlock`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceStatus {
    /// No sequence: rail down, relay at rest (pads on the front ends), not
    /// locked out.
    Idle,
    /// Both consents present and the rail up; the relay is moving or has
    /// moved the pads to the bridge; no current has flowed yet. Removing a
    /// consent now still stops everything.
    Armed,
    /// The sequence latch is set: the pulse is running and will complete
    /// whatever the consent lines do.
    Active,
    /// The sequence has ended, in this way. Drive is removed and the relay
    /// is returning (or has returned) the pads to the front ends. Locked
    /// out until both consents are removed.
    Ended(SequenceEnd),
    /// The rail was removed before any sequence started because the
    /// hardware's own limit on how long a permit may hold the rail up ran
    /// out. Locked out until both consents are removed.
    LockedOut,
}

impl SequenceStatus {
    /// True once current has flowed in this sequence (active or ended).
    #[must_use]
    pub const fn started(self) -> bool {
        matches!(self, SequenceStatus::Active | SequenceStatus::Ended(_))
    }

    /// True while the hardware refuses a new sequence until both consents
    /// have been removed.
    #[must_use]
    pub const fn locked_out(self) -> bool {
        matches!(self, SequenceStatus::Ended(_) | SequenceStatus::LockedOut)
    }
}

/// How a sequence ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceEnd {
    /// The last planned phase ended normally.
    Completed,
    /// The non-retriggerable hardware time cap expired first and cut the
    /// drive (for example a stuck phase timer).
    TimeCapTripped,
    /// The over-current trip cut the drive.
    OverCurrentTripped,
    /// A per-phase hardware cap cut the drive (D-63): phase 1 or phase 2
    /// ran longer than its own limit (for example a main controller that
    /// froze with a low side commanded on).
    PhaseCapTripped,
    /// Another hardware fault latch ended it (v0.3): idle current (a
    /// shorted low side), the bridge supply under-voltage, or the low-side
    /// driver supply monitor (`LSD_OK`).
    HardwareFault,
}

/// The four "held" sensors of the two discharge paths (design v0.3, change
/// I-4): two per path, each on its own line, read back by the main
/// controller (`HOLD_RB_A_N`, `HOLD_RB_A2_N`, `HOLD_RB_B_N`,
/// `HOLD_RB_B2_N`). `true` means that sensor reads "held" (path open, not
/// discharging). The hardware's `HOLD_OK` needs all four. The two sensors
/// of one path can disagree (one has failed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HoldReadback {
    /// Path A (the main controller's), first sensor.
    pub a1: bool,
    /// Path A, second sensor.
    pub a2: bool,
    /// Path B (the supervisor's), first sensor.
    pub b1: bool,
    /// Path B, second sensor.
    pub b2: bool,
}

impl HoldReadback {
    /// All four read "held".
    #[must_use]
    pub const fn all_held(self) -> bool {
        self.a1 && self.a2 && self.b1 && self.b2
    }
    /// Both sensors of path A read "held".
    #[must_use]
    pub const fn a_held(self) -> bool {
        self.a1 && self.a2
    }
    /// Both sensors of path A read "not held".
    #[must_use]
    pub const fn a_released(self) -> bool {
        !self.a1 && !self.a2
    }
    /// Both sensors of path B read "held".
    #[must_use]
    pub const fn b_held(self) -> bool {
        self.b1 && self.b2
    }
    /// Both sensors of path B read "not held".
    #[must_use]
    pub const fn b_released(self) -> bool {
        !self.b1 && !self.b2
    }
    /// None of the four reads "held".
    #[must_use]
    pub const fn none_held(self) -> bool {
        self.a_released() && self.b_released()
    }
}

/// A self-test request that is not an ordinary sequence (D-62, HARDWARE_DESIGN
/// §B14.5), run by the delivery sequencer under the REAL permit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    /// T-3: move the patient relay to the bridge and hold it there for
    /// this many ms; command no switch.
    RelayMove {
        /// How long `RELAY_CMD` is held, ms.
        hold_ms: u32,
    },
    /// T-4: move the relay, then command a low side WITHOUT its high-side
    /// lead. The hardware must refuse the start.
    StartWithoutLead,
    /// T-5: a full shock-mode sequence (1 ms, 0.5 ms gap, 1 ms) with the
    /// pads read open by both controllers, only while the main
    /// controller's own reading counts as empty.
    DryRun,
    /// FW-16 (T-12), under the TEST permit: close the test relay, then
    /// hold `CMD_HA` (the high-side lead) for this many ms with no low
    /// side, so that an idle-current injection can be made during it.
    LeadHold {
        /// How long `CMD_HA` is held, ms.
        hold_ms: u32,
    },
}

/// Where the patient relay's position sense says the pads are connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelayPosition {
    /// At rest: pads on the heart-signal and pad-resistance front ends.
    /// The only position in which pad and heart readings mean anything.
    FrontEnds,
    /// Pads on the output bridge.
    Bridge,
    /// Neither contact confirmed: moving, bouncing, or a sense fault.
    Between,
}

/// One step of the bridge switch test (D-61), run only under a test permit,
/// at low voltage, into the device's internal test load (never the pads:
/// the patient relay cannot move under a test permit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeTestStep {
    /// Low-side switch of leg A.
    LowSideA,
    /// Low-side switch of leg B.
    LowSideB,
    /// High-side switch of leg A.
    HighSideA,
    /// High-side switch of leg B.
    HighSideB,
}

impl BridgeTestStep {
    /// Every step, in the order the self-test runs them.
    pub const ALL: [BridgeTestStep; 4] = [
        BridgeTestStep::LowSideA,
        BridgeTestStep::LowSideB,
        BridgeTestStep::HighSideA,
        BridgeTestStep::HighSideB,
    ];
}

/// What one bridge test step found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeTestOutcome {
    /// The switch turned on and off as commanded.
    Pass,
    /// Commanded on, it did not conduct (failed open, or its drive failed).
    DoesNotTurnOn,
    /// Commanded off, it still conducted (shorted, or its drive is stuck on).
    DoesNotTurnOff,
    /// The hardware could not run the step: the test rail was not up (no
    /// test permit, capacitor above the test limit) or a sequence was
    /// running.
    Refused,
}

/// The result of one bridge test step, as the board layer measures it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BridgeTestResult {
    /// The board layer's own verdict ([`BridgeTestOutcome::Refused`] if it
    /// could not run the step; otherwise what its gate-drive readback saw).
    pub outcome: BridgeTestOutcome,
    /// FW-14: `I_SHOCK` with the switch under test commanded ON together
    /// with its partner across the test load, mA. The firmware judges it
    /// (it must be at least [`crate::Config::current_present_ma`]); it is
    /// only meaningful with the capacitor at the bridge-test voltage.
    pub measurement: u16,
    /// FW-14: `I_SHOCK` with the switch under test commanded OFF and its
    /// partner still on, mA (must be below the present threshold).
    pub off_ma: u16,
}

/// FW-16 (design §B14.5 T-12, J-3): the three injection lines the
/// supervisor drives (`BTI_OC`, `BTI_IF`, `BTI_IS`, sheet 13). Each reaches
/// its comparator only while `TEST_MODE` is high (an AND gate on sheet 13)
/// and can only push it towards tripping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeInjection {
    /// `BTI_OC` into the 80 A over-current comparator.
    OverCurrent,
    /// `BTI_IF` into the fast (3 A) idle-current comparator.
    IdleFast,
    /// `BTI_IS` into the slow (5 A) idle-current comparator.
    IdleSlow,
}

impl BridgeInjection {
    /// Every line, in the order T-12 tests them.
    pub const ALL: [BridgeInjection; 3] = [
        BridgeInjection::OverCurrent,
        BridgeInjection::IdleFast,
        BridgeInjection::IdleSlow,
    ];
}

/// FW-16 / FW-14: the bridge's fault and current lines as the main
/// controller samples them (every ms in the self-test).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BridgeMonitor {
    /// `BR_FAULT_N` reads low: a sheet-12 fault latch is set (over-current,
    /// idle current, rail collapse, a cap).
    pub fault: bool,
    /// `I_SHOCK`, mA (24.0 mV/A, `[thresholds.bridge] i_shock_scale`).
    pub current_ma: u16,
    /// `OUT_A_TAP` (1:1,000), as capacitor-side volts.
    pub out_a: Volts,
}

/// The charger's two hardware stop comparators read back (design revision
/// 0.4, D-68, sheet 10): `CHG_STOP_A_N` and `CHG_STOP_C_N`. `true` means the
/// line reads LOW: that comparator says the capacitor is at its stop and
/// the charger is held off. Each has about 2.6 V of hysteresis (system
/// figures `[charger.stop] hysteresis`), so it reads "at stop" until the
/// capacitor has drooped that far below the stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChargerStops {
    /// The adult comparator (in the chain in both modes).
    pub adult: bool,
    /// The child comparator (in the chain only with the child stop selected).
    pub child: bool,
}

impl ChargerStops {
    /// The stop that ends the charge with the charger's selection set to
    /// `ceiling` (the switch's second contact, D-60): the child stop if
    /// child is selected (the adult one, higher, is then a backstop), the
    /// adult stop otherwise.
    #[must_use]
    pub const fn selected(self, ceiling: PatientMode) -> bool {
        match ceiling {
            PatientMode::Adult => self.adult,
            PatientMode::Child => self.child || self.adult,
        }
    }
}

/// FW5-2 (rev 0.5, K-2, contract issue 7): the three inputs by which the
/// main controller reads back sheet 09's two permit gates and the
/// low-voltage signal. Each field is the LEVEL of the line (`true` = high).
///
/// * `CHILD_OK_RB_N` (PE8) and `DRY_OK_RB_N` (PE10): U944 (SN74LVC2G06,
///   inverting open drain on 5V0_SYS) pulls the line LOW when that gate
///   PASSES; R436/R437 47 kΩ pull it up to 3V3_MAIN otherwise. So a line
///   reads high when the gate blocks, when U944 is dead and when 5V0_SYS is
///   off: a dead readback can never read "passing".
/// * `LOWV_OK` (PE12, through R438 100 kΩ): HIGH while the capacitor is
///   below 50.4–57.0 V on the main's chain (`[limits] lowv_ok`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermitGateReadback {
    /// `CHILD_OK_RB_N` reads high (child gate blocking, or no readback).
    pub child_ok_rb_n: bool,
    /// `DRY_OK_RB_N` reads high (dry-run gate blocking, or no readback).
    pub dry_ok_rb_n: bool,
    /// `LOWV_OK` reads high (capacitor below the low-voltage level).
    pub lowv_ok: bool,
}

impl PermitGateReadback {
    /// The child delivery gate (`CHILD_OK`) reads "passing".
    #[must_use]
    pub const fn child_passes(self) -> bool {
        !self.child_ok_rb_n
    }
    /// The dry-run gate (`DRY_OK`) reads "passing".
    #[must_use]
    pub const fn dry_passes(self) -> bool {
        !self.dry_ok_rb_n
    }
}

/// FW5-2: how the board-support layer must set up one main-controller input
/// pin. Written down here because the pin choice carries a hazard: PE8,
/// PE10 and PE12 also carry TIM1's complementary outputs in alternate
/// function 1 (contract issue 7; rev5-changes §R16 item 3), which the
/// firmware must never select there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpioInput {
    /// The net name on sheet 04.
    pub net: &'static str,
    /// GPIO port letter.
    pub port: char,
    /// Pin number in the port.
    pub pin: u8,
    /// U401 package pin (STM32U585, contract issue 7).
    pub package_pin: u16,
    /// Alternate function to select: always `None` here (plain GPIO input,
    /// `MODER` = 00). Never `Some(1)` (TIM1 complementary outputs).
    pub alternate_function: Option<u8>,
    /// The pin's internal pull resistor (`PUPDR`). See [`InputPull`].
    pub internal_pull: InputPull,
}

/// The STM32's internal pull resistor on an input pin (`GPIOx_PUPDR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputPull {
    /// No internal pull (`PUPDR` = 00).
    None,
    /// Internal pull-up to the pin's supply (`PUPDR` = 01; ≈ 40 kΩ [BK]).
    Up,
}

/// FW5-2: the three permit-gate readback inputs as the board layer must
/// configure them (contract issue 7, HARDWARE_DESIGN v0.5.1 §V5.2).
///
/// K-44 (review 4 N-1, HARDWARE_DESIGN §V5.12): `CHILD_OK_RB_N` and
/// `DRY_OK_RB_N` also take the STM32's internal pull-up, in parallel with
/// the board's R436 / R437 (47 kΩ to 3V3_MAIN). With R436 or R437 open the
/// line would otherwise float while U944 lets go (gate blocking, U944 dead,
/// 5V0_SYS off) and could read "passing"; with the internal pull-up it still
/// reads "blocking", so that single fault is benign. Open hardware point
/// (WP-B to confirm, §V5.12 N-1): U944's sink current in the "passing" state
/// with both pull-ups (≤ ≈ 150 µA) is above the 100 µA row of its VOL table.
/// `LOWV_OK` keeps no internal pull: it is push-pull (U703 on 07) through
/// R438, and its one default is R949 on 09 (R8).
pub const PERMIT_GATE_INPUTS: [GpioInput; 3] = [
    GpioInput {
        net: "CHILD_OK_RB_N",
        port: 'E',
        pin: 8,
        package_pin: 59,
        alternate_function: None,
        internal_pull: InputPull::Up,
    },
    GpioInput {
        net: "DRY_OK_RB_N",
        port: 'E',
        pin: 10,
        package_pin: 63,
        alternate_function: None,
        internal_pull: InputPull::Up,
    },
    GpioInput {
        net: "LOWV_OK",
        port: 'E',
        pin: 12,
        package_pin: 65,
        alternate_function: None,
        internal_pull: InputPull::None,
    },
];

/// Everything the MAIN controller can see and do.
pub trait MainHardware {
    /// The main controller's clock.
    fn now(&self) -> Millis;
    /// Resistance between the pads right now. Pads that are off read very high.
    fn pad_resistance(&mut self) -> Ohms;
    /// Capacitor voltage on the main controller's sensor.
    fn capacitor_voltage(&mut self) -> Volts;
    /// `Some(_)`: raise `CHG_SESSION` and `CHG_RUN` (the charger runs until
    /// its OWN hardware stop of the selected mode acts, D-68); `None`: lower
    /// both. The voltage is the firmware's plan, for the record only: since
    /// revision 0.4 the charger has no set point the firmware can give it
    /// (its FB pin is grounded) and the firmware no longer stops the charge
    /// on its reading. See [`MainHardware::charger_stops`].
    fn set_charger(&mut self, target: Option<Volts>);
    /// The charger's hardware stop comparators (v0.4, D-68).
    fn charger_stops(&mut self) -> ChargerStops;
    /// Drive `CHG_TEST` (v0.4): scales the charger's sense by 5.647 so both
    /// stops act at about 349 V (adult) and 204 V (child), for the daily
    /// ratio test (FW-15 T-10).
    fn set_charger_test(&mut self, on: bool);
    /// Hold the discharge path open (`true`, capacitor may stay charged) or
    /// release it (`false`, capacitor empties into the internal load).
    ///
    /// Board-layer rules from design v0.3 (change order FW-11, rev3
    /// simulation notes §2): the hold clock `HOLD_M_CLK` runs at
    /// **1.5 kHz ± 10 %** (outside about 1.35–1.65 kHz an aged sensor in the
    /// cold reads "held" only on the ripple peaks) and is always stopped
    /// **low** (stopped high, the path does not release for more than
    /// 30 ms). "Held" may take up to 35 ms after the clock starts and "not
    /// held" up to 25 ms after it stops; see [`MainHardware::hold_readback`].
    fn set_discharge_hold(&mut self, hold: bool);
    /// `CHG_DONE_N` read back: the charger CHIP has ended a charge by
    /// ITSELF. Normal charges end at the stop comparators (D-68,
    /// [`MainHardware::charger_stops`]), so this happens only when the
    /// chip's last-resort primary-side over-voltage trip fired
    /// (2,116–2,316 V simulated, system figures `[limits] primary_trip`). The
    /// firmware then empties the capacitor and never restarts the charger
    /// (it would refill to that level, beyond the capacitor's short surge
    /// rating, D-65).
    fn charger_done(&mut self) -> bool;
    /// The four "held" sensors (v0.3, I-4). See [`HoldReadback`].
    fn hold_readback(&mut self) -> HoldReadback;
    /// Raise (`true`) or lower (`false`) `K_SUPPLY_EN`, the patient-relay
    /// coil supply and its reservoir (change order FW-12, I-15). It must be
    /// up at least [`crate::Config::coil_supply_lead_ms`] before the relay
    /// is commanded: without it the relay does not move, and with a
    /// reservoir not yet full it moves slowly and loads the battery.
    fn set_coil_supply(&mut self, on: bool);
    /// Raise the request line for a self-test probe of the real-permit path
    /// (D-62). The board layer's delivery sequencer runs it. Withdrawn
    /// with [`MainHardware::withdraw_shock_request`].
    fn request_probe(&mut self, probe: Probe);
    /// Raise the shock request line. With `Some(plan)` the plan's phase
    /// timings are loaded into the main controller's phase timer, which the
    /// hardware starts by itself once the interlock rail is up and the
    /// patient relay reads [`RelayPosition::Bridge`] (or, under a test
    /// permit, once the rail is up). With `None` the line is raised with no
    /// sequence loaded: the self-test uses that to probe the interlock and
    /// to hold the test rail up for the bridge switch steps. Called once per
    /// shock.
    fn request_shock(&mut self, plan: Option<&ShockPlan>);
    /// Lower the shock request line. Safe to call at any time, repeatedly.
    /// Has no effect on a sequence the hardware has already latched (D-59).
    fn withdraw_shock_request(&mut self);
    /// The hardware's sequence status, read from the bridge sheet directly
    /// (not through the supervisor).
    fn sequence_status(&mut self) -> SequenceStatus;
    /// The patient relay's position sense.
    fn patient_relay(&mut self) -> RelayPosition;
    /// FW-11 (c): the `DRY_RUN` line as the main reads it back. The
    /// supervisor raises it only for self-test steps T-1…T-5; in a rescue
    /// the main refuses to raise its shock request unless it reads low.
    fn dry_run(&mut self) -> bool;
    /// FW5-2: `CHILD_OK_RB_N`, `DRY_OK_RB_N` and `LOWV_OK` now (plain GPIO
    /// inputs PE8, PE10, PE12; see [`PERMIT_GATE_INPUTS`]).
    fn permit_gates(&mut self) -> PermitGateReadback;
    /// FW-9 (S-3): how long `SEQ_ACT_M_N` was low (sequence active) in the
    /// last sequence that has ended, µs, measured by the board layer with a
    /// timer input capture on both edges (resolution 0.1 ms or better).
    /// `None` if no sequence has been captured.
    fn sequence_capture_us(&mut self) -> Option<u32>;
    /// FW5-7 (K-25): the board layer's relay rule P-7 found `I_SHOCK` at or
    /// above 1 A at `SEQ_DONE_M_N` + 2 ms in the last sequence ("current
    /// after the end": current keeps flowing after the hardware ended the
    /// shock, which needs two failed switches). Stays true until the board
    /// layer loads its next sequence.
    fn current_after_end(&mut self) -> bool;
    /// Run one bridge switch test step (D-61) and report the result. Only
    /// meaningful while the test rail is up: request raised with no
    /// sequence (`request_shock(None)`) under the supervisor's test permit.
    /// Otherwise the board layer returns [`BridgeTestOutcome::Refused`].
    /// The step's drive is separate from the phase timer and must not set
    /// the sequence latch (a hardware requirement; see the crate README).
    fn bridge_test_step(&mut self, step: BridgeTestStep) -> BridgeTestResult;
    /// FW-16: `BR_FAULT_N`, `I_SHOCK` and `OUT_A_TAP` now.
    fn bridge_monitor(&mut self) -> BridgeMonitor;
    /// True while the cancel control is pressed.
    fn cancel_pressed(&mut self) -> bool;
    /// The position of the adult/child switch, from its primary contact
    /// (the one the firmware has always read).
    fn patient_mode(&mut self) -> PatientMode;
    /// The position the switch's SECOND contact reports: the one that sets
    /// the charger's hardware voltage ceiling, read back (D-60, review
    /// R-8). It should always equal [`MainHardware::patient_mode`].
    fn patient_mode_ceiling(&mut self) -> PatientMode;
    /// The battery as the power monitor sees it now.
    fn battery(&mut self) -> BatteryStatus;
    /// Put the battery under a realistic load briefly and report the result
    /// (used by the self-test).
    fn battery_under_load(&mut self) -> BatteryStatus;
    /// State of the plugged-in pad set (presence and use-by date).
    fn pad_cartridge(&mut self) -> PadCartridge;
    /// The main controller's own temperature readings (D-48): both cells,
    /// the capacitor, next to the pads and the board. The supervisor's slot
    /// ([`crate::heat::TempPoint::Supervisor`]) is left `None`; its reading
    /// arrives in the supervisor's report. `None` where a sensor did not
    /// answer.
    fn temperatures(&mut self) -> SensorSet;
    /// Speak and show a prompt.
    fn prompt(&mut self, prompt: Prompt);
    /// One beat of the CPR compression metronome (a click or tone).
    fn metronome_beat(&mut self);
    /// Set the ready / not-ready indicator.
    fn set_ready_indicator(&mut self, ready: bool);
    /// Send a status (heartbeat) message to the supervisor.
    fn send_status(&mut self, status: &MainStatus);
    /// The latest report from the supervisor not yet read, if any.
    fn supervisor_report(&mut self) -> Option<SupervisorReport>;
}

/// Everything the SUPERVISOR can see and do. It is a different chip with its
/// own sensors; nothing here is shared with [`MainHardware`].
pub trait SupervisorHardware {
    /// The supervisor's own clock.
    fn now(&self) -> Millis;
    /// Capacitor voltage on the supervisor's own, independent sensor.
    fn capacitor_voltage(&mut self) -> Volts;
    /// Pad resistance on the supervisor's own measurement.
    fn pad_resistance(&mut self) -> Ohms;
    /// The supervisor's own view of the cancel control.
    fn cancel_pressed(&mut self) -> bool;
    /// The supervisor's own temperature sensor on the capacitor body, read
    /// through its own converter (D-48, parts study R-H1), or `None` if it
    /// did not answer.
    fn temperature(&mut self) -> Option<DeciC>;
    /// Raise (`true`) or lower (`false`) the shock permit line.
    fn set_permit(&mut self, permit: bool);
    /// Raise (`true`) or lower (`false`) `OVP_TEST`: since design v0.4.1 it
    /// lowers the over-voltage latch's trip to about 1,503 V (`[limits]
    /// ovp_test_trip`) for the weekly level test T-6.
    fn set_ovp_test(&mut self, on: bool);
    /// Drive `OVP_RST`. The latch is released by a RISING EDGE only; a line
    /// held high does not keep it clear.
    fn set_ovp_reset(&mut self, high: bool);
    /// `OVP_TRIP` read back: the hardware over-voltage latch is set (it
    /// then forces both discharge paths to release).
    fn ovp_tripped(&mut self) -> bool;
    /// `CHILD_V_OK` read back (v0.4, sheet 08): high while the capacitor is
    /// below the child delivery gate (≈ 1,251 V on the supervisor's chain).
    fn child_v_ok(&mut self) -> bool;
    /// FW-11 (c): drive `DRY_RUN` (sheet 09: with it high, the real permit
    /// needs `LOWV_OK`, i.e. an empty capacitor).
    fn set_dry_run(&mut self, on: bool);
    /// FW-16: drive the three bridge injection lines: `Some(line)` raises
    /// that one alone, `None` lowers all three. They act only while the
    /// hardware is in test mode.
    fn set_bridge_injection(&mut self, line: Option<BridgeInjection>);
    /// Raise (`true`) or lower (`false`) the TEST permit line (D-61). It
    /// lets the interlock rail rise for the self-test only while the
    /// capacitor is below the hardware's own test-voltage limit, never
    /// powers the patient relay, and with the shock permit also present
    /// gives neither (a hardware requirement).
    fn set_test_permit(&mut self, on: bool);
    /// The hardware's sequence status, on the supervisor's own input.
    fn sequence_status(&mut self) -> SequenceStatus;
    /// Hold the discharge path open (`true`) or release it (`false`).
    fn set_discharge_hold(&mut self, hold: bool);
    /// The latest status message from the main controller not yet read, if any.
    fn receive_status(&mut self) -> Option<MainStatus>;
    /// Send a report back to the main controller.
    fn send_report(&mut self, report: &SupervisorReport);
    /// Switch the supervisor's own fault alarm on (`true`) or off (`false`).
    ///
    /// A dedicated buzzer and light, wired to the supervisor alone and
    /// labelled on the case (for example "Device fault. No shocks. Continue
    /// CPR."), so that a device whose main controller has died is never
    /// silent. The supervisor switches it on whenever it has a latched fault,
    /// and if the main controller has never sent a message since switch-on.
    fn set_fault_alarm(&mut self, on: bool);
}
