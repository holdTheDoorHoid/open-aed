# Capture notes — WP-F storage (sheet `11_hv_storage`)

> **NOT FOR CONSTRUCTION — unreviewed design.** HIGH VOLTAGE (up to 2,200 V). This page describes a circuit
> diagram for review. It has not been built, simulated in SPICE or measured, and it has not been reviewed by a
> qualified high-voltage or medical-device engineer. Nothing here tells anyone to build, power, probe or test
> anything (SAFETY.md §2a, CLAUDE.md rule 2), and nothing here is safe or ready for use on a person or animal.

Captured 27 November 2026 against contract issue 2 and `docs/HARDWARE_DESIGN.md` v0.2. Pin table:
`hardware/aed-main/specs/11_hv_storage.toml`; custom symbols: `hardware/lib/src/aed_storage.toml`.
Labels used below: **[DS]** read from the maker's datasheet (named in the part list), **[CALC]** my arithmetic,
**[SIM]** my own *behavioural* time-step model (idealised diodes and switches, written for this capture; **not
SPICE, not measured**), **[EST]** estimate, **[UNVERIFIED]** not confirmed.

## 1. What is on this sheet, in plain language

This page is the part of the device that holds the energy and guarantees it can always be let out. The big
capacitor itself sits off the board on two terminals (J1101). Across it are, permanently, a slow "bleeder"
resistor chain and two separate measuring chains (one read by each controller). Also across it are two
**discharge paths**, A and B. Each path is three power resistors in series with a stack of four special
transistors that **conduct unless they are actively held off** — so with no power at all, the capacitor empties
through them. Path A is held off only by the main controller's clock signal, path B only by the supervisor's.
Each clock drives a small "charge pump" that makes a negative voltage to hold its stack off; when the clock
stops, a release circuit dumps that voltage quickly and the stack conducts. A light-coupled sensor (an
optocoupler) on each stack tells the interlock "held" **only** while the hold voltage is really present — a dead,
missing or unplugged sensor reads "not held", which blocks charging. A second optocoupler per stack lets the
supervisor's hardware over-voltage comparator force both stacks on regardless of what either controller is doing.
The capacitor's negative side (`HV_RTN`) joins the electronics ground at one point through two separate copper
bonds.

## 2. Part list

182 parts, 115 nets (395 pin connections), all on this sheet. Datasheets were read on 27 Nov 2026. Littelfuse,
Infineon, Vishay, Toshiba, Ohmite and Nexperia refuse automated downloads; I read their own PDFs through the
built-in browser on the maker's site (text extracted in the page), except where noted.

| Refs (A / B) | Qty | Part | Maker, MPN | Datasheet (read 27 Nov 2026) |
|---|---:|---|---|---|
| J1101 | 1 | capacitor terminals, 2 pins | **TBD** (depends on the made-to-order capacitor's terminations) | PARTS_STUDY Appendix A |
| J1102 | 1 | case-NTC connector, 4 pins | JST B4B-PH-K-S(LF)(SN) | jst-mfg.com ePH.pdf |
| NT1101, NT1102 | 2 | net ties HV_RTN–GND | copper | — |
| Q1101–Q1104 / Q1105–Q1108 | 8 | depletion MOSFET 1,000 V | Littelfuse/IXYS **IXTT10N100D2** | littelfuse.com assetdocs (DS100326A(4/17), "Preliminary") — Littelfuse's own site via browser |
| R1101–R1103 / R1104–R1106 | 6 | dump resistor 1.5 kΩ 10 % ceramic composition | Ohmite **EY152KE** | Ohmite catalogue page (ohmite.com/catalog/ey-series); the linked PDF on ohmite.com returns an HTML page, so the series sheet was read from the DirectIndustry copy of Ohmite's catalogue |
| R1107–R1110 / R1111–R1114 | 8 | sharing string 10 MΩ 1 % 2512 | Stackpole **HVCR2512FTD10M0** | seielect.com sei-hvcr.pdf (rev 9/22/2025) |
| C1101–C1104 / C1105–C1108 | 8 | speed-up 3.3 nF 2 kV C0G 2220 | KEMET **C2220C332JGGACTU** | KEMET C0G HV SMD (C1009, 12/16/2024) |
| R1115–R1117 / R1118–R1120 | 6 | upper-gate 100 kΩ 2512 HV | Stackpole **RVC2512FT100K** | sei-rvc.pdf |
| R1121–R1123 / R1124–R1126 | 6 | upper gate-source 10 MΩ 0603 | Yageo RC0603FR-0710ML | Yageo RC series |
| D1101–D1104 / D1105–D1108 | 8 | gate TVS 15 V bidirectional | Littelfuse **SMF15CA** | littelfuse.com SMF series (Revised 11/02/23), via browser |
| C1111–C1114, C1115–C1117 / C1118–C1121, C1122–C1124 | 14 | pump and hold 2.2 µF 25 V X7R 0805 | KEMET C0805C225K3RACTU | KEMET X7R SMD **[UNVERIFIED that this exact code is stocked]** |
| D1109–D1112 / D1113–D1116 | 8 | pump Schottky pair | Diodes Inc. **BAT54S-7-F** | diodes.com DS11005 Rev 35-2 |
| C1109 / C1110 | 2 | reservoir 3.3 µF 25 V X7R 1206 | KEMET C1206C335K3RACTU | KEMET X7R **[UNVERIFIED code]** |
| R1127+R1128 / R1129+R1130 | 4 | gate-source 680 k + 330 k (1.01 MΩ, 1:3 test tap) | Yageo RC0603 | Yageo |
| R1131 / R1132 | 2 | `HOLD_*_DRV` default 100 k to GND | Yageo RC0603 | Yageo |
| R1133 / R1134 | 2 | pump clock series 10 Ω | Yageo RC0603 | Yageo |
| Q1109 / Q1110 | 2 | release switch N-MOSFET | onsemi **BSS138** | onsemi bss138-d.pdf |
| Q1112 / Q1113 | 2 | release pilot P-channel JFET (normally on) | onsemi **MMBFJ177LT1G** | onsemi mmbfj177lt1-d.pdf (Rev 9, Oct 2024) |
| R1188 / R1189 | 2 | release MOSFET gate-source 1 MΩ | Yageo RC0603 | Yageo |
| R1135 / R1136 | 2 | pilot-bias bleed 1.8 MΩ | Yageo RC0603 | Yageo |
| R1190, R1191 / R1192, R1193 | 4 | pilot-pump inner-node bleeds 2.2 MΩ | Yageo RC0603 | Yageo |
| C1125–C1130 / C1131–C1136 | 12 | pilot pump 3 × 10 nF, 2 × 4.7 nF, 1 × 2.2 nF C0G 50 V 0603 | KEMET C0603C103/472/222J5GACTU | KEMET C0G |
| D1117–D1119 / D1120–D1122 | 6 | pilot-pump low-leakage diode pair | Diodes Inc. **BAV199-7-F** | diodes.com BAV199 (DS30232 Rev 12-2) |
| U1101 / U1102 | 2 | **held** sensor, photo-Darlington | Toshiba **TLP187(TPL,E** | toshiba TLP187_datasheet_en_20260727 (Rev 6.0), via browser |
| R1137 / R1139 | 2 | held string series 3.9 kΩ | Yageo RC0603 | Yageo |
| D1125 / D1126 | 2 | held threshold zener 4.7 V (low-current) | onsemi **MMSZ4688T1G** | onsemi mmsz4678t1-d.pdf |
| R1138 / R1140 | 2 | LED shunt 22 kΩ | Yageo RC0603 | Yageo |
| U1103 / U1104 | 2 | over-voltage **force** opto | Toshiba TLP187(TPL,E | as above |
| R1141 / R1142, R1143, Q1111 | 4 | OVP LED resistors 240 Ω, `OVP_TRIP` default 100 k, LED switch BSS138 | Yageo; onsemi BSS138 | as above |
| R1144–R1151 | 8 | bleeder 2.49 MΩ 1 % 2512 | Stackpole **RVC2512FT2M49** | sei-rvc.pdf |
| R1152–R1161 | 10 | main string 4.02 MΩ 2512 | Stackpole **HVCR2512FTD4M02** (**not a standard value — see C-2**) | sei-hvcr.pdf |
| R1162, R1163 | 2 | main bottom leg 80.6 kΩ 0.1 % 1206 | Panasonic ERA-8AEB8062V | Panasonic ERA-xA |
| R1164, D1123, TP1101 | 3 | main tap 10 kΩ + clamp + test point | Yageo; TI **TPD1E01B04DPYR** | ti.com tpd1e01b04.pdf |
| R1165–R1184 | 20 | supervisor string 1.99 MΩ 0.1 % 25 ppm 1206 | Vishay **TNPV12061M99BEEA** | vishay.com doc 28881 (29-Apr-2026), via browser |
| R1185, R1186 | 2 | supervisor bottom leg 79.6 kΩ 0.1 % | Vishay TNPW120679K6BEEA | Vishay TNPW e3 |
| R1187, D1124, TP1102 | 3 | supervisor tap 10 kΩ + clamp + test point | as main | |
| TP1103–TP1106 | 4 | test points `HOLD_A_HELD_N`, `HOLD_B_HELD_N`, `STKA_GTP`, `STKB_GTP` | pads | §15 |

The test relay K1301 and the 200 Ω test load R1303 are assigned to sheet 13 by the contract (§2, §8) and are
**not** on this sheet.

## 3. The depletion stack: datasheet facts and checks

### 3.1 IXTT10N100D2 [DS, DS100326A(4/17), "Preliminary Technical Information"]

VDSX 1,000 V (TJ 25–150 °C); VGSX ±20 V continuous, VGSM ±30 V transient; PD 695 W (TC 25 °C); TJ −55…150 °C;
RthJC 0.18 K/W; weight 4 g (TO-268). VGS(off) **−2.5 to −4.5 V** (VDS 25 V, ID 1 mA). IDSX(off) ≤ 10 µA at VDS =
1,000 V, VGS = −5 V, 25 °C; ≤ 250 µA at 125 °C. RDS(on) ≤ 1.5 Ω at VGS = 0, ID = 5 A; ID(on) ≥ 10 A at VGS = 0,
VDS = 25 V. gfs 11/17 S. Ciss 5,320 pF, Coss 300 pF, Crss 70 pF (VGS −10 V, VDS 25 V). Qg 200 nC, Qgs 19 nC, Qgd 98 nC.
Body diode VSD ≤ 1.3 V at 10 A. **SOA specification: VDS 800 V, ID 0.22 A, TC 75 °C, tp 5 s (176 W).** Fig. 11
(normalised VGS(off) and BVDSX vs TJ, read from the curve): VGS(off) ≈ 0.93 at −20 °C, 1.00 at 25 °C, ≈ 1.05 at
60 °C; BVDSX ≈ 0.94 at −20 °C. Fig. 9: the cut-off moves more negative when hot. Fig. 16 (FBSOA, TC 75 °C) has a
**DC line**: power-limited (≈ 400 W) up to ≈ 300 V, then falling to ≈ 0.13–0.15 A at 1,000 V. Fig. 17: ZthJC ≈ 0.045
K/W at 1 ms, ≈ 0.10 at 10 ms, ≈ 0.16 at 100 ms, 0.18 at ≥ 1 s (curve readings).

Pinout: TO-268 terminals 1 Gate, 2 and 4 (tab) Drain, 3 Source. KiCad's TO-268-2 footprint numbers the tab pad 2
and has no centre-lead pad, so symbol pin 2 = drain = tab.

### 3.2 Cut-off margin [CALC]

Worst cut-off magnitude over −20…+60 °C: 4.5 V × 1.05 = **4.74 V** (hot); smallest: 2.5 V × 0.93 = **2.33 V**
(cold). Hold bias at the worst simulated corner −7.4 V [SIM] → **2.66 V beyond the worst cut-off**. The "held"
threshold (§5) sits at 5.49–7.00 V: at least **0.75 V beyond the worst cut-off**, so the sensor cannot read
"held" while the bottom device is at or above its cut-off; and at least **0.40 V inside** the worst hold level with
an end-of-life opto (1.0 V with a new one).

### 3.3 Static sharing [CALC]

String 4 × 10 MΩ from the stack top to `HV_RTN`, taps T1–T3. The gate of upper device k goes through 100 kΩ to tap
T(k−1); the device then sets its own source about |VGS(off)| above its gate, i.e. each upper device is a **source
follower of its tap**. Node voltages are fixed by the string, not by leakage: each device blocks V/4 (545 V at the
OVP comparator's top, 2,182 V) ± the cut-off spread (≤ 2.2 V). The stack's off-state leakage (≤ 10 µA at 25 °C;
≈ 30 µA at 60 °C by log interpolation **[EST]**; less at −7 V than at the −5 V test point) simply flows through the
followers; the only current the taps must supply is the gate network's (10 MΩ gate-source: 0.35 µA at 3.5 V; TVS
leakage ≤ 1 µA at 15 V, far less at 3.5 V) → tap error ≤ 0.35 µA × 10 MΩ ≈ 3.5 V of 545 V. String current 55 µA,
30 mW per 2512 element (rated 2 W, 3,000 V). The strings and the stack leakage form an extra, always-present
bleed path from `HV_CAP_P` (through the dump resistors) — they help, they cannot keep a hazardous voltage, and they
touch no node of the held sensing (which is only the bottom gate and `HV_RTN`).

**Finding F-1 (R-22 is not fixed by going to four devices).** With tap-referenced followers a **shorted** device
does not redistribute its share over three devices as the design says (727 V). If device k shorts, the device
below it (k−1) — or, for the top device, the one below the top — now blocks two tap intervals: **V/2 = 1,091 V at
2,182 V, 1,004 V at 2,008 V, 975 V at a normal 1,950 V charge**, against 1,000 V at 25 °C and ≈ 940 V at −20 °C.
A shorted string resistor does the same (it shorts one tap interval). The overstressed device most likely breaks
down and then fails short; the stack then conducts (the capacitor still empties) but the bottom gate is still
biased, so the sensor keeps reading "held" while the path is conducting: no hazard, but every charge then runs
into a conducting 4.5 kΩ path (charge time-out; τ fit). **Proposed fix (contract issue C-1):** five devices per
stack (shorted neighbour 2/5 × 2,182 = 873 V; at −20 °C 93 % of 940 V), or 1,500–1,700 V parts of the same D2
family (Littelfuse lists D2 depletion parts "up to 1,700 V"; part not checked), or a mid-stack voltage monitor.
I did not change the device count because the contract fixes eight IXTT10N100D2 and the reference block.

### 3.4 Dynamic sharing and the gate network [CALC/EST]

- 3.3 nF / 2 kV C0G across each string resistor = 11 × Coss(25 V) and far more than Coss at hundreds of volts.
  The contract §8 says 1 nF; §9 says "≥ 10 × Coss" — 1 nF is only 3.3 × the 300 pF datasheet value, so I chose
  3.3 nF (contract issue C-10). 545 V on a 2,000 V part; 2220 case so the pad gap (≈ 3.5–4 mm) exceeds the
  placeholder in-string spacing rule 0.6 + 0.005 × 545 = 3.3 mm [UNVERIFIED rule].
- **Release (turn-on):** the bottom device's gate rises; it starts to conduct, its drain falls a little, the
  follower above sees its VGS rise and conducts more, and so on: the upper devices stay followers of their taps
  while the taps (resistive + capacitive divider of the falling stack voltage) fall together, so each device keeps
  ≈ V_stack/4 throughout the transition. When fully on, each upper gate is pulled above its source and clamped by
  its TVS at ≈ 17–18.5 V (SMF15CA VBR 16.7–18.5 V, VC 24.4 V at 8.2 A; VGSX ±20 V, VGSM ±30 V); the 100 kΩ limits
  the clamp current. Every device conducts at VGS ≥ 0 (RDS(on) ≤ 1.5 Ω).
- **Re-hold (turn-off):** in normal use the hold is applied before charging (nothing to turn off). If a hold
  returns during a dump the bottom device turns off into the remaining current (≤ 0.485 A) and the followers
  re-take their tap shares; transient sharing is set by the 3.3 nF capacitors. **[SIM needed with the maker's
  model]**
- **Every device has a defined gate bias under any single open:** bottom gate — 1.01 MΩ to `HV_RTN`, TVS, release
  switch (three independent paths); upper gates — 100 kΩ to the tap **and** 10 MΩ gate-source (capture addition):
  if the 100 kΩ opens, VGS → 0 and the device conducts (= the "shorted device" case, F-1); if the 10 MΩ opens, the
  100 kΩ still defines it; if the TVS opens, only the clamp is lost (fault-case gate over-voltage possible).
- Upper-gate resistor stress: a few volts normally (follower); a fault that collapses the devices below puts up to
  the device's own share (545 V, 727 V with F-1) across it for < 1 ms (the 3.3 nF taps discharge through it,
  τ ≈ 0.7 ms, ≈ 2–9 mJ). RVC2512 100 kΩ: 316 V working, 790 V overload (2.5 × √(P·R)) [DS]: **pulse rating
  [UNVERIFIED]**.

### 3.5 Safe operating area and energy during a release [CALC/EST]

The stack turns on into up to 2,182 V through 4.5 kΩ. Linear-region power of the whole stack is at most
V²/(4R) = 2,182² / 18,000 = **265 W**, at a stack voltage of V/2 → **66 W per device at 273 V, 0.24 A**.

- **Normal release** (release switch working): the bottom gate crosses the ≈ 0.8 V linear window (Fig. 9:
  ≈ 0.5 A at 0.8 V above cut-off) in ≲ 1–2 ms [EST from the reservoir discharge rate]: ≤ 265 W × 2 ms ≈ 0.5 J for
  the stack, **≈ 0.13 J per device**; junction rise ≈ ZthJC(2 ms) × 66 W ≈ 0.06 × 66 ≈ 4 K. FBSOA (TC 75 °C) at 273 V:
  the 1 ms and 10 ms lines are far above 0.24 A. **Large margin.**
- **Release circuit failed** (gate decays only through 1.01 MΩ, τ = 3.3 s): crossing the linear window takes
  ≈ 3.3 s × 0.8/4 ≈ 0.7 s. Energy into the stack is bounded by the stored energy: in the V/2 regime about half the
  energy goes to the stack, ≈ 119 J at 2,182 V → **≈ 30 J per device over ≈ 0.5–1 s** at ≤ 66 W. The DC FBSOA line
  at 273 V is power-limited (≈ 400 W at TC 75 °C), and the guaranteed SOA point is 176 W for 5 s at 800 V, so
  66 W per device is inside the curves **provided the case stays ≤ 75 °C**. Thermal: ZthJC(1 s) × 66 W ≈ 12 K plus
  case heating ≈ 30 J / (≈ 1.6 J/K for a 4 g TO-268 with its copper) ≈ 19 K **[EST]**. Plausible on paper; this is
  a single-fault case and path B normally dumps the capacitor in parallel within ≈ 1 s. **Needs SPICE with the
  IXYS model and a PCB thermal model** (design §16 [SIM] item 4).
- **Fully on**, the "decaying 0.4–1 A for hundreds of ms": ≤ 0.485 A per path, VDS ≈ 0.7 V, 0.35 W per device,
  ∫I²R dt = 0.485² × 1.5 Ω × 0.225 s ≈ **0.08 J per device per dump** — trivial; the datasheet SOA is not the limit.
- One shorted device (F-1): the overstressed neighbour is in avalanche/breakdown, not linear operation; no SOA
  rating covers it (no avalanche rating given). Listed in the failure table.

## 4. Hold pumps, release, re-hold (stack A; B identical)

### 4.1 Why four stages (departure D-1) [CALC, SIM]

A single clock (`HOLD_A_DRV`, 0/3.3 V) can drive only a single-phase multiplier: each stage adds at most
Vclk − 2·VF. Three stages from 3.1 V with cold Schottky drops (BAT54S VF ≤ 0.32 V at 1 mA at 25 °C [DS]; ≈ 0.40 V
at −20 °C [EST, +2 mV/K]): 3 × 3.1 − 6 × 0.40 = **6.9 V unloaded** — the contract's "−7.0 V or more negative at
1.1 mA" cannot be met at the cold corner even with no load. My model of the contract's own 3-stage arrangement with
2.2 µF and 1.1 mA gives −6.1 V nominal [SIM]. A two-phase Dickson would need a complementary clock net that the
contract does not have. I therefore captured **four stages** (4 × BAT54S, 4 pump + 3 hold capacitors of 2.2 µF,
plus the 3.3 µF reservoir) **and** cut the load from ≈ 1.1 mA to ≈ 0.3–0.9 mA by using a photo-Darlington sensor
(§5).

Pump connections (stage k): pump capacitor from the clock to P_k; BAT54S pin 1 (A) = H_k, pin 3 (COM) = P_k, pin 2
(K) = H_(k−1) (H_0 = `HV_RTN`); hold capacitor H_k to `HV_RTN`; H_4 = the bottom gate `STKA_G` with the 3.3 µF
reservoir. All stage capacitors are referenced to `HV_RTN` at the stack; the pump capacitors are the only path from
the `GND`-referenced clock, so the pump keeps working if one star tie opens (R-9).

### 4.2 Simulated hold level [SIM — behavioural model, not SPICE]

Model: clock source 30–40 Ω + 10 Ω series, capacitors derated to 70 % at the hot/cold corners (X7R DC bias),
diode VF corners as above, Schottky leakage 1 µA/V at 60 °C [EST], held string as §5, 1.01 MΩ, release circuit as
§4.3.

| Corner | Hold level | Ripple | Clock current rms / peak |
|---|---|---|---|
| 25 °C, 3.3 V, 2 kHz | −8.7 V | 0.15 V | 6.5 / 12 mA |
| −20 °C, 3.1 V, 1 kHz | −7.4 V | 0.24 V | 4.3 / 11 mA |
| −20 °C, 3.1 V, 2 kHz | −7.7 V | 0.11 V | 4.2 / 8 mA |
| 60 °C, 3.2 V, 1 kHz | −7.8 V | 0.27 V | 6.2 / 16 mA |
| 60 °C, 3.2 V, 5 kHz | −8.5 V | 0.07 V | 6.0 / 8 mA |
| 3.5 V clock, fresh parts | −9.1 V | 0.32 V | 8.1 / 21 mA |

Rows 1, 2, 4 and 6 were re-run with the final release circuit and agree within 0.05 V; rows 3 and 5 and the ripple
and clock-current columns come from an earlier run with a 4.7 kΩ/10 kΩ held string (load within ≈ 0.1 mA of the
final one). The over-voltage-force result (§6) was also run before the release circuit was finalised; the release
circuit does not take part in it.

Maximum unloaded gate: 4 × 3.5 − 8 × 0.27 ≈ 11.8 V < 15 V TVS stand-off and ≪ VGSX 20 V. Capacitor DC stress ≤ 13 V
(25 V parts).

### 4.3 Release (departure D-3) [SIM]

The design's release — a depletion BSS126 across gate and source, held off by a small negative bias pumped from the
same clock and referenced to the gate node — was simulated first (BSS126, then the 30 Ω BSS139 of the same family).
Two physical problems appeared: (1) at 1 kHz a bias pump fast enough to collapse in a few ms cannot hold the
release device off against the BSS126/BSS139 threshold spread (−2.7…−1.6 V; hot −2.8 V); (2) once the gate node
starts to rise, the static pump capacitors see that rise as a clock edge and **pump the release device back off**
(the release stalled for > 40 ms). Captured instead:

- **Pilot Q1112, MMBFJ177 P-channel JFET — normally ON with no power** (IDSS 1.5–20 mA, VGS(off) **0.8–2.5 V**,
  rDS(on) ≤ 300 Ω, VDG −25 V, VGS 25 V [DS]). Source `HV_RTN`, drain `RLSA_NG`, gate `RLSA_JB`.
- Its gate bias comes from a **positive 3-stage BAV199 pump referenced to `HV_RTN`** (fixed), so the moving gate node
  cannot pump it. 10 nF pump capacitors, 4.7 nF inner hold capacitors each bled by 2.2 MΩ, 2.2 nF output with
  1.8 MΩ (τ = 4 ms). The inner bleeds are needed because a positive multi-stage pump stopped *low* otherwise keeps
  its output near the inner stage's voltage.
- **Switch Q1109, BSS138** (drain `HV_RTN`, source `STKA_G`, gate `RLSA_NG`, 1 MΩ gate-source R1188): when the pilot
  conducts it puts the whole hold voltage (7–9 V) on the BSS138 gate, which then empties the reservoir and any charge
  left in the pump at 3.5–6 Ω. The energy that turns it on is the charge it removes, so it needs no supply.
- **What releases the stack if the release circuit fails:** the 1.01 MΩ gate-source chain (τ = 3.3 s → conducting
  within ≈ 0.7–1.6 s) and, independently, the other stack. Pilot or BSS138 shorted → the stack can never be held
  (fails safe, found at switch-on).

Simulated times after the last clock edge (gate above −2.3 V = conducting even for the coldest device):

| Corner | Clock stopped | Gate > −2.3 V | "Not held" (LED < 0.19 mA) |
|---|---|---|---|
| 25 °C, 2 kHz, pilot VGS(off) 1.5 V | low | 13.9 ms | 11.4 ms |
| −20 °C, 1 kHz, pilot 2.5 V | low | 1.4 ms | 1.2 ms |
| 60 °C, 1 kHz, pilot 2.5 V | high | 16.4 ms | 9.0 ms |
| 3.5 V clock, pilot 0.8 V (slowest) | low | 21 ms | 17 ms |
| 3.5 V clock, pilot 0.8 V | high | > 30 ms (end of run) | 16 ms |

**The contract's "conducting ≤ 10 ms" and "not held ≤ 5 ms after the last edge" are not met at all corners** (C-7).
Neither is a safety limit in itself: the disarm limit is 3 s and the dump takes ≈ 0.9–1.8 s; the charger cut-off
(D-25) follows "not held" within ≈ 1–17 ms. A second weakness: with a pilot at the top of its VGS(off) spread
(2.5 V), at −20 °C and a 1 kHz clock the pilot bias only just exceeds VGS(off) (3.3 V at the end of a cycle), and a
re-hold after a release did not complete within the 30 ms simulated. That fails safe (stack conducts, "not held",
no charging) but is an availability risk at the 1 kHz end of the accepted band (C-7, doubt 2).

### 4.4 Re-hold and power-up [SIM]

From fully discharged pump capacitors (power-up) "held" appears 25–60 ms after the first edge; after a release
(inner capacitors still charged) 0.5–27 ms. The contract's "held within ≤ 5 ms of the first edge" is met only at
favourable corners (C-7). Firmware F-2 already waits for `HOLD_RB_*_N` before charging.

## 5. "Held" sensing (departure D-2) [DS, CALC]

String per stack: `HV_RTN` → 3.9 kΩ → MMSZ4688 4.7 V zener (4.47–4.94 V at 50 µA; IR ≤ 10 µA at 3 V) → TLP187 LED
(22 kΩ across it) → `STKA_G`. TLP187: photo-**Darlington**, CTR ≥ 1,000 % at IF 1 mA, VCE 1 V; saturated CTR ≥ 500 %
at 10 mA; VCE(sat) ≤ 1.0 V at IC 10 mA / IF 1 mA; dark current ≤ 0.2 µA at 200 V (25 °C), ≤ 20 µA at 85 °C; VCEO
300 V; −55…110 °C [DS]. The interlock sheet pulls `HOLD_A_HELD_N` up with 10 kΩ to `5V0_SYS`: reading "held" needs
the Darlington to sink ≈ 0.46 mA.

- **Threshold** (gate magnitude at which "held" appears) [CALC]: |Vg| = VZ + V_LED + 3.9 kΩ × (I_LED + V_LED/22 kΩ).
  Lowest (zener 4.47 V, LED knee 0.85 V, unspecified-maximum CTR assumed 10,000 % so I_LED = 4.6 µA): **5.49 V**.
  Highest with a new opto (CTR derated to 500 % at low IF, I_LED 92 µA, zener 4.99 V, LED 1.10 V cold): **6.64 V**;
  end-of-life opto (CTR halved, I_LED 184 µA): **7.00 V**.
- Against the cut-off (4.74 V worst): ≥ 0.75 V margin — the sensor cannot read "held" while the bottom device
  conducts. Against the worst hold (−7.4 V): LED current 0.29 mA at the worst zener/LED corner, **3.1 × the new-opto
  need and 1.55 × the aged-opto need**.
- **An aged opto fails to "not held"**: less CTR means less sink current, `HOLD_A_HELD_N` rises, the interlock
  blocks charging. Dark current (≤ 20 µA at 85 °C) pulls the line down by ≤ 0.2 V through 10 kΩ — 17 × below what
  would read "held".
- The 22 kΩ shunt keeps zener leakage (≤ 10 µA → 0.22 V) and any sub-threshold current below the LED's knee; without
  it, a high-CTR Darlington could read "held" from leakage at |Vg| ≈ 4 V, which is a **conducting** stack.
- Open, unsoldered, unpowered (`5V0_SYS` off) or missing opto, open string, open pull-up: all read "not held" (R11).
  Contract R-6 satisfied. Remaining fail-to-"held" fault: Darlington C–E short (fault 9; found by F-7).
- `HOLD_*_HELD_N` low level is up to ≈ 0.8–1.0 V (Darlington): sheet 09 must read it with V_IL ≥ 1.2 V (C-9).

## 6. Over-voltage force (R-10) [DS, CALC, SIM]

`OVP_TRIP` (0/3.3 V, 100 kΩ pull-down here) drives the gate of Q1111 (BSS138, VGS(th) 0.8–1.5 V; RDS(on) specified
only at 4.5 V and 10 V — **[UNVERIFIED] at 3.1 V**, ample for 17 mA). Q1111 sinks two separate LED branches from
`3V3_SUP` through 240 Ω each: (3.3 − 1.15 − 0.1)/240 = **8.5 mA**, ≥ 7 mA cold. Each TLP187 Darlington (collector
`HV_RTN`, emitter `STKx_G`) can then sink ≥ 35 mA (saturated CTR ≥ 500 %), against the running pump's short-circuit
current of ≈ 10–15 mA [SIM]. With a 20 mA sink model the gate is pulled to −0.34…−0.38 V and passes −2.3 V within
**1.1–2.4 ms** at every corner [SIM], while both controllers keep clocking; the held LED goes dark → "not held".
The comparator sees only a MOSFET gate and 100 kΩ (contract issue C-5 explains why the LEDs are fed from `3V3_SUP`).

## 7. Dump resistors [DS, CALC]

Ohmite EY152KE: 1.5 kΩ ± 10 %, 2.5 W at 25 °C, **400 J single impulse**, max working **550 V**, max overload 1,100 V
(2.5 × rated or this, 5 s), max pulse 25 kV, −40…110 °C, TCR −1,200 ± 300 ppm/K; pulse-tolerance test 200 V, 112 J,
10,000 cycles, 26 s rest, ±2 % [DS, Ohmite catalogue as reproduced by DirectIndustry].

| | Both paths | Path A or B alone |
|---|---|---|
| Path resistance | 2 × 4.5 kΩ in parallel = 2.25 kΩ (+ ≈ 3 Ω of RDS(on)) | 4.5 kΩ (+ 6 Ω) |
| τ (100 µF) | 0.225 s | 0.451 s |
| To 50 V from 2,008 / 2,182 V | 0.83 / 0.85 s | 1.66 / 1.70 s |
| To 38 V (§B5.3 "empty") from 2,008 / 2,182 V | 0.89 / 0.91 s | 1.79 / 1.83 s |
| Worst tolerance (+10 % R, +5 % C), one path, 2,182 V → 38 V | — | 2.11 s (limit 3 s) |
| Energy per resistor (1,950 / 2,008 / 2,182 V) | 31.7 / 33.6 / 39.7 J | 63.4 / 67.2 / 79.4 J |
| Peak voltage per resistor | 650 / 669 / 727 V | same |
| Peak power per resistor | 282 / 299 / 353 W | same |
| Peak current per path | 0.43 / 0.45 / 0.485 A | same |

Energy ≤ 20 % of the 400 J single-impulse rating. Repetition: one path alone every 120 s → 79 J/120 s = **0.66 W
average per resistor**; at 60 °C, if the 2.5 W rating derates linearly to 0 at 110 °C (derating curve not seen
**[UNVERIFIED]**), ≈ 1.5 W. Ohmite's own pulse test (112 J every 26 s, 10,000 cycles) is harsher in energy and rate
than our 5,000 × ≤ 80 J at ≥ 120 s, but at 200 V. **Voltage:** 669–727 V exceeds the 550 V *working* rating for the
first ≈ 0.13 s of a one-path dump (0.06 s with both paths) — inside the 1,100 V / 5 s overload rating and the 25 kV
pulse rating, but Ohmite must confirm repeated exposure (R-field `Verify`). Fallback in the parts study (885SP,
1,000 V) would need a contract change. Body dimensions of the EY 2.5 W were not readable (catalogue image too small):
footprint DIN0617 at 25.4 mm pitch **[UNVERIFIED]**.

## 8. Permanent bleeder [CALC]

8 × 2.49 MΩ = 19.92 MΩ (Stackpole RVC2512: 3,000 V working, power-limited √(1 W × 2.49 MΩ) = 1,578 V; 4,000 V
overload). Per element at 2,182 V: **273 V, 30 mW**. Always-connected total: bleeder 19.92 MΩ ∥ main string 40.24 MΩ
∥ supervisor string 39.84 MΩ ∥ two sharing strings 40.0045 MΩ each = **6.66 MΩ**, τ = 666 s:

- 2,008 V → 50 V: 666 × ln(2,008/50) = **41.0 min** (2,182 V: 41.9 min). The design's ≈ 41 min is confirmed.
- Bleeder alone: 1,992 s × ln(40.2) = **2.04 h** (2,182 V: 2.09 h).
- Loss while charged: 2,008²/6.66 MΩ = **0.61 W** (0.72 W at 2,182 V). The stacks' off-state leakage adds to the
  bleed (not counted).

## 9. Sense strings [DS, CALC]

| | Main (`VCAP_M_TAP` → 07) | Supervisor (`VCAP_S_TAP` → 08) |
|---|---|---|
| String | 10 × 4.02 MΩ HVCR2512 (thick film, VCR −2 ppm/V, 100 ppm/K, 1 %) = 40.2 MΩ | 20 × 1.99 MΩ TNPV1206 (thin film, < 1 ppm/V, 25 ppm/K, 0.1 %) = 39.8 MΩ |
| Per element at 2,182 V | 218 V, 12 mW (rating 3,000 V, 2 W) | 109 V, 6 mW (rating 700 V, 0.52 W) |
| Voltage-coefficient error at full scale | −2 ppm/V × 218 V = −0.044 % | < 0.011 % |
| Bottom leg | 2 × 80.6 kΩ 0.1 % (Panasonic ERA-8A) ∥ = 40.3 kΩ | 2 × 79.6 kΩ 0.1 % (Vishay TNPW) ∥ = 39.8 kΩ |
| Ratio | **998.5** (contract 1:998) | **1,001.0** (contract 1:1,000 — use 1,001) |
| Tap at 2,182 V / 60 V | 2.185 V / 60.1 mV | 2.180 V / 59.9 mV |
| Clamp | 10 kΩ + TPD1E01B04 to `GND` | same |
| Clamp leakage error | ≤ 10 nA × ≈ 50 kΩ = 0.5 mV (0.02 %) | same |

Where the legs are: both bottom legs and both clamps are on this sheet, as the contract (§8 sheet 11) assigns; the
bottom legs return to `HV_RTN` (the capacitor's own negative), the clamps to `GND` (R-21). The two strings share no
part, maker, value or node except `HV_CAP_P` and `HV_RTN`; the bleeder is a third maker's series. The clamp's
breakdown is 6.4 V typical, not 3.6 V: a 3.6 V zener leaks too much (MMSZ4685: up to 7.5 µA at 2 V → 0.4 V error);
the input is current-limited to ≤ 55 µA by the 40 MΩ string, so 07/08's own input resistor (R7) carries it (C-11).

## 10. HV_RTN–GND ties and net classes

NT1101 ∥ NT1102 (`Device:NetTie_2`, 2 mm SMD pads — the layout must make them two separate wide bonds carrying the
65 A shock return and ≈ 450 A fault pulse). Everything that must keep working if they separate is AC- or
light-coupled. Net classes: every node that can sit at hundreds of volts is named `HV_*` (61 nets: stack nodes, taps,
upper gates, dump-resistor junctions, bleeder and string nodes) → class HV; `HV_CAP_P` → HV_PULSE; `HV_RTN` →
RTN_PULSE. The bottom-gate, pump, release, held-string and tap-divider nodes (`STK*`, `PMP*`, `RLS*`, `HLD*`,
`VCAP*_DIV`, `OVP_*`) are galvanically on the capacitor through the stacks but stay within ≈ 20 V of `HV_RTN` (bounded
by the gate TVS); I named them without `HV_` so they fall in Default class — otherwise they would get 12.5 mm
clearance from the ground they are tied to (the R-18 problem again). Integrator to confirm (C-13).

## 11. Failure table (every part; stack A shown, stack B identical with its own references)

"Empties" = how the capacitor still empties. "Detect" = which check finds it. ST = switch-on/daily self-test,
F-7 = hold released one at a time with τ fit, charge = charge time-out/τ during charging.

| Part (A / B refs) | Fault | Capacitor still empties? | Reads "held" while conducting? / "not held" forever? | Detected by |
|---|---|---|---|---|
| J1101 | open | Capacitor disconnected from everything (also from the charger and bridge): its own stored energy stays on it (only its internal leakage) — **hazard to anyone opening the device** | no / charging never reaches voltage | charge (no voltage rise); listed as a mechanical-integrity item (doubt 5) |
| J1101 | short | capacitor shorted (fault 42) | — | charge |
| J1102 | open / short | unaffected (NTC only) | no | NTC reading out of range (07/05) |
| NT1101 or NT1102 | open | yes (other tie) | no | none (latent; layout inspection) |
| both ties | open (2 faults) | both stacks still conduct when released (sources on `HV_RTN`); sensors opto-isolated | taps read relative to wrong ground | readings disagree |
| R1144–R1151 bleeder | open | yes, through both paths (bleeder is backup only) | no | not detected (latent; 41 min → ≈ 80 min backup) |
| bleeder | short (one) | yes; 8 → 7 elements, 312 V each | no | not detected (latent) |
| R1152–R1161 main string | open | yes | main reads 0 | main/supervisor disagreement → S latches |
| main string | short (one) | yes | main reads 10 % low (fault 15) | disagreement |
| R1162/R1163 | open (one) | yes | main reads ×2 (fault 16) | disagreement |
| R1164 | open | yes | main reads 0 | disagreement |
| D1123 | short | yes | main reads 0 | disagreement |
| D1123 | open | yes | no clamp (latent) | none |
| R1165–R1186 supervisor string | as main | yes | S reads 0 / ≈ 5 % low / ×2 (fault 16a: OVP trips at ≈ 1,090 V) | disagreement; OVP dumps |
| R1187, D1124 | as main | yes | as main | disagreement |
| TP1101–TP1106 | short to neighbour (handling) | yes | could pull a tap/`HELD_N` | readings |
| **R1101–R1103** dump A | open | yes, path B (fault 8) | no | F-7 (τ with A alone ≫) |
| dump A | short (one) | yes, faster (3 kΩ path, 1,091 V per remaining resistor) | no | F-7 τ shorter |
| **Q1101** (bottom) | short D–S | yes: whole stack A conducts (followers cascade) | **yes — gate still biased, reads "held" while A conducts** | charge (charger into 4.5 kΩ: ≈ 420 V max) and F-7 τ |
| Q1101 | open | yes, path B (fault 7) | no | F-7 |
| Q1101 | G–S short | yes, A conducts | no ("not held") | ST (cannot charge) |
| Q1101 | G–D short | gate tied to its drain → device conducts; TVS clamps gate node to ≤ 18 V | "not held" | ST |
| **Q1102–Q1104** (upper) | short D–S | yes, but **F-1**: neighbour at V/2 (> rating) on the next full charge → likely fails short → A conducts | **"held" while A conducts** after the second failure | latent until the cascade; then charge/F-7 |
| Q1102–Q1104 | open | yes, path B | no | F-7 |
| R1107–R1110 sharing string | open (one) | yes; that follower loses its tap reference → its gate goes via 10 MΩ to its source → conducts (= shorted device, F-1) | as above | latent (F-1) |
| sharing string | short (one) | yes; one tap interval collapses → F-1 | as above | latent |
| C1101–C1104 | short | as string short (F-1) | as above | latent |
| C1101–C1104 | open | dynamic sharing lost on one interval | no | not detected **[SIM needed]** |
| R1115–R1117 upper gate | open | yes; VGS → 0 via 10 MΩ → device conducts (F-1) | as above | latent |
| R1115–R1117 | short | gate on tap directly; TVS takes clamp current from the tap (≤ 55 µA) | no | none |
| R1121–R1123 | open | none (100 kΩ defines gate) | no | none |
| R1121–R1123 | short | VGS = 0 → device conducts (F-1) | as above | latent |
| D1101 (bottom TVS) | short | yes, A conducts | "not held" | ST |
| D1101 | open | yes | no; gate over-voltage protection lost (latent) | none |
| D1102–D1104 | short | device conducts (F-1) | as above | latent |
| D1102–D1104 | open | release still works; upper gate may exceed ±30 V at turn-on **[SIM]** → gate rupture → short/open | as above | latent |
| R1131 (`HOLD_A_DRV` 100 k) | open | yes; no effect while driven; floating input if 09's buffer is dead (input caps keep it near 0; no clock = no bias) | no | none (latent) |
| R1131 | short | clock shorted → no bias → A conducts | "not held" | ST |
| R1133 (10 Ω) | open | yes, A conducts (no clock) | "not held" | ST |
| R1133 | short | none (higher peak buffer current) | no | none |
| C1111–C1114 pump caps | open | yes; one stage dead → bias ≈ −5.5 to −6 V: may read "not held" (fails safe) or hold with less margin | possible "not held" forever on A | ST / F-7 |
| C1111–C1114 | short | clock shorted into a stage → bias collapses → A conducts | "not held" | ST |
| C1115–C1117 hold caps | open | bias lower (more ripple) | possible "not held" | ST |
| C1115–C1117 | short | stage shorted to `HV_RTN` → bias ≈ −2 to −5 V | "not held" | ST |
| D1109–D1112 BAT54S | open | bias collapses → A conducts | "not held" | ST |
| D1109–D1112 | short | bias collapses → A conducts | "not held" | ST |
| C1109 reservoir | open | yes; hold-up ≈ 0 ms, ripple ≫ → "held" flickers | possibly "not held" | ST (flicker) |
| C1109 | short | A conducts | "not held" | ST |
| R1127/R1128 gate-source | open | yes; release circuit still empties the gate; only the slow backup path is lost (fault 10a) | no | F-7 only if the release also fails |
| R1127/R1128 | short | R1128 short: tap to `HV_RTN`, 680 k remains; R1127 short: 330 k load (+20 µA) | no | none |
| TP1105 | — | — | — | — |
| **Q1109** BSS138 release | open | yes, but slowly: 1.01 MΩ (≈ 0.7–1.6 s) — path B meanwhile (fault 10a) | no | F-7 (late start of A's decay) |
| Q1109 | short D–S | A conducts | "not held" | ST |
| Q1109 | G–S short | release lost (as open) | no | F-7 |
| **Q1112** MMBFJ177 pilot | open (no conduction) | release lost (as Q1109 open) | no | F-7 |
| Q1112 | short / always on | Q1109 always on → A conducts | "not held" | ST |
| R1188 (1 MΩ G–S of Q1109) | open | pilot leakage (≤ 1 nA) could slowly turn Q1109 on → A partly conducts | "not held" | ST |
| R1188 | short | Q1109 never turns on, but the pilot itself then conducts 1.5–20 mA straight from `HV_RTN` into the gate node: a slower release (3.3 µF × 7 V / 1.5 mA ≈ 15 ms worst) | no | F-7 timing |
| R1135 pilot bleed / R1190–R1191 inner bleeds | open | yes; release slower (pilot bias held by stored charge, tens of ms to seconds) | no | F-7 timing (late) |
| R1135, R1190–R1191 | short | pilot bias collapses → pilot on → Q1109 on → A conducts | "not held" | ST |
| C1125–C1130 pilot-pump caps | open | pilot not biased → A conducts (fails safe), or (C1130 open) bias ripple large → A partly conducts | "not held" | ST |
| C1125–C1130 | short | pilot bias collapses → A conducts | "not held" | ST |
| D1117–D1119 BAV199 | open / short | pilot bias collapses → A conducts | "not held" | ST |
| **U1101** held opto | Darlington C–E short | yes (sensor only) | **reads "held" always** (fault 9) | F-7: release A alone, `HOLD_RB_A_N` must go high |
| U1101 | LED open / output open / not fitted / aged | yes | "not held" forever on A → no charging | ST |
| R1137 / D1125 / R1138 | open | yes | "not held" | ST |
| R1137 | short | yes; LED current ≈ 1 mA more; threshold ≈ 5.3 V (still > 4.74 V cut-off) | no | none |
| D1125 zener | short | **threshold drops to ≈ 1.2 V: reads "held" while the gate is far above cut-off** — a conducting stack A could read "held" | **yes** | **not detected by F-7 when the release works** (the gate collapses fully, LED goes dark) — see doubt 4 |
| R1138 | short | LED shorted → "not held" | "not held" | ST |
| U1103 OVP opto | Darlington C–E short | A conducts | "not held" | ST |
| U1103 | LED open or output open | yes; OVP force lost on A only (other stack's force remains) | no | not detected (latent; no OVP test) |
| R1141 | open / short | force lost on A / LED overcurrent only during a trip (13 mA) | no | latent |
| Q1111 OVP switch | open | OVP force lost on both stacks (one layer; primary trip and firmware remain, fault 33) | no | latent |
| Q1111 | short | both forced on → no charging | "not held" both | ST |
| R1143 (`OVP_TRIP` 100 k) | open | none while 08 drives; if 08 is unpowered, Q1111's gate floats (could force — fails safe) | no | none |
| `3V3_SUP` lost | — | S dead → path B conducts; OVP force unavailable (nothing to force: B already on) | — | M link loss |

**Unsafe outcomes and what I did.**
- *Fail-to-"held" through a conducting bottom device (Q1101 short, upper-device cascade from F-1).* Inherent to
  sensing the gate, not the current. The capacitor still empties; the charger feeds 4.5 kΩ (≈ 420 V at 40 W), charge
  time-out and τ fit detect it. Not fixable on this sheet without a current sensor in each stack; recorded.
- *Zener short → "held" at almost any negative bias.* This is new with the low-current zener design and **is a
  latent single fault that F-7 cannot see** while the release works. With a second fault (release slow or failed,
  main frozen with charger on) the charger could run while stack A is only partly off. Within this sheet, a fix is a
  second series element so one short cannot remove the threshold (e.g. two 2.4 V zeners in series, or zener +
  silicon diode chain); I did **not** add it in this capture because it moves the threshold band and needs the same
  margin study — **recorded as finding F-2 and top doubt 4**.
- *J1101 open.* The capacitor keeps its charge with nothing on the board able to drain it: the off-board capacitor
  needs its own bleed or a terminal design that cannot open (doubt 5, Appendix A says "internal bleed resistor: none,
  unless agreed" — propose agreeing one).

## 12. Departures from the design specification

| # | Design / contract | Captured | Why |
|---|---|---|---|
| D-1 | 2 × three-stage pumps, −7.4 V at 1.1 mA | **four stages**, 2.2 µF | a single-clock 3-stage pump is ≤ 6.9 V unloaded at −20 °C (§4.1) |
| D-2 | hold-sense opto "VOS618A class, CTR at 1 mA", LED ≈ 1 mA, 1.5 kΩ | **TLP187 photo-Darlington**, 3.9 kΩ + 22 kΩ LED shunt, LED 0.3–0.9 mA | the pump cannot supply 1.1 mA at −7 V (§4.1); VOS618A needs ≈ 0.5 mA LED for 0.46 mA out new and fails to "not held" early in life |
| D-3 | release: BSS126-class depletion switch with clock-derived bias | **P-JFET pilot (normally on) + BSS138**, positive 3-stage pilot pump referenced to `HV_RTN` | the gate-referenced bias either would not stay off at 1 kHz or was pumped back off by the rising gate (§4.3) |
| D-4 | supervisor string 12 × 3.32 MΩ TNPV1206 | **20 × 1.99 MΩ TNPV1206** (ratio 1:1,001) | TNPV1206 range ends at 2.0 MΩ [DS 28881] |
| D-5 | speed-up 1 nF 1 kV C0G | **3.3 nF 2 kV C0G 2220** | ≥ 10 × Coss (300 pF) per contract §9; pad gap for 545 V |
| D-6 | `OVP_TRIP` drives the opto LEDs through a resistor | `OVP_TRIP` → BSS138 → two LED branches from `3V3_SUP` | 17 mA from the comparator output is unreasonable; contract §4 already lists `3V3_SUP` on 11 for these LEDs |
| D-7 | gate-source 1 MΩ | 680 k + 330 k = 1.01 MΩ | §15 1:3 test tap without extra load |
| D-8 | — | 10 MΩ gate-source on each upper device | defined gate bias if a 100 kΩ opens |
| D-9 | tap clamp "3.6 V zener/TVS" | TPD1E01B04 (VRWM 3.6 V, breakdown 6.4 V, ≤ 10 nA) | a 3.6 V zener's leakage would cost up to 0.4 V of a 2.2 V tap |
| D-10 | — | 10 Ω clock series resistor per pump | limits buffer peak current (8–21 mA [SIM]) |
| D-11 | §B5.4 "≤ 10 ms conducting; hold-up 3.5 ms" | 1.4 ms to > 30 ms; not-held 1.2–17 ms [SIM] | see §4.3 |

## 13. Contract issues (proposed changes; I changed no net names)

- **C-1 (major) R-22 not fixed.** Tap-referenced followers put a shorted device's share on one neighbour: V/2 =
  1,091 V at 2,182 V (975 V at 1,950 V, above the ≈ 940 V cold rating). *Proposal:* five devices per stack (refs
  Q1101–Q1105 / Q1106–Q1110, release switches renumbered), or higher-voltage D2 parts, and correct §B5.4/§13
  fault 6 ("727 V" is wrong).
- **C-2 HVCR2512 4.02 MΩ is not a standard value** (HVCR list 10 M–100 M, rev 9/22/2025; "other values may be
  available"). Captured as the contract says, flagged `Verify`. *Proposal:* confirm with Stackpole, or use Stackpole
  HVC2512 (precision HV chip, 1 M–100 M at 0.1 %, 3,000 V, ±25 ppm) at 4.02 MΩ, or 4 × 10 MΩ HVCR2512 with a
  re-computed bottom leg (WP-C's thresholds follow).
- **C-3 Supervisor ratio** becomes 1:1,001 (D-4). WP-C (08: OVP 2,160 V, AD7171 scaling) must use 1,001.0.
- **C-4 Pump requirement** "−7.0 V at 1.1 mA from a 2 kHz 3.3 V clock" with three stages is not achievable with one
  clock phase. *Proposal:* "four stages; ≤ −7.4 V at −20 °C, 3.1 V, 1 kHz at the sheet's real load (≤ 0.9 mA)", or
  add a complementary clock net `HOLD_A_DRV_N`/`HOLD_B_DRV_N` (two-phase Dickson: 3 stages would then give
  ≈ −8.7 V).
- **C-5 OVP LED drive:** contract §5.4 says `OVP_TRIP` → LEDs via resistor, §4 says `3V3_SUP` feeds the LEDs on 11.
  Captured: `3V3_SUP` + BSS138 gated by `OVP_TRIP`. *Proposal:* state this in §5.4 ("loads: one MOSFET gate + 100 k").
- **C-6 Hold-drive filter position:** the 8 kHz two-pole low-pass (§9 WP-D, design §B5.4) must sit **before** the
  hold buffer on 09; the buffer output must drive the pump directly (≤ 40 Ω, 0/3.3 V square, ≥ 10 mA rms, 20 mA
  peaks). A filter after the buffer would starve the pump.
- **C-7 Timing numbers (§10 WP-D with WP-F):** simulated "held" 0.5–27 ms after the first edge (25–60 ms from a cold
  pump), "not held" 1.2–17 ms after the last edge, conducting 1.4 to > 30 ms. *Proposal:* raise the minimum hold-clock
  frequency to 2 kHz (F-1), and restate the limits as "held ≤ 30 ms, not held ≤ 20 ms, conducting ≤ 50 ms" — or
  ask for SPICE before fixing numbers. None is a safety limit (dump 0.9–1.8 s, disarm 3 s).
- **C-8 Release switch:** contract §8 "BSS126 class with clock-derived bias" → JFET pilot + BSS138 (D-3). Q1112/Q1113
  are new references inside the sheet's block.
- **C-9 `HOLD_*_HELD_N` low level** is ≤ 1.0 V (Darlington VCE(sat)); 09's reader needs V_IL ≥ 1.2 V at 5 V
  (74HC/AHC/LVC at 5 V all qualify; 3.3 V logic does not).
- **C-10 Speed-up capacitor:** §8 says 1 nF, §9 says ≥ 10 × Coss (= 3 nF): use 3.3 nF (D-5).
- **C-11 Tap clamp level:** the clamp breaks down at ≈ 6.4 V; 07/08 must keep their ≥ 100 kΩ input resistors (R7) so
  ≤ 55 µA into a 3.3 V ADC pin is harmless.
- **C-12 `HV_CAP_P` default resistor** "(bleeder on 11)": satisfied by the bleeder.
- **C-13 Net classes:** low-voltage nodes on the capacitor side are named without `HV_` (Default class); confirm
  with the integrator that the layout keeps them away from the `HV_*` nets by the HV rule.
- **C-14 Off-board capacitor bleed:** Appendix A says "internal bleed resistor: none, unless agreed". J1101 open
  leaves the capacitor charged with no drain at all. *Proposal:* agree an internal bleeder (or a terminal construction
  that cannot open) with the capacitor maker.

## 14. Unverified pins, ratings and assumptions

- **Pins:** BAT54S and BAV199 — Diodes Inc. drawings show the diode arrangement but no pin numbers; standard SOT-23
  top-view numbering assumed (1 = anode of the lower-left diode, 2 = cathode of the lower-right, 3 = common). MMBFJ177
  1 D / 2 S / 3 G and BSS138 1 G / 2 S / 3 D read from onsemi's text. IXTT10N100D2 tab = pin 2 by the KiCad footprint's
  numbering (datasheet calls it 4). TLP187 1 A / 3 K / 4 E / 6 C from the datasheet text. `PinoutVerified` reads "NO"
  for both custom symbols until a person checks them.
- **Footprints:** J1101 has no part or footprint (`footprint_todo`); TPD1E01B04 (TI X1SON "DPY") placed on the stock
  0402 diode footprint; EY 2.5 W body length; TO-268 tab pad numbering.
- **Ratings not stated by the datasheets:** EY repeated 727 V for 0.13 s (550 V working); EY derating curve;
  RVC2512 100 kΩ short-pulse voltage; BSS138 RDS(on) at 3.1 V; TLP187 CTR below IF = 1 mA and its maximum CTR
  (none specified); CTR ageing (not specified by Toshiba — I assumed −50 % at end of life); IXTT10N100D2 avalanche
  (none given) and its "Preliminary" status; KEMET X7R part codes (series checked, exact codes not); HVCR 4.02 MΩ
  availability; MMBFJ177 VGS(off) temperature drift; BAV199 leakage at 60 °C at 3–10 V (only 25 °C/75 V and
  150 °C/75 V given).
- **Assumptions:** clock source ≤ 40 Ω; 3V3 rails 3.1–3.5 V at the pump; X7R at 70 % of nominal under bias and
  temperature; Schottky VF +2 mV/K cold; capacitor-case temperatures as the device's −20…+60 °C.
- **All timing and pump numbers are [SIM] from a behavioural model I wrote for this capture** (time-step, exponential
  diodes with series resistance, square-law JFET, linear MOSFETs). It has not been compared with SPICE or measurement.

## 15. Things a reviewer should check first (my own top five doubts)

1. **F-1: shorted-device sharing.** I believe the design's 727 V is wrong for this topology and the neighbour sees
   V/2. If I am right, four 1,000 V devices are not enough at 2,182 V (C-1).
2. **The release and re-hold timing at the 1 kHz end and with pilot JFETs at either end of their 0.8–2.5 V spread**
   (§4.3). My model says it works but slowly, and marginally at −20 °C/1 kHz. This wants SPICE with real models,
   and probably a contract decision on the clock frequency (C-7).
3. **The hold pump is now four stages from one clock** and still only −7.4 V at the cold/1 kHz corner; the held
   threshold band (5.49–7.00 V) leaves 0.4 V with an end-of-life opto there. Check the CTR-ageing assumption and the
   X7R derating.
4. **F-2: a shorted threshold zener** makes the held sensor read "held" at almost any bias and F-7 cannot see it.
   Consider two series threshold elements (and redo §5).
5. **The dump resistors' voltage** (727 V vs 550 V working) and **J1101/the off-board capacitor's own bleed** —
   both need the makers (Ohmite; the capacitor maker).

## 16. Totals and build

182 parts (93 resistors, 36 capacitors, 26 diodes, 13 transistors, 4 optocouplers, 2 connectors, 2 net ties, 6 test
points); 115 nets, 395 pin connections; 10 inter-sheet global nets (`HV_CAP_P`, `HOLD_A_DRV`, `HOLD_B_DRV`,
`HOLD_A_HELD_N`, `HOLD_B_HELD_N`, `OVP_TRIP`, `VCAP_M_TAP`, `VCAP_S_TAP`, `NTC_CAP_M`, `NTC_CAP_S`) and three rails
(`GND`, `HV_RTN` — made here, flagged — and `3V3_SUP`). `bash tools/build.sh`: 0 ERC errors; accepted until the
driver sheets are captured: `GND` and `3V3_SUP` not driven (01, 03), `NTC_CAP_M`/`NTC_CAP_S` single-ended (07, 05);
J1101 footprint to be made; netlist round trip matches the pin table exactly.

Not done: SPICE of the stack, pump and release; PCB thermal estimate for the TO-268s; the five-device alternative;
a two-element threshold (F-2); a test-point check against the as-yet-uncaptured readers.

---

## Revision 0.3 (27 November 2026)

> **NOT FOR CONSTRUCTION — unreviewed design.** Every figure marked [SIM] below is a simulation with hand-built models
> (ngspice 42, `hardware/aed-main/sim/rev3-wpf/`), not a measurement. Nothing here has been built, and nothing here
> is safe or ready for use on a person or animal.

Applied from `capture-notes/rev3-changes.md` section WP-F (F-1…F-12), against `docs/HARDWARE_DESIGN.md` v0.3 and
`contract.md` issue 3. Branch `worktree-agent-a3965dc4adad4d619`.

### R3.0 In plain language

The two discharge paths now use stronger 1,700-volt transistors, and each transistor's control wire has a one-way
valve (a high-voltage diode) so that one failed transistor cannot drag its neighbours' share of the voltage onto a
single part. Each path also has two independent "held" sensors on separate wires, so one failed sensor part can
no longer make the path look held when it is not.

I drew all of that, then simulated the circuit exactly as drawn, part by part, including every single part failing
open or short. Three things came out that the change order did not expect:

1. **One part of the change order had to be changed.** The voltage-sharing chain was a single 4.7 MΩ resistor per
   step. If the bottom one of those ever broke open, the new valves would let the whole capacitor voltage
   (≈ 2,170 V) land on one transistor rated about 1,670–1,700 V [SIM]. I made each step **two 10 MΩ resistors side
   by side** (5.0 MΩ): if one breaks the other still holds the step, and the worst case is then well inside the
   rating. It also solves a parts problem: no high-voltage 4.7 MΩ chip resistor could be confirmed, while the 10 MΩ
   part is already on this sheet. Eight extra resistors, change W-1.
2. **The cold-weather "held" check still does not work in my simulation unless the hold clock is at least about
   3.2 V.** The earlier check runs that said it worked at −20 °C were, it turns out, run at room temperature for
   the semiconductor parts (a quirk of the simulator, explained in R3.7). At a true −20 °C with the 3.1 V clock the
   design assumes, the hold voltage is about 0.4–0.5 V too weak and the sensors flicker. This fails safe (the
   device refuses to charge in the cold) but it would make the device unusable; it needs the design authority and
   the interlock-sheet owner, because the fix is the clock amplitude or the pump, not a value on this sheet.
3. **A shorted reference diode in a "held" sensor is now caught**, better than the change order says: it overloads
   the hold pump, the other sensor reads "not held", and the device refuses to charge — visible at the next
   self-test instead of hiding.

With change W-1, every single-part failure I simulated keeps every transistor inside its rating in steady state and
through a realistic charge–shock–recharge sequence, with the smallest margin about 0.19 of the rating (one cold
Monte Carlo run with a shorted sharing-string element; 0.24 for every other fault) [SIM]. The one exception is a
deliberately impossible test (a 1 µs voltage jump followed by a 2 ms recharge with a transistor already shorted),
reported in R3.3. Discharge still works by default with any one part failed.

### R3.1 Changes applied (designators)

| Change | Parts | What |
|---|---|---|
| F-1 | Q1101–Q1108 | IXTT10N100D2 → **IXTT2N170D2** (new symbol `aed_storage:IXTT2N170D2`, pins 1 G / 2 D = tab / 3 S read from DS100418B page 2; the old symbol is removed) |
| F-2 | **D1127–D1132** GP02-40 (DO-41, 12.7 mm pitch footprint) | gate steering diode in each upper feed; R1115–R1120 now end on new nets `HV_A_GF2..4` / `HV_B_GF2..4`; anode `HV_x_GFk`, cathode `HV_x_Gk` |
| F-3 | **R6101–R6106** 22 MΩ CRHV2512 | across each steering diode |
| F-4 | R1121–R1126 | 10 MΩ 0603 → **100 MΩ CRHV2512** |
| F-5 + **W-1** | R1107–R1114 + **R6115–R6122** | sharing string: each of the four elements is **2 × 10 MΩ HVCR2512 in parallel** (5.0 MΩ) instead of one 4.7 MΩ — departure, see R3.8 |
| F-6 | **R6107–R6114** 10 MΩ HVCR2512, **C1137–C1144** 3.3 nF 2 kV C0G 2220 | drain–source across every device |
| F-7 | C1101–C1108 | kept; MPN aligned with the new parts to **C2220Y332JGGACAUTO** (the only 3,300 pF 2 kV C0G 2220 code found in a listing) |
| F-8 | D1112 / D1116 pin 1 → `PMPA_H4` / `PMPB_H4`; **R1194 / R1195** 470 Ω | pump output resistor |
| F-9 | Q1112, Q1113 | MMBFJ177 → **MMBFJ270** (stock P-JFET symbol, 1 D / 2 S / 3 G — see R3.5) |
| F-10 | D1125, D1126 → **MMSZ4687T1G**; **R1196 / D1133 / R1197 / U1105 / TP1107** (A), **R1198 / D1134 / R1199 / U1106 / TP1108** (B) | second held sensor per stack on new globals **`HOLD_A_HELD2_N`**, **`HOLD_B_HELD2_N`** |
| F-11 | group notes | pump requirement, release ≤ 25 ms stopped low, 1.5 kHz; "727 V" removed (dump-resistor text now 733 V at 2,200 V) |
| F-12 | — | capacitor bleed and surge rating stay requirements on C1101 (`docs/requirements/storage-capacitor.md`); nothing drawn |

New references: D1127–D1134, C1137–C1144, U1105–U1106, R1194–R1199, TP1107–TP1108, overflow R6101–R6122.
Sheet total 230 parts (was 182). The sheet keeps its NOT FOR CONSTRUCTION notice.

### R3.2 Static sharing, as drawn [SIM `stack_static_wpf.cir`]

Stack A as drawn (B is identical). Each case is a DC solution at 2,200 V (1,950 V where stated). Temperature
factors from IXYS DS100418B Fig. 12: **cold** = −20 °C, \|V_GS(off)\| × 0.89, device leakage ≤ 6.5 µA, steering-diode
leakage 0.5 µA [EST], rating **1,666 V**; **hot** = 70 °C, × 1.11, ≤ 96 µA, steering-diode leakage **50 µA** (its
100 °C maximum, a deliberate bound), rating **1,700 V**. Monte Carlo: resistors ± 2 %, V_GS(off) anywhere in
−2…−4 V, device leakage 2–100 % of its maximum, diode leakage 0–100 % of the corner value; 100 runs for the
no-fault and shorted-device cases, 12 runs for every other fault. **Margin = 1 − worst / rating.**

| Case (2,200 V unless stated) | Cold: worst device V (margin) | Hot: worst device V (margin) |
|---|---|---|
| No fault (Monte Carlo 100) | 566 V (0.66) | 640 V (0.62) |
| Any one device shorted (Monte Carlo 100, random position) | 1,168 V (0.30) | 1,267 V (0.25) |
| Device shorted, by position (Q1101 short: the whole path conducts): Q1101 / Q1102 / Q1103 / Q1104 | 3 / 1,166 / 910 / 808 V (worst 0.30) | 3 / 1,246 / 1,051 / 929 V (worst 0.27) |
| Any one device open | 578 V (0.65) | 646 V (0.62) |
| String element shorted (R110x ‖ R611x), by position 1 / 2 / 3 / 4 | 655 / 747 / 1,353 / 748 V (worst 0.19) | 733 / 780 / 855 / 814 V (worst 0.50) |
| One resistor of a string pair open | 895 V (0.46) | 896 V (0.47) |
| String capacitor C1101–C1104 shorted | 753 V (0.55) | 886 V (0.48) |
| Per-device 10 MΩ R6107–R6110 shorted | 1,165 V (0.30) | 1,274 V (0.25) |
| Per-device 10 MΩ open | 1,219 V (0.27) | 1,007 V (0.41) |
| Per-device 3.3 nF C1137–C1140 shorted | 1,175 V (0.29) | 1,277 V (0.25) |
| 100 kΩ feed R1115–R1117 shorted | 568 V (0.66) | 625 V (0.63) |
| 100 kΩ feed open | 1,107 V (0.34) | 1,107 V (0.35) |
| Steering diode D1127–D1129 shorted | 565 V (0.66) | 614 V (0.64) |
| Steering diode open | 565 V (0.66) | 625 V (0.63) |
| 22 MΩ bypass R6101–R6103 shorted | 567 V (0.66) | 622 V (0.63) |
| 22 MΩ bypass open | 1,104 V (0.34) | 648 V (0.62) |
| 100 MΩ gate–source R1121–R1123 shorted | 1,168 V (0.30) | 1,277 V (0.25) |
| 100 MΩ gate–source open | 566 V (0.66) | 619 V (0.64) |
| Gate TVS D1101–D1104 shorted | 1,171 V (0.30) | 1,284 V (0.24) |
| Gate TVS open | 563 V (0.66) | 618 V (0.64) |
| *Change order's single 4.7 MΩ element open: R1107 / R1108 / R1109 / R1110 (nominal parts)* | 2,156 / 1,257 / 1,022 / 873 V (worst -0.29) | 2,175 / 1,226 / 1,233 / 883 V (worst -0.28) |

What the table says, in plain terms:
- Healthy stack: every device 553 V with nominal parts, ≤ 566 V cold / 640 V hot with tolerance spread.
- **Any one device shorted: ≤ 1,168 V cold / 1,267 V hot (margins 0.30 / 0.25)** — the design authority's "≈ V/2" holds; the hot figure is set by the
  steering diodes' leakage (next table).
- **The worst single fault is a shorted sharing-string element (R1109 ‖ R6117, or its capacitor C1103): 1,353 V**
  in one cold Monte Carlo run (735 V with nominal parts). In that run all three upper devices were pinched hard off
  (gates at the 15 V clamp) and the bottom device took the per-device resistors' share; I did not find a mechanism
  that makes this unique to the cold corner, and it may be a second DC solution reached by the sweep. Margin 0.19.
- Open per-device resistor across the bottom device (R6107): 1,219 V cold (0.27).
- **The change order's single 4.7 MΩ element, open:** **2,156 V cold / 2,175 V hot on the bottom device** with R1107 open (1.29 / 1.28 × the rating), 1,257 V with R1108 open. That is why W-1.

Steering-diode leakage, hot, device 2 shorted, nominal parts [SIM]:

| GP02-40 leakage | 0 | 5 µA (25 °C max) | 50 µA (100 °C max) | 200 µA |
|---|---|---|---|---|
| Bottom device | 1,161 V | 1,172 V | 1,278 V | 1,631 V |

About 2.2 V per µA. The datasheet's typical curve gives ≈ 1.3–3 µA at 100 °C, so the 50 µA row is pessimistic
by roughly an order of magnitude at 70 °C; the 200 µA row shows where it would stop being acceptable.

Stress on the other parts in the worst static fault cases [SIM]: steering diode reverse ≤ 548 V (rated
4,000 V); 22 MΩ bypass the same voltage, ≤ 14 mW; 100 kΩ feed ≤ 7 V (it no longer sees the fault voltage);
upper gate–source ≤ 18 V (TVS clamp, so the 100 MΩ dissipates nothing); string resistor ≤ 892 V per element
(one of a pair open) — all within the HVCR/CRHV 3,000 V working ratings.

### R3.3 Dynamic sharing [SIM `stack_dynamic_wpf.cir`, `stack_shock_wpf.cir`]

Bounding events (much faster than anything that can reach a held stack, as in sim/charger-storage): 1 µs step
1,000 → 2,200 V; 2,200 → 1,200 V in 10 ms (shock-like); 1,200 → 2,200 V in 2 ms. Worst C0G pattern = the string
capacitor and the per-device capacitor of one position at −5 %, all others +5 %.

| Case | Cold (margin) | Hot (margin) |
|---|---|---|
| Healthy, worst C0G pattern, any event | 646 V (0.61) | 1,033 V (0.39) — 1 µs step |
| Healthy, Monte Carlo 40 runs (all 3.3 nF ± 5 %, cut-off, leakage) | 814 V (0.51) | 1,044 V (0.39) |
| Device 2 shorted, 1 µs step | 1,633 V (0.02) | 1,615 V (0.05) |
| Device 2 shorted, 10 ms fall / 2 ms rise straight after that step | 1,600 / **2,087 V (fails)** | 1,280 V |
| Device 3 / 4 shorted, any event | 1,021 / 802 V | 1,061 / 844 V |

**Realistic sequence** (`stack_shock_wpf.cir`: charge to 2,200 V in 1 s, shock 2,200 → 1,200 V in 10 ms, recharge
in 1 s, worst C0G pattern): healthy ≤ 554 V; device 2 shorted ≤ 1,161 V cold / 1,280 V hot; device 3 ≤ 1,023 V;
device 4 ≤ 836 V — never above the static value. The 2,087 V case needs a 1 µs step and a 2 ms recharge within half
a second of each other with a device already shorted; the charger cannot do either. Reported in R3.7 (item 8), not
acted on. Release edge (turn-on from 2,200 V): ≤ 179 V on any device (`discharge_wpf.cir`).

### R3.4 Hold, release and "held" readback across −20…+70 °C [SIM `held_threshold_wpf.cir`, `hold_held_wpf.cir`]

Thresholds (gate magnitude at which a line falls below 1.2 V), 47 kΩ + 1 MΩ pull-ups on sheet 09, semiconductors at
the stated temperature:

| Corner | Threshold, each sensor | Margin over the 2N170D2's worst cut-off at 70 °C (4.44 V) | One zener shorted | One zener open |
|---|---|---|---|---|
| Low (70 °C, 4.09 V zener, CTR 10,000 %) | **4.72 V** | **0.28 V** | that sensor 0.71 V; HOLD_OK still needs 4.72 V | that line never low (4.10 V) → never "held" |
| Nominal (25 °C) | 5.47 V | 1.03 V | 1.15 V; HOLD_OK 5.47 V | never "held" |
| High (−20 °C, 4.52 V, aged CTR 250 %) | **5.98 V** | — | 1.40 V; HOLD_OK 5.98 V | never "held" |

Hold pump, release and both lines (clock stopped **low**; "held" = both lines < 1.2 V; requirement HELD_N ≤ 1.0 V
while held; "conducting" = gate above the smallest cut-off at that temperature, 1.78 / 2.0 / 2.22 V):

| Case | Held after power-up | Hold, worst point | Highest HELD_N while held | Conducting after stop | "Not held" after stop |
|---|---|---|---|---|---|
| −20 °C, aged, 3.1 V, 1.35 / 1.5 / 1.65 kHz, pilot 2.0 V | 34 / 35 / 56 ms | −5.59 / −5.52 / −4.30 V | **4.92 / 4.97 / 4.99 V — fails** | 1.3–1.4 ms | 1.3 ms |
| −20 °C, **new** sensors (CTR 500 %), 3.1 V, 1.5 kHz | 33 ms | −5.52 V | **4.95 V — fails** | 1.3 ms | 1.3 ms |
| −20 °C, aged, 3.1 V, 1.5 kHz, pilot 0.5 V | 31 ms | −5.87 V | **2.88 V — fails** | 7.4 ms | 6.9 ms |
| −20 °C, aged, **3.2 V**, 1.5 / 1.35 kHz | 29 / 30 ms | −6.04 / −5.91 V | **0.78 V** / 2.19 V (fails) | 1.7 ms | 1.6 ms |
| −20 °C, aged, **3.3 V**, 1.5 kHz | 27 ms | −6.23 V | **0.63 V** | 1.9 ms | 1.9 ms |
| −20 °C, aged, **2.9 V**, 1.5 kHz | never (pilot not pinched off; gate −1.25 V) | | | | |
| 25 °C, nominal, 3.3 V, 1.5 kHz, pilot 1.2 V | 27 ms | −5.87 V | 0.59 V | 4.0 ms | 4.0 ms |
| 70 °C, new sensors, 3.2 V, 1.35 kHz, pilot 0.5 V | 18 ms | −6.04 V | 0.55 V | **20.9 ms** | 18.3 ms |
| 70 °C, aged, 3.1 V, 1.65 kHz, pilot 2.0 V | 24 ms | −6.33 V | 0.60 V | 2.1 ms | 2.1 ms |
| 25 °C, fresh, 3.5 V, 1.65 kHz, pilot 0.5 V | 19 ms | −6.33 V | 0.55 V | **22.0 ms** | 19.0 ms |
| −20 °C, sensor 2 zener **shorted** | never "held" (gate sags to −3.92 V) | | sensor 1 line 4.99 V | | |
| −20 °C, sensor 2 zener **open** | never "held" | −5.57 V | sensor 2 line 4.99 V | | |
| 70 °C, sensor 2 zener **shorted** | never "held" (gate −4.43 V) | | sensor 1 line 4.95 V | | |

- **Release ≤ 25 ms with the clock stopped low: met** (worst 22.0 ms conducting, 19.0 ms "not held").
- **Held at −20 °C, 3.1 V, aged sensors: not met** in this model (problem 6 in R3.7). The aged-cold threshold
  (5.98 V) is 0.46 V above the hold level (−5.52 V). At 3.2 V it is met only near 1.5 kHz; at 3.3 V it is met.
- **Each held sensor with its zener shorted or open: fails to "not held" and is visible at the next self-test.**
- The 1 ms clock gap never released a held path where the path held (HELD_N ≤ 0.61 V during it).

### R3.4a Discharge and resistor pulse stress [SIM `discharge_wpf.cir`]

From 2,200 V to below 60 V (always-connected loads included, the capacitor's own 10 MΩ left out):

| Case | Time | Peak current per path | Dump resistor (each): peak power / energy | Bottom device: peak / energy |
|---|---|---|---|---|
| One path, nominal | 1.63 s | 0.49 A | 354 W / 80.0 J | 63 W / 0.35 J |
| One path, slowest (R + 10 %, cold TCR, C + 5 %) | 1.98 s | 0.42 A | 304 W / 84.0 J | 59 W / 0.32 J |
| One path, fastest (R − 10 %, hot, C − 5 %) | 1.32 s | 0.57 A | 415 W / 75.9 J | 72 W / 0.39 J |
| Both paths, nominal / slowest | 0.82 / 0.99 s | 0.49 / 0.42 A | 354 / 304 W, 40 / 42 J | 0.18 J |
| One path, R − 10 % with C + 5 % (most energy per resistor) | 1.54 s | 0.54 A | 391 W / 83.9 J | 70 W / 0.41 J |
| One path, device 2 shorted | 1.63 s | 0.49 A | 355 W / 80.2 J | 96 W / 0.35 J |
| One path, **release failed** (gate decays through 1.01 MΩ only) | **4.68 s** | 0.23 A | 78 W / 44.6 J | 41 W / **26.6 J** |

Limit 3 s: met by one path alone except when its release has also failed (then path B, held by the other
controller, must release too — as in v0.2). Dump resistors: ≤ 84 J of the EY's 400 J single-impulse rating; 733 V
across each at the start against 550 V working (unchanged open question for Ohmite). Every high-value resistor
dissipates microwatts to milliwatts during a dump: R6107 (10 MΩ per device) ≤ 0.14 W peak (with a shorted
neighbour), R1107 (string) ≤ 43 mW, R6101 (22 MΩ) ≤ 11 mW, R1115 (100 kΩ) ≤ 0.18 W for microseconds (≤ 14 µJ),
R1121 (100 MΩ) ≤ 3 µW — negligible against the 1–2 W ratings; no pulse rating is published to compare with.
Standing loss per stack at 2,200 V: string 0.24 W + per-device resistors 0.12 W.
### R3.5 Datasheets consulted, and what each says about the items the design authority could not verify

| Part | Document (as opened 27 Nov 2026) | What was checked | Finding |
|---|---|---|---|
| IXTT2N170D2 | IXYS **DS100418B(02/12)**, from the datasheets.com mirror (no Littelfuse-hosted copy found) | ratings, pinout, **Fig. 12** (normalised BV_DSX and V_GS(off) vs T_J) | V_DSX 1,700 V (T_J 25–150 °C); BV_DSX ≥ 1,700 V; V_GS(off) −2.0…−4.0 V; I_DSX(off) ≤ 25 µA / 500 µA (125 °C); R_DS(on) ≤ 6.5 Ω; C_iss 3,650 pF; terminals 1 G, 2/4 D (tab), 3 S — **pinout confirmed**. **Fig. 12 (typical curves, my reading):** BV_DSX ≈ 0.98 at −20 °C (≈ 0.985 at −40 °C) → **1,666 V cold**, *better* than the assumed 0.94 / 1,598 V; but \|V_GS(off)\| ≈ 0.89 at −20 °C and **≈ 1.11 at 70 °C**, *worse* than the assumed 1.06 → worst cut-off magnitude **4.44 V** at 70 °C, not 4.24 V. No avalanche rating. FBSOA point 204 W at 1,700 V / 120 mA / 5 s (T_C 75 °C) |
| GP02-40 | Vishay **doc 88635, revision 09-Aug-2022** | ratings, Fig. 4 (reverse leakage vs % V_RRM) | V_RRM 4,000 V; I_R ≤ 5 µA (25 °C) / ≤ 50 µA (100 °C) at rated V; typical (Fig. 4) ≈ 1.3–3 µA at 100 °C, almost flat with voltage; C_J 3 pF; DO-41. **Marked "Not for New Designs"** — see R3.8 |
| CRHV2512 (22 MΩ, 100 MΩ) | Vishay **doc 68002, revision 12-Nov-2024** | range, voltage, VCR | 2512: 10 MΩ–1 GΩ (1 %), 3,000 V max working (or √(P·R)), 1 W at 70 °C, VCR 10 ppm/V, TCR ±100 ppm/K. **No pulse/surge rating stated** (only "short time overload < 0.5 % ΔR", level not given). Ordering codes built from the document's scheme, not seen in a listing |
| HVCR2512 (10 MΩ) | Stackpole SEI-HVCR — **not re-opened** (vendor URL returns a 404 page; distributor copy timed out) | — | 3,000 V working and 10 MΩ in the standard list, as read for the v0.2 capture [UNVERIFIED this session] |
| 4.7 MΩ HV 2512 (change order F-5) | CRHV 68002 (above); HVCR list as read for v0.2 | is the value orderable? | **Not found**: HVCR list starts at 10 MΩ, CRHV2512 at 10 MΩ; CRHV1210 4M70 exists (1,750 V) but its 3.2 mm body is short for 733–880 V. Resolved by W-1 (2 × 10 MΩ) |
| C2220Y332JGGACAUTO | **DigiKey listing** only; KEMET C1035 datasheet **not opened** (expired TLS certificate on content.kemet.com) | rating, construction | 3,300 pF ± 5 %, 2,000 V, C0G, 2220, floating-electrode, flexible termination, AEC-Q200, ≤ 2.7 mm thick [distributor, UNVERIFIED]. C0G capacitance change with DC voltage is negligible for class-I ceramics (general property, **not checked in KEMET's data**). The previously drawn C2220C332JGGACTU was **not** found in any listing |
| MMBFJ270 | onsemi **MMBFJ270/D Rev 2, May 2022** | ratings, pinout | V_DG −30 V, V_GS 30 V, V_GS(off) 0.5–2.0 V, I_DSS 2–15 mA. **Pin numbers are not printed**: the package drawing puts D and S on the two-lead side and G alone, consistent with 1 D / 2 S / 3 G (as the MMBFJ177) [human check needed] |
| MMSZ4687T1G | onsemi **MMSZ4678T1/D Rev 13, Aug 2021** | V_Z, leakage, **temperature coefficient** | 4.09 / 4.30 / 4.52 V at 50 µA; I_R ≤ 4 µA at 2 V; **Fig. 1: typical TC ≈ 0 mV/K at 4.3 V** (≈ +0.8 mV/K for the old 4.7 V part), so ngspice ignoring the zener `tbv1` no longer matters |
| TLP187, BSS138, BAT54S, BAV199, SMF15CA, EY152KE | unchanged from v0.2 (datasheets as listed in §2–§7) | — | — |

**Creepage at 2,200 V (note only; no layout).** Voltages across each part are the simulated worst cases of R3.2/R3.3.
- TO-268 (IXTT2N170D2): drain is the tab; gate and source are the two outer leads (lead pitch 5.45 mm, from the
  standard TO-268 outline; the TO-268 dimension table was not read in DS100418B). Tab-to-source sees ≈ 550 V
  normally and up to ≈ 1.3 kV after a single fault (static) or 1.6 kV transiently. The package's own tab-to-lead
  distance (a few mm) is below plain-board creepage for 1.3–1.6 kV; coating or potting will be needed. Gate–source
  ≤ 18.5 V (TVS).
- DO-41 (GP02-40) on 12.7 mm pitch: anode–cathode normally < 1 V, up to the steering voltage after a device short
  (≈ 0.45–0.6 kV [SIM]); ≈ 10 mm between pads.
- 2512 chips (HVCR/CRHV): ≈ 4.5 mm between terminations [EST]; up to 880 V (string pair, one open) and
  ≈ 1.3 kV (per-device 10 MΩ across a device after a neighbour's short) → coating needed for the latter.
- 2220 C0G: ≈ 4.5 mm terminal gap [EST]; up to ≈ 1.3–1.6 kV after a fault → coating (surface arc-over is a known
  limit of HV MLCCs above ≈ 1 kV; KEMET guidance not read).
- The whole stack (top to `HV_RTN`) is 2,200 V: group distances between the top device, dump resistors and
  low-voltage nodes are a layout requirement (§B12), not settled here.
### R3.6 Part-failure table for the new and changed parts (stack A shown; stack B identical with its own references)

"Discharges by default?" = does the path still empty the capacitor when nothing holds it (no clock, no power)?
"Visible?" = which check finds the fault: **ST** = switch-on / daily self-test (the path cannot be held, or a
held line reads "not held"), **T-7** = per-sensor read-back during the self-test discharge (each of the four HELD
lines proven separately, §B14.5), **τ** = discharge time-constant fit when each path is released alone,
**charge** = charge time-out. Device voltages are the simulated worst case at 2,200 V across −20…+70 °C with
tolerance spread (static, R3.2), against 1,666 V (cold) / 1,700 V (hot).

| Part (A / B) | Fault | Discharges by default? | Worst device voltage | Visible? |
|---|---|---|---|---|
| Q1101–Q1104 (IXTT2N170D2) | any one D–S short | yes (that device conducts; with no hold all conduct) | see R3.2 table: ≤ 1,168 V cold / 1,267 V hot (Q1102 worst; a Q1101 short makes the whole path conduct) | no, latent while the other three share; a second short is then a cascade risk. τ unchanged (4.5 kΩ dominates). **Latent** |
| Q1101–Q1104 | open | path A no; path B yes (fault 7) | ≤ 646 V | τ (path A alone does not discharge) |
| Q1101 | G–S short | yes, A conducts | — | ST (cannot hold A) |
| R1107–R1110 ‖ R6115–R6118 (string pair) | one resistor of a pair open | yes | ≤ 896 V | **latent** (that tap shifts by ≈ 1/5 of the voltage) |
| string pair | element shorted | yes | ≤ 1,353 V (cold, one run; 855 V hot) | latent |
| *as change order: single 4.7 MΩ* | *open* | *yes* | ***2,156–2,175 V — above the rating*** | *latent; the device then breaks down* |
| C1101–C1104 | short | yes | as element short, ≤ 886 V | latent |
| C1101–C1104 | open | yes | dynamic only: see R3.3 | latent |
| R6107–R6110 (per-device 10 MΩ) | open | yes | ≤ 1,219 V | latent |
| R6107–R6110 | short | yes (that device bypassed) | ≤ 1,274 V | latent (as a device short) |
| C1137–C1140 (per-device 3.3 nF) | short | yes | ≤ 1,277 V | latent (as a device short) |
| C1137–C1140 | open | yes | static unaffected; fast edges see the device's own capacitance (R3.3) | latent |
| R1115–R1117 (100 kΩ feed) | open | yes | ≤ 1,107 V (gate then held only by 100 MΩ to its source → device conducts, as a short) | latent |
| R1115–R1117 | short | yes | ≤ 625 V | none needed (feed resistance only) |
| D1127–D1129 (GP02-40) | open | yes | ≤ 625 V (22 MΩ still feeds the gate) | latent |
| D1127–D1129 | short | yes | ≤ 614 V; a **second** fault (a device short above it) then drags the tap as in v0.2 (≈ 2.1 kV, CS cfg 1) | latent |
| R6101–R6103 (22 MΩ bypass) | open | yes | ≤ 1,104 V | latent |
| R6101–R6103 | short | yes | ≤ 622 V (diode bypassed: the v0.2 feed) | latent |
| R1121–R1123 (100 MΩ G–S) | open | yes | ≤ 619 V | none |
| R1121–R1123 | short | yes (device conducts at VGS = 0) | ≤ 1,277 V (= a device short) | latent |
| D1101–D1104 (gate TVS) | short | yes (device conducts) | ≤ 1,284 V; bottom TVS short: A conducts | upper: latent; D1101: ST |
| D1101–D1104 | open | yes | ≤ 618 V, but the gate–source voltage then reached 73 V in a hot run (V_GSM ±30 V): gate rupture likely, after which the device is a short (≤ 1,284 V) | latent (clamp lost) |
| R1194 (470 Ω pump output) | open | yes: no bias reaches the gate, A conducts | — | ST ("not held") |
| R1194 | short | yes | — | none; the cold power-up lock-out of sim/rev3 §2 can return at > 1.6 kHz (fails to "not held") |
| Q1112 (MMBFJ270 pilot) | open / never conducts | yes, slowly: release only through R1127 + R1128 (1.01 MΩ), path B meanwhile | — | τ / late "not held" in T-7 |
| Q1112 | always on | yes, A conducts | — | ST |
| D1125 / D1133 (MMSZ4687) | **short** | yes | — | **ST: the shorted sensor's LED pulls ≈ 1.2 mA from the pump, the gate sags to −3.9 V (cold) / −4.4 V (hot) and the other sensor reads "not held"** [SIM R3.5]. Fails safe and visible (better than the change order's "the other sensor decides") |
| D1125 / D1133 | open | yes | — | ST: that line never reads "held" |
| R1137 / R1196 (3.9 kΩ) | open | yes | — | ST (that line "not held") |
| R1137 / R1196 | short | yes | — | not visible; threshold ≈ 0.2–0.4 V lower on that sensor only (other sensor unchanged) |
| R1138 / R1197 (22 kΩ shunt) | open | yes | — | not visible; that sensor's threshold falls ≈ 0.3 V and leakage can reach the LED — the other sensor still decides |
| R1138 / R1197 | short | yes | — | ST (that line "not held") |
| U1101 / U1105 | Darlington C–E short | yes | — | T-7 (that line stays low when A is released alone) |
| U1101 / U1105 | LED or output open, not fitted, aged | yes | — | ST ("not held") |
| TP1107 / TP1108 | short to neighbour | yes | — | ST / T-7 |
| `HOLD_A_HELD2_N` wire | open | yes | — | ST (47 kΩ pull-up on 09 reads "not held") |

No single fault of a new part stops a path from discharging by default. Every single fault that raises a device
above its simulated fault-free level is latent (not seen by a self-test); with W-1 none of them exceeds the rating
in this model (worst margin in R3.2). The zener short, previously the latent fault F-2/I-4, is now visible.
### R3.7 Problems with the change order and the evidence behind it (for the design authority)

1. **F-5 single 4.7 MΩ string elements make a single open resistor an overstress** [SIM R3.2]. With the gate
   feeds steered, an open bottom element (R1107) lets tap T1 float up to the stack top; every upper device then
   conducts and the bottom device is asked to block **2,156–2,175 V** (cold rating 1,666 V; ratio 1.29). An
   open R1108 gives 1,257 V. This is the same class of fault as I-3 (a tap losing its reference) and was not in the
   CS Q1 case list (string *short* only). **Departure W-1** (below) fixes it on this sheet.
2. **F-5 part not available as specified**: no 4.7 MΩ high-voltage 2512 chip was found (HVCR list and CRHV2512
   both start at 10 MΩ). W-1 uses the existing HVCR2512 10 MΩ.
3. **F-2 GP02-40 is "Not for New Designs"** (Vishay 88635 rev 09-Aug-2022). It is drawn as ordered, with a
   `Verify` field. A replacement must be a 2–4 kV, ≤ 0.25 A rectifier whose **hot reverse leakage stays below
   ≈ 50 µA at 70 °C**: device-short sharing degrades about 2.2 V per µA of steering-diode leakage (R3.2 table:
   1,161 / 1,172 / 1,278 / 1,631 V at 0 / 5 / 50 / 200 µA, hot, device 2 shorted).
4. **F-1 temperature factors**: Fig. 12 gives BV_DSX ≈ 0.98 at −20 °C (1,666 V, better than assumed) but
   \|V_GS(off)\| ≈ 1.11 at 70 °C (worse than the 1.06 assumed). With a true 70 °C sensor model the lowest held
   threshold is **4.72 V** [SIM R3.4], so the margin over the worst cut-off (4.44 V) is **0.28 V**, not the 0.71 V
   of sim/rev3 §1. Still positive, but thin; it rests on typical-curve readings.
5. **The −20 °C results in `sim/rev3` and `sim/charger-storage` were not at −20 °C for the semiconductors.** In
   ngspice 42 `reset` returns the circuit to the netlist temperature (27 °C), and those netlists set `option temp`
   before `reset`. Checked with one BAT54 at 1 mA: 0.323 V after "−20 °C" + `reset` (the same as 27 °C); 0.263 V
   with `option temp=70` given after `reset`. My netlists set `option temp=$tc` after `reset`.
6. **With that corrected, the aged cold case fails** [SIM R3.4]: at −20 °C, 3.1 V clock, capacitors at 70 %,
   both sensors read "held" only on the ripple peaks (HELD_N swings to 4.9 V) at 1.35, 1.5 and 1.65 kHz — with
   aged *and* with new sensors (CTR 500 %). Hold worst point −5.5 V against an aged-cold threshold of 5.98 V. At a
   3.2 V clock it holds at 1.5 kHz (HELD_N ≤ 0.78 V) but not at 1.35 kHz; at 3.3 V it holds; at 2.9 V the release
   pilot is never pinched off and the path never holds. Fails safe (no charging) but unusable in the cold. Not
   fixable by a value on this sheet: bigger pump capacitors (4.7 µF) or a 220 Ω output resistor bring back the
   power-up lock-out; a 47 kΩ LED shunt only lowers the swing to 4.4 V. **Needs a decision** (raise and specify
   the hold-clock amplitude at the pump ≥ 3.2 V over temperature on sheet 09, or redesign the pump), then a cold
   measurement. This is the "unsettled" item; my answer is that it is not met in this model.
7. **F-10's description of a shorted zener is incomplete** (in the safe direction): the other sensor does not
   simply "decide" — the shorted string loads the pump (≈ 1.2 mA), the gate sags to −3.9 V (cold) / −4.4 V (hot)
   and the path reads "not held", so the fault is visible at the next self-test. At 70 °C the sagged gate (−4.43 V)
   sits at the worst cut-off (4.44 V): the bottom device may conduct slightly, but the path reads "not held" and
   the charger is not enabled.
8. **Dynamic bounding case with a shorted device**: a 1 µs 1,000 → 2,200 V step on a stack with device 2 shorted
   puts 1,633 V on the bottom device (margin 0.02); with the network not yet settled, the following
   bounding events reach 2,087 V (above the rating). These steps are far faster than anything that can reach a held stack (the
   charger needs seconds); the realistic shock-and-recharge sequence (`stack_shock_wpf.cir`) never exceeds the
   static value (≤ 1,280 V). Reported, not acted on.
9. Smaller points: the 100 kΩ gate-feed resistors R1115–R1120 now see < 1 V normally and ≤ 7 V in a fault
   (the diode takes the stress), so their v0.2 pulse-rating `Verify` is withdrawn; R1121–R1126 (100 MΩ) see ≤ 18 V
   while the TVS is intact, so a high-voltage chip is not needed there electrically — kept as ordered (surface
   leakage at 100 MΩ favours the larger body).

### R3.8 Departures from the change order

| # | Change order | Drawn | Why |
|---|---|---|---|
| W-1 | F-5: R1107–R1114 4.7 MΩ HV chip | **each element 2 × 10 MΩ HVCR2512 in parallel** (R1107–R1114 + new **R6115–R6122**), 5.0 MΩ per element, 20 MΩ per string | one open 4.7 MΩ element puts 2,156–2,175 V on one device [SIM]; with a pair, one open resistor gives ≤ 896 V. Also no 4.7 MΩ HV 2512 part was found. Costs 0.02 W more standing loss per stack at 2,200 V (string 0.24 W instead of 0.26 W: lower, since 20 MΩ > 18.8 MΩ) and slightly softer sharing (≤ +54 V in the device-short Monte Carlo against the 4.7 MΩ string) |
| W-2 | F-7: keep C1101–C1108 (C2220C332JGGACTU) | MPN changed to **C2220Y332JGGACAUTO** (same value, voltage, dielectric, case) for all 16 3.3 nF parts | the old code was not found in any listing; the AUTO code is the change order's own candidate for C1137–C1144 |
| W-3 | F-2: "GP02-40" | drawn as **GP02-40-E3/54** (ordering form of the datasheet's example code) with a `Verify` flag | part is "Not for New Designs" (problem 3) |

### R3.9 What still needs measurement or better models

- The hold level at a true −20 °C with the real clock buffer, pump capacitors and diodes (problem 6); the 1.35–1.65
  kHz window; the clock amplitude actually delivered at the pump input over temperature.
- IXTT2N170D2 V_GS(off) spread at 70 °C (Fig. 12 is a typical curve), BV_DSX at −20 °C (typical curve), and its
  behaviour in avalanche (no rating) — every single-fault margin here is to the *rating*, not to breakdown.
- Steering-diode reverse leakage at 70 °C for whichever part replaces GP02-40 (≤ 50 µA assumed as a bound).
- HVCR/CRHV pulse capability (not published) — simulated pulse dissipation is tiny (R3.3), but surge ratings matter
  for a dump into a shorted stack and for ESD/handling.
- KEMET C2220Y332JGGACAUTO datasheet: floating-electrode rating, surface arc-over guidance, ageing (C0G: none).
- Creepage/coating at 1.3–1.6 kV across single parts after a fault (R3.5).
- Thermal: the "release failed" case puts ≈ 27 J into the bottom device over ≈ 4.5 s at ≤ 41 W peak
  [SIM]; needs the maker's SOA at mid voltages and a board thermal model.
- All models are hand-built; no maker SPICE model exists for the depletion devices. The simulator needed
  continuation (DC sweeps) and a 20 µs step limit to give converged answers; an unsettled pseudo-transient fallback
  and a kinked leakage source both produced plausible-looking wrong numbers during this work (fixed; see R3.2).

### R3.10 Build, cross-check and files

- `bash tools/build.sh`: **BUILD OK** — 0 ERC errors; sheet 11 now 230 parts; netlist round trip matches the pin
  table. Nothing new needed an accepted ERC warning.
- `python3 tools/xcheck.py`: `HOLD_A_HELD2_N` and `HOLD_B_HELD2_N` are listed as **single-sheet nets** — expected:
  their far end (pull-ups and the four-line AND on 09_interlock, WP-D) is not yet drawn in this worktree, where sheet
  09 is still at issue 2 (its `HOLD_x_HELD_N` pull-ups still read 10 kΩ). Names are as contract issue 3 §5.4; not
  renamed.
- Files changed: `hardware/aed-main/specs/11_hv_storage.toml`, `hardware/lib/src/aed_storage.toml` (IXTT2N170D2
  replaces IXTT10N100D2), the generated `hardware/lib/aed_storage.kicad_sym`, `hardware/aed-main/11_hv_storage.kicad_sch`
  and the regenerated PDF, this file, and the new folder `hardware/aed-main/sim/rev3-wpf/` (netlists, models,
  `gen_ctl.py`, `run.sh`, `notes.md`).
- Simulation bookkeeping: on a heavily loaded machine the 70 °C half of `stack_static_wpf` was run as two parallel
  processes with the same cases (the second half with Monte Carlo seed 20261130); the committed `stack_static_wpf.ctl`
  runs everything in one process with seed 20261128, so a re-run reproduces the cases and the same order of
  results, not every last volt of the hot fault rows.

## Revision 0.4 (4 December 2026)

> **NOT FOR CONSTRUCTION — unreviewed design.** Every figure marked [SIM] below is a simulation with hand-built
> models (ngspice 42, `hardware/aed-main/sim/rev4-wpf/`, results in `out/summary.txt`), not a measurement. Nothing
> here has been built, and nothing here is safe or ready for use on a person or animal. Nothing here is an
> instruction to build, power or test anything.

Applied from `capture-notes/rev4-changes.md` section WP-F (F-1…F-6), against `docs/HARDWARE_DESIGN.md` v0.4 and
`contract.md` issue 4, with the hold-circuit fix of `sim/rev3-fix` (FIX §2). Branch
`worktree-agent-a1e98859e33105ca2`.

### R4.0 In plain language

Each discharge path is kept switched off by a small negative voltage made by a charge pump that only works while
its controller sends it a clock. In revision 0.4 that clock arrives at 5 volts instead of 3.3 volts (a level
translator on sheet 09), which makes the hold much stronger in the cold. I drew the sheet-11 half of that change,
added a second protection diode on every transistor gate, and then simulated the sheet exactly as drawn, with the
translator modelled from TI's datasheet, at −20, 27 and 70 °C, with old and new parts and a clock of 4.0 to 5.5 V.

1. **It holds everywhere, with room to spare.** The weakest hold (−20 °C, old parts, 4.0 V clock) is −7.90 V,
   1.55 V beyond what the "held" sensors need. It reads "held" within 21.4 ms of switch-on (the firmware waits 35 ms)
   and a 1 ms gap in the clock never lets go.
2. **It lets go in time in every way the clock can be lost:** clock stopped low ≤ 10.0 ms, stopped high ≤ 17.8 ms,
   controller's supply lost ≤ 16.0 ms, the 5 V supply lost ≤ 19.1 ms from the moment it starts to fall. The firmware
   allows 25 ms.
3. **But the change order as written had two single-part failures that broke that** (problem 1): if the new 1 kΩ
   resistor opened, losing a supply took up to 30 ms to release; if one particular new 1 MΩ resistor opened, release
   took up to 64 ms. I fixed both by splitting those resistors into two or three parallel parts of the same total
   value (departures W-4, W-5, eight extra resistors on the sheet). With any one of them open, release now stays
   ≤ 23.6 ms.
4. **The second protection diode on each gate has a hidden cost** (problem 2). The leakage of these diodes was never
   in any model. On the upper transistors it pushes voltage onto the bottom transistor, and doubling the diodes
   doubles it. If each diode leaks ≤ 2 µA when hot, little changes; at 10 µA each, a stack with one transistor
   already failed would put its full rating on another. The datasheet value is not known to me: it is now a
   requirement on the part (`Verify`).
5. **The 5 V translator may be driven harder than its rating at each clock edge** (problem 3): up to 64 mA for
   microseconds against a 50 mA absolute maximum, if the part is as strong as a typical one. **Answered:** WP-D
   added a 15 Ω resistor at each translator output on sheet 09; re-simulated (R4.12), the peak falls to 43 mA and
   the hold still has 2.1 V of margin at a 4.75 V supply (1.3 V at 4.0 V), so sheet 11 is unchanged.

### R4.1 Changes applied (designators; stack B identical with its own references)

| Item | Parts | What |
|---|---|---|
| F-1 | R1131, R1132 | 100 kΩ → **2.0 kΩ** 1 % 0.1 W, each with a new parallel **R6133 / R6134 2.0 kΩ** (= 1.0 kΩ: contract default kept; **departure W-4**) |
| F-1 | R1133, R1134 | 10 Ω → **22 Ω** (with a `Verify` on the translator's edge current, problem 3) |
| F-1 | **R6123, R6126** | 1.00 MΩ `RLSx_P1`–`HV_RTN` (as ordered) |
| F-1 | **R6124 ‖ R6135, R6127 ‖ R6136** | `RLSx_P2`–`HV_RTN`: **2 × 2.0 MΩ** instead of one 1 MΩ (**W-5**) |
| F-1 | **R6125 ‖ R6129 ‖ R6130, R6128 ‖ R6131 ‖ R6132** | `RLSx_P3`–`HV_RTN`: **3 × 3.0 MΩ** instead of one 1 MΩ (**W-5**) |
| F-1 | D1125, D1133, D1126, D1134 | MMSZ4687T1G → **MMSZ4688T1G** (4.47–4.94 V at 50 µA, onsemi MMSZ4678T1/D Rev 13) |
| F-2 | **D1135–D1142** SMF15CA | second gate–source clamp, each in parallel with D1101…D1108 (D1135 ∥ D1101 on `STKA_G`, D1139 ∥ D1105 on `STKB_G`) |
| F-3 | D1127–D1132 GP02-40 | `Verify` = the change order's NRND text and replacement requirement |
| F-4 | group notes `holdA`, `holdB`, `stackA`, `ovp`; U1101/U1102/U1105/U1106 and zener descriptions | thresholds, margins, hold level, release times as simulated (R4.2, R4.3); "0.71 V" and "4.95..6.12 V" removed ("727 V" was already gone) |
| F-5 | sheet comment, `terminals` and `stackA` notes | conformal coating required on the HV zone (1.3–1.6 kV across one part after a single fault) |
| F-6 | sheet comment, `terminals` note | capacitor cable loop inductance ≤ 0.2 µH (2.73 / 3.13 / 3.59 kV at 0.2 / 0.5 / 1 µH, SIM rev3-wpg S-2) |
| — | sheet header, `[sheet]`, `HOLD_x_DRV` net comment, R1194/R1195 descriptions; `Verify` on all 16 clamps | rev 0.4 sources; the cold lock-out now lies below a 3.5 V clock; clamp leakage requirement (problem 2) |

New references: R6123–R6136, D1135–D1142 (change order: R6123–R6128, D1135–D1142; R6129–R6136 are W-4/W-5).
Sheet total **252 parts** (was 230). The sheet keeps its NOT FOR CONSTRUCTION notice.

### R4.2 SIM-D3 (sheet-11 half): hold and release with the drawn sheet and the SN74LVC1T45 [SIM `hold_wpf.cir`] — BEFORE R990

> These are the **before R990** results (translator straight into R1133). Sheet 09 now has R990 / R991 15 Ω in series;
> the results with them are in **R4.12** and supersede this section's figures where they differ.

Translator model from TI SCES515N §5.5 (TA −40…85 °C): VOH ≥ 3.8 V at −32 mA (VCCB 4.5 V) and VOL ≤ 0.55 V at
32 mA, i.e. ≤ 21.9 Ω up / 17.2 Ω down; 25 / 22.9 Ω at 3.0 V; "if either VCC input is at GND, both ports are in the
high-impedance state". "Weak" = those limits, "strong" = 6 Ω [EST typical]. Aged = pump capacitors 70 %, sensor CTR
250 %, maximum zener; fresh = 100 %, CTR 10,000 %, minimum zener. Pilot pinch-off 2.0 V for holding, 0.5 V for
releasing. Details and traps in `sim/rev4-wpf/notes.md`.

**Hold** (bottom gate, worst point of the settled window, 1.35 / 1.65 kHz; "held" needs both lines < 1.2 V):

| Clock (`5V0_SYS`) | −20 °C aged | 27 °C aged | 70 °C aged |
|---|---|---|---|
| 4.0 V | **−7.90** / −8.01 V | −8.06 / −8.17 V | −8.12 / −8.24 V |
| 4.75 V | −8.78 / −8.95 V | −8.94 / −9.12 V | −9.01 / −9.19 V |
| 5.5 V | −9.59 / −9.81 V | −9.75 / −9.98 V | −9.82 / −10.06 V |
| 5.5 V, fresh, strong driver | −10.08 V | −10.26 V | **−10.35 V** (−10.65 V best point) |

- **Margin over the "held" threshold:** highest threshold (aged, max zener) 6.35 / 6.31 / 6.27 V at −20 / 27 / 70 °C
  [SIM `held_margin_wpf.cir`] → **1.55 V** at the weakest corner (−20 °C, 4.0 V), 1.75 V at 27 °C, 1.85 V at 70 °C;
  2.43 V at −20 °C with a 4.75 V clock. HELD_N ≤ 0.56 V while held at every corner.
- **Time to a steady "held" from cold:** ≤ **21.4 ms** (−20 °C, aged, 4.0 V, 40 % duty); 9.5–21.3 ms otherwise.
- **1 ms clock gap:** never released (HELD_N ≤ 0.56 V) at any corner of the table.
- **Stress cases:** 2 kHz and 40 % duty hold (−8.09 / −7.92 V). Clock 3.75 V: holds (−7.73 V); **3.5 V: holds
  (−7.43 V) but the 1 ms gap makes the lines read "not held" for a moment** (3.49 V), so ≈ 3.5 V is the edge;
  `5V0_SYS` is required ≥ 4.9 V in use (§B1.6). Gate never more negative than −10.65 V (clamps start at 16.7 V).
- **The two gate clamps on the bottom gate (F-2)** — with 500 pF and 0.1 / 1 / 20 µA per clamp (bounds) — change the
  hold by < 0.11 V and the release by < 0.1 ms against one clamp; at four times those bounds (2 nF, 80 µA) the hold
  moves 0.17 V and the release 0.03 ms. **No effect worth stating.**

**Release** (time from the event to the gate passing the smallest cut-off, −1.78 / −2.0 / −2.22 V; pilot 0.5 V):

| Way of losing the hold | −20 °C aged / fresh | 27 °C aged / fresh | 70 °C aged / fresh | worst |
|---|---|---|---|---|
| clock stopped **low** (firmware rule; controller reset) | 7.6 / 9.7 ms | 7.9 / 9.9 ms | 8.0 / 10.0 ms | **10.0 ms** |
| clock stopped **high** (controller frozen) | 12.7 / 16.2 ms | 13.6 / 17.0 ms | 14.5 / 17.8 ms | **17.8 ms** ("not held" 17.5 ms) |
| `5V0_SYS` lost, falling in 1 ms (timed from the start of the fall) | 8.4 / 9.8 ms | 8.7 / 10.0 ms | 11.8 / 15.8 ms | **15.8 ms** |
| `5V0_SYS` lost, falling in 20 ms | 14.4 / 17.8 ms | 15.8 / 18.5 ms | 16.9 / 19.1 ms | **19.1 ms** |
| controller rail lost (translator high-impedance), high or low half-cycle | 8.5 / 9.7 ms | 8.7 / 9.9 ms | 11.9 / 16.0 ms | **16.0 ms** ("not held" 10.0 ms) |
| over-voltage force opto lit, clock still running (fresh pump, aged opto) | 2.2 ms | — | 2.1 ms | **2.2 ms** |

Every case releases within the firmware's 25 ms. With the pilot at 2.0 V instead of 0.5 V, stopped high takes
8.5–9.3 ms. When `5V0_SYS` is lost the HELD pull-ups on 09 lose their supply too, so the lines cannot report "not
held" (they sit at 0 V); the logic that reads them is on `5V0_SYS` as well (problem 7). **`5V0_SYS` sagging and
staying** (clock running): at 4.0 and 3.5 V the path stays held; at 3.0 V it releases after 39 ms cold (holds hot);
at 2.5 V it releases in 4.9–10.2 ms. A sag is therefore not a reliable release, only a loss is — the direction the
design wants (a dip should not dump a charge); noted because §B1.6 says "below ≈ 4.0 V … dumps a charge".

**Translator current** (sampled every ≤ 10 µs): average ≤ 21.8 mA; edge peaks ≤ 47 mA with the datasheet-limit
driver at 5.5 V, **≤ 63.8 mA with a 6 Ω [EST] driver** (problem 3).

### R4.3 "Held" sensor margin (J-7) [SIM `held_margin_wpf.cir`]

| Corner | −20 °C | 27 °C | 70 °C |
|---|---|---|---|
| Lowest threshold (4.47 V zener, CTR 10,000 %, low LED drop, 20 µA dark current) | 5.39 V | 5.26 V | **5.13 V** |
| IXTT2N170D2 largest cut-off (4.0 V × DS100418B Fig. 12: 0.89 / 1.00 / 1.11) | 3.56 V | 4.00 V | 4.44 V |
| **Margin** (a conducting device can never read "held") | 1.83 V | 1.26 V | **0.69 V** |
| Highest threshold (4.94 V, CTR 250 %, high LED drop) | 6.35 V | 6.31 V | 6.27 V |
| Weakest hold at that temperature (4.0 V clock, aged) | 7.90 V | 8.06 V | 8.12 V |
| **Margin** (a held device always reads "held") | 1.55 V | 1.75 V | 1.85 V |

The change order's F-4 text says "sensor thresholds 4.72–6.35 V"; 4.72 V was the **MMSZ4687** low end. With the
MMSZ4688 drawn the band is **5.13–6.35 V**; the 0.69 V margin it quotes is 5.13 − 4.44 (D-R4-1).

### R4.4 SIM-F1: static sharing with steering-diode leakage and the second clamps [SIM `stack_static_f1.cir`]

The change order names `stack_static_n4` (sim/charger-storage). That netlist describes the rev-0.2 sheet through
configuration switches, so I used the rev-0.3 as-drawn netlist (`sim/rev3-wpf/stack_static_wpf.cir`) brought to
rev 0.4 instead (D-R4-3): two clamps per gate, the bottom gate held at −8.4 V (and −10.6 V) through R1194, clamp
leakage as a parameter. 2,200 V, DC sweep from 0 V; device leakage 30 % of its maximum; cold = −20 °C (cut-off
× 0.89, rating 1,666 V), hot = 70 °C (× 1.11, 1,700 V). No operating-point fallback in any run.

| GP02-40 leakage (each) | 0 | 5 µA | 10 µA | 20 µA | 50 µA |
|---|---|---|---|---|---|
| no fault, cold / hot | 553 / 554 V | 553 / 553 V | 553 / 553 V | 553 / 553 V | 553 / 553 V |
| Q1102 shorted, cold / hot | 1,160 / 1,161 V | 1,171 / 1,172 V | 1,183 / 1,184 V | 1,207 / 1,207 V | **1,277 / 1,278 V (margin 0.23 / 0.25)** |
| Q1103 shorted, cold / hot | 896 / 892 V | 920 / 914 V | 945 / 937 V | 994 / 983 V | 1,028 / 1,024 V |
| Q1104 shorted, cold / hot | 798 / 791 V | 823 / 814 V | 841 / 831 V | 870 / 856 V | 843 / 836 V |

About 2.3 V per µA on the worst case, as rev 0.3 found (1,278 V at 50 µA then and now). The stronger rev-0.4 hold
(−10.6 V) changes nothing (1,278 V). One diode at the bound and two at 10 %: ≤ 1,278 V.

**Clamp leakage (new; never modelled before)**, hot, Q1102 shorted (no fault in brackets), worst of GP02 5 / 50 µA:

| Leakage per clamp, at VGS ≈ 3.4 V | 0.1 µA | 1 µA | 2 µA | 3 µA | 5 µA | 10 µA |
|---|---|---|---|---|---|---|
| ONE clamp per gate (rev 0.3) | 1,279 V | 1,286 V | 1,294 V | 1,302 V | 1,318 V | 1,374 V (739 V) |
| **TWO clamps per gate (rev 0.4, F-2)** | 1,280 V | 1,294 V | 1,310 V | 1,326 V | 1,374 V | **1,697 V, margin 0.00** (1,035 V) |

Mechanism: each upper gate is fed from its tap through 22 MΩ (the steering diode blocks the other way), so leakage
from source to gate lifts that gate by ≈ 22 V per µA; the device follows its gate and the bottom device takes the
difference. **This is problem 2.**

### R4.5 Standing load [CALC `sim/rev4/standing.py`]

None of the new parts is across `HV_CAP_P`: R6123–R6136, R1131/R1132 sit on low-voltage nodes to `HV_RTN` / `GND`;
the clamps are diodes. `standing.py` over this worktree still finds **114 resistors**, sheet 11 unchanged, board
**3.077 MΩ (0.325 µS)** — this worktree still has sheet 13 at rev 0.3; with WP-G's G-1 (R1370/R1371 → 100 MΩ) the
board is 3.572 MΩ = **0.280 µS**, under the 0.300 µS contract maximum. Nothing to change in `[standing_load]` from
this sheet.

### R4.6 Single-fault check of the new and changed parts [SIM `out/faults.txt`]

"Release" = gate past the cut-off after the clock or a supply is lost, worst over −20 / 27 / 70 °C, aged / fresh,
pilot 0.5 / 2.0 V and the four ways of losing the clock (stopped low, stopped high, `5V0_SYS` lost, controller rail
lost). Requirement: ≤ 25 ms. Most serious first.

| Part | Fault | Result | Seen? |
|---|---|---|---|
| **R6125 (P3 bleed) as ordered: single 1 MΩ** | open | **release up to 64.5 ms** (stopped high), **45.3 ms stopped low**, 53.6 ms supply lost | stopped-low > 25 ms is caught by the self-test's release check; the stopped-high / supply cases are latent |
| **R1131 as ordered: single 1 kΩ** | open | **release up to 30.0 ms** (`5V0_SYS` lost), 29.4 ms (controller rail lost); clock stops unchanged (10 ms) | latent (the self-test stops the clock, it does not remove a supply) |
| R6124 as ordered: single 1 MΩ | open | 24.3 ms (stopped high, hot, fresh): inside 25 ms by 0.7 ms | latent |
| R6125 ‖ R6129 ‖ R6130 (W-5) | one open | ≤ 23.6 ms | latent (within the requirement) |
| | one shorted | never held | ST |
| R1131 ‖ R6133 (W-4) | one open | ≤ 16.9 ms | latent (within the requirement) |
| | one shorted | never held; translator driven into a short (160 mA peaks) | ST |
| R6124 ‖ R6135 (W-5) | one open | ≤ 18.0 ms | latent |
| | one shorted | never held (cold, aged); holds and releases in 12.5 ms (hot, strong pump) | ST, or none needed |
| R6123 (P1 bleed) | open | ≤ 17.8 ms (no effect) | none needed |
| | shorted | holds, releases ≤ 16.4 ms | none needed |
| R1133 (22 Ω) | shorted | holds (−11.0 V), releases 18.2 ms; **translator edge current 256 mA** (5× its absolute maximum; if it then fails, any stuck or open output releases the path) | latent until the translator fails |
| | open | never held | ST |
| D1125 / D1133 (MMSZ4688) | shorted | cold, old parts, 4.0 V clock: gate sags to −5.9 V and the other sensor reads "not held" (seen); at 5.5 V or hot: **held, latent** — that sensor reads "held" from about 1.5 V of bias, but `HOLD_OK` needs the other sensor too, whose threshold is ≥ 5.13 V > 4.44 V; release unchanged (9.9 ms) | latent (accepted in v0.4, J-2) |
| | open | never "held" | ST |
| D1135 (second bottom clamp) | open | no change | none needed |
| | shorted | gate shorted to `HV_RTN`: never held | ST |
| D1136–D1138 (second upper clamps) | open | no change (the partner clamp remains) | none needed |
| | shorted | that device conducts: as a device short (≤ 1,278 V, R4.4) | latent (as rev 0.3) |

**With W-4 and W-5, no single fault of a new or changed part keeps a path held longer than 23.6 ms, and none makes
a "held" line read wrongly in the unsafe direction** (a sensor with a shorted zener reads "held" early, but `HOLD_OK`
needs all four lines and the other sensor of the same path still needs ≥ 5.13 V).

### R4.7 Problems found (most serious first)

1. **The change order's F-1 has two single-part failures that delay release beyond the 25 ms allowance** [SIM]:
   one open 1 MΩ bleed on the last pilot-pump node (R6125 / R6128) → 43–64 ms; one open 1 kΩ pump-input resistor
   (R1131 / R1132) → 28–30 ms after a supply or controller loss. Both are bounded delays, not a path that never
   releases, and the other path (other controller) is unaffected — but a frozen controller with its clock stuck high
   plus one open resistor would leave that path held for 64 ms. **Fixed on this sheet by W-4 and W-5** (same total
   values; ≤ 16.9 ms and ≤ 23.6 ms with one part open). The 23.6 ms leaves 1.4 ms to the allowance in a hand-built
   model; more parts on P3, or a lower total there, would need the lock-out and gap cases re-run.
2. **F-2 doubles a leakage that was never modelled** [SIM R4.4]. Requirement now on every upper clamp (`Verify`):
   **≤ 2 µA at VR ≈ 3.5 V, 70 °C**. At 2 µA per clamp the worst single fault is 1,310 V (margin 0.23); at 5 µA
   1,374 V (0.19); at 10 µA 1,697 V (0.00). Littelfuse quotes IR ≤ 1 µA at 15 V, 25 °C (as read for WP-F §3.4); the
   hot value at 3.5 V was not available (the maker's page refused an automated download). TVS diodes usually leak
   far less at a quarter of their stand-off voltage, so this is probably met, **but it is not shown**. If it is not
   met, the cure is a gate clamp with a stated low leakage, or a lower feed resistance than 22 MΩ (which would need
   the I-3 steering analysis repeated) — not removing the second clamp, which J-11 needs.
3. **Translator edge current** [SIM]: ≤ 47 mA at SCES515N's output limits but up to 64 mA (22 mA average) if the
   part is as strong as a typical one (6 Ω [EST]); SCES515N's absolute maximum continuous output current is ±50 mA.
   R1133 at 33 Ω cuts the peak to 48 mA but moves the cold lock-out from below 3.5 V to between 3.75 and 4.0 V (it
   still holds at 4.0 V, −7.86 V) [SIM `out/other.txt`]. Left at 22 Ω as ordered; for the design authority and
   WP-D (who own the translator) — TI guidance on microsecond peaks into a capacitive load would settle it.
   R1133 shorted gives 256 mA peaks (R4.6). **Answered (R4.12):** WP-D added R990 / R991 15 Ω in series on sheet
   09; with them the strong-corner peak is 43.1 mA and the hold keeps its margin, so sheet 11 is unchanged. With
   R1133 shorted the series path is the translator + 15 Ω, so edge peaks are bounded by 5.5 V / 21 Ω = 0.26 A
   [CALC] (not re-simulated) and can still exceed 50 mA: R1133 shorted stays a latent translator-stress fault.
4. **Figures in the change order / design text that the drawn sheet does not meet exactly** [SIM]: "not held"
   after a stop **17.5 ms** (conducting 17.8 ms), not 16.9 ms (`system-figures` says ≤ 17.0); loss of `5V0_SYS`
   releases in **≤ 15.8 ms** (1 ms fall) / **19.1 ms** (20 ms fall, timed from its start), not "≈ 11 ms"; hold
   −7.90 … −10.65 V over 4.0–5.5 V, not "−8.2 to −9.8 V"; sensor band 5.13–6.35 V, not 4.72–6.35 V. All still inside
   the firmware's 25 / 35 ms. The differences come from the translator now being modelled from its datasheet
   (rev3-fix assumed 40 Ω and 4.75–5.25 V) and from the 5.5 V corner.
5. **A shorted sensor zener is latent** at most corners (R4.6), as v0.4 accepts (J-2). Noted because the
   cold, aged, 4.0 V corner still reveals it, so whether a self-test sees it depends on the supply and the parts.
6. **Simulator trap (affects another folder):** ngspice 42 evaluates `mode==3` and `mode==6` as false inside a
   B-source brace expression (1, 2, 4, 5 work). `sim/rev3-fix/hold_fix.cir` uses `mode==3` in its clock source, so
   its "buffer supply removed in a high half-cycle" cases actually ran as "stopped low, then high-impedance after
   0.9 ms". Not edited (not this package's folder); this folder uses `abs(mode-3)<0.5` and prints the mode back.
7. **With `5V0_SYS` absent the four HELD lines sit at 0 V** (their pull-ups are on `5V0_SYS`): "held" electrically.
   The logic reading them is unpowered too, so this is for WP-D to confirm on sheet 09 (that its defaults make
   `HOLD_OK` and the charger enables low), not a sheet-11 matter.

### R4.8 Departures from the change order

| # | Change order | Drawn | Why |
|---|---|---|---|
| W-4 | F-1: R1131 / R1132 1.00 kΩ | **2 × 2.0 kΩ in parallel** (R1131 ∥ R6133, R1132 ∥ R6134) = 1.0 kΩ | one open 1 kΩ delayed release to 30 ms after a supply loss [SIM]; one open of the pair: ≤ 16.9 ms. Contract default unchanged (1 kΩ) |
| W-5 | F-1: R6124 / R6127 and R6125 / R6128 1.00 MΩ | P2: **2 × 2.0 MΩ** (+ R6135 / R6136); P3: **3 × 3.0 MΩ** (+ R6129–R6132) | one open P3 bleed delayed release to 64 ms, one open P2 bleed to 24.3 ms [SIM]; with one part of a group open: ≤ 23.6 / 18.0 ms. Nominal values unchanged, so every nominal result stands |
| D-R4-1 | F-4: "sensor thresholds 4.72–6.35 V" | notes say **5.13–6.35 V** | 4.72 V is the MMSZ4687 figure; MMSZ4688 gives 5.13 V [SIM]; the 0.69 V margin the change order quotes is 5.13 − 4.44 |
| D-R4-2 | F-4: "hold −8.2 to −9.8 V" | notes say **−7.90 to −10.65 V** (4.0–5.5 V clock) | as simulated with the translator's datasheet output |
| D-R4-3 | SIM-F1 on `stack_static_n4` | run on the rev-0.3 as-drawn netlist brought to rev 0.4 (`stack_static_f1.cir`) | `stack_static_n4` describes the rev-0.2 sheet |

### R4.9 Figures to change in `system-figures.toml` (for the integrator)

**Updated after R990 (R4.12); these supersede the "before R990" values.**

| Key | Old | New | Source |
|---|---|---|---|
| `[timing.rescue] hold_not_held` | max 17.0 ms, "sim/rev3-fix (16.9 ms worst)" | **max 17.0 ms kept** ("not held" 16.8 ms, gate conducting 17.4 ms: 70 °C, fresh, 5.5 V, stopped high); ≤ 23.1 ms with one bleed part open | sim/rev4-wpf `r990.txt` |
| `[timing.rescue] hold_held_from_cold` | max 22.0 ms, "sim/rev3-fix (21.8 ms worst)" | **max 25.0 ms** (−20 °C, aged, 4.0 V clock, 1.35 kHz; 18.3 ms at 4.75 V; 26.5 ms at 40 % duty) — inside the firmware's 35 ms | sim/rev4-wpf `r990.txt` |
| new `[timing.rescue] hold_release_5v0_loss` | — | max 18.7 ms from the start of a 20 ms `5V0_SYS` fall (9.6 ms for a 1 ms fall) | sim/rev4-wpf `r990.txt` |
| new `[thresholds.hold] held_threshold` | — | min 5.13, max 6.35 V (gate magnitude) | sim/rev4-wpf `held_margin.txt` |
| new `[thresholds.hold] hold_level` | — | min 7.69, max 10.20 V (gate magnitude, clock 4.0–5.5 V) | sim/rev4-wpf `r990.txt` |
| new `[thresholds.hold] hold_clock_min` | — | lock-out edge 3.75–4.0 V at −20 °C, aged (holds at 4.0 V, never at 3.75 V) | sim/rev4-wpf `r990.txt` |
| `[standing_load]` | — | no change from sheet 11 | `standing.py`: no new resistor across `HV_CAP_P` |

Contract issue 4 §0 ("loss of 5V0_SYS now releases both paths within ≈ 11 ms") and HARDWARE_DESIGN v0.4 §B1.6 /
§B5.4 quote the rev3-fix figures; the integrator may want "≤ 20 ms" there. Before R990 the corresponding figures
were: not held 17.5 ms, held from cold 21.4 ms, 5V0_SYS loss 19.1 ms, hold 7.90–10.65 V (R4.2).

### R4.10 Unverified items

- SMF15CA capacitance and leakage above 25 °C (problem 2; `Verify` on D1101–D1108 and D1135–D1142).
- SN74LVC1T45: behaviour with VCCB between 0 and 1.65 V (assumed to follow VCCB down to 1.0 V, then
  high-impedance); typical output resistance (6 Ω assumed); repetitive edge peaks against the ±50 mA rating.
- `5V0_SYS` fall time on a supply loss (1 and 20 ms assumed).
- Carried over from rev 0.3 / rev3-fix: MMBFJ270 pinch-off drift with temperature (0.5–2.0 V swept instead),
  BAT54 drops at datasheet maxima, X7R at 70 % as "aged", opto CTR corners, IXTT2N170D2 Fig. 12 typical-curve
  readings, GP02-40 NRND (J-10, open), no avalanche rating.
- Ordering codes RC0603FR-072KL, RC0603FR-072ML, RC0603FR-073ML follow the Yageo RC scheme of the parts already on
  the sheet; not checked in a listing.

### R4.11 Build, cross-check and files

- `bash tools/build.sh`: BUILD OK, 0 ERC errors, netlist round trip matches the pin tables; no new ERC acceptance.
- `python3 tools/xcheck.py`: `HOLD_A_DRV` / `HOLD_B_DRV` now appear under "nets with more than one pull" (R1131 ∥
  R6133, R1132 ∥ R6134: the W-4 pair, intended); nothing else new for sheet 11.
- Files: `hardware/aed-main/specs/11_hv_storage.toml`, the generated `hardware/aed-main/11_hv_storage.kicad_sch`,
  this file, and `hardware/aed-main/sim/rev4-wpf/` (netlists, scripts, `notes.md`, `out/summary.txt`).

### R4.12 Follow-up: with R990 / R991 15 Ω at the translator outputs (sheet 09, WP-D) [SIM `run_r990.sh`, `out/r990.txt`]

WP-D added a 15 Ω resistor in series at each translator output to keep the SN74LVC1T45 within its ±50 mA rating
(answer to problem 3). Same netlist and corners as R4.2 with `r990 = 15`. Series path: translator 6 Ω (strong
[EST]) / 10 Ω (WP-D's typical estimate) / 21.9–25 Ω (SCES515N limit) + R990 15 Ω + R1133 22 Ω = 43–62 Ω.
**Sheet 11 does not change**: the hold keeps its margin at the lowest supply used.

**Minimum `5V0_SYS` used:** 4.75 V (5.0 V − 5 % [EST], the bound used since rev3-fix; the TPS62130's own output
tolerance was not read). For comparison, HARDWARE_DESIGN v0.4 §B1.6 *requires* `5V0_SYS` ≥ 4.9 V down to a 5.2 V
pack; both are shown.

| Check | Result after R990 | Before R990 | Requirement / allowance |
|---|---|---|---|
| Hold, −20 / 27 / 70 °C, aged, clock **4.75 V** (worst of 1.35 / 1.65 kHz) | −8.48 / −8.63 / −8.68 V → margin over 6.35 V **2.13 / 2.28 / 2.33 V** | −8.78 V (2.43 V) at −20 °C | > 0 |
| Same at 4.9 V | −8.63 / −8.78 / −8.83 V (margin 2.28 V cold) | — | |
| Same at 4.0 V | −7.69 / −7.83 / −7.87 V (margin **1.33 V** cold) | −7.90 V (1.55 V) | |
| Same at 5.5 V; strongest (fresh, 6 Ω) | −9.22 / −9.37 / −9.42 V; −9.49 / −9.66 / −9.72 V (most negative point −10.20 V) | −10.65 V | |
| **Lock-out edge, −20 °C, aged, pilot 2.0 V** | holds at **4.0 V** (−7.69 V), **never holds at 3.75 V** (gate −1.25 V); 70 °C still holds at 3.75 V | below 3.5 V (held at 3.5 V) | 0.75 V below the 4.75 V bound, 0.9 V below 4.9 V |
| 1 ms clock gap | never releases (HELD_N ≤ 0.56 V) at every 4.0–5.5 V corner | same | |
| **Time to steady "held" from cold** (1.35–1.65 kHz) | ≤ **25.0 ms** (−20 °C, aged, 4.0 V); ≤ 18.3 ms at 4.75 V; 26.5 ms at 40 % duty | 21.4 ms | 35 ms (firmware) |
| Stress, outside the clock specification: 2.0 kHz at 4.0 V, −20 °C, aged | held only after **66 ms** (settles at −7.83 V) | held 18.4 ms | clock is specified 1.5 kHz ± 10 % |
| Release, clock stopped low | ≤ 9.5 ms | 10.0 ms | 25 ms |
| Release, clock stopped high | ≤ **17.4 ms** ("not held" 16.8 ms) | 17.8 ms | 25 ms |
| Release, `5V0_SYS` lost (from the start of a 1 / 20 ms fall) | ≤ 9.6 / **18.7 ms** | 15.8 / 19.1 ms | 25 ms |
| Release, controller rail lost | ≤ 10.5 ms | 16.0 ms | 25 ms |
| Over-voltage force (hot, fresh pump, aged opto) | 1.8 ms | 2.1 ms | |
| Worst single faults (hot, fresh, stopped high): one P3 bleed open / one P2 bleed open; one R1131 open (supply or rail lost) | 23.1 / 17.6 ms; 9.8 ms | 23.6 / 18.0 ms; 16.9 ms | 25 ms |
| **Translator peak current, strong corner** (5.5 V, 6 Ω, 70 °C, fresh) | **43.1 mA** (40.5 mA cold); average ≤ 22 mA | 63.8 mA | ±50 mA absolute maximum |
| WP-D typical (10 Ω) at 5.0 V, 27 °C, nominal parts | hold −9.20 V, held after 16.6 ms, peak 31 mA | — | |

What changed: the extra 15 Ω weakens the pump by about 0.2–0.6 V of hold and moves the cold lock-out edge up from
below 3.5 V to between 3.75 and 4.0 V — the same place the 33 Ω option of problem 3 put it. It still holds with
≥ 2.1 V of margin at 4.75 V and ≥ 1.3 V at 4.0 V, so no split between R990 and R1133 is needed; lowering R1133
would only raise the edge current again. Release is slightly faster everywhere (the weaker pump stores less).
**Problem 3 is answered** for the intact circuit; the R1133-shorted case remains a latent translator-stress fault
(≤ 0.26 A bound [CALC]).

## Revision 0.5 (9 December 2026)

> **NOT FOR CONSTRUCTION — unreviewed design.** Simulated figures [SIM] come from hand-built models (ngspice 42,
> `hardware/aed-main/sim/rev5-wpf/`); nothing was built or measured. Nothing here is safe or ready for use on a person
> or animal, and nothing here is an instruction to build, power or test anything.

Applied from `capture-notes/rev5-changes.md` WP-F (F5-1) against `docs/HARDWARE_DESIGN.md` v0.5 (§V5.10),
`contract.md` issue 6 and `research_notes/rev5-maker-data.md` §6.

### R5.0 In plain language

The six small high-voltage diodes that steer the gates of the upper switches in both discharge paths (D1127–D1132)
were a Vishay part the maker marks "not for new designs". They are now a **Yangjie R4000** (4,000 V). It is a slightly bigger
body than the change order assumed (the DO-15 size, not DO-41), so its footprint changed, at the same lead spacing. The one figure that mattered was how much current it leaks when hot, because that leakage pushes extra
voltage onto the bottom switch when another switch has failed. The maker states 50 millionths of an ampere at 100 °C
and full voltage, the same number the design already assumed at 70 °C, so **the worst case is unchanged: 1,278 V on a
1,700 V part** [SIM]. The maker gives no 70 °C figure; its typical curve suggests the real 70 °C leakage is far lower,
which would bring the worst case down by about 100 V. The hold and the "held" sensors cannot be affected: these diodes
are not connected to them. The new diode drops a little more voltage when conducting; emptying the capacitor takes
exactly as long as before.

### R5.1 Read-through of the row against the sheet (RC.4 process change 10)

**Cannot be drawn as written: the footprint.** F5-1 says "Same DO-41 footprint", but the R4000 data sheet's outline
(page 3) is **DO-204AC (DO-15)**: body 5.8–7.6 mm long, 2.6–3.6 mm diameter, leads 0.70–0.90 mm (DO-41 is about 4.1–5.2
× 2.0–2.7 mm). Drawn with `Diode_THT:D_DO-15_P12.70mm_Horizontal` (same 12.7 mm pitch, so the layout spacing is kept;
the 7.6 mm body fits between the pads): departure W5-1. Everything else is as written: D1127–D1132 exist with pins
1 = K (`HV_x_Gn`), 2 = A (`HV_x_GFn`), `lib_id` `Device:D`; nothing else on the sheet names the GP02-40 except the
stack A note (updated).

### R5.2 Changes applied

| Item | Parts | What |
|---|---|---|
| F5-1 | D1127, D1128, D1129 (stack A), D1130, D1131, D1132 (stack B) | `value`/`mpn` GP02-40 / GP02-40-E3/54 → **R4000**; manufacturer → Yangzhou Yangjie Electronic Technology; datasheet → the LCSC copy of R4000 Rev 2.0; description (4 kV, 0.2 A, 5 / 50 µA, TJ 125 °C, ≈ 0.37 g); `DocRef` + "rev5 F5-1, HARDWARE_DESIGN v0.5 §V5.10, research rev5-maker-data §6"; `Verify` (below). Pins unchanged; **footprint `Diode_THT:D_DO-15_P12.70mm_Horizontal`** (W5-1) |
| — | group `stackA` note | "GP02-40 steering diode" → "R4000 (GP02-40 until rev 0.4)"; SIM-F5 results and the statement that the hold and held sensors do not see this leakage (stack B's note says "identical to stack A") |
| — | header comment, `[sheet] source`, `date` | rev 0.5 |

`Verify` on all six: leakage column headed "VALUE", not "max"; no 70 °C figure (typical curve only); 50 µA used at 70 °C;
maker's own site not reached; order code (R4000, packing code D1) not seen on a listing; VF 5 V at 0.2 A.

### R5.3 Maker data and the hot leakage [SPEC, EST]

From R4000 Rev 2.0 (23-Jan-15), LCSC copy, read 9 Dec 2026: IRM1 **5 µA** at VRRM, 25 °C; IRM2 **50 µA** at TA 100 °C,
VR = VRRM; VF 5 V at 0.2 A; TJ −55…125 °C; 0.37 g. **No 70 °C figure and no explicit "max" heading.** Fig. 4 (typical
reverse current against % of VRRM, read from the plot): 25 °C ≈ 0.01–0.04 µA, 100 °C ≈ 1.8–4 µA, 125 °C ≈ 9–28 µA; no
70 °C curve. Interpolating log-linearly in temperature: ≈ 0.25–0.6 µA typical at 70 °C [EST]; the 100 °C limit scaled by
the same ratio gives ≈ 6–8 µA maximum at 70 °C [EST]. In the circuit a steering diode blocks a few volts in normal use
and ≈ 710 V (≈ 18 % of VRRM) in the worst single fault [SIM node voltages], where Fig. 4 reads about half the full-voltage
value. **The bound used for the design remains 50 µA at 70 °C**, i.e. the maker's 100 °C figure, which the sheet's
rev 0.4 requirement ("≤ 50 µA at 100 °C at rated voltage, stated by the maker") now meets exactly at its limit.

### R5.4 SIM-F5 [SIM `sim/rev5-wpf/f5_cases.py`, `f5_discharge.py`; `out/summary.txt`]

Static sharing at 2,200 V on the rev 0.4 as-drawn stack netlist (`../rev4-wpf/stack_static_f1.cir`), the three upper
steering diodes replaced by the R4000 model (forward fitted to the maker's Fig. 3: 2.9 V at 10 mA; and a variant at the
table's 5 V / 0.2 A). 30 runs, no operating-point fallback, temperature proof ok in every run.

| Case | Q1102 shorted | Q1103 shorted | Q1104 shorted | no fault |
|---|---|---|---|---|
| GP02-40 model, 50 µA, 70 °C (identity check) | 1,278 V (0.25) | 1,024 V | 836 V | 553 V |
| **R4000, 50 µA at 70 °C (design bound)** | **1,278 V (0.25)** | 1,024 V (0.40) | 836 V (0.51) | 553 V |
| R4000, 6 µA at 70 °C [EST maximum] | 1,174 V (0.31) | 919 V | 819 V | 553 V |
| R4000, 0.3 µA at 70 °C [EST typical] | 1,161 V (0.32) | 893 V | 792 V | 553 V |
| R4000 forward at table maximum, 50 µA, 70 °C | 1,278 V | 1,024 V | 836 V | 553 V |
| R4000, 5 µA, −20 °C (rating 1,666 V) | 1,171 V (0.30) | 920 V | 823 V | 553 V |
| R4000, 50 µA at **100 °C** [EST device data; outside −20…+70 °C] | 1,278 V (0.25) | 1,017 V | 827 V | 554 V |
| R4000, 50 µA + 2 µA per gate clamp (rev 0.4 clamp requirement), 70 °C | 1,310 V (0.23) | — | — | 584 V |

(margin = 1 − worst / rating; rating 1,700 V at 25–70 °C, 1,666 V at −20 °C.)

**Hold and "held" sensor margins: unchanged by construction, not re-run.** The steering diodes connect only
`HV_x_GFn` and `HV_x_Gn` (n = 2…4: the upper gates), checked against the pin table. The hold pump, the bottom gate
`STKx_G` and both held sensors are not connected to them, and the rev 0.4 hold and held-margin netlists do not contain
them, so a re-run would reproduce R4.3 / R4.12 exactly: held threshold 5.13–6.35 V; margins 0.69 V (a conducting device
never reads "held", 70 °C) and 1.33 V (a held device always reads "held", −20 °C, 4.0 V clock, after R990). At 100 °C
(asked by the change order) the sensors and the hold pump are outside the −20…+70 °C range their models cover; nothing
in them depends on the steering diodes.

**Discharge with the R4000 forward drop** (`../rev3-wpf/discharge_wpf.cir`, one path, 2,200 V; GPL vs R4KMAX): time
to 60 V **1.629 s nominal, 1.318 s fastest — identical**; peak current, dump-resistor energy (80.0 J) and bottom-device
energy unchanged; worst-device peak power 62.7 → 63.9 W, 72.4 → 73.7 W, and 95.8 → 108.0 W with device 2 shorted
(+13 %, same energy per device). The 552 V "release-edge" reading in the R4KMAX fastest case is the held value at the
window's first point, a read-out artefact (dump time identical).

### R5.5 Problems found (most serious first)

1. **The R4000's leakage figure is not labelled "max" and is given only at 100 °C** [SPEC]. The design uses it at
   70 °C as a bound. If the "VALUE" column were typical rather than maximum, the bound would rest on nothing; Fig. 4's
   typical 100 °C value (≈ 4 µA at full voltage) is 12 × lower than 50 µA, which suggests the 50 µA is a limit, but this
   is not stated. Kept in `Verify`; a maker's confirmation (or a second source with a stated maximum) would close it.
2. **Device peak power in a dump with one device already shorted rises 13 %** (96 → 108 W) with the R4000's higher
   forward drop at its table maximum [SIM]. Energy per device is unchanged (the dump is resistor-limited); the rev 0.3
   pulse-stress judgement was on energy, so no change is proposed. Noted for the qualified reviewer.
3. **SMF15CA hot leakage** (rev 0.4 problem 2) still unknown; with 2 µA per clamp the worst case is 1,310 V as before.

### R5.6 Departures from the change order

| # | Row | Departure | Why |
|---|---|---|---|
| — | F5-1 | SIM-F5 asked to "re-run the hold and held margin checks … with 50 µA per steering diode". Those checks were **not re-run**; static sharing (the check the leakage does affect) was re-run instead, at 70 °C, −20 °C and 100 °C | the steering diodes are not part of the hold or held-sensor circuits (R5.4); the change order's own expectation ("unchanged") holds by construction |
| **W5-1** | F5-1 | Footprint **DO-15** (`Diode_THT:D_DO-15_P12.70mm_Horizontal`) instead of the ordered "same DO-41 footprint" | the R4000 is a DO-204AC (DO-15) part (maker's outline, page 3); a DO-15 body (up to 7.6 × 3.6 mm) does not match a DO-41 land pattern. Same 12.7 mm pitch, same pins |
| — | F5-1 | Manufacturer field reads "Yangzhou Yangjie Electronic Technology" (the data sheet's name), not "Yangjie" | the maker's name as printed |

### R5.7 Figures to change in system-figures.toml

None. The worst single-fault stack stress stays 1,278 V (1,310 V with 2 µA clamps), as in revision 0.4.

### R5.8 Unverified items

- R4000 leakage: column not labelled "max"; no 70 °C figure; maker's own site not reached (data sheet from LCSC).
- R4000 forward drop below 10 mA (Fig. 3 starts at 10 mA; the model extrapolates).
- R4000 order code (R4000, packing code D1, tape) not seen on a distributor listing.
- IXTT2N170D2 cut-off and leakage at 100 °C (extrapolated for the 100 °C case only).

### R5.9 Build, cross-check and files

`bash tools/build.sh`: 0 ERC errors, 0 unaccepted warnings, netlist round trip matches (sheet 11: 252 parts,
unchanged count). `tools/xcheck.py`: nothing new for sheet 11. No temporary ERC acceptance. Files:
`specs/11_hv_storage.toml`, the generated `11_hv_storage.kicad_sch`, this file, `sim/rev5-wpf/`.
