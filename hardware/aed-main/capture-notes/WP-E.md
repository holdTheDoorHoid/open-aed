# WP-E capture notes — sheet `10_hv_charger` (high-voltage charger)

Captured 27 November 2026 against contract issue 2 and `docs/HARDWARE_DESIGN.md` v0.2; **revised the same day to
design revision 0.3 / contract issue 3 — see the section "Revision 0.3" at the end, which supersedes §3.6, §3.7 and
§8 where they differ.** **Revised again 4–5 December 2026 to design revision 0.4 / contract issue 4 — section
"Revision 0.4" at the very end supersedes everything above on the FB/child ceiling (withdrawn), the eFuse (now
TPS259850) and the charge time.**

> **NOT FOR CONSTRUCTION — unreviewed design.** Drawn with AI assistance. It has not been reviewed by a qualified
> high-voltage or medical-device engineer, and nothing in it has been built, simulated in circuit form or
> measured. This sheet creates about 2,200 V. These notes contain no assembly, test or bring-up steps and no
> transformer winding recipe (SAFETY.md §2a, CLAUDE.md rule 2). Nothing here is safe or ready for use on a
> person or animal.

Tags as in the design document: **[CALC]** arithmetic shown here; **[EST]** estimate with its basis;
**[UNVERIFIED]** not confirmed against a maker's document; **[SIM]** needs circuit simulation or measurement.
Nothing in this file is simulated.

Files: `hardware/aed-main/specs/10_hv_charger.toml` (pin tables), `hardware/lib/src/aed_charger.toml` (custom
symbols), generated `hardware/aed-main/10_hv_charger.kicad_sch`, `hardware/lib/aed_charger.kicad_sym`.

---

## 1. What is on the sheet, in plain language

This page turns the 2-cell battery (5.5–8.4 V) into about 2,000 V for the storage capacitor. An electronic fuse
(TPS25982) switches the battery onto a local supply called VTRANS only while the interlock sheet allows a charging
session; it starts gently so the battery is not jolted, and it disconnects in well under a millisecond if anything
downstream shorts. A small comparator watches VTRANS and, only once it is high enough for long enough, lets the
interlock's "charge now" signal reach the charger chip (LT3751). That chip repeatedly stores energy in a
made-to-order 1:50 transformer and releases it through two high-voltage diodes in series and a fusible resistor
into the capacitor. In adult mode (and whenever the mode switch is absent, open or undecided) the chip simply runs
until the main controller stops it or its own transformer-side voltage trip fires. In child mode a precision
resistor chain makes the chip regulate itself at about 1,280–1,370 V, so a child charge cannot go much higher even
if every piece of software fails; the page reports to the main controller which ceiling is really active. If either
discharge path is not proven held off, the interlock removes both the supply and the charge signal (D-25).

## 2. Parts

All datasheets read 27 Nov 2026. "Not opened" = the ordering code is a plausible catalogue part but its maker's
datasheet was not read in this capture; ratings marked [UNVERIFIED] and a `Verify` field is on the part.

| Ref | Part (MPN) | Maker | Datasheet (version) | Read? |
|---|---|---|---|---|
| U1001 | LT3751IUFD#PBF | Analog Devices | analog.com/media/en/technical-documentation/data-sheets/lt3751.pdf — **analog.com refused automated access** (curl HTTP/2 error 92, also over HTTP/1.1); read rev D (12/17, "3751fd", 34 pp., author field "Analog Devices") from the mirror https://static.chipdip.ru/lib/439/DOC011439824.pdf | read in full (pins, EC, operation, applications) |
| U1002 | TPS259824ONRGER | Texas Instruments | ti.com/lit/ds/symlink/tps25982.pdf, SLVSEI3D (rev. May 2026) | read (pins, ratings, EC, dVdt, ILIM, ITIMER, fault response, package outline RGE0024M) |
| U1003 | TLV3012BIDBVR | Texas Instruments | ti.com/lit/ds/symlink/tlv3012.pdf, SBOS300C (Apr 2023) | read (pins, EC B version, orderables) |
| U1004 | SN74LVC1G97DBVR | Texas Instruments | ti.com/lit/ds/symlink/sn74lvc1g97.pdf, SCES416O (Nov 2026) | read (pins, function table, Schmitt thresholds) |
| U1005 | SN74LVC1G04DBVR | Texas Instruments | ti.com/lit/ds/symlink/sn74lvc1g04.pdf, SCES214AF (Oct 2025) | read (pins, Ioff) |
| U1006 | SN74LVC1G07DBVR | Texas Instruments | ti.com/lit/ds/symlink/sn74lvc1g07.pdf, SCES296AG (Oct 2025) | read (pins) |
| Q1001, Q1002 | BSC070N10LS5ATMA1 | Infineon | infineon.com Infineon-BSC070N10LS5-DataSheet-v02_02-EN.pdf, Rev 2.2 (2023-03-08) | read (pins, ratings, RDS(on), Qg, thermal); ordering suffix not confirmed |
| Q1003, Q1004 | BSS138 | onsemi | onsemi.com bss138-d.pdf, Rev 7 (Apr 2024) | read (pins, IDSS, RDS(on)) |
| T1001 | made to order | — | `docs/HARDWARE_DESIGN.md` §B4.5 (requirement) | terminals defined by our symbol |
| D1001, D1002 | UX-F5B | Sanken | semicon.sanken-ele.co.jp/sk_content/ux-f5b_ds_en.pdf, UX-F5B-DSE Rev 1.6 (Nov 2022) | read |
| R1004 | **not selected** | — | `docs/HARDWARE_DESIGN.md` §14 requirement | no catalogue part found |
| R1001 | WSK25125L000FEA (5 mΩ, 1 %, 1 W, Kelvin) | Vishay Dale | vishay.com/docs/30108/wsk2512.pdf, rev 11-Dec-2023 | read |
| R1027–R1040 | TNPV12102M87BEEA (2.87 MΩ 0.1 % 25 ppm/K, 1210) | Vishay Draloric | vishay.com/docs/28881/tnpve3.pdf, rev 29-Apr-2026 | read (ranges, Umax 1,000 V, P70) |
| 0.1 % 0603 resistors | TNPW0603…BEEA | Vishay Dale | vishay.com/docs/28758/tnpw_e3.pdf | not opened (ordering codes per the TNPW scheme) |
| 1 % resistors | CRCW0603/1206 | Vishay Dale | vishay.com/docs/20035/dcrcwe3.pdf; HP: docs/20043 | not opened |
| F1001 | 0453015.MR (NANO2 453, 15 A, 65 V) | Littelfuse | littelfuse.com 453 series page | not opened (Littelfuse refused; distributor listings only) |
| L1001 | XAL1010-102MEB (1.0 µH) | Coilcraft | coilcraft.com XAL1010 page | not opened |
| D1003 | ES3D-E3/57T | Vishay | vishay.com/docs/88584/es3a.pdf | not opened |
| D1004 | SMCJ45A | Littelfuse | SMCJ series datasheet | not opened (figures from memory) |
| D1005 | SMBJ12A | Littelfuse | SMBJ series datasheet | not opened |
| D1006 | 1N4148WS-7-F | Diodes Inc. | diodes.com ds30098.pdf | not opened |
| C1009, C1010 | 16SEPF330M (330 µF 16 V polymer) | Panasonic | OS-CON pages | not opened — requirement stated on the part |
| Ceramics | Murata GRM… codes as in the spec | Murata | murata.com product pages | not opened |
| TP1001–TP1004 | bare pads | — | — | — |

## 3. Programming arithmetic [CALC]

### 3.1 LT3751 lockouts (datasheet: V = 1.225 V + 50 µA × R; pin threshold 1.195–1.255 V, pin current 48.5–51.5 µA; resistors 0.1 %)

| Function | R | Low / nominal / high | Against |
|---|---|---|---|
| UVLO1 (VTRANS low) | 69.8 kΩ | 1.195 + 48.5 µ × 69.73 k = **4.58** / 4.72 / 1.255 + 51.5 µ × 69.87 k = **4.85 V** | VTRANS min for RVTRANS 4.75 V |
| OVLO1 (VTRANS high) | **154 kΩ** (contract 155 k not E-series) | **8.66** / 8.93 / **9.19 V** | pack max 8.4 V: 0.26 V margin |
| UVLO2 (VCC low) | 71.5 kΩ | **4.66** / 4.80 / **4.94 V** | VCC min 4.75 V; 5V0_SYS tolerance — **see contract issue C3** |
| OVLO2 (VCC high) | **87.6 kΩ** (contract 87.5 k not E-series) | **5.44** / 5.61 / **5.77 V** | 5V0_SYS ≤ 5.1 V [EST ±2 %] |

### 3.2 Comparator-reference resistors and current limit

- RVTRANS = RVOUT = 40.2 kΩ, RDCM = 18.2 kΩ = 0.45 × 40.2 k (datasheet Table 2 row "5 to 80" for ΔVDRAIN; VTRANS
  5.3–8.4 V, ΔVDRAIN = (Vout + drops)/50 ≤ 46 V). RBG = 931 Ω → trip current 0.98/931 = 1.05 mA (datasheet: best
  accuracy 0.1–2 mA).
- Sensed trip level: Vout + Vdrops = 0.98 × N × RVOUT/RBG = 0.98 × 50 × 40,200/931 = **2,115.8 V**. With RVOUT ≠ RVTRANS
  by ±0.2 % the datasheet's second formula adds N × VTRANS × 0.002 = ±0.84 V.
- Current limit: 106 mV (100–112 mV) / 5.0 mΩ = **21.2 A** (with the 1 % resistor 19.8–22.6 A) plus the 180 ns
  propagation delay × VTRANS/LPRI = 180 ns × 8.4 V/6.75 µH = +0.22 A → **19.8–22.9 A**. Transformer requirement
  "≤ 10 % L loss at 25 A" covers it. Sense inductance error VTRANS × L_RS/L_PRI = 8.4 × 1 nH/7.5 µH = 1.1 mV (1 %).
- LPRI check (datasheet: LPRI ≥ 3 µs × VOUT/(IPK × N) so the VOUT comparator has time to see the flyback):
  3 µs × 2,200/(19.8 × 50) = **6.67 µH** against the transformer's minimum 6.75 µH — 1 % margin; at the trip's upper
  end with comparator overdrive (2,284 V) it needs 6.92 µH: **not met** (contract issue C2).

### 3.3 eFuse (TPS25982, SLVSEI3D)

- ILIM: R = 1460/(ILIM − 0.11) → 113 Ω gives **13.0 A** nominal. Datasheet tolerance rows (100 Ω: 12.85–15.99 A
  around 14.71; 182 Ω: 7.23–9.07 around 8.13) scaled to 113 Ω and 1 % resistor: **11.4–14.5 A** [CALC from
  interpolation]. Fast trip 2.1 × ILIM: ≤ 30.4 A, response 400 ns.
- Normal maximum through the eFuse = switch average current at full charge = IPK × V/(2(V + N × VT)) =
  22.9 × 2,000/(2 × (2,000 + 50 × 5.33)) = **10.1 A** (cold 5.5 V pack, maximum current limit). Margin to the lowest
  ILIM 11.4 A: 13 %. The LC filter's ringing on a load step is blanked by ITIMER (below).
- dV/dt: CdVdt = 4600/SR → 2.2 nF gives SR = 2.09 V/ms nominal; with IdVdt 2.0–6.33 µA (4.6 typ) and C ±10 %:
  **0.83–3.2 V/ms** → inrush into ≈ 722 µF effective (4 × 13 µF DC-biased ceramic [EST] + 660 µF polymer + 10 µF) =
  **0.6–2.3 A**; VTRANS at 8.4 V after 2.6–10.2 ms; at 5.3 V after 1.7–6.4 ms.
- ITIMER (blanking before the breaker acts): C × ΔV/I = 470 pF × 0.98 V/2.1 µA = **0.22 ms** (0.11–0.48 ms). Input
  filter: L 1 µH, C ≈ 722 µF → f0 = 5.9 kHz, Z0 = 37 mΩ, half-period 84 µs < 0.11 ms minimum blanking. TI recommends
  > 100 µs.
- Retry: RETRY_DLY 2.2 nF → 91.7 ms (Table 7-5), NRETRY open → 4 retries, then latched off (departure D4).
- EN: VTRANS_EN 0/5 V (abs max 7 V, recommended ≤ 6 V); on above 1.23 V; latch reset below 0.8 V.
- Thermal: 10.1 A² × 4.5 mΩ (max, hot) = 0.46 W × RθJA 34.6 K/W = 16 K rise.

### 3.4 VTRANS_GOOD (U1003 TLV3012B + U1004)

IN+ = VTRANS × Rb/(Ra + Rb) with positive feedback Rh from OUT; IN− = REF (1.242 V). Ra 309 k, Rb 100 k (0.1 %),
Rh 7.68 M (1 %). Gain g = 1 + Ra/Rb + Ra/Rh = 4.1302; hysteresis h = Ra/Rh = 0.04023.
- Rising: Vref × g = **5.13 V nominal**; band with REF 1.223–1.260 V (±1.5 %) ± drift 100 ppm/K × 45 K, offset ±9 mV
  (over temperature), internal hysteresis 2–8 mV, ratio ±0.2 %: **4.99–5.29 V**.
- Falling: Vref × g − 5V0_SYS × h = **4.93 V nominal**, band **4.76–5.07 V** (5V0_SYS 4.9–5.1 V).
- Checks: rising low edge 4.99 V > UVLO1 top 4.85 V (R-5 satisfied with 0.13 V margin). Rising top 5.29 V is below the
  unloaded pack at near-empty (≈ 6.0 V [EST]). Falling top 5.07 V is below the loaded VTRANS at a 5.5 V cold pack
  (5.5 − 10 A × ≈ 17 mΩ path [EST] = 5.33 V), margin ≈ 0.26 V less ripple (≈ 0.1 V [EST]).
- Delay: 100 k (1 %) + 22 nF (±10 %) charged from the comparator's push-pull output into U1004's Schmitt input
  (VT+ 2.16–2.74 V at 4.5 V, 2.61–3.33 V at 5.5 V; interpolated 2.39–3.04 V at 5.0 V): t = τ × ln(V/(V − VT+)) =
  **1.27–2.29 ms** (≥ 1 ms required). D1006 discharges the capacitor through the comparator output when VTRANS drops.
- AND: TI function Y = C̄·B + C·A; B (pin 1) = 0 → Y = A·C = CHARGE_EN · VTG_DLY.
- Behaviour: if VTRANS sags below 4.76–5.07 V during a charge, CHARGE falls (clean stop), and rises again 1.3–2.3 ms
  after VTRANS recovers — a CHARGE toggle, which also clears any LT3751 FAULT latch. Firmware should expect this.

### 3.5 Child ceiling (FB)

Top string 14 × 2.87 MΩ = 40.18 MΩ, bottom 36.9 kΩ, all 0.1 % (ratio ±0.2 %): k = 1 + 40.18 M/36.9 k = **1,089.9**
(design 1,090.4). FB bias current flows out of the pin, up to 300 nA, into R∥ = 36.87 kΩ: raises FB by up to 11 mV,
which only lowers the output. Two BSS138 off-state leakage (assumed ≤ 100 nA each at ≤ 1.4 V, 60 °C [EST, not
specified]) lowers FB and raises the output by up to 200 nA × 36.9 k/1.25 V = 0.6 %.

| Child threshold (true volts) | Formula | Band |
|---|---|---|
| Charge → regulation hand-over | (1.12 − 0.011) × k × 0.998 … 1.20 × k × 1.002 | **1,206 – 1,310** |
| Regulated point | (1.19 − 0.011) × k × 0.998 … 1.25 × k × 1.002 | **1,282 – 1,365** (1,374 with FET leakage) |
| No-load stop | 1.38 × k × 1.002 | **≤ 1,507** (≤ 1,516 with leakage) |

Adult (FETs on): FB = 55 µA × ≈ 3.5 Ω/2 ≈ 0.1 mV → charge mode.

### 3.6 Stack-up bands for the parts chosen [CALC; rectifier-drop model EST]

Firmware window tops from the design (§B4.4): adult **2,008.6 V**, child **1,192.4 V**.

Primary-side trip: sensed level 2,115.8 V nominal; comparator 0.955–1.005 V (±2.55 %), N ±1 %, RVOUT/RBG ±0.2 %,
RVOUT/RVTRANS mismatch ±0.84 V → sensed **2,036 – 2,197 V**. The datasheet also specifies a **VOUT comparator
overdrive of 20 mV typical, 40 mV maximum for a 2 µs pulse**; added to the threshold that raises the sensed top to
2,240 V (typ) / **2,284 V** (max). Our flyback pulse at the trip is 3.0–4.7 µs, so less overdrive is likely, but the
datasheet gives no figure for it [UNVERIFIED]. The true capacitor voltage at the trip is the sensed level minus the
drops in the secondary at the instant of peak secondary current (0.39–0.46 A): 2 × UX-F5B (VF 11 V typ / 14 V max at
0.35 A, 25 °C; modelled as 8–9 V knee + slope, +1.5 V cold, −2 V hot [EST]), R1004 (10 Ω), secondary winding
(assumed ≤ 20 Ω [EST]): **18.7 – 48.3 V**. The design assumed about 5 V.

| Layer | Adult (true V) | Child (true V) |
|---|---|---|
| Firmware target / top of at-plan window | 1,950 / **2,008.6** | 1,150 / **1,192.4** |
| Child FB hand-over (lowest) | — | **1,206** (13.6 V above the window) |
| Child FB regulated point | — | **1,282 – 1,365** |
| Child FB no-load stop (highest) | — | **1,507** |
| Primary-side trip, low / nominal / high | **1,988** / ≈ 2,088 / **2,197** (2,178 with the minimum drop credited) | same (above the child FB) |
| Primary-side trip high with max comparator overdrive | **2,284** (2,265 with minimum drop) | same |
| OVP comparator, sheet 08 (design value, not this sheet) | 2,138 – 2,182 | same |
| Capacitor rating (D-41) | 2,200 continuous; 2,420 for 10 s | same |

**Overlaps found:**
1. **Adult primary-trip low edge 1,988 V is 21 V below the window top 2,008.6 V** (all worst cases stacked: comparator
   at 0.955 V, N −1 %, high-VF diodes cold, 20 Ω winding, main sensor reading 1 % + 7 V low). On such a unit the
   hardware trip can stop an adult charge before the firmware reaches its target, and a CHARGE toggle repeats it:
   failure to shock. (Contract issue C1.)
2. **Adult primary-trip high edge 2,197 V sits at the 2,200 V rating, and 2,284 V with maximum overdrive is above it**
   (below 2,420 V). This layer only matters if firmware regulation, the firmware over-voltage limit and the OVP
   comparator have all failed. (Contract issue C1.)
3. Child: no overlap; child FB regulated top 1,365 V (design 1,377 V: the bias current only lowers the output).
4. The primary-trip band overlaps the OVP comparator band — harmless (either may act first).

### 3.7 Charge time [CALC] (t = C·V·(V + 2·N·VT)/(η·VT·IPK); VT = pack − 10 A × 17 mΩ path [EST])

| Case | to 1,950 V | to 2,008.6 V (window top) | child to 1,150 V |
|---|---|---|---|
| 8.4 V full, η 0.75, 100 µF, IPK 21.2 A | 4.13 s | 4.35 s | 1.73 s |
| 7.2 V, η 0.75 | 4.63 s | 4.87 s | 1.91 s |
| 5.8 V typical cold, η 0.75 | 5.47 s | 5.77 s | 2.20 s |
| 5.5 V cold sag (design §B4.2), η 0.65 | 6.59 s | 6.95 s | 2.64 s |
| 5.5 V, η 0.65, 105 µF, IPK 19.8 A (min) | **7.41 s** | **7.81 s** | 2.96 s |
| 5.5 V, η 0.60, 105 µF, IPK 19.8 A | **8.03 s** | **8.46 s** | 3.21 s |

≤ 7 s (D-29) is met at nominal and typical-cold conditions, **not at the tolerance corners** (worse than the
design's 7.2/7.8 s because the 0.17 V supply-path drop is now included). Firmware limit 12 s not reached. Owner
question 11 (§17) stands.

### 3.8 Pack and primary currents at full charge (2,000 V) [CALC]

| Pack | VT | Battery (eFuse) average | Primary RMS | Ripple to the bulk caps | Frequency | Input power |
|---|---|---|---|---|---|---|
| 8.4 V | 8.23 V | 8.8 A | 11.2 A | 6.9 A RMS | 42.9 kHz | 72 W |
| 5.8 V | 5.63 V | 9.3 A | 11.5 A | 6.7 A RMS | 31.0 kHz | 52 W |
| 5.5 V, IPK max | 5.33 V | **10.1 A** | **12.4 A** | **7.2 A RMS** | 27.4 kHz | 54 W |

Primary peak 22.9 A (from the bulk capacitors). Battery peak ≈ 10.1 A + filtered ripple (LC attenuation ≈ (27.4/5.9)²
≈ 21× → ≈ 0.35 A RMS) ≈ **10.6 A**. Pack protector thresholds (WP-A: OC ≥ 30 A ms, SC ≥ 60 A ≥ 100 µs) are above the
eFuse's 14.5 A / 30 A fast trip (R-16 coordination; see contract issue C6 for the margin at OC).

## 4. Stress against rating

| Part | Stress (worst) | Rating (source) | Margin / note |
|---|---|---|---|
| Q1001/Q1002 VDS | VTRANS 8.4 + reflected ≤ 45.7 + clamp overshoot: D1004 ≈ 75 V at 23 A [UNVERIFIED], +5 % hot, + D1003 forward recovery ≈ 4 V [EST] → **≈ 90 V** | 100 V; EAS 55 mJ single pulse (Infineon) | 10 %; avalanche rating as backup (leakage energy ≈ 20 µJ/cycle, but repetitive avalanche is not rated) [SIM] |
| Q1001/Q1002 current | 22.9 A peak total, 6.2 A RMS each (shared, not guaranteed) | ID,pulse 318 A; 61 A cont. at TC 100 °C | large |
| Q1001/Q1002 dissipation | 6.2² × 8.5 mΩ × 1.55 (hot) = 0.50 W + turn-off ½ × 52 V × 22.9 A × 10 ns × 43 kHz / 2 = 0.13 W each | RthJA 50 K/W (6 cm² Cu) | +32 K steady (charging is ≤ 7 s at a time) → ≈ 92 °C at 60 °C ambient; Tj 150 °C |
| Q1001/Q1002 gate | VCC 5 V (+0.5 V overshoot) | ±20 V; Qg ≤ 20 nC each at 4.5 V → 40 nC, driver 2 A → 20 ns | ok; RDS(on) specified at 4.5 V |
| R1001 | IPK² × R/3 × (V/(V + N·VT))² = 22.9² × 5 m/3 × (2,000/2,267)² = **0.68 W** | 1 W at 70 °C (WSK2512) | 68 % (design asked 2 W, departure D7) |
| D1003 | 22.9 A for ≈ 100 ns per cycle | ES3D 3 A avg, IFSM ≈ 100 A [UNVERIFIED] | — |
| D1004 | clamp energy ½ × Lleak × IPK² × Vcl/(Vcl − Vor) = ½ × 75 nH × 22.9² × 72/28 = 50 µJ/cycle → **2.2 W** near full charge | SMCJ: 1,500 W 10/1000 µs; steady-state rating [UNVERIFIED] | about 2 W for the last ≈ 1–2 s of each charge [SIM] |
| R1026 / C1023 snubber | 1 nF × 52² × 43 kHz = 0.12 W; C sees −9 to +80 V | 0.5 W (CRCW1206 HP) / 250 V C0G | ok |
| D1001, D1002 reverse | capacitor 2,420 V (test) + 50 × 9.19 V (OVLO1 top) = **2,880 V** each | 8 kV VRM; VZ ≥ 8.5 kV (Sanken) | 2.8× per diode; either alone blocks (R-15). Ringing at turn-on [SIM] |
| D1001, D1002 forward | average ≤ IPK/2N = 0.23 A (output near zero), peak 0.46 A | IF(AV) 0.35 A at TL ≤ 110 °C; repetitive peak **not stated**; IFSM 15 A (10 ms) | 65 %; ≈ 2 W per diode early in a charge (0.2 A × 10 V) [EST]; Tj max 120 °C |
| D1001, D1002 recovery | — | trr 70 ns typ, **150 ns max** | **LT3751 recommends < 100 ns**: max exceeds it (efficiency, charge time) |
| D1001, D1002 capacitance | — | **not stated** | counts against the 15 pF secondary-capacitance budget [UNVERIFIED] |
| R1004 | 0.26 A RMS (0.7 W) for ≈ 1 s early in a charge, ≈ 0.1 A later; both-diodes-short fault: 2,182 V/(10 Ω + winding) ≈ 200 A | requirement: open ≤ 10 ms at ≥ 5 J, ≥ 3 kV across the open element | **no part found** |
| R1027–R1040 | 2,200/14 = 157 V each (173 V at 2,420 V); 8.6 mW | TNPV1210: Umax 1,000 V; 0.33–0.5 W | large; creepage per element 0.6 + 0.005 × 173 = 1.5 mm (placeholder rule §B12) |
| R1017, R1018 (RVOUT, RDCM) | ≈ 2 V normally; up to 90 − 60 (pin clamp) = 30 V in a spike; 0.75 mA | 0603 thin film (TNPW0603 Umax 75 V [UNVERIFIED]); pin limit ±10 mA | ok |
| C1005–C1008 | 8.4 V (9.2 V at OVLO1) | 25 V | ok; ≈ 13 µF effective each [EST] |
| C1009, C1010 | 8.4 V; ≈ 3–3.5 A RMS each | 16 V; ripple rating **[UNVERIFIED]** | requirement written on the part |
| C1001, C1002 | VTRANS_IN spike: ½ × 1 µH × 14.5² = 105 µJ into 20 µF → +3.2 V (+ TVS 19.9 V max clamp) | 25 V | ok |
| L1001 | 10.1 A DC + 0.35 A RMS | Isat/Irms **[UNVERIFIED]** | requirement Isat ≥ 25 A, Irms ≥ 12 A |
| F1001 | 10.1 A for ≤ 7 s, repeated | 15 A (67 %) [UNVERIFIED temperature derating] | — |
| U1002 | 10.1 A, 0.46 W | 15 A continuous (recommended) | 67 % |
| U1001 | VCC 8 mA × 5 V + gate 40 nC × 5 V × 43 kHz = 49 mW | θJA 43 K/W | ok |
| T1001 | 12.4 A RMS primary for ≤ 8.5 s; 22.9 A peak | requirement 11.4 A RMS for 7 s; ≤ 10 % L loss at 25 A | **RMS 12.4 A exceeds the 11.4 A written in §B4.5** (cold pack, max IPK) — contract issue C8 |

## 5. Failure table for the charger (single part fails open or short)

Columns: **Over-charge?** = can the capacitor exceed its normal target because of this fault alone (and what stops
it). **Battery rail?** = can the fault pull down `VBAT_SYS` (and so the supervisor's alarm). **Runs when it must
not?** = can the charger run without `VTRANS_EN`/`CHARGE_EN` (D-25).

| Part | Fails | Over-charge? | Battery rail? | Runs when it must not? | Detected / result |
|---|---|---|---|---|---|
| F1001 | open | no | no | no | no charging; ChargeTimeout |
| F1001 | short | no | only if U1002 also fails (2 faults) | no | latent |
| L1001 | open | no | no | no | no charging |
| L1001 | short (turns) | no | no | no | more ripple in the eFuse; possible nuisance trip (retries) |
| D1005 | open | no | no | no | latent (spike protection lost) |
| D1005 | short | no | **VTRANS_IN shorted → F1001 blows** (fuse clears 15 A; pack protector may act first — R-16 coordination of a fuse vs the pack is not proven) | no | no charging; possible dark device (as fault 40) |
| C1001/C1002 | short | no | as D1005 short | no | as D1005 |
| U1002 | open / off | no | no | no | no charging |
| U1002 | IN–OUT short | no | no (L1001/F1001 still in series; a later primary short then reaches F1001 only) | **supply path always on**, but CHARGE is still gated by CHARGE_EN (one D-25 gate remains) | latent; VTRANS present without a session |
| U1002 | IN–GND short | no | **yes → F1001** (as D1005) | no | as D1005 |
| R1002 (ILIM) | open / short | no | no | no | ILIM 0 A (off) / ILIM-short fault (off): no charging |
| C1003 (dVdt) | open | no | no | no | fastest slew ≈ 10× inrush (≈ 7–20 A briefly) — may hit ILIM during start (current-limited start) [SIM] |
| C1004 (ITIMER) | open / short | no | no | no | open: no blanking → possible nuisance trips (retries); short: fault, off |
| C1027 (RETRY) | open / short | no | no | no | open: minimum-delay retries; short: latch-off (as the design) |
| R1005 (VTRANS_EN pull-down) | open | no | no | no (driver on 09 is push-pull; with the driver unpowered EN floats — eFuse EN has 0.1 µA leakage) [UNVERIFIED float behaviour] | latent |
| C1005–C1010 | short | no | through U1002: **eFuse limits and trips** (R-16) | no | no charging |
| C1005–C1010 | open | no | no | no | more ripple; slower |
| U1003 | output stuck high | no | no | CHARGE may rise before UVLO1 → LT3751 FAULT latch at start (R-5 race returns) | firmware retry clears it (toggle) |
| U1003 | output stuck low / unpowered | no | no | no | no charging (CHARGE held low) |
| R1006/R1007/R1008 | open/short | no | no | no | threshold moves: either never good (no charge) or good early (as U1003 stuck high) |
| C1013 | open | no | no | no | no delay; comparator alone still guards UVLO1 |
| C1013 | short | no | no | no | no charging |
| D1006 | open | no | no | no | slow reset of the delay after a sag (RC 2.2 ms) |
| U1004 | output stuck high | no | no | **CHARGE high without CHARGE_EN**, but the supply (VTRANS_EN, D-25) still gates it: with the eFuse off only the bulk's ≈ 28 mJ is available | latent until the interlock self-test; one D-25 gate remains |
| U1004 | output stuck low / open | no | no | no (R1011 holds CHARGE low) | no charging |
| R1010/R1011 | open | no | no | no | latent |
| U1001 | dead | no | no | no | no charging |
| U1001 | switching without CHARGE | no | no | needs VTRANS → gated by VTRANS_EN | latent |
| U1001 VOUT comparator dead | **primary trip lost** | no | no | layers left: firmware, firmware OV, OVP comparator |
| R1012–R1015 | open | no | no | no | UVLO open → pin sees no current → reads "low": FAULT, no charging [UNVERIFIED pin behaviour]; OVLO open → OV lockout trips → no charging [UNVERIFIED] |
| R1012–R1015 | short | no | no | no | UVLO short → lockout disabled (latent); OVLO short → pin at supply → FAULT, no charging |
| R1016 (RVTRANS) | open | no | no | no | DCM/VOUT references lost → no proper switching [UNVERIFIED] |
| R1017 (RVOUT) | open | **primary trip lost** | no | no | latent; other layers act |
| R1017 | short | no | no | no | RVOUT pin at the drain: current ≫ limit (pin damage) → trips at once → no charging |
| R1018 (RDCM) | open | no | no | no | DCM comparator never fires → 500 µs start-up timeouts → very slow charging, ChargeTimeout |
| R1019 (RBG) | short | **primary trip lost** (datasheet: RBG to ground disables the comparator) | no | no | latent |
| R1019 | open | unknown: no bias current [UNVERIFIED] | no | no | either trips at once (no charge) or trip lost |
| Q1001/Q1002 | open | no | no | no | half the switch capacity (thermal) / both open: no charging |
| Q1001/Q1002 | drain-source short | no | **primary short to GND through T1001: U1002 breaker trips in ≤ 0.48 ms (fast trip ≤ 30 A in 400 ns), 4 retries, then latched off**; F1001 backup | no | no charging; rest of the device and the supervisor's alarm unaffected (design fault 13) |
| R1022–R1025 | open | no | no | no | one FET floating/undriven (open gate resistor → that FET off; open pull-down → latent) |
| R1001 | open | no | no | no | sense lost → current limit never reached? CSP sees the source voltage → limit trips at once [UNVERIFIED] → no charge |
| R1001 | short | no | primary current unlimited until saturation → eFuse breaker (13 A average exceeded) | no | no charging; transformer stress |
| D1003/D1004 | open | no | no | no | leakage spike unclamped → Q1001/2 avalanche every cycle (EAS rated single-pulse only) → FET failure later → as Q short |
| D1003 + D1004 | short | no | VTRANS_SW tied to VTRANS (primary shorted) → no energy transfer | no | no charging |
| R1026/C1023 | open | no | no | no | more ringing, more clamp loss |
| C1023 | short | no | no | no | R1026 across the primary: overheats (≈ 8 V²/10 Ω = 6 W while switching) [EST] → open |
| T1001 | primary open | no | no | no | no charging |
| T1001 | primary–secondary insulation breakdown | 2 kV onto the primary side | possible | — | **hazard**; insulation requirement §B4.5 is the protection |
| T1001 | secondary open | no | no | no | no charging; drain sees large leakage energy → clamp |
| D1001 or D1002 | short (one) | no | no | no | latent: the other blocks the full voltage (R-15) — not detectable in normal use |
| D1001 or D1002 | open | no | no | no | no charging |
| D1001 + D1002 | both short (two faults) | capacitor discharges into the secondary | no | — | R1004 opens (design fault 14a) — part not found |
| R1004 | open | no | no | no | no charging |
| R1004 | short | no | no | no | latent (fuse function lost) |
| R1027–R1040 (one) | open | **child: FB → 0 → charge mode → child ceiling lost** (contained by primary trip ≤ 2,197/2,284 V and the OVP comparator; firmware sets the child dose) | no | no | adult unaffected; design fault 12 |
| R1027–R1040 (one) | short | child ceiling 7 % lower: hand-over ≥ 1,120 V — **below the child window top 1,192 V** → child charge may slow in regulation mode | no | no | possible slow child charge |
| R1041 | open | no (FB pulled up by the pin current → no-load stop) | no | no | child: no charging; adult: FETs hold FB at 0 |
| R1041 | short | child ceiling lost (FB = 0) | no | no | as a string open |
| C1024 | short | as R1041 short | no | no | — |
| Q1003 or Q1004 | open | no | no | no | the other FET keeps FB grounded: adult unaffected (that is why there are two) — latent |
| Q1003 or Q1004 | short | child ceiling lost (adult ceiling always; design fault 36, not read back) | no | no | child dose still set by firmware and checked by S |
| U1005 | output stuck low | no | no | no | **child ceiling in the adult position → adult charges stop at ≈ 1,300 V: no adult shock**; seen on MODE_HW_RB_N (≠ pole A) at switch-on → "not ready" |
| U1005 | output open / unpowered | no | no | no | R1043 → adult ceiling |
| U1005 | output stuck high | child ceiling lost | no | no | MODE_HW_RB_N stays high in CHILD → disagreement seen |
| R1042 | open | no | no | no | MODE_CHILD_HW floats when the contact is open → undefined ceiling (LVC input floating) — latent |
| R1043 | open | no | no | no | latent |
| U1006 | output stuck low | no | no | no | readback says "child" in ADULT → disagreement → "not ready" (false alarm) |
| U1006 | output open | no | no | no | readback always "adult" → a real child-ceiling fault in ADULT would go unseen (two faults) |

**Summary.** No single part on this sheet can, on its own, over-charge an **adult** capacitor beyond the layers on
other sheets (firmware OV, OVP comparator); several single faults remove the **primary-side trip** silently (RVOUT
open, RBG short, comparator dead). Several single faults remove the **child ceiling** (one string resistor open,
R1041 short, either FB FET short, U1005 stuck high) — contained by the adult-level layers and by firmware dosing.
No single part lets the charger run without **D-25**'s gating: the supply (eFuse, VTRANS_EN) and the CHARGE pin
(CHARGE_EN via U1004) are two independent gates, and a stuck part in either leaves the other. Faults that can pull
down `VBAT_SYS` are a short at the eFuse **input** (D1005, C1001/C1002, U1002 IN–GND) — downstream of F1001 but
upstream of the eFuse; coordination of F1001 against the pack protector is **not proven** (C6). A shorted primary
switch is limited by the eFuse (R-16). **Failure to shock:** U1005 stuck low (detected at switch-on), the
primary-trip low-edge overlap (§3.6), VTRANS_GOOD comparator stuck low, and the latched eFuse after 4 retries.

## 6. Unverified pins, ratings and assumptions

Pins:
- **TPS25982 exposed pads**: pad 25 = IN, pad 26 = GND inferred from the outline drawing geometry (the pin table says
  "Pad 1"/"Pad 2"). Must be confirmed before the footprint is drawn.
- **LT3751 QFN**: read from a mirror of rev D (analog.com refused); QFN numbering is not a rotation of the TSSOP
  (17 = RDCM, 18 = NC) — the pin table and the top-view drawing agree.
- **T1001 terminals** are defined by our symbol, not by any maker.
- Diode polarity of D1003–D1006 follows KiCad's convention (pad 1 = cathode band); maker datasheets not opened.
- BSC070N10LS5: KiCad's TDSON-8-1 footprint merges pins 5–8 and the tab into pad 5; our symbol pin 5 = drain.
- SN74LVC1G97: KiCad pin names IN1/IN0/IN2 = TI's B/A/C on pins 1/3/6 (checked against TI's pin table).

Ratings / data not confirmed: F1001 (453 series ratings, fast-acting), L1001 (XAL1010-102 Isat/Irms/DCR),
C1009/C1010 (polymer ESR, ripple, ordering code), all Murata ordering codes, D1003 (ES3D), D1004 (SMCJ45A VBR/VC and
steady-state power), D1005 (SMBJ12A), R1004 (no part), UX-F5B junction capacitance and repetitive peak current (not
stated), BSS138 off-state leakage at low VDS and 60 °C (not specified), LT3751 VOUT-comparator overdrive at 3–5 µs
pulses (only 2 µs given), LT3751 behaviour with RBG open and with UVLO/OVLO resistors open, TPS25982 operation below
TJ −15 °C (recommended range starts at −15 °C), ordering suffix ATMA1 of BSC070N10LS5, eFuse EN behaviour if
VTRANS_EN's driver is unpowered (pull-down present), DONE/FAULT open-collector outputs not back-powering the
unpowered LT3751 from the 3V3_MAIN pull-ups (abs max 24 V suggests no diode to VCC).

Assumptions [EST]: rectifier VF model; secondary winding ≤ 20 Ω; leakage inductance 1 % (75 nH); supply-path
resistance 17 mΩ; X7R 22 µF ≈ 13 µF at 8.4 V; 5V0_SYS 5.0 V ±2 %; pack ≈ 6.0 V unloaded when near empty;
efficiency 0.60–0.75 (design values).

[SIM] items: clamp and snubber values with the real transformer; LC-filter/charger interaction (filter output
impedance ≈ Q × Z0 ≈ 0.1 Ω against the converter's −V²/P ≈ −0.5 Ω input resistance: Middlebrook margin ≈ 5× [EST]);
eFuse ITIMER versus the LC step response at CHARGE restarts; child-mode regulation at 1:50 and ≈ 1,300 V (design §16
rank 6); FET current sharing at turn-off.

## 7. Departures from the design specification (and why)

| # | Design / contract | Captured | Why |
|---|---|---|---|
| D1 | FB top 10 × 4.02 MΩ 0.1 % HV thin film | **14 × 2.87 MΩ TNPV1210 0.1 % 25 ppm/K** (ratio 1,089.9 vs 1,090.4) | Vishay's high-voltage thin film (TNPV) stops at 3.01 MΩ (1210) / 2 MΩ (1206); no 4.02 MΩ 0.1 % thin-film part was found |
| D2 | OVLO1 155 k, OVLO2 87.5 k | **154 k, 87.6 k** | not E96/E192 values; thresholds move by −0.05 V / +0.005 V |
| D3 | one FB N-MOSFET | **two BSS138 in parallel (Q1003, Q1004)** | one FET failing open would otherwise put the child ceiling on every adult charge — an undetected failure to shock (the readback reads the gate drive, not the FET) |
| D4 | eFuse "latches off" | **4 automatic retries 92 ms apart, then latch-off** | a nuisance trip (e.g. input-filter ringing at a CHARGE restart) would otherwise stop all charging until firmware toggles CHG_SESSION, which F-3 does not ask for; a real short still ends latched off after ≈ 0.4 s |
| D5 | F1001 "15 A time-lag", drawn after the eFuse; LC filter after the eFuse | **0453015.MR fast-acting, upstream of the eFuse; L1001 before the eFuse** | the eFuse soft start removes inrush, so a fast fuse coordinates better (R-16); upstream it also covers an eFuse input-to-ground short; with L before the eFuse the eFuse sees only filtered current and no inductive kick at turn-off |
| D6 | VTRANS_GOOD > 5.0 V | **5.13 V rising / 4.93 V falling nominal** | the LT3751 UVLO1 band reaches 4.85 V and the comparator's own band is ±3 %: 5.0 V nominal would overlap UVLO1 |
| D7 | R1001 5.0 mΩ, 2 W | **WSK2512, 1 W** | the datasheet formula gives 0.68 W worst case; a 4-terminal 2512 is the stock Kelvin footprint. Raise if the reviewer wants the design's margin |
| D8 | bulk 4 × 47 µF X7R | **4 × 22 µF 25 V X7R** + 2 × 330 µF polymer | better DC-bias margin at 8.4 V; the polymers carry the ripple |
| D9 | "Primary clamp RCD/TVS at ≈ 75 V" | diode + SMCJ45A to VTRANS (≈ 75 V above VTRANS at 23 A) + RC snubber across the primary | datasheet recommends an RC snubber; the TVS keeps the drain ≈ 90 V |
| D10 | design net name `VTRANS_GOOD` | local nets `VTG_SNS`, `VTG_CMP`, `VTG_REF`, `VTG_DLY` | the net-class pattern `*VTRANS*` would put any net containing "VTRANS" in class PWR_HI (3 mm tracks) |
| D11 | — | added: DONE/FAULT 10 µs RC filters, CHARGE pull-down, FB filter capacitor, UVLO/OVLO pin capacitors, gate resistors and pull-downs, eFuse input TVS, four test points (§15) | datasheet recommendations and fail-safe defaults |

## 8. Contract issues (proposed changes)

- **C1 — Primary-side trip band (blocker-class for review).** With the real rectifier drops (≈ 19–48 V, not ≈ 5 V)
  and the datasheet's comparator overdrive, RBG 931 Ω gives a true trip of **1,988 – 2,197 V** (2,284 V with maximum
  overdrive). The low edge overlaps the adult window top (2,008.6 V) by 21 V; the high edge reaches the 2,200 V
  rating. No RBG value fits both: the band's width (≈ 10–12 %) exceeds 2,200/2,008.6 = 1.095. **Captured as the
  contract says (931 Ω).** Proposal: treat the primary trip as a last-resort layer and set it so it can never stop a
  normal charge — **RBG 909 Ω** (band 2,037 – 2,250 V, 2,339 V with max overdrive, all below the 2,420 V test rating),
  state in §B4.4 that the OVP comparator is the only layer below 2,200 V (as R-7 already said), update F-3 item 6, and
  ask ADI for the comparator overdrive at 3–5 µs. Also specify the secondary winding resistance in §B4.5.
- **C2 — Transformer inductance tolerance versus the LT3751 sensing time.** LPRI ≥ 3 µs × VOUT/(IPK × N) needs
  6.67 µH at 2,200 V and 6.92 µH at 2,284 V against a minimum of 6.75 µH. Proposal: §B4.5 Lpri 7.5 µH +10 %/−5 %
  (≥ 7.1 µH) or 8.2 µH ±10 %.
- **C3 — UVLO2 (71.5 kΩ) band 4.66–4.94 V versus 5V0_SYS.** The top overlaps 5V0_SYS at −2 % (4.90 V); the bottom is
  below the 4.75 V minimum VCC (R-20). LT3751 tolerance (±0.14 V) cannot fit 4.75–4.90 V. Captured as contracted.
  Proposal: WP-A sets 5V0_SYS to ≥ 5.05 V minimum (e.g. 5.15 V nominal — all 5V0_SYS loads tolerate 5.5 V [check
  per part]) and keeps 71.5 kΩ.
- **C4 — FB string part does not exist** (D1). Update contract §8 to 14 × 2.87 MΩ TNPV1210 0.1 % (or name another
  maker's 4.02 MΩ 0.1 % part).
- **C5 — Non-standard values** OVLO1 155 k → 154 k, OVLO2 87.5 k → 87.6 k (D2).
- **C6 — TPS25982 cold rating and coordination.** Recommended TJ starts at **−15 °C**; D-44 requires full-speed
  charging at −20 °C. Ask TI, or choose a −40 °C-rated eFuse/hot-swap controller. Also: the eFuse lets up to
  2.1 × ILIM ≈ 30 A flow for up to 0.48 ms before tripping — equal to the pack protector's OC threshold "≥ 30 A with
  millisecond delay"; WP-A should set OC ≥ 35 A or ≥ 1 ms. F1001 versus the pack protector for an eFuse-input short
  is not coordinated (the protector will usually act first: residual "dark device" like fault 40).
- **C7 — Firmware (F-3) additions.** (a) The charger can stop **silently**: if VTRANS sags or the eFuse trips, my
  VTRANS-good gate drops CHARGE before the LT3751's UVLO1, so neither DONE nor FAULT goes low. Add: "if the
  capacitor voltage does not rise for ≥ 200 ms with CHG_RUN high, lower CHG_SESSION and CHG_RUN for ≥ 2 ms and
  restart" (this also clears the eFuse latch). (b) F-3 item 1 "≥ 5 ms": the hardware now waits for VTRANS-good, which
  takes up to ≈ 9 ms after VTRANS_EN (soft start 1.7–6.4 ms to 5.3 V + delay 1.3–2.3 ms); firmware timeouts must
  allow ≥ 15 ms before expecting voltage to rise. (c) DONE low in adult mode means the hardware trip fired before the
  firmware target — report it. (d) There is no readback of VTRANS or VTRANS-good; consider a contract net
  `VTRANS_GOOD_RB_N` (open drain, 10 → 04) in a later issue.
- **C8 — Transformer RMS current.** §B4.5 says 11.4 A RMS; at a 5.5 V pack with the maximum current limit it is
  **12.4 A**. Update the requirement.
- **C9 — `HV_CAP_P` vs `HV_RECT`.** No change needed, but note for WP-F: the capacitor's charge current arrives
  through R1004 (10 Ω): the bleeder/sense strings on sheet 11 see HV_CAP_P directly.

## 9. Things a reviewer should check first (my top five doubts)

1. **The primary-side trip band (§3.6, C1)** — my rectifier-drop model, the meaning of the "VOUT comparator
   overdrive" spec at 3–5 µs pulses, and whether RBG should move to 909 Ω.
2. **TPS25982**: the −15 °C recommended junction minimum against D-44's −20 °C charging, the pad 25/26 = IN/GND
   pairing, circuit-breaker versus active-limiter choice, ITIMER blanking against the LC filter step, and the
   coordination margin with the pack protector (C6).
3. **The primary clamp margin**: about 90 V on a 100 V switch depends on SMCJ45A clamping figures I could not open,
   the leakage inductance (1 % assumed) and diode forward recovery — needs simulation with the real transformer.
4. **VTRANS_GOOD and UVLO2 margins**: VTRANS-good falling top 5.07 V vs ≈ 5.33 V loaded VTRANS at a cold pack
   (≈ 0.26 V margin before ripple), and the UVLO2 band against 5V0_SYS (C3). Either could stop charging in the cold.
5. **The rectifiers and R1004**: UX-F5B trr (150 ns max) exceeds the LT3751's < 100 ns recommendation and its
   capacitance is unstated — charge time and efficiency may be worse than the 0.60–0.75 assumed; and no HV fusible
   resistor rated ≥ 3 kV open-circuit was found.

## 10. Not done

- Footprints to be made (marked `footprint_todo`): TPS25982 RGE0024M (two exposed pads), T1001 (made to order),
  UX-F5B high-voltage axial land pattern (creepage across ≈ 2.9 kV), R1004 (part not chosen).
- Maker datasheets not opened for the passives, protection diodes, fuse, inductor and polymer capacitors (§2).
- No simulation of anything on this sheet.
- No layout; creepage figures are the placeholder rule of §B12.

## 11. Totals

- **93 parts**: 6 ICs (U1001–U1006), 4 transistors (Q1001–Q1004), 1 transformer, 6 diodes (D1001–D1006), 1 fuse,
  1 inductor, 43 resistors (R1001–R1043), 27 capacitors (C1001–C1027), 4 test points.
- **61 nets** on the sheet: 5 rails (`GND`, `5V0_SYS`, `VBAT_SYS`, `HV_RTN`, local rail `VTRANS`), 7 inter-sheet nets
  (`VTRANS_EN`, `CHARGE_EN`, `CHG_DONE_N`, `CHG_FAULT_N`, `MODE_CHILD_HW`, `MODE_HW_RB_N`, `HV_CAP_P`), 49 local nets
  (16 of them high voltage: `HV_SEC`, `HV_D_MID`, `HV_RECT`, `HV_FB_1`…`HV_FB_13`; plus the global `HV_CAP_P`).
  245 pin connections; netlist round trip matches exactly.
- No inter-sheet net was renamed, added or deleted.

---

## Revision 0.3

27 November 2026, against `docs/HARDWARE_DESIGN.md` v0.3, `contract.md` issue 3 and the change order
`rev3-changes.md` section WP-E (E-1…E-4). **NOT FOR CONSTRUCTION — unreviewed design.** Simulated figures are marked
[SIM] and come from hand-built models in `sim/rev3-wpe/` (new this revision) and `sim/charger-storage/` (CS); nothing
has been built or measured, and nothing here is an instruction to build, power or test anything.

### R3.1 In plain language

- **One resistor changed (R1019, 931 Ω → 876 Ω).** It sets the charger chip's own built-in voltage stop. That stop
  cannot be made accurate enough to sit between a normal charge (at most 2,008.6 V) and the capacitor's 2,200 V
  rating, and at the old value it could sometimes stop a normal adult charge early — a failure to shock. It is now a
  **last-ditch stop above the normal range**: somewhere between 2,116 and 2,316 V (2,409 V in the very worst case).
  Two other independent limits (the firmware's at 2,070 V and the latching hardware comparator at 2,073–2,142 V) act
  first; this one only matters if both have failed, and it then relies on the capacitor's new surge rating
  (≥ 2,420 V for ≥ 1 s). I re-did the arithmetic from the datasheet and got the same band as the simulation.
- **The made-to-order transformer's requirement is tighter**: it must now be at least 90 % efficient, its inductance
  may vary by +10 %/−5 % instead of ±10 %, and it must carry 12.4 A RMS.
- **Charge time, honestly:** about 4.2 s normally, about 5–6 s in the cold worst case *if* the transformer meets its
  90 % requirement — and possibly about 7.1 s (just over the 7 s target) in one cold corner that depends on a detail
  of the charger chip the datasheet does not explain. My earlier 7.4–8.0 s was too pessimistic: it guessed the
  losses of everything at 35–40 %; the simulation shows the circuit itself loses about 13 %.
- **One new problem for the design authority (P4 below):** the last-ditch stop ends one charge but does not stop the
  firmware from starting another. In the two-failure case it protects against, the firmware's own "charger seems
  stuck, restart it" rule (FW-18) would keep refilling the capacitor to the last-ditch level, for much longer than
  the 1 s the capacitor's surge rating covers. A firmware rule closes it.
- The four items left open last time: C7 is closed (it became firmware rule FW-18), C3, C4 and C6 stay open, each
  with what would settle it.

### R3.2 Changes applied to the sheet (designators)

| Change order | Designator | Before → after | Where |
|---|---|---|---|
| E-1 | **R1019** (RBG) | 931 Ω → **876 Ω 0.1 %**, `TNPW0603876RBEEA` (TNPW ordering scheme, not checked against the maker's page: `Verify` field) | spec part R1019 |
| E-2 | **T1001** | value "1:50 7.5uH +10/-5% (made to order)"; description: Lpri 7.5 µH **+10 %/−5 %**, **efficiency ≥ 90 % at 20 A peak, 30–45 kHz**, **12.4 A RMS**, **secondary winding resistance stated by the maker** (design assumes ≤ 20 Ω), turns ±1 % marked load-bearing; `Verify` records P2 and P3 | spec part T1001; library symbol `T_FLYBACK_1to50` value and description |
| E-3 | R1001 | kept 5.0 mΩ; `DocRef` records why 4.7 mΩ was not taken | spec part R1001 |
| E-4 | sheet notes | controller box text replaced (876 Ω band, last-resort layer, D-65); header comment now "≈ 2,000 V normal, up to 2,409 V last resort"; clamp note (reflected 46.7/48.5 V); rectifier note; FB string note (C4) | spec `ctrl`, `power`, `hv_out`, `fb` notes and `comments` |
| — (open items) | R1014, U1002 | `description`/`Verify` now say "OPEN (WP-E C3 / C6, O-16)" | spec |

No net was renamed, added or removed; part count stays 93; contract net names and levels unchanged.

### R3.3 Arithmetic: the primary-side trip with RBG 876 Ω [CALC; checked in `sim/rev3-wpe/l3_trip_rev3.cir`]

LT3751 rev D: Vout + V_drops = 0.98 V × N × RVOUT/RBG (sensed level); comparator 0.955 / 0.98 / 1.005 V over
temperature; overdrive 20 mV typ / 40 mV max for a 2 µs pulse. RVOUT/RBG = 40,200/876 = 45.890.

| Quantity | Formula | Result |
|---|---|---|
| Sensed, nominal | 0.98 × 50 × 45.890 | **2,248.6 V** |
| Sensed, low | 0.955 × 49.5 × 45.890 × 0.998 − 0.84 | 2,164.2 V |
| Sensed, high | 1.005 × 50.5 × 45.890 × 1.002 + 0.84 | 2,334.6 V |
| Sensed, high + 40 mV overdrive | 1.045 × 50.5 × 45.890 × 1.002 + 0.84 | 2,427.4 V |
| **True capacitor trip** (minus drops 48.3 / 33.5 / 18.7 V) | | **2,115.9 / ≈ 2,215 / 2,315.9 V; 2,408.7 V with max overdrive** |
| Monte Carlo, 200,000 uniform samples [SIM] | | 2,120–2,311 V; 2,396 V with overdrive |

This matches the change order and CS Q4 (2,116–2,316 V, 2,409 V). Checks against the design:
- **Never stops a normal charge:** low edge 2,115.9 − 2,008.6 = **107 V** above the window top (change order: ≥ 107 V). ✔
- **Above the rated voltage:** the low edge is below 2,200 V for some units and the **nominal ≈ 2,215 V is above it** —
  as intended for a last resort; the comparator (≤ 2,142 V) and firmware limit (≤ 2,098 V) sit below 2,200 V. ✔ (design text accurate)
- **Inside the required surge rating** (`docs/requirements/storage-capacitor.md`: ≥ 2,420 V for ≥ 1 s, ≥ 100 events):
  2,420 − 2,315.9 = **104 V** without overdrive, **11 V** at the very top with maximum overdrive. ✔ but thin at the top,
  and only for an event that ends within 1 s — see P4.
- Side effects checked: rectifier reverse voltage 2,408.7 + 50 × 9.19 = 2,868 V per UX-F5B (8 kV, 2.8×); FB string
  172 V per element (1,000 V part); R1004's ≥ 3 kV open-element requirement still covers it.
- **Inductance sensing rule** (datasheet: LPRI = 3 µs × VOUT/(IPK × N) "guarantees" the comparator sees the flyback;
  much higher VOUT "could result in a runaway condition"), lowest IPK 100 mV/5.05 mΩ = 19.8 A: needs **7.07 µH** at the
  2,335 V sensed top and **7.35 µH** at 2,427 V. The v0.3 minimum 7.125 µH gives a simulated flyback of **3.04 µs** at
  2,316 V true and **2.93 µs** at 2,409 V [SIM] (v0.2's 6.75 µH: 2.88 / 2.78 µs). See P2.
- **Clamp:** reflected voltage at the trip top (VOUT + drops)/N = 46.7 V (48.5 V with overdrive), was 45.7 V; the
  SMCJ45A standoff is 45 V, minimum breakdown 50.0 V [UNVERIFIED], ≈ 47.8 V cold [EST]. Simulated clamp energy at
  2,409 V with the cold-minimum TVS: 37.5 µJ/cycle against 21 µJ at 2,200 V with a nominal TVS; drain peak ≤ 76 V;
  delivered energy down 1 % [SIM]. Not a problem, recorded as P6.

### R3.4 Charge time, reconciled

| Source | What it assumed | To 1,950 V, worst corner |
|---|---|---|
| WP-E v0.2 §3.7 (mine) | lumped efficiency 0.60–0.65 for **everything** (switch, diodes, transformer), 5.5 V pack less 0.17 V path drop, 19.8 A peak, 105 µF; no simulation | **7.41–8.03 s** |
| CS Q3 [SIM] | per-cycle circuit simulation: switch, sense, diodes, snubber, clamp, path drop; **no transformer core or AC winding loss**; L −10 %; 6.66 MΩ standing load; no limit from the LT3751 clock | **5.29 s** (circuit efficiency 0.87) |
| This revision [SIM, `charger_rev3.cir`] | CS method plus a **transformer efficiency factor**, L **+10 %/−5 %**, standing load **2.80 MΩ** (S-12), and a pessimistic [EST] bound for the LT3751 one-shot clock | see below |

| Corner (5.5 V pack unless stated, 100 mV sense, R +1 %, hot switch, slow diodes, C +5 %) | to 1,150 V | to 1,950 V | to 2,008.6 V |
|---|---|---|---|
| Nominal 7.2 V, 25 °C, transformer 90 % | 1.71 s | **4.18 s** | 4.41 s |
| Typical cold 5.8 V, 90 % | 2.00 s | **5.01 s** | 5.28 s |
| Worst, L −5 %, no transformer loss (compare CS 5.29 s) | 2.11 s | 5.34 s | 5.63 s |
| **Worst, L −5 %, transformer 90 %** | 2.35 s | **5.94 s** | 6.27 s |
| Worst, L +10 %, 90 %, clock 38 µs (typical) | 2.42 s | 6.03 s | 6.36 s |
| Worst, L −5 %, transformer 75.6 % | 2.80 s | **7.10 s** | 7.50 s |
| Worst, L +10 %, 90 %, clock 32 µs (datasheet minimum), [EST] bound | 2.68 s | **7.08 s** | 7.47 s |
| Cold, highest peak current, L +10 %, 90 %, clock 32 µs, [EST] bound | 2.58 s | 7.14 s | 7.54 s |

**Honest range:** **≈ 4.2 s** (nominal) to **≈ 6.0 s** (cold worst corner) **if the transformer meets ≥ 90 %** and the
LT3751's one-shot clock does not shorten cycles; **up to ≈ 7.1 s** — just missing D-29's 7 s — if the transformer
reaches only ≈ 76 %, or if the clock limits long cycles at a cold pack the way my pessimistic bound assumes (P3).
Add ≈ 0.3–0.4 s to reach the top of the at-plan window. Both earlier numbers were "right for what they assumed":
mine over-counted the circuit losses, CS left out the transformer and the clock. Child (1,150 V): 1.7–2.8 s.

### R3.5 Open items from §8, re-examined against v0.3

| Item | v0.3 status | Result |
|---|---|---|
| **C3** UVLO2 band (4.66–4.94 V) vs `5V0_SYS` | v0.3 unchanged (71.5 kΩ, contract §8); §B1.6 now states `5V0_SYS` ≥ 4.9 V, and the datasheet's VCC minimum is 4.75 V (rev D EC table, read) | **Open.** The band (±0.14 V from the pin's ±30 mV threshold and ±3 % current) is wider than the 4.75–4.90 V gap, so no resistor on this sheet fits. Settled by either WP-A raising the `5V0_SYS` minimum to ≥ 5.0 V (TPS62130 set-point) **and** ADI confirming correct behaviour for 4.66 V ≤ VCC < 4.75 V, or the design authority accepting a cold-charging stop below 4.94 V. Marked on R1014. |
| **C4** FB string part (10 × 4.02 MΩ 0.1 % thin film is not made) | contract issue 3 §8 and design §B4.3 still say 10 × 4.02 MΩ | **Open (documentation only).** The sheet keeps 14 × 2.87 MΩ TNPV1210 (ratio 1,089.9). Settled by the contract/design adopting it, or naming a real 4.02 MΩ 0.1 % part. At the new trip top each element sees 172 V of its 1,000 V. |
| **C6** TPS25982 recommended only from TJ −15 °C | SLVSEI3D (May 2026) re-read: recommended TJ −15 to 125 °C; D-44 requires charging at −20 °C. The coordination half is closed by A-4 (pack OC ≥ 35 A or ≥ 1 ms, to be captured on 01) | **Open (cold rating).** Settled by a TI statement covering −20 °C, or by choosing a −40 °C-rated eFuse/hot-swap controller (the WP-A TPS25947 class is a candidate to check). Marked on U1002. |
| **C7** silent charger stop; firmware rules | (a) and (b) adopted as FW-18 / F-3 item 7 | **Closed** for (a), (b). (c) "`CHG_DONE_N` low in adult mode" is now more important and is restated as **P4**. (d) a `VTRANS_GOOD` readback net remains a proposal for a later contract issue (not drawn; no net added). |

### R3.6 Problems with the change order (for the design authority)

- **P1 — E-2 wording.** "7 s is missed only below ≈ 76 % overall" should read "below ≈ 76 % **transformer**
  efficiency (≈ 0.66 overall)", as §B4.2 and CS Q3 say. Confirmed by simulation: 75.6 % → 7.10 s.
- **P2 — §B4.5's reason for −5 % is computed for the old trip.** "Needs ≥ 6.92 µH at 2,284 V" is the 931 Ω band. With
  876 Ω the datasheet rule needs 7.07 µH at the no-overdrive top and 7.35 µH at the overdrive top; 7.125 µH meets the
  first by 0.7 % and misses the second by 3 % (flyback 2.93 µs, still longer than the 2 µs at which the overdrive is
  specified). **Captured as ordered (+10 %/−5 %).** Options: accept; tighten the lower limit to ≈ −2 % (hard to make);
  or raise the nominal (≈ 7.8 µH +10/−5 %), which worsens P3.
- **P3 — the LT3751 upper inductance rule was not checked by anyone.** Datasheet: LPRI < 38 µs / (IPK (1/VTRANS +
  N/VOUT)), or less than the expected output power results; the clock is 32–44 µs. At a 5.33 V cold VTRANS and 2,000 V
  this allows 6.57–7.80 µH (22.9 A) / 7.10–8.43 µH (21.2 A): the 7.5 µH nominal already exceeds it at the minimum clock,
  and the CS model does not include the clock. The datasheet does not say how the clock limits the cycle; my bound gives
  ≈ 7.1 s (R3.4). Settled by ADI applications engineering, or by running ADI's (encrypted, LTspice-only) LT3751 model.
  Not a safety issue (slower charge only), but it decides whether D-29 is met in the cold.
- **P4 — the last-resort stop can be held for longer than the surge rating covers.** In charge mode the trip sets
  DONE and ends *one* charge; nothing in hardware prevents the next. In the case L3 exists for (firmware limit and
  OVP comparator both failed — e.g. a wrong main reading), the firmware still regulates: F-3's 3 V restart, a
  VTRANS-good toggle, and especially **FW-18** ("no rise for ≥ 200 ms → drop and restart") would refill the capacitor
  to 2,116–2,409 V every few hundred milliseconds for as long as it holds, against a surge rating of ≥ 1 s per event.
  Proposal (firmware, not drawn): **in adult mode, `CHG_DONE_N` low means the last-resort trip fired — lower
  `CHG_SESSION`, do not restart, release the hold (dump), record a fault, "not ready"**; FW-18 must check
  `CHG_DONE_N` first. This uses a signal independent of the voltage reading. Alternatively state a cumulative
  duration in the capacitor's surge requirement.
- **P5 — nominal last-resort trip above the continuous rating.** ≈ 2,215 V nominal > 2,200 V. Consistent with D-65
  and §B4.4 ("last resort"), but §B4.6's wording "stops a charge at 2,116–2,316 V" should not be read as "below the
  rating". No change.
- **P6 — clamp margin at the trip top.** Reflected 46.7–48.5 V exceeds the SMCJ45A's 45 V standoff; simulated extra
  clamp loss ≤ 16 µJ/cycle, ≈ 0.7 W (benign) with the TVS figures from memory. D1004 unchanged; SMCJ datasheet to be
  read.
- **P7 — contract §8 still lists the FB string as 10 × 4.02 MΩ** (C4).

### R3.7 Datasheets consulted this revision

| Part | Document | Status |
|---|---|---|
| LT3751 | "LT3751 High Voltage Capacitor Charger Controller with Regulation", rev D (12/17, "3751fd"), copy saved earlier from the distributor mirror (analog.com refuses automated access) | **opened**: EC table (VOUT comparator, overdrive, current limit, one-shot clock, VCC range), Pin Functions RBG equations, Transformer Design (LPRI rules), RBG selection |
| TPS25982 | TI SLVSEI3D (Oct 2018, revised May 2026) | **opened**: recommended operating conditions (TJ −15…125 °C) |
| SMCJ45A | Littelfuse SMCJ series | **not opened** (figures from memory, UNVERIFIED) |
| UX-F5B, TNPV1210, BSS138, others | as §2 | not re-opened (unchanged parts) |
| TNPW0603 876 Ω | Vishay TNPW (document 28758) | **not opened**: ordering code per the series scheme |

### R3.8 Build and checks

`bash tools/build.sh`: **BUILD OK** (first run). `python3 tools/xcheck.py`: runs; sheet 10's inter-sheet nets all
reach their far sheets; the only single-sheet entry for this sheet is the local rail `VTRANS` (expected). The
whole-design PDFs were regenerated by the build but are **not committed** from this worktree (they contain every
sheet and would conflict with the seven parallel packages); regenerate at integration.

### R3.9 Still needs simulation, data or measurement

1. Transformer core + AC winding loss and secondary winding resistance (maker data) — decides the charge time and the
   secondary-drop part of the trip band.
2. LT3751 one-shot-clock behaviour on long cycles (P3) and VOUT-comparator overdrive for 2.9–3.3 µs pulses (ADI).
3. SMCJ45A breakdown and clamping figures, cold (datasheet).
4. A real LT3751 model run of the trip with the drawn values (the trip band here is arithmetic plus Monte Carlo).
5. Firmware behaviour after an unexpected `CHG_DONE_N` (P4) — a firmware/simulator test, once the rule exists.

## Revision 0.4

4–5 December 2026, against `docs/HARDWARE_DESIGN.md` v0.4, `contract.md` issue 4, `system-figures.toml` issue 1 and
the change order `rev4-changes.md` section WP-E (E-1…E-11). **NOT FOR CONSTRUCTION — unreviewed design.** Written
with AI assistance. Simulated figures [SIM] come from hand-built models in `sim/rev4-wpe/` (results in
`sim/rev4-wpe/out/summary.txt`); calculated figures [CALC] from `sim/rev4-wpe/bands_wpe.py`
(`out/bands_wpe.txt`). Nothing has been built or measured, nothing here is an instruction to build, power or test
anything, and nothing in this project is safe or ready for use on a person or animal.

### R4.1 In plain language

- **The charger now stops itself.** Until now the charger chip simply ran until something else stopped it, and in
  revision 0.3 nothing reliable did, so the device would not have delivered an adult shock. The sheet now has its
  own small measuring circuit: the existing high-voltage resistor chain, a precision 2.5 V reference and two
  precision comparators. One switches the charger off when the capacitor reaches **1,955.8–1,990.9 V** (adult), the
  other at **1,138.5–1,165.5 V** (child) when the mode switch's second contact says "child" [CALC, confirmed by
  SIM-E1: 1,956.1–1,990.8 V and 1,138.7–1,165.4 V at the corners]. These bands are slightly narrower than the
  ones in `system-figures.toml`, so every margin in the band stack is unchanged or a little better.
- **What happens after the stop.** The capacitor then leaks down slowly (about 7–10 V per second). After about a
  quarter to two-fifths of a second it is 2.6 V lower and the comparator lets the charger run again for a few
  milliseconds, topping it back up — but only if the firmware is still allowing charging. The firmware is to stop
  allowing it as soon as it sees the stop (FW-3), so in normal use nothing restarts. Nothing else needs resetting.
- **A daily self-test can check both stopping points at low voltage** (about 351 V and 205 V) by switching a
  resistor into the chain. Two things in the change order would have spoiled that test and are corrected (below).
- **The charger's electronic fuse is replaced** by a part rated down to −40 °C (TPS259850), as ordered. I confirmed
  the part and its temperature rating on TI's own datasheet. Its settings are worked out from that datasheet and
  checked in a simulation, which found one problem (the charger could start before the fuse had finished its gentle
  start); one connection fixes it.
- **Charge time.** If the charger chip behaves as its datasheet describes for this mode, a full adult charge takes
  at most **6.2 s** in the worst cold corner [SIM]. If the chip's "refresh clock" also interrupted charging (the
  datasheet describes it only for the other mode, so I think it does not), the worst cold corner would be
  **7.4 s**, just over the 7 s target. Only the chip maker can settle this.
- **No single failure found that lets a child charge reach the adult level *and* be delivered.** Several single
  failures on this sheet do let a child charge rise to the adult point, but the separate child delivery gate on
  sheets 08/09, the firmware's child limit in both controllers and the stop-miss check each block delivery on
  their own (table R4.6).

### R4.2 Changes applied to the sheet

| Item | Designators | What was done | Status |
|---|---|---|---|
| E-1 | U1001 pin 8, ~~C1024~~ | FB tied to GND; C1024 deleted | done |
| E-2 | R1027–R1040, R1041, **R1044**, **C1028**, **R1045**, Q1003, Q1004 | string kept; tap renamed `CHG_VS`; bottom leg 2 × 102 kΩ 0.1 % 25 ppm/K (TNPW0603102KBEEA); 10 nF C0G tap filter; 237 kΩ test resistor `CHG_VSB`–GND shorted by Q1003 ∥ Q1004 (gates `CHG_TG`) | done |
| E-3 | **U1007**, **C1029**, **C1030** | REF3425IDBVR on 5V0_SYS, EN to IN, `VREF_C` (new local rail in `[nets] power`), 100 nF in, 4.7 µF out | done |
| E-4 | **U1008**, **U1009**, **R1048–R1052**, **R1054**, **R1055**, **C1031**, **C1032** | adult and child TLV9031 with the ordered values | done |
| E-5 | U1004 (output → `CHG_G1`), **R1057**, **U1010**, **R1056**, **U1011**, **C1033**, **C1034** | '97 as selector, '11 AND into CHARGE | done, plus **R1061 100 Ω / C1040 1 nF** on CHARGE (departure D4) |
| E-6 | **U1012**, **C1035** | SN74LVC2G07 readbacks `CHG_STOP_A_N`, `CHG_STOP_C_N` | done |
| E-7 | U1005, R1043, U1006 | `FB_GATE` → `MODE_ADULT_I`; readback meaning "child stop selected" | done |
| E-8 | **U1013**, **R1046**, **R1047**, **C1036** | test-ratio inverter and defaults | done with **SN74LV1T04** instead of SN74LVC1G04 (departure D1) |
| E-9 | U1002 → **TPS259850RQPR**; R1002, R1003, C1003, C1004 re-valued; ~~C1027~~ deleted; **R1053**, **R1058–R1060**, **C1037–C1039** new; D1005 SMBJ12A kept (checked); new symbol `aed_charger:TPS259850_RQP` (old TPS25982 symbol removed) | drawn from SLVSGG3A | done, plus **PG → `VTG_DLY`** (departure D2) |
| E-10 | T1001 requirement | charge time with the clock modelled: SIM-E2 (R4.8). The T1001 `Verify` field and §B4.5 text are the integrator's (design document) | done (simulation); text change for §B4.5 proposed below |
| E-11 | group notes | group `fb` replaced by group `stop`; controller box states the primary trip as last resort and the new meaning of `CHG_DONE_N` | done |

Part count 93 → 129. Refs used: U1007–U1013, R1044–R1061 (R1053 used for the eFuse IREF resistor, R1058–R1061 new),
C1028–C1040. New nets on the sheet: `CHG_VS`, `CHG_VSB`, `CHG_TG`, `VREF_C`, `THA`, `THC`, `SA_OK`, `SC_OK`,
`STOP_SEL_OK`, `CHG_G1`, `LT_CHG_D`, `MODE_ADULT_I`, `EF_VDD`, `EF_SWEN`, `EF_IREF`; inter-sheet `CHG_STOP_A_N`,
`CHG_STOP_C_N`, `CHG_TEST`. Removed: `CHG_FB`, `FB_GATE`, `EF_RETRY`. Standing load: the bottom leg change moves
the string from 40.217 to 40.231 MΩ (−0.00001 µS); `sim/rev4/standing.py` on this worktree: 3.079 MΩ board
(sheet 13 not yet changed here), so the contract maximum is unaffected.

### R4.3 FB tied to ground: what the LT3751 datasheet says (brief item 1)

Source: LT3751 rev D ("3751fd", 12/17), the copy read from a distributor mirror (analog.com refuses automated access).

- **p.8, Pin Functions, FB:** "FB pin should not float. Tie FB pin to either a resistor divider or ground."
- **p.15, Selecting Operating Mode:** "Tie the FB pin to GND to operate the LT3751 as a capacitor charger. In this
  mode, the LT3751 charges the output at peak primary current in boundary mode operation. … Power delivery is
  halted once the output reaches the desired output voltage set by the RVOUT and RBG pins."
- **p.10, Figure 1:** FB below 1.16 V = charge mode; the EC table's current limit 100–112 mV is specified "FB Pin =
  0V".
- **DONE (p.8):** "When the target output voltage (charge mode) is reached or the FAULT pin goes low, a transistor
  turns on." With FB at ground the VOUT comparator (the last-resort trip, 2,116–2,316 V) and DONE are exactly the
  charge-mode behaviour; the sheet's own stop acts through CHARGE, not DONE, so `CHG_DONE_N` now only reports the
  chip stopping itself (contract issue 4).
- **Start-up (p.11):** start-up protection is a charge-mode feature ("Toggling the CHARGE pin always generates a
  start-up one-shot …"); nothing about it depends on FB. So every restart after a hardware stop is a normal start.
- **The refresh clock (p.14):** "When the LT3751 enters regulation, the internal circuitry deactivates switching when
  the internal one-shot clock is high." With FB grounded the part never enters regulation (R4.8).
- Side effects found: none on DONE, on the VOUT comparator or on start-up. One related item was found: the
  CHARGE pin's "turn-on ramp rates should be between 10ns to 10ms" (p.8); a logic gate edge is ≈ 2 ns, so the new
  AND gate now drives CHARGE through 100 Ω / 1 nF (rise ≈ 0.2 µs) (departure D4). This was equally true of the
  drawing since revision 0.2.

### R4.4 The stop bands from the parts as drawn (brief item 2)

[CALC `bands_wpe.py`; worst-case linear sums; −20…+60 °C ambient, parts to +70 °C, |ΔT| ≤ 45 K from 25 °C; over life]

| Term | Adult | Child | Source |
|---|---|---|---|
| Ratio | 1 + 40.18 MΩ / 51.0 kΩ = 788.843 | same | drawn values |
| Threshold while charging (output high, 5.0 V) | 2.50167 V | 1.46020 V (2.5 × 6.98/11.97 with R1054) | drawn values |
| Threshold after the stop | 2.49833 V | 1.45683 V | |
| Hysteresis, true volts | 2.63 V | 2.65 V | |
| Divider: initial 0.20 + TCR 0.225 + life 0.20 [EST] + VCR/self-heat 0.004 [EST] | ±0.629 % | ±0.629 % | TNPV/TNPW 0.1 %, 25 ppm/K |
| Reference: 0.05 + 0.099 (6 ppm/K over the whole −40…125 °C box) + life 0.010 [EST] + hysteresis 0.003 + load/line 0.001 | ±0.163 % | ±0.163 % | SBAS804G §6.5 |
| Child divider R1048/R1049 (0.1 %, 25 ppm/K, life 0.05 % each [EST]) × (1 − 0.583) | — | ±0.219 % | |
| Comparator offset ±2 mV (SNOSDA3H §5.7, −40…125 °C) | ±0.080 % | ±0.137 % | |
| Bias current into the 50.9 kΩ tap: 5 pA typ, no maximum given; 1 nA assumed [EST] | ±0.002 % | ±0.004 % | |
| 5V0_SYS 4.9–5.1 V on the hysteresis lift | ±0.003 % | ±0.005 % | |
| One test FET conducting hot (9 Ω in the bottom leg) | −0.018 % | −0.018 % | BSS138 ≤ 6 Ω at 4.5 V, ×1.5 hot [EST] |
| Tap filter lag at the real charge rate (150–350 V/s adult, 254–593 V/s child; SIM-E2 gives 173–304 / 292–477 V/s) × 0.48–0.53 ms | +0.07…+0.19 V | +0.12…+0.32 V | C1028 ±5 % |
| One switching cycle after CHARGE falls (2.16 mJ max into 95 µF) | ≤ 0.012 V | ≤ 0.020 V | |
| **Stop band** | **1,955.8–1,990.9 V** (nominal 1,973.4) | **1,138.5–1,165.5 V** (nominal 1,151.9) | |
| system-figures.toml issue 1 | 1,954.9–1,993.5 (1,973.4) | 1,136.4–1,167.7 (1,151.3) | |
| SIM-E1 at the corners (transient, sheet as drawn) | 1,956.06 / 1,973.42 / 1,990.79 V | 1,138.66 / 1,152.00 / 1,165.37 V | `out/summary.txt` |

The differences from `system-figures.toml`: the reference term is smaller (0.163 % against 0.21 %, which counted
the long-term drift twice), the overshoot is 0.2–0.3 V, not 1.5 V (the figure assumed a 100 nF tap capacitor; the
drawing has 10 nF), and the child nominal is 0.6 V higher because its hysteresis lift is 2.4 mV, not the adult's
1.7 mV. **Every band edge moves inwards** (adult top −2.6 V, child top −2.2 V), so the 28 V child firmware margin
becomes 30.5 V and nothing in `sim/rev4/out/bands.txt` gets worse; the at-plan windows may stay as they are.
Simulated overshoot after the stop: 0.005–0.011 V in every corner (the lag is part of the stop point).

**The test stops** (`CHG_TEST` high): the ratio becomes 1 + 40.18 M/(51.0 k + 237 k) = 140.51, which scales the
stops by **1/5.614**, not 1/5.647 (5.647 is the bottom-leg ratio, not the divider ratio). Test stops: adult
**351.5 V** nominal (347.8–355.3 V, +1.8…+2.9 V of tap lag at 667–971 V/s → 349.6–358.2 V), child **205.2 V**
(202.4–207.9 V, +2.4…+3.6 V → 204.8–211.5 V) [CALC; SIM-E1 nominal: see R4.5]. The test FETs' off-state leakage,
which flows in parallel with R1045, raises both test stops: about +1 % per 0.1 µA (adult) and +1.6 % per 0.1 µA
(child). The BSS138's leakage at 2 V and 25–70 °C is not specified (0.5 µA is the 50 V, 25 °C limit): problem P3.

### R4.5 No chatter, no early stop, and what happens after the stop (brief item 3) [SIM-E1]

Sheet as drawn, transient, `stop_e1.cir` (models and their limits: `sim/rev4-wpe/notes.md`).

| Case | Result [SIM] |
|---|---|
| Adult nominal / −20 °C low corner / +70 °C high corner | stops at **1,973.42 / 1,956.06 / 1,990.79 V**; overshoot after CHARGE falls 0.005–0.008 V; one CHARGE fall each (no chatter) |
| Child nominal / low / high | **1,152.00 / 1,138.66 / 1,165.37 V**; overshoot 0.005–0.011 V; one fall each |
| After the stop, `CHG_RUN` left high, fastest droop (τ 199 s) | comparator re-arms **0.280 s** after the stop at 1,970.66 V (2.76 V lower), the charger restarts and stops again at the same point (2 falls) |
| Same, slowest droop (τ 286 s) | re-arm after **0.402 s** at 1,970.66 V |
| Child, `CHG_RUN` left high | re-arm after **0.498 s** at 1,149.13 V |
| Adult, firmware lowers `CHG_RUN` 10 ms after `CHG_STOP_A_N` falls (FW-3) | **no restart** (one fall); the capacitor drifts down freely (1,969.2 V at 0.45 s) |
| `CHG_TEST`, adult position, 31 W | `CHG_STOP_C_N` falls at 210.8 V, the charge stops at **354.0 V** (351.5 V + 2.5 V tap lag at ≈ 880 V/s) |
| Same with 0.2 µA FET leakage | 216.3 V / **360.6 V** (+1.9 %) |
| `CHG_TEST`, child position, 23 W | stops at **208.4 V** (205.2 V + lag) |
| Switching noise coupled straight onto `CHG_VS` (secondary swing −350 V…+1,993 V at 38 kHz), adult | 2 fF: stop 0.3 V early; 5 fF: 0.8 V; **10 fF: 1.6 V early, still one clean stop** (same at 30 and 43 kHz); 14 fF: one extra restart 75 ms later; **20 fF: chatter** (178 CHARGE toggles in 0.08 s, the charge creeps up to the re-arm point and stays there); 50 fF: chatter from the start |
| Same, child | 5 fF: 0.5 V early; 20 fF: 1.9 V early, one clean stop |

**What this shows.** The stop is clean and repeatable at every corner; the overshoot after CHARGE falls is
negligible (the tap lag of 0.1–0.3 V is already in the band). Noise does not cause an early stop of any size that
matters until the coupled noise peak approaches the hysteresis; beyond that the comparator chatters, which still
cannot raise the voltage (each restart stops at the same threshold) but would stop the charge up to one
hysteresis (≈ 2.6 V) low and pulse DONE/FAULT at every restart. Hence the layout requirement on the sheet
(≤ 4 fF; chatter from about 14–20 fF).

**After the stop (brief item 3).** With `CHG_RUN` still high the hardware alone holds the capacitor between the
re-arm point and the stop (a 2.6 V top-up every 0.28–0.50 s): it never charges higher. With the firmware's FW-3
rule the charge simply ends. Nothing in hardware needs anything from the firmware except `CHG_RUN` itself: there
is no latch to reset, `CHG_DONE_N` is not asserted, and a later `CHG_RUN` rise (the final top-up of FW-3) starts a
new charge cycle from wherever the voltage is, stopping at the same threshold (the comparator may still be in its
"stopped" state if the voltage has drifted less than 2.6 V, in which case the top-up does nothing until it has:
the 450 ms top-up allowance of FW-3 covers the 0.28–0.50 s worst case only for the child and slow adult cases;
see figures note under R4.11).

### R4.6 Single faults in the stop circuit (brief item 4)

"Never stops" rows end at the first of: the main's stop-miss check FW-5 (2,040 V reading = 2,013–2,068 V true;
child 1,200 V reading = 1,181–1,219 V true) → dump; the firmware limits FW-6/L1 in both controllers (adult
2,043–2,098 V true, child 1,196–1,234 V true); the latching comparator L2 2,071–2,141 V (dumps); the LT3751 primary
trip L3 2,116–2,316 V. In child mode the child delivery gate (`CHILD_V_OK` 1,236–1,264 V, sheets 08/09) also
refuses delivery. Self-tests: T-10 daily ratio test (adult position: `CHG_STOP_C_N` must fall at ≈ 205 V and the
charge must stop at ≈ 351.5 V), the switch-on check of `MODE_HW_RB_N` against pole A (D-60), and every charge.

| Fault | Adult position | Child position | Caught by / found by |
|---|---|---|---|
| One string element open (any of R1027–R1040) | never stops | never stops | FW-5 at 2,013–2,068 V (child 1,181–1,219 V); found at the next charge and by T-10. ≈ 2 kV then sits across one 1,000 V-rated part: arcing risk (P7) |
| One string element shorted | 1,832.6 V (−7.1 %) | 1,069.7 V | at-plan windows (adult 1,880 V reading minimum) → no shock, fault; T-10 (test stop 326 V) — **corrected 9 Dec 2026 (review 4 U-2, design authority): T-10 does not find it at the high reading corner (326.6 V reads 336.8 V, inside the window); the weekly full charge does (≤ 7 days); K-39** |
| R1041 or R1044 open | 988.0 V | 576.7 V | FW-5 "stops early" (low below 1,000 V reading) and at-plan; T-10 (test stop ≈ 300 V) |
| R1041 or R1044 shorted, or C1028 shorted | never stops | never stops | FW-5; T-10 (test stop ≈ 426 V, or none) |
| C1028 open | no change at rest; switching noise reaches the comparators unfiltered | same | latent; see R4.5 (chatter, early stop by the noise amplitude) |
| R1045 open | none | none | T-10 (test stop ≈ 6 V: stops at once) |
| R1045 shorted, or either FET shorted | none | none | T-10 (no stop at 351.5 V: the firmware must end that test charge itself, P5) |
| One test FET open | none | none | latent, harmless (the other FET shorts R1045) |
| Both FETs open, `CHG_TG` stuck low, U1013 output low, `CHG_TEST` stuck high | 351.5 V | 205.2 V | no shock (FW-5 "stops early" at once); can never raise a stop |
| `CHG_TEST` stuck low, U1013 output stuck high, R1047 open | none | none | T-10 (test charge does not stop) |
| Reference low (e.g. −5 %) | 1,874.8 V | 1,094.3 V | at-plan windows → no shock; T-10 (334 V) |
| Reference high (fails to 5V0_SYS) | never stops (3,944 V) | adult comparator never; child at 2,300 V → never | FW-5; L1; L2. Child: FW-5 child, gate. T-10 |
| Reference dead / output open / C1030 shorted | no charging (VREF_C pulled to 0 by R1048/R1049) | same | charger never starts → fault |
| U1008 output stuck high | never stops | child stop works | FW-5 (STOP_A_N stays high); T-10 |
| U1008 stuck low / unpowered | no charging | no charging | charger never starts |
| R1050 open | THA follows SA_OK: never stops (or never starts, depending on the power-up state) | child stop works | FW-5; T-10 |
| R1050 shorted, R1051 open | no hysteresis: stop ≈ 1.3 V lower, may chatter at the stop | same | latent (bounded by the stop) |
| R1051 shorted | never stops | child works | FW-5; T-10 |
| U1009 stuck high; R1048 shorted; R1049 open; R1054 shorted | none (adult stop acts) | **adult point 1,955.8–1,990.9 V** | FW-5 child (STOP_C_N stays high at 1,200 V reading) → dump; FW-6 child limit both controllers; child delivery gate; at-plan child window; T-10 (STOP_C_N does not fall at 205 V, or falls at 351.5 V) |
| U1009 stuck low; R1049 shorted | none (STOP_C_N reads low from 0 V) | no charging | T-10 (STOP_C_N must fall at 205 V, not at 0 V) |
| Selector U1010 output stuck high | none | **adult point** | FW-3 lowers `CHG_RUN` when `CHG_STOP_C_N` (read before the selector) falls, so the charge ends near the child point plus firmware latency; FW-6, gate as above. **Not found by any self-test** (P4) |
| Selector dead / output stuck low | no charging | no charging | charger never starts |
| `MODE_CHILD_HW` open (pole B open in child) | — | adult point | `MODE_HW_RB_N` ≠ pole A → not ready; FW-7; gate (D-60, unchanged) |
| `MODE_CHILD_HW` stuck high in adult, or U1010 C input stuck high | child stop on an adult | — | `MODE_HW_RB_N` mismatch → switch-on self-test fails (D-50: CPR guidance); no adult shock |
| U1011 output stuck high | CHARGE no longer follows `CHG_RUN` nor the stops: never stops | same | `CHG_STOP_A_N` reads low, so FW-5 does **not** fire; L1 (2,043–2,098 V) and L2 (2,071–2,141 V) end it; child: FW-6, gate, L2. T-10 (test charge does not stop). Proposed firmware rule (P6) |
| U1011 stuck low, R1061 open, U1004 output open | no charging | no charging | charger never starts |
| U1004 output stuck high | stops at the stop but `CHG_RUN` no longer ends a charge: tops up every 0.3–0.6 s while the session is on | same | firmware sees charging with `CHG_RUN` low (P6); `CHG_SESSION` (eFuse) still ends it |
| U1012 output stuck low (either) | readback says "at stop" from 0 V | same | FW-5 "stops early"; T-10 |
| U1012 output open (either) | charge stops in hardware but never reads "stopped": no "charged" → no shock | same | T-10 (readback must fall) |
| U1013 dead / unpowered | R1047 → FETs on → normal ratio | same | T-10 (test charge does not stop) |

**Blocker check.** No single fault on this sheet both raises a child charge to the adult level and lets it be
delivered: every row that gives the adult point in the child position leaves the child delivery gate (sheet 08
U805 + sheet 09 D-1, separate string, reference, comparator and switch contact) and the firmware limits of both
controllers intact. **No blocker to report.**

### R4.7 The eFuse: TPS259850 (brief item 5, E-9)

**Part confirmed on TI's own datasheet** (SLVSGG3A, May 2022, revised Sep 2022, including its package option
addendum): orderable **TPS259850RQPR**, status **Active**, "Op temp (°C) −40 to 125", marking TP9850; recommended
operating junction temperature **−40 to 125 °C** (§7.3); 4.5–16 V; latch-off variant (TPS259851 is the auto-retry
one). The change order's description (4.5–16 V, TJ −40…125 °C, OCP 10–60 A, latch-off) is correct; the orderable
code it left open is TPS259850**RQPR** (VQFN-HR, 26 pins, 4.5 × 5 mm, no exposed pad; footprint to be drawn).

Settings (SLVSGG3A equation numbers):

| Function | Part | Value | Result |
|---|---|---|---|
| Reference (eq. 5) | R1053 | 20.0 kΩ 1 % | VIREF = 24.3–25.7 µA × 20 kΩ = 0.48–0.52 V (recommended 0.3–1.2 V) |
| Breaker threshold (eq. 6) | R1003 | 2.10 kΩ 1 % | IOCP = 13.1 A nominal, **12.2–14.0 A** (GIMON 17.81–18.57 µA/A) |
| Breaker blanking (eq. 8) | C1004 | 470 pF C0G | **0.20–0.64 ms** (ΔV 1.24–1.76 V, I 1.29–2.98 µA) |
| Fast trip (2 × IOCP, 186–214 %) | — | — | **22.7–30.0 A**, ≈ 0.4 µs; fixed fast trip 99–210 A |
| Start-up limit (eq. 10, 12) | R1002 | 768 Ω 1 % | 4.4–7.6 A (CLREF(SAT) 17–29 %); current-sharing trigger (eq. 16) ≈ IOCP |
| Slew rate (eq. 3) | C1003 | 33 nF C0G | 1.27 V/ms typ, 0.76–1.93 V/ms; inrush 0.5–1.4 A into ≈ 712 µF; ramp to 8.4 V 4.4–11 ms |
| VDD filter | R1058, C1037 | 10 Ω, 2.2 µF | as TI's application (§9.2.3) |
| SWEN pull-up | R1059, R1060 | 100 k / 330 k from 5V0_SYS | 3.8 V (2.5–5 V required) |
| IREF, IMON noise | C1038, C1039 | 150 pF, 22 pF | as TI recommends |
| Input TVS | D1005 | SMBJ12A (kept) | VC 19.9 V at 30 A (Verify) against the 20 V IN absolute maximum: meets TI's rule by 0.1 V; SIM-E3 peak 15.1 V |

**Coordination (WP-A A-3):** any current from 14.0 A up is broken within 0.64 ms, and anything at or above 30.0 A
by the fast trip within about 0.4 µs, so "≥ 30 A within ≤ 1 ms" holds with margin [CALC; SIM-E3 below].

**SIM-E3** (`efuse_e3.cir`, behavioural eFuse from SLVSGG3A figures; LT3751 as its primary current):

| Case | Result [SIM] |
|---|---|
| Nominal 7.2 V | VTRANS 5 V at 5.5 ms, PG at 7.4 ms, CHARGE at 9.2 ms; eFuse current while charging 8.8 A average, 11.4 A peak; no trip (run retried with the trapezoidal integrator after a time-step stop at PG) |
| Most trip-prone: 5.5 V pack, IOCP 12.2 A, blanking 0.20 ms, fastest ramp, Lpri 7.125 µH, 22.9 A peaks | 9.8 A average, 13.0 A peaks (ringing at the charge start and ripple); **no false trip**; VTRANS ≥ 5.10 V |
| Slowest ramp (0.76 V/ms), 8.4 V pack, start-up limit 4.4 A, **without** the PG connection | CHARGE starts at 9.8 ms while the eFuse is still ramping: **4 CHARGE starts** (start-up hiccup) and the model's current jumps when the eFuse leaves its start-up limit (the 85 A peak in the log is the model's gate refilling a collapsed bulk with no current limit after PG; a real part's fast trip would act — not used as a figure) |
| Same **with** PG → `VTG_DLY` (as drawn) | one clean start at 14.7 ms; 12.0 A peak; no trip. This is the start delay at the slowest corner |
| Overload 14.5 A (IOCP 14.0 A, slowest blanking 0.64 ms) | breaks 1.05 ms after the fault (the input-filter ringing resets the timer once) |
| Overload 20 A | breaks after 0.68 ms |
| Overload 30 A (fast-trip threshold at its 30.0 A maximum) | fast trip **61 µs** after the fault |
| Hard short while charging | fast trip 0.56 µs; V(IN) peak **15.1 V** with SMBJ12A (13.7 V with an SMBJ10A) against the 20 V absolute maximum |
| Input voltage, every case | V(IN) ≤ **15.5 V** (highest: the 30 A fast trip) |

So **≥ 30 A is broken within 1 ms** (61 µs worst simulated; ≤ 0.64 ms calculated even at 29.9 A by the breaker),
and the normal charge does not trip the breaker at its most sensitive corner.

### R4.8 Charge time with the refresh clock (brief item 6, SIM-E2, E-10, J-13)

**Reading of the datasheet.** The LPRI upper limit "LPRI < 38µs / [IPK(1/VTRANS + N/VOUT)]" (p.16) sits in the
Transformer Design section after "The LPRI equation is adequate for most regulator applications" and speaks of the
"refresh clock period"; the refresh is described on p.14 as active "when the LT3751 enters regulation". In charge
mode (FB grounded, E-1) cycles are started by the DCM comparator (boundary mode, p.10–11) and the 26 kHz clock is
used by the start-up mode at low output voltage (p.11). **My reading (A): the refresh clock does not shorten
charge-mode cycles, so J-13 does not apply with FB grounded.** Because only ADI can confirm it, SIM-E2 also runs a
pessimistic reading (B): blanking for 1/20 of every clock period (≥ 1.5 µs) cutting any on-time it meets.

Charge time [SIM, `charge_time_e2.cir`; 90 % transformer; standing load 2.09 MΩ hot / 2.632 MΩ nominal; C 105 /
100 µF], to the **top of the adult stop band (1,990.9 V)**:

| Corner | A (no refresh in charge mode) | B, clock 32 / 38 / 44 µs |
|---|---|---|
| Nominal 7.2 V pack, 7.5 µH, 106 mV / 5.0 mΩ | **4.34 s** | 4.68 / 5.05 / 5.13 s |
| Nominal 7.2 V, 8.25 µH | 4.34 s | 4.56 / 4.84 / 5.11 s |
| Cold 5.5 V, 7.125 µH, lowest peak current (100 mV / 5.05 mΩ), slow diodes, hot switch, C +5 % | **6.21 s** (worst A) | 6.51 / 6.89 / **7.36 s** |
| Cold 5.5 V, 7.125 µH, highest peak current | 5.42 s | 6.44 / 5.64 / 6.07 s |
| Cold 5.5 V, 8.25 µH, lowest peak current | 6.19 s | **7.43** / 6.44 / 6.89 s (worst B) |
| Cold 5.5 V, 8.25 µH, highest peak current | 5.41 s | 7.38 / 6.25 / 5.63 s |
| 8.4 V pack, 8.25 µH, highest peak current | 3.82 s | 4.07 / 4.36 / 4.51 s |

To 1,950 V the times are about 0.2–0.27 s shorter (worst A 5.98 s, worst B 7.16 s). Child (to 1,165.5 V): A
1.57–2.41 s, B up to 2.93 s. Charge rate at the adult stop (reading A): 173–304 V/s (nominal 262 V/s), inside the
150–350 V/s the band arithmetic uses; at the test stops 667–971 V/s (351.5 V) and 866–1,193 V/s (205 V).

**Against the 7 s target (D-29), adult:** met in every corner under reading A (worst **6.21 s**: cold 5.5 V pack,
Lpri −5 %, lowest peak current, worst parasitics, 90 % transformer). Under reading B it is missed by up to 0.43 s
in the cold corners with a 32 µs clock and Lpri +10 % (7.43 s) or a 44 µs clock and Lpri −5 % (7.36 s). The B
results are not monotonic in L or clock period (phase locking between the cycle and the clock), which is one more
reason to get ADI's statement rather than tune the transformer to this model. Plus ≤ 14.7 ms start delay (SIM-E3).
Proposed sentence for §B4.5 / T1001 (E-10): "Charge time with the 32–44 µs clock modelled (SIM-E2): ≤ 6.2 s if the
refresh clock is inactive in charge mode as the datasheet's p.14 implies; ≤ 7.4 s if it is active (to be confirmed
by ADI)."

### R4.9 Problems found (most serious first)

- **P1 — the daily test line could not have worked as ordered (fixed, departure D1).** `CHG_TEST` comes from the
  main controller at 3.3 V; the ordered SN74LVC1G04 on 5V0_SYS needs 0.7 × VCC = 3.5 V to see a high. A test
  request could have been read as "no test" (full adult charge while the firmware expects ≈ 351 V) or left the
  inverter half-on. Drawn as SN74LV1T04 (TTL-level input at 5 V, 5.5 V tolerant, as sheet 09 already uses).
- **P2 — the charger could start before the eFuse finished its soft start (fixed, departure D2).** The TPS259850
  limits start-up current to 4.4–7.6 A until its ramp is complete; the charger draws ≈ 10 A. With the 33 nF ramp
  (slowest 0.76 V/ms) VTRANS crosses the 4.99–5.29 V "good" threshold and the 1.27–2.29 ms delay ends while the
  eFuse is still ramping. SIM-E3 shows the result without the fix (start-up hiccup). Fix drawn: the eFuse's PG
  output holds the VTRANS-good delay node low until the eFuse reports steady state.
- **P3 — the daily test's numbers.** The test stops are 351.5 / 205.2 V nominal (not 349 / 204: the change order
  used the bottom-leg ratio), plus 1.8–3.6 V of tap lag at the test's charge rate, plus an unspecified FET leakage
  term (≈ +1 % per 0.1 µA adult). FW-15's windows (349 ± 15 V, 204 ± 12 V) should be re-centred on the as-drawn
  figures in R4.11, and a leakage figure obtained for the BSS138 at 2 V, 70 °C (or a FET with a specified low-VDS
  leakage chosen).
- **P4 — one latent single fault in the child path.** A selector (U1010) output stuck high makes the child position
  use the adult stop. FW-3 still ends the charge when `CHG_STOP_C_N` falls (the readback is taken before the
  selector), and the child gate and firmware limits back it, so no overdose is possible, but no self-test finds it:
  T-10 runs in the adult position. Proposal (firmware): when the switch is in CHILD at switch-on, run T-10 in that
  position and require the charge to stop by itself at ≈ 205 V.
- **P5 — T-10 needs a firmware limit of its own.** With R1045 or a test FET shorted the test charge does not stop at
  351.5 V; the firmware must lower `CHG_RUN` itself above ≈ 375 V reading during T-10 (state in FW-15).
- **P6 — two gate failures defeat `CHG_RUN` without tripping FW-5.** U1011 output stuck high (charge never stops,
  readbacks look normal) and U1004 output stuck high (charge restarts after each droop). L1/L2 still end the first
  case below 2,141 V and the eFuse session ends both, but a firmware rule would catch them earlier: "if the reading
  rises by more than 20 V while `CHG_RUN` is low, or after the selected `CHG_STOP_x_N` has read low, lower
  `CHG_SESSION` (eFuse off), release the holds, fault".
- **P7 — an open string element puts ≈ 2 kV across one 1,000 V part** until something dumps the capacitor (seconds).
  Unchanged from revision 0.3's FB string, now more important because the string is the stop. Proposal for layout:
  creepage of each element sized for the full capacitor voltage, or accept as a known single-fault stress.
- **P8 — charge time against 7 s depends on an LT3751 question (R4.8).**
- **P9 — switching noise is a layout requirement.** The stop works as simulated only if the coupled switching noise
  on `CHG_VS` stays below the hysteresis (stray capacitance from the secondary onto `CHG_VS` ≲ 14 fF; ≤ 4 fF for
  ≤ 0.8 V error). Written on the sheet as a layout requirement; to be checked at layout.
- **P10 — TPS259850 open points:** whether the 13.7 ms insertion delay repeats after each EN shutdown (start delay
  up to ≈ 28 ms instead of 14.7 ms); PG's pull-up here is the 5V0_SYS level (5.0–5.1 V) where TI recommends ≤ 5 V
  (absolute maximum 5.5 V); the input TVS meets TI's clamp rule by only 0.1 V on remembered SMBJ12A figures
  (simulated peak 15.1 V; SMBJ10A is the fallback).
- **P11 — final top-up versus the hysteresis (firmware, FW-3).** If the final top-up comes less than 0.28–0.50 s
  after the last stop, the stop comparator has not yet re-armed and nothing happens; the firmware must not treat
  "no rise" as a fault, and the 450 ms allowance is shorter than the slowest child re-arm (0.50 s) [SIM-E1].

### R4.10 Departures from the change order

- **D1 (E-8):** U1013 is **SN74LV1T04DBVR**, not SN74LVC1G04DBVR — reason P1.
- **D2 (E-9):** U1002 PG (pin 19) is connected to `VTG_DLY` instead of being left open — reason P2. A PG pin left
  open by a soldering fault removes only this gating (start-up hiccup, no safety effect).
- **D3 (E-9):** C1027 (the TPS25982's retry-delay capacitor, no function on the new part) is deleted. Refs added
  beyond the change order's list: R1058–R1061, C1037–C1040 (and R1053, listed as unused, is used).
- **D4 (E-5):** R1061 100 Ω + C1040 1 nF between U1011 and the CHARGE pin (net `LT_CHG_D` → `LT_CHARGE`): the
  datasheet's minimum CHARGE ramp of 10 ns (R4.3).
- **D5 (E-2/E-4 figures):** the change order's test stops (349 / 204 V) and ratio "× 5.647" are replaced by the
  as-drawn 351.5 / 205.2 V and 1/5.614 in the sheet notes (P3).

### R4.11 Figures to change in system-figures.toml

| Key | Old | New | Source |
|---|---|---|---|
| `[charger.stop] adult` | min 1954.9, nom 1973.4, max 1993.5 | **min 1955.8, nom 1973.4, max 1990.9** | `sim/rev4-wpe/out/bands_wpe.txt` [CALC]; SIM-E1 corners 1,956.1–1,990.8 |
| `[charger.stop] child` | min 1136.4, nom 1151.3, max 1167.7 | **min 1138.5, nom 1151.9, max 1165.5** | same; SIM-E1 1,138.7–1,165.4 |
| `[charger.stop] error_reference` | max 0.21 | **max 0.163** | 0.05 + 0.099 (box over −40…125 °C) + 0.010 life [EST] + 0.003 + 0.001 (SBAS804G §6.5) |
| `[charger.stop] error_divider` | max 0.65 | **max 0.629** | bands_wpe.py |
| `[charger.stop] error_child_divider` | max 0.30 | **max 0.219** (of the threshold) | bands_wpe.py |
| `[charger.stop] overshoot` | min 0.0, max 1.5 (51 kΩ × 100 nF) | **min 0.07, max 0.33** (tap 50.9 kΩ × 10 nF at 150–593 V/s + one cycle ≤ 0.02 V) | bands_wpe.py; SIM-E1 0.005–0.011 V beyond the stop point |
| `[charger.stop] hysteresis` | nom 2.6 | **adult 2.63, child 2.65** (add key `hysteresis_child`) | bands_wpe.py; SIM-E1 re-arm |
| `[charger.stop] adult_test` | 345.4 / 349.4 / 353.4 | **min 347.8, nom 351.5, max 358.2** (includes 1.8–2.9 V lag; FET leakage excluded, +1 %/0.1 µA) | bands_wpe.py; SIM-E1 |
| `[charger.stop] child_test` | 201.2 / 203.9 / 206.9 | **min 202.4, nom 205.2, max 211.5** (lag 2.4–3.6 V; leakage +1.6 %/0.1 µA) | same |
| new `[charger.stop] test_scale` | — | **nom 5.614** (stops ÷ 5.614; FW-2 used 5.647) | ratio 788.84 / 140.51 |
| `[charger.stop] rate_full_charge` | 150 / 205 / 350 V/s | keep (SIM-E2 reading A gives 173–304 V/s at 1,956 V, nominal 262) | SIM-E2 |
| `[charger.time] to_adult` | min 3.3, nom 3.74, max 5.9 | **min 3.82, nom 4.34, max 6.21** (to the adult stop top 1,990.9 V, reading A); note "7.43 s if the refresh blanking acts in charge mode (reading B, unconfirmed)" | SIM-E2 |
| `[charger.time] to_child` | min 1.39, max 2.11 | **min 1.57, nom 1.75, max 2.41** (to 1,165.5 V, reading A; 2.93 s reading B) | SIM-E2 |
| `[timing.rescue] final_topup` | max 450 ms | check: after a stop the comparator re-arms only once the capacitor has drifted 2.63 V (0.28–0.40 s adult, ≈ 0.50 s child [SIM-E1]); a final top-up asked for sooner than that after the last stop does nothing until then. 450 ms covers the adult cases, not the slowest child case (0.50 s) | SIM-E1 |
| `[charger.time] start_delay` | max 15 | **max 14.7** (slowest ramp, PG gating, 2.29 ms delay) [SIM-E3]; **+13.7 ms if the TPS259850 insertion delay repeats after each enable** (Verify) | SIM-E3 |
| `[standing_load]` | — | no change (string 40.231 MΩ instead of 40.217 MΩ: −0.00001 µS) | sim/rev4/standing.py |

Text to change elsewhere (integrator): contract issue 4 `CHG_TEST` row "≈ 349 / 204 V" → "≈ 351 / 205 V"; FW-2
"1/5.647" → "1/5.614"; FW-15 windows; HARDWARE_DESIGN §B4.3/§B4.5 (eFuse TPS259850RQPR; T1001 requirement E-10
sentence: SIM-E2 done, result R4.8).

### R4.12 Temporary ERC acceptances

Two, both `isolated_pin_label`, in `specs/10_hv_charger.toml`: `CHG_STOP_A_N` and `CHG_STOP_C_N` (their reader
and pull-ups on sheet 04 are WP-B's B-1, not in this worktree). The revision-0.3 acceptance for `MODE_HW_RB_N`
(expired: sheet 04 is captured) is removed. The integrator removes the two new ones once sheet 04 carries the nets.

### R4.13 Unverified items

- LT3751: whether the periodic refresh blanking acts in charge mode (reading A vs B, R4.8) — ADI applications
  engineering; the datasheet copy is a distributor mirror of rev D.
- TPS259850: insertion delay after an EN full shutdown; PG pull-up level 5.0–5.1 V against the recommended ≤ 5 V;
  footprint RQP0026A not drawn.
- BSS138 off-state leakage at VDS ≈ 2 V, 25–70 °C (test-stop accuracy).
- TLV9031 input bias current maximum (only 5 pA typical is given); output state while 5V0_SYS rises (rev H removed
  the power-on-reset feature; CHG_G1 holds CHARGE low for ≥ 1 ms after VTRANS is good, so it cannot act).
- TNPV1210 life drift and voltage coefficient (0.2 % and 0.1 ppm/V assumed); REF3425 drift beyond 2,000 h
  (100 ppm assumed).
- SMBJ12A figures (VBR 13.3–14.7 V, VC 19.9 V at 30 A) and the Murata/Vishay ordering codes: from memory or the
  series schemes, not checked on the makers' pages.
- 5V0_SYS maximum (5.1 V assumed; §B1.6 states only the 4.9 V minimum).

### R4.14 Datasheets read this revision

| Part | Document | Read |
|---|---|---|
| LT3751 | rev D "3751fd" (distributor mirror) | Pin Functions p.8, Operation p.10–14 (modes, start-up, periodic refresh), p.15–16 (operating mode, LPRI rules), EC table |
| TPS259850 | TI SLVSGG3A (Sep 2022) incl. package option addendum | §6 pins, §7.1–7.8, §8.3 (all protection functions, fault table, single-point failures), §9.1–9.2 design procedure, RQP0026A outline |
| TLV9031 | TI SNOSDA3H (Nov 2025) | §5.7, §5.8, §6.4.5 |
| REF3425 | TI SBAS804G (Apr 2026) | §6.5 |
| SN74LV1T04 | TI SCLS738E (as used on sheet 09) | not re-opened: input levels as sheet 09's capture notes |
| BSS138, TNPV1210, TNPW0603, SMBJ12A | — | not opened (`Verify` fields) |

## Revision 0.5

> **NOT FOR CONSTRUCTION — unreviewed design.** Simulated figures [SIM] come from hand-built models (ngspice 42,
> `hardware/aed-main/sim/rev5-wpe/`); nothing was built or measured. Nothing here is safe or ready for use on a person
> or animal, and nothing here is an instruction to build, power or test anything.

Applied 9 December 2026 from `capture-notes/rev5-changes.md` WP-E (E5-1) against `docs/HARDWARE_DESIGN.md` v0.5
(§V5.5), `contract.md` issue 6 and `system-figures.toml` issue 4. No part, value or net changed on sheet 10: notes and
`Verify` fields only.

### R5.1 In plain language

- **The maker withdrew a promise about the two "stop" comparators** (U1008 adult, U1009 child). Their data sheet no
  longer says what they output while their 5-volt supply is switching on. For a moment they could say "keep charging"
  when the capacitor is already full.
- **I simulated the start-up of the charger's control with the capacitor already charged** (0, 1,000, 1,200 and
  2,000 V, adult and child, three supply ramps), with every enable line already "on" and the comparators forced to the
  wrong answer for as long as the data sheet leaves open. **As drawn, the charger was never switched on with the
  capacitor above its stop.** Two things on the sheet prevent it: while the 5 V supply is off, the voltage-sense
  divider sits in its "test" ratio, so the comparators see a voltage far above the stop as soon as they wake up; and
  the charger chip itself refuses to switch until its supply is nearly at 5 V, by which time the comparators have
  been awake for a while.
- **Two statements in the change order's note are not how the circuit behaves.** The "at least 1 ms delay after the
  transformer supply is good" holds only once the 5 V supply is up (with a slow ramp it ends early, at about 0.8 V of
  supply); and the reference voltage rising slowly is not what protects the start-up (I modelled it rising instantly
  and the result was the same). I wrote the note as simulated.
- **The two "stopped" signals the main controller reads say "not stopped" for 0.5–6.7 ms after the 5 V supply starts
  rising** (longer with a slower ramp), because their outputs are dead until the supply is up. The firmware's rule to
  wait 10 ms before using them covers this with the supply as drawn.
- **New problem found:** while the 5 V supply is off and the capacitor still holds more than about 840 V, the sense
  voltage at the comparators' inputs is above their absolute maximum rating (6 V; 14 V at 2,000 V), from a very weak
  source (55 millionths of an ampere). It lasts until the discharge paths empty the capacitor (about 1.3–1.6 s). Not
  changed here, because the obvious fix (a clamp diode) would remove the very effect that keeps the start-up safe; it
  needs a decision (problem E5-P1).

### R5.2 Read-through of the row against the sheet (RC.4 process change 10)

E5-1 can be drawn as written (U1008, U1009 and group `stop` exist; notes and fields only). Two statements in its note
do not hold as drawn and were written as simulated instead (DEP-E5-1): "CHG_G1 needs VTRANS good and the ≥ 1 ms delay"
(true only once 5V0_SYS is up) and "VREF_C rises after the comparators so the stops first read 'at the stop'" (what
makes them read "at the stop" is `CHG_VS` starting high, from the unpowered test ratio; VREF_C's start-up speed is not
specified and is not needed).

### R5.3 Changes applied

| Row | Drawn | Status |
|---|---|---|
| E5-1 | U1008 `DocRef`/`Verify`: TLV9031 rev H, no power-up state; SIM-E5 reference; the unpowered-input problem. U1009 `Verify` "as U1008". Group `stop` note: three new paragraphs (power-up, readbacks at power-up, unpowered input). Header comment, `source`, `date` | done, wording per DEP-E5-1 |

### R5.4 SIM-E5 results [SIM `sim/rev5-wpe/stop_powerup.cir`, `cases.py`; `out/summary.txt`]

Sheet 10 groups `stop` and `vtgood` as drawn; 5V0_SYS 0 → 5 V in 1 ms, 2.35 ms (the TPS62130 soft start drawn on
sheet 03) and 20 ms; capacitor 0 / 1,000 / 1,200 (child) / 2,000 V; both comparators forced high below 1.65 V and for
30 µs after (also 300 µs); CHG_RUN, CHG_SESSION, CHARGE_EN high and VTRANS already good from t = 0 (worst case, as
ordered; PG gating ignored); VREF_C with no start-up delay; the LT3751 allowed to switch only while CHARGE > 0.9 V and
its VCC (5V0_SYS) is above UVLO2 (4.66 V, the band minimum). `CHG_VS` at t = 0 = the drawn unpowered value
(Vcap / 140.51) and, as a pessimistic variant, 0 V. 38 runs, no operating-point fallback, 25 °C printed back.

| | 1 ms ramp | 2.35 ms (drawn) | 20 ms ramp |
|---|---|---|---|
| `CHG_G1` first high (ramp starts at 0.1 ms) | 2.05 ms | 2.81 ms | 3.35 ms, with 5V0_SYS at ≈ 0.8 V |
| LT3751 enabled with the capacitor above the selected stop, as drawn | **0** | **0** | **0** |
| same, `CHG_VS` starting at 0 V (not as drawn) | 0.07 ms at 2,000 V adult (≤ 3 cycles, < 0.02 V rise); 0 otherwise | 0 | 0 |
| `CHG_STOP_A_N`/`_C_N` "not stopped" with the capacitor above that stop, as drawn | 0.46 ms | 0.91 ms | 6.73 ms |
| same, `CHG_VS` starting at 0 V | ≤ 2.12 ms | ≤ 1.28 ms | 6.73 ms |
| capacitor below both stops (0, 1,000 V) | charges normally once `CHG_G1` is high | same | same |

What stops a charge in the window in which the stops may read wrong: (1) as drawn, the comparators read "at the stop"
from the moment their supply is valid, because `CHG_VS` falls towards its final value from the higher unpowered-ratio
value (SNOSDA3H 6.4.2.2: IN− above the input range → output low); (2) below 1.65 V, where the comparators are not
specified, the LT3751 is in its VCC lockout (UVLO2 4.66–4.94 V); (3) `CHARGE_EN` needs `HOLD_OK` (09), which takes
milliseconds after 5V0_SYS; (4) firmware FW5-3. The ordered expectation "CHARGE stays below 0.3 V until VTRANS-good +
delay" is **not** met with a 20 ms ramp in the model: `CHG_G1` and then `CHARGE` rose to ≈ 0.8 V while 5V0_SYS was
≈ 0.8 V (the logic follows its own sub-specification supply; real LVC parts are unspecified there). The LT3751 cannot
act on it (UVLO2), so no charge results. With 1 ms and 2.35 ms ramps it is met.

### R5.5 Problems found (most serious first)

1. **E5-P1 — comparator inputs above their absolute maximum while 5V0_SYS is off and the capacitor is charged**
   [CALC]. With 5V0_SYS off, `CHG_TG` has no supply (U1013 unpowered, R1047 pulls up to the dead rail), Q1003/Q1004
   are off, and `CHG_VS` = Vcap × 288 k / 40.47 MΩ = Vcap / 140.51 (R1045 now in the bottom leg): 6 V at 843 V, 14.2 V at 2,000 V, against the TLV9031's 6 V
   absolute maximum (SNOSDA3H 5.1: inputs −0.3 to 6 V from V−; "fault tolerant up to 5.5 V independent of VS",
   6.4.2.2). The source is weak (≤ Vcap / 40.2 MΩ ≤ 55 µA; input-current rating ±10 mA) and it lasts until the
   discharge paths have emptied the capacitor after 5V0_SYS is lost (hold released ≤ 18.7 ms, to 60 V in 1.3–1.6 s
   [SIM rev3-wpf, rev5-wpf]). Not new in revision 0.5 (R1045 and the FETs date from rev 0.4) but not recorded before.
   Options for the design authority: (a) accept, if TI confirms the inputs tolerate > 6 V at ≤ 55 µA; (b) a low-leakage
   diode (BAV199 class, nA) from `CHG_VS` to 5V0_SYS — then `CHG_VS` starts low at power-up, which is the pessimistic
   SIM-E5 variant: the LT3751 could be enabled above the stop for ≤ 0.07 ms with a 1 ms supply ramp (≤ 3 cycles,
   < 0.02 V), never with the drawn 2.35 ms soft start; (c) make R1045's short normally-on when unpowered (needs a
   different switch; not obvious). I recommend asking TI first (a), then (b).
2. **E5-P2 — the VTRANS-good delay does not hold during a slow 5V0_SYS ramp** [SIM]. U1004's delay RC (R1009/C1013) is
   fed from `VTG_CMP`, i.e. the 5V0_SYS level, and its Schmitt threshold scales with 5V0_SYS, so with a 20 ms ramp
   `CHG_G1` rises when 5V0_SYS is ≈ 0.8 V. Harmless because the LT3751's VCC lockout holds it off until 4.66–4.94 V,
   but the sheet must not claim the delay as a power-up barrier (the `stop` note says so). With the drawn 2.35 ms soft
   start `CHG_G1` rises 2.81 ms after the start, after 5V0_SYS is up.
3. **E5-P3 — readbacks at power-up (for FW5-3).** `CHG_STOP_A_N`/`_C_N` read "not stopped" until 5V0_SYS passes
   1.65 V + the power-on time (0.46 / 0.91 / 6.73 ms for a 1 / 2.35 / 20 ms ramp). FW5-3's "≥ 10 ms after `EN_5V0`"
   covers the drawn soft start. VREF_C is low until 5V0_SYS passes ≈ 2.6 V, so the stop levels sit low (reading
   "stopped" early) while 5V0_SYS ramps; if the ramp can ever be longer than ≈ 8 ms the 10 ms should be counted from
   5V0_SYS good rather than from `EN_5V0`.
4. **K-30 (open, not in my row):** U1003 (TLV3012B, `VTRANS_GOOD`) was not re-checked for a similar withdrawal; the
   model forced its output high from the start (pessimistic), so SIM-E5 does not depend on it.

### R5.6 Departures from the change order

| # | Row | Departure | Why |
|---|---|---|---|
| DEP-E5-1 | E5-1 | The `stop` note and the U1008 `Verify` state the protection as simulated: the unpowered-ratio start of `CHG_VS` and the LT3751's VCC lockout. "CHG_G1 needs VTRANS good and the ≥ 1 ms delay" is kept with the qualifier "only once 5V0_SYS is up"; "VREF_C rises after the comparators so the stops first read 'at the stop'" is replaced (VREF_C's start-up is not specified and is not needed) | R5.4; R5.5 items 1–2 |

### R5.7 Figures to change in system-figures.toml

| Key | Old | New | Source |
|---|---|---|---|
| (new, suggested) `timing.charger.stop_readback_valid_after_5v0` | — | **max 0.91 ms** after the 5V0_SYS ramp starts, with the drawn 2.35 ms soft start (0.46 ms for a 1 ms ramp, 6.73 ms for 20 ms) | SIM-E5 `sim/rev5-wpe/out/summary.txt` |

No existing figure changes.

### R5.8 Unverified items

- TLV9031 output during power-up (no POR in SNOSDA3H rev H, read 9 Dec 2026 from ti.com) and its input behaviour
  above the 6 V absolute maximum (E5-P1).
- REF3425 start-up time (not relied on: modelled as instant).
- SN74LVC1G97 / '1G11 / '2G07 behaviour below VCC 1.65 V (modelled as ideal logic following the supply).
- TLV3012B power-up state (K-30; modelled high from the start).
- 5V0_SYS ramp: 2.35 ms is the TPS62130 soft-start arithmetic on sheet 03 (Css 4.7 nF), not a maker's measured figure.

### R5.9 Temporary rule-check acceptances

None. `bash tools/build.sh`: 0 ERC errors, 0 unaccepted warnings, netlist round trip matches (sheet 10: 129 parts,
unchanged). `tools/xcheck.py`: nothing new for sheet 10.
