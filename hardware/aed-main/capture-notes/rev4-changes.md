# Change order for capture: design revision 0.4, contract issue 4

**NOT FOR CONSTRUCTION — unreviewed design.** Written 4–5 December 2026 with AI assistance by the design authority
for the paper design. Nothing here has been built or measured; simulated figures are marked [SIM] and come from
hand-built models; calculated figures [CALC]. Nothing here is an instruction to build, power or test anything, and
nothing in this project is safe or ready for use on a person or animal.

Sources: `docs/HARDWARE_DESIGN.md` **v0.4** (§V4 maps every review finding S-1…S-17 and integration problem
J-1…J-26 to its resolution; §RC is the root-cause section), `contract.md` **issue 4**, `system-figures.toml`
**issue 1**, the second review `docs/reviews/2026-11-28-hardware-design-review-2.md`, `01-rev3-integration.md`,
`sim/rev3-fix/notes.md` (**FIX**), `sim/rev4/notes.md` (**R4**), owner decisions **D-68, D-69** (4 Dec 2026).

## How to use this document (plain language)

Each of the eight work packages below lists exactly what to change on its own sheets. The packages work in parallel:
every wire that crosses between sheets is defined in `contract.md` issue 4 (§0 lists the new and changed ones), and
every number a package needs from another package is in `system-figures.toml`. Where a part could not be confirmed
on a maker's or distributor's page it says so ("part to be identified", with the ratings it needs, or `Verify`).
New reference designators continue each sheet's numbering (contract §2). Every new internal node gets a default
resistor to its blocking state; every new part carries `MPN`, `Manufacturer`, `Datasheet`, `DocRef` and, where a
rating is not confirmed, `Verify` (contract R10). **Do not edit another package's sheet; do not edit
`hierarchy.toml` or `00_root.toml` except where item I-1 below says the integrator does.**

**New rule for every package (root cause RC-1, HARDWARE_DESIGN §RC):** when you change a value that appears in
`system-figures.toml`, you must change the figure there in the same change, with its source. A package that adds or
changes a resistor across `HV_CAP_P` must re-run `sim/rev4/standing.py` and stay under the contract maximum
(0.300 µS on the board, contract §4).

Datasheets read for this change order (4 Dec 2026, by a research helper; maker PDF unless "listing"): LT3751 rev D
(mirror), SN74LVC1T45 SCES515N, TPS22917 SLVSDW8B, TPS22918 SLVSD76C, TPS25982 SLVSEI3D, TPS25984 SLVSGX1B,
TPS25985 SLVSGG3A, TLV9031 SNOSDA3H, LMV761 SNOSA98I, REF3425 SBAS804G, MGJ2 KDC_MGJ2_G01, GC05MPS33J Rev 22/Apr,
MSC090SDA330B2 DS00004450A, MSC080SMA330B4N DS00005914A, Stackpole HVCR rev 9/22/2025, 2N7002K/D Rev 21, Vishay
GP02-40 doc 88635 (headed "Not for New Designs"). Lifecycle statements from listings only are marked as such.

---

## WP-A power (sheets 01, 02, 03)

| # | Sheet | Change | Values / parts | Reason |
|---|---|---|---|---|
| A-1 | 01 | **J-12:** the comparator input resistor of the battery-load timer becomes two resistors in parallel: **R112 4.7 MΩ → 9.31 MΩ** 1 % (`LT_NODE`–`LT_IN`) and new **R118 9.31 MΩ** 1 % (`LT_NODE`–`LT_IN`), same series and footprint as the drawn R112 (drawn MPN "generic 0402 1 %": keep generic, `Verify` value availability) | 4.66 MΩ total (WP-A's 4.7 MΩ choice holds within 1 %; the clamp-current argument of WP-A R112 is unchanged). One open part now leaves 9.31 MΩ: the input is still defined and the timer still ends the load | J-12: as drawn one open R112 floats the comparator input and the 86 W load can stay on |
| A-2 | 03 | Sheet note only: "`5V0_SYS` now also supplies the hold-pump clocks (WP-D D-2): its loss releases **both** discharge paths within ≈ 11 ms [SIM FIX]. That is the safe direction and is intended (HARDWARE_DESIGN v0.4 §B1.6)." | — | J-2 common cause, stated |
| A-3 | 01 | No change for J-23 (MAX17320 over-discharge threshold may be as low as 32.6 A; the ≥ 1 ms delay is what meets the coordination rule). Record: the charger eFuse changes to TPS259850 (WP-E E-9); its circuit-breaker timer is re-derived by WP-E and must stay ≤ 1 ms at ≥ 30 A so the coordination rule still holds | — | J-23 (open: ADI minimum figure) |

## WP-B controllers (sheets 04, 05)

| # | Sheet | Change | Values / parts | Reason |
|---|---|---|---|---|
| B-1 | 04 | New inputs **`CHG_STOP_A_N`**, **`CHG_STOP_C_N`** with pull-ups **R433, R434 100 kΩ** 1 % to 3V3_MAIN (contract default on 04) | 0402 100 kΩ as R431 | S-1: the main sees when the charger's own adult and child stops have acted |
| B-2 | 04 | New output **`CHG_TEST`** (push-pull GPIO; default resistor is on 10) | — | S-1 / J-5 ratio test of the charger stop |
| B-3 | 04 | New input **`DRY_RUN`** (read-back of the supervisor's line) through **R435 100 kΩ** series (contract R7; no pull here, the default is on 09) | — | S-6: the main confirms `DRY_RUN` is low before any rescue request |
| B-4 | 04 | Move **`SEQ_ACT_M_N`**, **`SEQ_DONE_M_N`** and **`BR_FAULT_N`** to input-capture channels of one timer (any free general-purpose timer; resolution ≤ 10 µs) | pin re-assignment only | S-3: the cap self-tests measure from the hardware edge with 0.1 ms or better |
| B-5 | 05 | New outputs **`DRY_RUN`**, **`BTI_OC`**, **`BTI_IF`**, **`BTI_IS`** (push-pull GPIO on 3V3_SUP; defaults on 09 and 13) | — | S-6, J-3 |
| B-6 | 05 | New input **`CHILD_V_OK`** through **R519 100 kΩ** series (R7; default is on 09) | — | S-1: the supervisor checks the child delivery gate's level in the weekly test |
| B-7 | 05 | `OVP_TEST` keeps its pin; its meaning changes (contract issue 4: "high = threshold lowered to ≈ 300 V") | — | J-5 |
| B-8 | 04, 05 | Pin budget: main 79 + 4 (`CHG_STOP_A_N`, `CHG_STOP_C_N`, `CHG_TEST`, `DRY_RUN`) = **83 of 114**; supervisor 28 + 5 (`DRY_RUN`, `BTI_OC`, `BTI_IF`, `BTI_IS`, `CHILD_V_OK`) = **33 of 52** | — | — |

## WP-C ui + sense (sheets 06, 07, 08)

| # | Sheet | Change | Values / parts | Reason |
|---|---|---|---|---|
| C-1 | 08 | **S-5 / J-22, input filter outside the latch loop.** R805 now `OVP_FIN`–`OVP_SENSE` and **100 kΩ → 90.9 kΩ** 0.1 % (TNPW0603 series as R805); new **R817 9.09 kΩ** 0.1 % `VCAPS_BUF`–`OVP_FIN`; new **C813 10 nF C0G** `OVP_FIN`–GND (C0603C103J5GACTU as C801) | Rin = 90.9 + 9.09 = 99.99 kΩ ≈ Rf (trip ratio changes by −0.005 %); filter τ ≈ 9.09 kΩ × 10 nF ≈ 91 µs (≈ 83 µs with the 100 kΩ loading) [CALC]. A real over-voltage rises ≤ 350 V/s: lag ≤ 0.03 V. The latch feedback R806 stays unfiltered, so a trip still latches cleanly. Margin at the top of the rev-0.4 adult stop (1,993.5 V) to the comparator's lowest trip (2,071 V): 77.5 V = 38.7 mV at `OVP_SENSE` | S-5: 78 mV with no filter was the only immunity |
| C-2 | 08 | **J-5 / J-15, test the LEVEL.** Remove **R812** and **D801** (injection into `VCAPS_IN`). New level-test network on the threshold: **R818 1.50 kΩ** 0.1 % `OVP_REF`–`OVP_TS1`; **Q802, Q803 BSS138** in series (`OVP_TS1`–Q802–`OVP_TS2`–Q803–GND; both gates `OVP_TEST`); R813 (100 kΩ `OVP_TEST`–GND) stays | `OVP_TEST` high: R808 ∥ R818 = 1.369 kΩ → `OVP_REF` = 2.5 × 1.369 / 22.87 = 0.1497 V → trip at 2 × 0.1497 × 1,001.0 = **≈ 300 V** of capacitor [CALC; with ≤ 12 Ω of FET resistance 302.5 V]. The supervisor compares its **own** reading at the trip with 302.5 ± 7 V: the string ratio cancels, so the test sees the comparator side (R805/R806/R817, C813 leakage, `OVP_SENSE` leaks, Vos, `OVP_REF` divider). J-5's leak (trip 2,107 → 2,211 V, +5 %) moves the test trip by ≈ +15 V: **seen**. Two FETs in series: one shorted FET cannot pull the real threshold down. BSS138 off-state leakage at ≈ 1 V into the 9.0 kΩ `OVP_REF` node: ≤ 0.2 µA hot [EST] → ≤ 1.8 mV → trip ≤ 3.6 V **lower** (safe direction) | J-5; the injection at `VCAPS_IN` also put the ADC at full scale (side effect gone) |
| C-3 | 08 | **S-1, child delivery gate.** New **U805 TLV9031DBVR** on 3V3_SUP (as U803; SNOSDA3H: Vos ±2 mV over −40…125 °C): IN− = `CVK_SNS` (**R820 10.0 kΩ** 0.1 % from `VCAPS_BUF`, **C814 100 nF** C0G to GND, 1 ms), IN+ = `CVK_REF` (**R821 10.0 kΩ** 0.1 % `VREF_S`–`CVK_REF`, **R822 10.0 kΩ** 0.1 % `CVK_REF`–GND, **R823 4.99 MΩ** 1 % `CHILD_V_OK`–`CVK_REF` hysteresis), OUT = **`CHILD_V_OK`**; **C815 100 nF** supply | threshold 1.2500 V × 1,001.0 = **1,251 V** nominal; band ≈ **1,236–1,264 V** (supervisor string ±0.51 %, ADR3425 ±0.2 %, divider ±0.2 %, Vos ±0.16 %); hysteresis 3.3 V [CALC]. High = capacitor below the child ceiling | S-1: a child charge stopped at the adult point can never reach the pads (WP-D D-1) |
| C-4 | 08 | Sheet notes: OVP nominal 2,105 V with the corrected ratio 1:1,001.0 (band 2,071–2,141 V, as the group note already computed); new `OVP_TEST` meaning; `CHILD_V_OK` | — | J-14 |
| C-5 | 07 | No circuit change. Sheet note: `LOWV_OK` now also gates the real permit during a dry run (WP-D D-1) | — | S-6 |
| C-6 | 07 | Main string stays HVCR2512 (owner question 4 of HARDWARE_DESIGN §17 unchanged) | — | I-16 |

## WP-D shock logic (sheets 09, 12)

### Sheet 09

| # | Change | Values / parts | Reason |
|---|---|---|---|
| D-1 | **SW2a enable gains two hardware conditions.** Today U902 EN = `PERMIT_OK`. New: **`SW2A_EN` = `PERMIT_OK` · `CHILD_OK` · `DRY_OK`**, where **`CHILD_OK` = `MC_ADULT` OR `CHILD_V_OK`** and **`DRY_OK` = NOT `DRY_RUN` OR `LOWV_OK`**. Parts: **U939 SN74LVC1G17** (Ioff, on **3V3_MAIN**): in `MODE_CHILD_N` (new reader; its pull-up stays on 04), out `MC_ADULT` (high = switch not in child); **U940 SN74LVC1G32** `CHILD_OK`; **U941 SN74LVC1G04** `DRY_RUN` → `DRY_N`; **U942 SN74LVC1G32** `DRY_OK` = `DRY_N` OR `LOWV_OK`; **U943 SN74LVC1G11DBVR** `SW2A_EN` → U902 EN. Defaults: **R981 100 kΩ** `CHILD_V_OK`–GND (contract), **R982 100 kΩ** `DRY_RUN`–GND (contract), **R983 100 kΩ** `MC_ADULT`–5V0_SYS, **R984 100 kΩ** `CHILD_OK`–GND, **R985 100 kΩ** `DRY_N`–5V0_SYS, **R986 100 kΩ** `DRY_OK`–GND, **R987 100 kΩ** `SW2A_EN`–GND; decoupling **C965–C969 100 nF**. Level crossing 3.3 V → 5 V logic: use exactly the arrangement this sheet already uses for `LOWV_OK` (3V3_MAIN) and `PERMIT_OK` (3V3_SUP); if that is a 3.3 V-supplied gate, put U940/U942 on the same rail | start path only (D-59): SW5 still completes a started pulse. Fail directions (R11): `CHILD_V_OK` open → in the CHILD position every real permit is blocked → no child shock (safe direction; found by the weekly level check T-11); U939 dead → `MC_ADULT` high → child gate absent (latent; needs pole B open as well); `DRY_RUN` open → gate absent (latent, = rev 0.3); any of U940/U942/U943 dead → no permit → found by T-2 at switch-on | S-1 (a child charge stopped at the adult point is undeliverable in hardware), S-6 (hardware "empty" gate for the real-permit self-test) |
| D-2 | **J-2 / J-7 hold drive at 5 V** (FIX §2, adopted): U908/U909 outputs move to new local nets **`HA_BUF`/`HB_BUF`**; new **U937, U938 SN74LVC1T45DBVR** (TI SCES515N: pin 1 VCCA, 2 GND, 3 A, 4 B, 5 DIR, 6 VCCB; "if either VCC input is at GND, both ports are in the high-impedance state"; ±32 mA at VCCB 4.5 V; VIH 2.0 V at VCCA 3.0–3.6 V; TA −40…85 °C): VCCA = 3V3_MAIN (U937) / 3V3_SUP (U938), DIR tied to VCCA, VCCB = **5V0_SYS**, A = `HA_BUF`/`HB_BUF`, B = **`HOLD_A_DRV`/`HOLD_B_DRV`**. Decoupling **C970, C971 100 nF** (VCCB), **C972, C973 100 nF** (VCCA). Defaults **R988, R989 100 kΩ** `HA_BUF`/`HB_BUF`–GND | contract: `HOLD_x_DRV` swing becomes 5V0_SYS; default 1 kΩ on 11 (WP-F F-1). [SIM FIX] cold aged hold −8.40…−8.50 V (2.05 V over the 6.35 V threshold); release ≤ 16.9 ms in every way the clock or supply can be lost; held ≤ 21.8 ms from cold | J-2, J-7; consequence: loss of 5V0_SYS releases both paths ≤ 11 ms (safe direction, HARDWARE_DESIGN v0.4 §B1.6) |
| D-3 | **S-16:** SW4 **U905 TPS22918 → TPS22917DBVR** (TI SLVSDW8B: always-on true reverse-current blocking, reverse leakage ≤ 1 µA, adjustable quick output discharge through the QOD pin, 1–5.5 V, 2 A, −40…125 °C). Pinout differs from the TPS22918: redraw from SLVSDW8B; QOD pin connected as SLVSDW8B describes for "QOD enabled with the internal resistance". Production status: `Verify` (not confirmed on a listing) | SW5 holding the rail no longer reverse-biases SW4's body diode | S-16 |

### Sheet 12

| # | Change | Values / parts | Reason |
|---|---|---|---|
| D-4 | **J-9 / J-21 XFER timer stiffened:** **R1275 110 kΩ → 11.0 kΩ** 0.1 % 25 ppm/K thin film; **C1253 100 nF → 1.00 µF ±2 % C0G** — *part to be identified* (≥ 10 V, C0G/NP0, ±2 %, 1206 or 1210, ≤ 10 nA leakage); **Q1201 2N7002LT1G → 2N7002K** (onsemi 2N7002K/D Rev 21: IDSS ≤ 10 µA at TJ 125 °C, 60 V — the extracted unit read "mA", almost certainly µA: `Verify` in the PDF; VGS(th) 1.0–2.3 V). R6225 10 Ω stays (0.33 A peak) | same τ (11 ms); charging current at threshold 108 µA instead of 11 µA, so a 10 µA hot leakage moves `XFER` by ≈ +1 ms (was: 2.5 µA already broke the 14 ms firmware wait) [CALC; to simulate, SIM-D1] | J-9 |
| D-5 | **S-4 relay current-zero hold.** The coil-off term "NOT (done + 1 ms)" of `K_EN` (WP-D DEP-7) becomes "NOT (done + 1 ms AND NOT `IDLE_ANY`)": new **U1278 SN74LVC1G04** (`IDLE_ANY` → `IDLE_NONE`), **U1279 SN74LVC1G08** (`D1M_OFF` = the existing done+1 ms signal AND `IDLE_NONE`) feeding the place where the done+1 ms signal enters the `K_EN` gate today; **R6229 100 kΩ** `IDLE_NONE`–GND, **R6230 100 kΩ** `D1M_OFF`–GND (dead gate → coil held → ended by the coil cap 83.7–96.4 ms; T-5 sees it) | while ≥ 3 A (fast path, 2.54–3.87 A) still flows with no low side enabled, the relay is not released; bounded by the coil cap. With one shorted switch the current is already zero 10 µs after the phase end [SIM R4 case A], so this only matters with two failed switches | S-4 |
| D-6 | **J-25 edge start:** confirm in the sheet note that `SEQ_ACTIVE` is set by the **rising edge** of `CMD_LB` (clocked latch) and that a `CMD_LB` already high when the start conditions become true does **not** start a sequence; if the drawn logic is level-sensitive, change the start latch to a clocked one (SN74LVC1G74 clocked by the buffered `CMD_LB`) | — | J-25, REV3_NOTES §3.4 |
| D-7 | Sheet notes: per-phase cap bands **10.75–11.92 ms and 7.31–8.10 ms** (J-20, +60 ns kill path) and the energy bound ≤ 179 J at the top of the rev-0.4 window (HARDWARE_DESIGN §B13.6) | — | J-20 |

New refs on 09: U937–U943, R981–R989, C965–C973. On 12: U1278–U1279, R6229–R6230.

## WP-E charger (sheet 10)

| # | Change | Values / parts | Reason |
|---|---|---|---|
| E-1 | **LT3751 FB to ground permanently** (pure charge mode in both modes): U1001 FB pin → GND directly. Delete **C1024**. The LT3751 rev D text allows it ("Tie FB pin to either a resistor divider or ground") | the child FB regulator ceiling is withdrawn; its role is taken by the child hardware stop (E-4), the child delivery gate (WP-C C-3, WP-D D-1) and the child firmware limit (FW-6) | S-1 |
| E-2 | **The FB string becomes the charger's own voltage sense.** R1027–R1040 (14 × 2.87 MΩ TNPV1210, unchanged) now end at local net **`CHG_VS`** (renamed from `CHG_FB`). Bottom leg: **R1041 36.9 kΩ → 102 kΩ** 0.1 % 25 ppm/K (TNPW0603 series) `CHG_VS`–`CHG_VSB`, new **R1044 102 kΩ** 0.1 % in parallel; new **C1028 10 nF C0G** `CHG_VS`–GND (τ 0.51 ms); test resistor **R1045 237 kΩ** 0.1 % `CHG_VSB`–GND; **Q1003, Q1004 BSS138** (kept) now drain `CHG_VSB`, source GND, gates **`CHG_TG`** (both on in normal use, shorting R1045) | ratio 1 + 40.18 MΩ / 51.0 kΩ = **788.8**; one open bottom resistor doubles the tap → the charge stops at about half voltage (safe, seen at once). Test ratio with both FETs off: × (51.0 + 237)/51.0 = 5.647 | S-1 |
| E-3 | **Reference** new **U1007 REF3425IDBVR** (TI SBAS804G: ±0.05 %, 6 ppm/K max, VIN to 12 V) on 5V0_SYS, EN to IN, output local rail **`VREF_C`**; **C1029 100 nF** in, **C1030 4.7 µF** out (as sheet 07) | — | S-1 |
| E-4 | **Stop comparators** (both **TLV9031DBVR**, SNOSDA3H, on 5V0_SYS, push-pull; decoupling **C1031, C1032 100 nF**). Adult **U1008**: IN− = `CHG_VS`, IN+ = `THA` (**R1050 1.00 kΩ** 0.1 % `VREF_C`–`THA`, **R1051 1.50 MΩ** 1 % `SA_OK`–`THA`), OUT = **`SA_OK`** (high = below the adult stop), **R1052 100 kΩ** `SA_OK`–GND. Child **U1009**: IN− = `CHG_VS`, IN+ = `THC` (**R1048 4.99 kΩ** 0.1 % `VREF_C`–`THC`, **R1049 6.98 kΩ** 0.1 % `THC`–GND, **R1054 4.32 MΩ** 1 % `SC_OK`–`THC`), OUT = **`SC_OK`**, **R1055 100 kΩ** `SC_OK`–GND | adult stop **1,954.9–1,993.5 V** (nominal 1,973 V); child stop **1,136.4–1,167.7 V** (nominal 1,151 V, ratio 6.98/11.97 = 0.5831, centred low: Q-61); hysteresis 2.6–2.7 V; test stops 349 V / 204 V [CALC, sim/rev4/out/bands.txt]. Dead comparator → output pulled low → no charging (safe, seen as a charger that never starts) | S-1, D-68 |
| E-5 | **Stop logic.** U1004 output renamed **`CHG_G1`** (= `CHARGE_EN` · VTRANS-good-delayed, unchanged function); **R1057 100 kΩ** `CHG_G1`–GND. New **U1010 SN74LVC1G97DBVR** as a 2:1 selector (TI pin 1 = B = 5V0_SYS, pin 3 = A = `SC_OK`, pin 6 = C = `MODE_CHILD_HW`; Y = **`STOP_SEL_OK`**: in child, the child comparator; in adult, always high), **R1056 100 kΩ** `STOP_SEL_OK`–GND. New **U1011 SN74LVC1G11DBVR** (3-input AND; pinout as WP-D's U1238 on sheet 12): `LT_CHARGE` = `CHG_G1` · `SA_OK` · `STOP_SEL_OK`. R1011 stays on `LT_CHARGE`. Decoupling **C1033, C1034 100 nF** | the adult comparator stays in the chain in child mode (a dead child comparator still stops at the adult point, which the child delivery gate refuses to deliver) | S-1 |
| E-6 | **Readbacks.** New **U1012 SN74LVC2G07DBVR** (as U935 on 09): inputs `SA_OK`, `SC_OK` → outputs **`CHG_STOP_A_N`**, **`CHG_STOP_C_N`** (open drain, low = at or above that stop; pull-ups on 04). Decoupling **C1035 100 nF**. Ioff: high-impedance with 5V0_SYS off | — | S-1, FW-5 |
| E-7 | **Mode readback kept.** U1005 (inverter) output renamed **`MODE_ADULT_I`** (was `FB_GATE`), R1043 stays as its pull-up, U1006 still copies it to **`MODE_HW_RB_N`** (low = child **stop** selected) | meaning changes from "child FB ceiling active" to "child stop selected" | D-60 kept |
| E-8 | **Test ratio drive.** New **U1013 SN74LVC1G04DBVR** on 5V0_SYS: in **`CHG_TEST`**, out **`CHG_TG`**; **R1046 100 kΩ** `CHG_TEST`–GND (contract default); **R1047 100 kΩ** `CHG_TG`–5V0_SYS (dead inverter → FETs on → normal ratio). **C1036 100 nF** | `CHG_TEST` stuck high → every charge stops at ≈ 349 V → no adult shock, seen at the first charge (FW-5); it can never raise the stop | S-1, J-5 analogue for the charger |
| E-9 | **R-16 / O-16 cold eFuse:** **U1002 TPS259824ONRGER → TPS259850** (TI SLVSGG3A: 4.5–16 V, TJ −40…125 °C, OCP 10–60 A, latch-off variant). Not pin-compatible: redraw from SLVSGG3A; re-derive ILIM (≈ 13 A), the fault timer (must trip ≥ 30 A within ≤ 1 ms, WP-A A-3), dV/dt and the input TVS. Orderable code and production status: `Verify` | TPS25982 is specified only from TJ −15 °C (SLVSEI3D §6.3), the device must work at −20 °C | R-16 (re-opened by the review) |
| E-10 | **T1001 requirement** (§B4.5) adds: "the charge-time figure is to be confirmed with the LT3751's 32–44 µs refresh clock modelled (LT3751 rev D p.16: LPRI < 38 µs / [IPK(1/VTRANS + N/VOUT)])" — see J-13 | — | J-13 |
| E-11 | Sheet notes: group `fb` replaced by group `stop` (this table); the LT3751 primary trip remains the last resort (2,116–2,316 V; 2,409 V with overdrive); `CHG_DONE_N` now means only "the LT3751 stopped itself" (its trip or a fault) | — | — |

New refs on 10: U1007–U1013, R1044–R1057 (R1053 unused), C1028–C1036.

## WP-F storage (sheet 11)

| # | Change | Values / parts | Reason |
|---|---|---|---|
| F-1 | **Hold pump for the 5 V drive (FIX §2, adopted):** **R1131, R1132 100 kΩ → 1.00 kΩ** 1 % 0.1 W (`HOLD_x_DRV` default; 25 mW while the clock is high); **R1133, R1134 10 Ω → 22 Ω**; new **R6123, R6124, R6125 1.00 MΩ** 1 % from `RLSA_P1`, `RLSA_P2`, `RLSA_P3` to `HV_RTN`; new **R6126, R6127, R6128** the same for `RLSB_P1..P3`; **D1125, D1133, D1126, D1134 MMSZ4687T1G → MMSZ4688T1G** (onsemi MMSZ4678T1/D Rev 13: 4.47–4.94 V at 50 µA) | [SIM FIX] held margin 0.69 V (was 0.28 V); release ≤ 16.9 ms; holds down to a 4.0 V clock | J-2, J-7 |
| F-2 | **J-11:** a second gate-source clamp on every device: new **D1135–D1142 SMF15CA** (same part as D1101–D1108), each in parallel with D1101…D1108 respectively | an open clamp no longer leaves the gate unprotected (one part open = no change) | J-11 |
| F-3 | **J-10:** the steering diodes D1127–D1132 stay **GP02-40** with `Verify = "NRND (Vishay 88635 'Not for New Designs'); replacement needed: VRRM ≥ 2 kV (≥ 3 kV preferred), IF ≥ 10 mA, IR ≤ 50 µA at 100 °C at rated voltage, stated by the maker"`. No replacement with a published hot leakage was found (Diotec HV3/HV4 state only 25 °C) | — | J-10 (open, supply) |
| F-4 | Sheet notes: thresholds and margins corrected (J-1, J-7): sensor thresholds **4.72–6.35 V** (MMSZ4688, 47 k + 1 M pull-ups), margin over the IXTT2N170D2's worst cut-off at 70 °C **0.69 V**; hold −8.2 to −9.8 V; "727 V" and "0.71 V" texts removed; a shorted sensor zener is **latent** (the other sensor still needs the real bias) | — | J-1, J-7 |
| F-5 | Sheet note (J-24): HV parts on this sheet can see 1.3–1.6 kV after a single fault: conformal coating required on the HV zone [requirement; the coating type is for the layout/standards work] | — | J-24 |
| F-6 | Sheet note (J-6): the capacitor cable (J1101 to C1101, both conductors) loop inductance **≤ 0.2 µH** (requirement on the cable and capacitor placement) | with the film string open, 0.2 µH gives 2.73 kV, 0.5 µH 3.13 kV, 1 µH 3.59 kV [SIM rev3-wpg S-2] | J-6 |

New refs on 11: R6123–R6128, D1135–D1142.

## WP-G bridge power (sheet 13)

| # | Change | Values / parts | Reason |
|---|---|---|---|
| G-1 | **S-2 standing load:** **R1370, R1371 10 MΩ → 100 MΩ** HVCR2512 (Stackpole HVCR rev 9/22/2025: 100 MΩ listed, 3,000 V working, ±100 ppm/K) | removes 0.045 µS: board 3.077 → 3.572 MΩ, 2.632 MΩ with the capacitor's bleed; τ 263 s nominal [CALC sim/rev4]. Balancing current still ≈ 10 µA at 1 kV [EST: ≫ film leakage]. One open part leaves the other film part to take up to 2,200 V (rated 3,000 V) | S-2, S-8 |
| G-2 | **S-12 low-side supply over-voltage:** `LSD_OK` becomes a window. U1316 output renamed **`LSD_UVOK`** (local); new **U1319 TLV7031DBVR** (as U1316): IN+ = `LSD_TH` (shared), IN− = `LSD_OVS` (**R1383 100 kΩ** 0.1 % `LSD_P20V`–`LSD_OVS`, **R1384 9.09 kΩ** 0.1 % `LSD_OVS`–GND, **C1352 100 pF** C0G), OUT = **`LSD_OVOK`** (high = rail below 22 V); new **U1320 SN74LVC1G08** `LSD_OK` = `LSD_UVOK` · `LSD_OVOK`; **R1385, R1386 100 kΩ** to GND on the two local outputs | upper trip 1.827 V × 109.09 / 9.09 = **21.9 V** (21.5–22.5 V) against the MSC080SMA330B4N's +23 V gate rating. Also confirm (sheet note) that the drawn MGJ2 preloads give ≥ 10 % load (≥ 8 mA on +20 V, ≥ 4 mA on −5 V): Murata KDC_MGJ2_G01 states a 10 % minimum load and up to ≈ 1.25 × Vout below 5 % load | S-12 |
| G-3 | **J-3 self-test injection into the bridge protection.** Three identical channels, each: an **SN74LVC1G08** (Ioff, on BRIDGE_3V3) A = `BTI_x` (from 05), B = **`TEST_MODE`** (new reader on 13, contract issue 4) → `TI_x`; then a resistor and **two BAS116LT1G in series** into the comparator input. **OC:** U1321, `TI_OC` → **R1387 820 Ω** → D1339, D1340 → `OC_SNS` (after R1350). **Fast idle:** U1322, `TI_IF` → **R1388 10.0 kΩ** → D1341, D1342 → `IDF_IN`. **Slow idle:** U1323, `TI_IS` → **R1389 10.0 kΩ** → D1343, D1344 → `IDLE_SNS`. Defaults: **R1390, R1391, R1392 100 kΩ** `BTI_OC`/`BTI_IF`/`BTI_IS`–GND (contract), **R1393, R1394, R1395 100 kΩ** `TI_x`–GND; decoupling **C1353–C1355 100 nF** | injected level [CALC, diode drops 0.6–0.9 V each]: OC 1.5–2.1 V × 100/920 = 0.16–0.23 V against the 0.160 V trip (80–114 A equivalent: WP-G to re-value R1387 so the minimum is ≥ 1.25 × the trip band top, e.g. 620 Ω); fast idle 1.5–2.1 V × 100/10.1 k = 15–21 mV ≥ 2 × the 6.6–8.5 mV band; slow idle: WP-G to size R1389 for ≥ 2 × the 119 mV threshold into `IDLE_SNS`'s 1 kΩ source. **Failure analysis in HARDWARE_DESIGN v0.4 §V4.6 J-3:** the injection only adds signal in the trip direction (two series diodes), is gated by `TEST_MODE` in hardware so a stuck line cannot act in a rescue, and every stuck-on state trips the protection (refusal, seen) rather than masking it | J-3 |
| G-4 | **S-9 freewheel diode:** **D1301, D1302 GC05MPS33J → MSC090SDA330B2** (Microchip DS00004450A Rev A: 3,300 V, IFSM 615 A at 8.3 ms, IFRM 258 A, IR ≤ 200 µA at 3,300 V/25 °C, TJ 175 °C, TO-247 MAX; production status from a listing only: `Verify`), still two in series | GC05MPS33J: DigiKey shows "Obsolete", last-time buy 31 May 2026 (listings). The new part is much larger (more capacitance and mass, ≈ +10 g [EST]); its reverse leakage matters only during a fault (D_FW is near 0 V at rest). Re-simulate turn-off (SIM-G2) | S-9 |
| G-5 | **S-9 output switches:** QHA/QHB/QLA/QLB stay **MSC080SMA330B4N**; `Verify = "lifecycle: listings say in production (B4N) and obsolete (B4, no N); obtain a Microchip lifecycle statement"`. Documents no longer name G2R120MT33J as the alternative (DigiKey: obsolete). Fallback candidates, not drawn: MSC025SMA330B4N (Microchip, same maker, 25 mΩ, larger die: gate drive and every bridge simulation would change), G2R50MT33K (GeneSiC, status conflicting between listings) | — | S-9 |
| G-6 | **R1301 (R_S) requirement:** add `Verify = "single-pulse rating for a full-capacitor dump: ≥ 200 J at 2,200 V in ≤ 2 ms"`; the drawn OY 2 W part states 80 J | after a same-leg shoot-through destroys QHA (S-4 case B) the stored energy goes mostly into R_S | S-4 |
| G-7 | Sheet notes, failure table: S-4 case A (QHA breaks the phase-end current: 1.8–7.4 mJ, ≤ 97 °C from 70 °C [SIM R4]) and case B (same-leg shoot-through from fully on: QHA destroyed, 0.57–1.57 J in 10 µs [SIM R4]); every "survives" row restated per S-7 (HARDWARE_DESIGN §13) | — | S-4, S-7 |

New refs on 13: U1319–U1323, R1383–R1395, C1352–C1355, D1339–D1344.

## WP-H patient + front ends (sheets 14, 15, 16)

| # | Change | Values / parts | Reason |
|---|---|---|---|
| H-1 | No circuit change. `docs/requirements/patient-relay.md` v0.4 adds the coil time constant (J-17) and an abnormal-break statement (S-4) | — | J-17, S-4 |
| H-2 | **J-18:** R1406 stays 515 kΩ with `Verify = "TPS61089 current limit at 515 kΩ is outside SLVSD38C Figure 7-3 (100–400 kΩ): obtain TI's statement; fallback 340 kΩ (battery peak 4.3 A, WP-H R3.7)"` | — | J-18 (open) |
| H-3 | **J-19:** no change; the impedance-noise margin waits for a measured ADS1292R noise figure (FW-20 adds a run-time noise check) | — | J-19 (open) |
| H-4 | Sheet 15/16 notes: drive taps are **2 × 24 kΩ DPCR + 2.0 kΩ** (as drawn since issue 2), MAX30009 at **96 kHz** — contract issue 4 corrected (J-14) | — | J-14 |

## Integrator (contract, hierarchy, documents)

| # | Change |
|---|---|
| I-1 | `hierarchy.toml`: `HV_CAP_FM` into the pulse net class (J-24). |
| I-2 | Contract issue 4 (all nets above); `system-figures.toml` issue 1; HARDWARE_DESIGN v0.4. |

---

## Firmware (to be made by the firmware work; nothing here edits firmware)

| # | What | Value / rule | Where | Source |
|---|---|---|---|---|
| FW-1 | **One source of figures.** A host-only generator crate in the firmware workspace (proposed name `aed-figgen`, a `[[bin]]`, `std` only, **no dependencies**) reads `hardware/aed-main/system-figures.toml` (restricted subset, rule 3 of that file: hand-parsed, ≈ 150 lines) and writes `firmware/crates/aed-types/src/figures.rs`: one `pub const` per entry (`MIN`, `NOM`, `MAX` as `f64` or scaled integers), each with a doc comment carrying `source` and `status`. The generated file is committed. A host test in `aed-sim` re-generates it in memory and fails if the committed file differs (as `aed-waveform`'s DESIGN_TABLE test does). `config.rs` defaults, `LatchTiming` and `aed-sim/src/plant.rs` take every hardware figure from `aed_types::figures`; no hardware number is typed twice. The device crates gain no dependency (D-24: still only `libm`); `DEPENDENCIES.md` unchanged | — | new crate; `aed-types`, `aed-core/src/config.rs`, `interlock.rs`, `aed-sim` | RC-1 |
| FW-2 | **Plant charger = the circuit's charger.** Remove `charger_set_point_gain`; the simulated charger runs while `CHG_RUN` is high and stops when the TRUE voltage reaches the hardware stop of the selected mode (a value drawn from the `[charger.stop]` band at the run's corner), restarts only after the voltage falls by the hysteresis, overshoots by up to 1.5 V; it reports `CHG_STOP_A_N`/`CHG_STOP_C_N`; `CHG_TEST` scales the stops by 1/5.647; the standing load uses `[standing_load] tau` at the corner (199 / 263 / 286 s) | — | `aed-sim/src/plant.rs`, `hw.rs` | S-1, S-2, S-11 |
| FW-3 | **Charging sequence (D-68, D-69).** `CHG_RUN` high from the start of the analysis (D-29) until `CHG_STOP_x_N` of the selected mode reads low, then low: **no top-ups for the rest of the analysis**. At "shock advised": one **final top-up** (`CHG_RUN` high until the stop reads low again, or 450 ms at most), then the 3 s countdown starts with `CHG_RUN` low; **no top-up in the countdown**. Drop `CHG_SESSION` when the countdown ends or the shock is abandoned. Remove the 1 V-sag top-up of FW-13 (rev 3) | — | `rescue.rs` `ChargeControl` | S-2, Q-60 |
| FW-4 | **At-plan and agreement windows (D-68).** Replace `is_at_plan(reading, plan)` and `reached_plan` by: "charged" = the selected `CHG_STOP_x_N` has read low since the last `CHG_RUN` rise **and** the own reading is within `at_plan_centre ± at_plan_halfwidth` (adult 1,953 ± 73 V, child 1,139 ± 53 V reading); the supervisor applies the same window to its own reading before a permit. `readings_agree` unchanged (2 % + 24 V: 64 V at 2,000 V, covering the 53.9 V in-spec difference). Both controllers keep checking during the countdown | from `[windows.*]` | `config.rs`, `supervisor.rs`, `rescue.rs` | S-1 |
| FW-5 | **Stop-miss check.** If the main's reading passes `stop_miss_reading` (adult 2,040 V, child 1,200 V) and the selected `CHG_STOP_x_N` is still high: `CHG_RUN` and `CHG_SESSION` low, release both holds (dump), fault `ChargerStopMissing`, not ready. If `CHG_STOP_A_N` reads low below 1,000 V outside a `CHG_TEST` charge: fault `ChargerStopsEarly` | — | `rescue.rs` | S-1 (an open charger string) |
| FW-6 | **Mode-specific firmware over-voltage limit.** Adult 2,070 V reading (unchanged); **child 1,215 V reading** in child mode; both controllers | `[windows.child] overvoltage_limit_reading` | `config.rs`, `supervisor.rs` | S-1 |
| FW-7 | **Mode disagreement (D-60 unchanged, new means).** `MODE_HW_RB_N` ≠ pole A: record, not ready. In a rescue with pole A = child and the hardware adult stop selected (pole B open): charge on the main's own reading to the child at-plan centre and lower `CHG_RUN` there (the child delivery gate refuses anything above ≈ 1,236 V); with pole A = adult and the child stop selected (pole B shorted): no adult dose is possible — guide CPR, no shock (the switch-on self-test already fails, D-50) | — | `rescue.rs` | D-60 |
| FW-8 | **Blanking (D-67).** Unchanged rule ("discard while `CHG_RUN` is high and 100 ms after; a 'shock' answer reached while blind does not count"), which now covers only the initial charge and the final top-up | — | `rescue.rs` | S-2 |
| FW-9 | **S-3 cap tests against the hardware bands.** Measure from the `SEQ_ACT_M_N` edge with input capture (≤ 0.1 ms); accept phase 1 **10.6–12.1 ms**, phase 2 **7.2–8.2 ms**, overall **23.5–26.5 ms**, taken from `figures`. Add an aed-sim test injecting a phase-1 cap at 9.5 ms (must fail T-8) and at 12.5 ms (must fail) | `[timing.sequencer] *_accept` | `selftest.rs`, `aed-sim/tests` | S-3, J-20 |
| FW-10 | **S-5 over-voltage trip policy (recommendation of Q-62, pending the owner).** In a rescue, after a latched `OVP_TRIP`: allow **one** `OVP_RST` per rescue if (a) both controllers' readings taken in the 100 ms before the trip were below the mode's `stop_miss_reading` and (b) both now read empty; record it; a second trip, or a trip with either reading above, stays latched for the rescue (CPR guidance, alarm). In standby: not ready until a self-test passes | — | `supervisor.rs` `run_ovp` | S-5 |
| FW-11 | **S-6 diversity.** (a) The supervisor gets its **own** implementation of "empty", "agree" and "at plan" in a separate module (independently written, own unit tests), working in integer millivolts at its tap with its own thresholds: empty = raw reading < 40 V **and** the main's report < 50 V; (b) at link-up each controller sends a 32-bit checksum of its safety constants and both refuse permits on a mismatch with the expected pair; (c) the supervisor raises **`DRY_RUN`** for T-1…T-5 only and lowers it before any rescue permit; the main reads `DRY_RUN` and refuses to raise `SHOCK_REQ` in a rescue unless it reads low | — | `supervisor.rs`, `selftest.rs`, new module | S-6 |
| FW-12 | **S-13:** drop `CMD_HA` within 1 ms if `SEQ_ACT_M_N` has not gone low within 0.2 ms of the `CMD_LB` edge | — | `sequencer.rs` | S-13 |
| FW-13 | **S-17 / J-16:** `test_permit_max_voltage` 60 → **50 V** | — | `config.rs` | S-17 |
| FW-14 | **J-25:** the switch and current checks of §B14.3 run at **40–50 V**: charge on the main's reading to 45 V, lower `CHG_RUN` and `CHG_SESSION`, then the test permit | — | `selftest.rs` | J-25 |
| FW-15 | **New self-test steps.** Daily: **T-10 charger ratio test** — `CHG_TEST` high, charge: `CHG_STOP_C_N` must fall at 204 ± 12 V and the charge must stop by itself at 349 ± 15 V (main and supervisor readings; window = band ± reading error + tap lag computed from the measured rate). Weekly: **T-6 (new) OVP level** — separate charge with `CHG_TEST` and `OVP_TEST` high: `OVP_TRIP` must rise when the **supervisor's own** reading is 302.5 ± 9 V, then latch, force, reset as before; **T-11 child gate level** — during the weekly full-energy charge the supervisor records its reading when `CHILD_V_OK` falls: 1,251 ± 26 V | `[charger.stop] *_test`, `[limits] ovp_test_trip`, `child_delivery_gate` | `selftest.rs`, `supervisor.rs` | J-5, S-1 |
| FW-16 | **J-3 injection tests** (test mode, 40–50 V, 200 Ω load): `BTI_OC` during phase 1 → `BR_FAULT_N` low and `I_SHOCK` → 0 within one sample; `BTI_IF` during the high-side lead → `BR_FAULT_N` low **and** `OUT_A_TAP` falling while `CMD_HA` is still high (proves the kill latch); `BTI_IS` likewise. With no injection the same sequences must end without fault | — | `selftest.rs`, `supervisor.rs` | J-3 |
| FW-17 | Hold timing (FIX): keep 25 ms "not held" and 35 ms "held from cold" allowances (simulated 16.9 / 21.8 ms) | — | — | J-2 |
| FW-18 | **Scenario set "does it shock" (HARDWARE_DESIGN §RC.3)** as aed-sim integration tests that read only `figures`, run at the low and high corner of every figure together and at the two mixed corners named there | — | `aed-sim/tests/does_it_shock.rs` | RC-2 |
| FW-19 | REV3_NOTES-style claims must name the plant's limits beside every "works" (S-11) | — | firmware notes | S-11 |
| FW-20 | Run-time impedance-noise check: if the compression channel's noise over the last quiet 2 s exceeds 10 mΩ RMS, treat compression sensing as failed (D-38) | — | `aed-cpr` | J-19 |

## Simulations each package must run on its sheet as drawn

Each goes in `sim/rev4-wp<x>/` with the header conventions of the existing folders; every netlist prints its
temperature proof, sets the temperature after `reset`, reads no result during start-up, uses `TCV` not `TBV1`,
checks for operating-point fallbacks, prints each swept parameter back, and writes a dated, hashed
`out/summary.txt`, which is committed (RC-4).

| # | Package | Netlist / script | Settles |
|---|---|---|---|
| SIM-A1 | WP-A | `battery.cir` with R112 ∥ R118 and each open | on-time 124–220 ms with one open |
| SIM-C1 | WP-C | OVP latch with the C-1 filter: band, latching, reset, rejection of 50 mV × 50 µs pulses | S-5 |
| SIM-C2 | WP-C | OVP level test (C-2) with FET leakage 0–1 µA, the J-5 leak, R805/R806/R808 open | test window 302.5 ± 9 V; J-5 seen |
| SIM-C3 | WP-C | `CHILD_V_OK` band −20…+70 °C | 1,236–1,264 V |
| SIM-D1 | WP-D | **Sheet 12 as a whole** (J-26): all latches, caps, HSK, relay timers, edge start, D-4 XFER with 0–10 µA leakage hot, D-5 current-zero hold | J-26, J-9, J-21, J-25 |
| SIM-D2 | WP-D | Sheet 09 SW2a gate (D-1) with every input dead | fail directions of D-1 |
| SIM-D3 | WP-D/F | `sim/rev3-fix/hold_fix.cir` against the drawn sheets 09 and 11, translator output from SCES515N | J-2 confirmation |
| SIM-E1 | WP-E | Stop comparators + string + tap filter + LT3751 CHARGE: stop band, overshoot, no chatter with 30–43 kHz charger noise on the string, `CHG_TEST` ratio | S-1 |
| SIM-E2 | WP-E | Charge time with the LT3751 refresh clock (32–44 µs) modelled, L_pri 7.1–8.25 µH, VTRANS 5.5–8.4 V | J-13 |
| SIM-E3 | WP-E | TPS259850 limit, timer and inrush | E-9 |
| SIM-F1 | WP-F | `stack_static_n4` with GP02-40 leakage 5–50 µA (old S-8) | J-10 risk |
| SIM-G1 | WP-G | `rev3-wpg` S-1 cases from **70 °C** | J-8, S-7 |
| SIM-G2 | WP-G | `rev3-wpg` S-2 with a MSC090SDA330B2 model | G-4 |
| SIM-G3 | WP-G | `sim/rev4` case B with a proposed sub-0.5 µs island gate pull-down | S-4 case B mitigation |
| SIM-G4 | WP-G | `rev3-wpg` S-3/S-3b with the injection networks fitted (no false trip; injection levels at the corners) | J-3 |
| SIM-H1 | WP-H | relay supply with R1406 per TI's answer; coil τ 5 ms limit | J-17, J-18 |
