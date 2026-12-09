# Maker data for revision 0.5 (K-1, K-3, K-4, K-7, K-20, N-4)

**NOT FOR CONSTRUCTION — unreviewed design.** This note gathers makers' published figures for a paper design. Nothing
here says any part, or the device, is safe or ready for use, and nothing here is an instruction to build, power or
test anything. Figures marked [CALC] are my arithmetic on published numbers, not maker data.

Research date: 9 December 2026. Each figure is labelled:

- **PUBLISHED**: a figure in the maker's data sheet (min, max or rating);
- **TYPICAL ONLY**: the maker gives only a typical value;
- **NOT FOUND**: no maker figure found in the sources reached.

Where the maker's own site refused automated reading, the copy actually read is named.

## Plain-language summary

1. **R1301 (K-1, T-4).** No maker publishes a joule rating *at 2.2 kV in under 2 ms* together with a failure mode,
   so no part fully meets the stated requirement on paper. The best fit found is **three Ohmite (formerly Kanthal
   Globar) 251AS bulk-ceramic resistors of 12 Ω in parallel (4.0 Ω)**: each is rated 400 J and 2,500 V, and the maker
   says its energy ratings are for **pulses shorter than 10 ms**, which covers our ≈ 0.5 ms dump. Together they weigh
   about 9 g (bodies). A single **Ohmite AZ39GKE** (3.9 Ω, 2,800 J, 2,500 V) also works on paper but weighs 33 g and
   its joule rating has no stated pulse width. **No maker states how these resistors fail** (open or arcing).
2. **MSC090SDA330B2 pinout (N-4).** Read from Microchip's own data sheet (revision C, January 2025): **pin 1 and
   the back of the package are the cathode, pin 2 is the anode.** The drawing (1 = K, 2 = A, tab = K) **matches**.
   Two figures quoted in the specs are out of date (reverse leakage now ≤ 95 µA, not 200 µA; see §2).
3. **INA240 speed (K-3).** TI publishes **only typical** speed figures (400 kHz bandwidth, 2 V/µs slew rate, 9.6 µs
   settling). **No overload-recovery figure exists** in the data sheet; a TI forum moderator confirms recovery
   "will need some time" without a number. K-3 stays open; review 3's circuit fix (T-3) remains the way out.
4. **LT3751 refresh clock (K-7).** I could not reach ADI's data sheet or any ADI engineer's answer this round (ADI's
   site and every mirror timed out or refused). Nothing new; K-7 stays open.
5. **MSC080SMA330B4N (K-1, K-4).** New data sheet found (DS00005914A, April 2025). It has **no short-circuit
   withstand time and no turn-off (RBSOA) rating**. Its thermal-impedance curve runs off the bottom of the chart at
   about **10–15 µs**, so there is still **no maker figure below 10 µs**. Pulsed current rating 107 A.
6. **Quick checks.** TPS22917DBVR is **Active / Production**; its discharge resistance is **150 Ω typical only**.
   TPS259850's start delay is **13.7 ms typical only**, triggered by the supply rising, and TI does not say whether it
   repeats after the enable pin is pulled low. **TLV9031: TI deleted its power-on-reset feature in the November 2025
   data sheet**, so no power-up output state is promised any more (a new finding). A GP02-40 replacement with a
   published hot leakage exists: **Yangjie R4000** (4 kV, ≤ 50 µA at 100 °C). SMF15CA hot leakage: not reached.

---

## 1. R1301 replacement (K-1, T-4)

### What is needed

From the capture notes K-1 and review 3 T-4: about 3.9 Ω; single pulse ≥ 250 J at up to 2,200 V in ≤ 2 ms; normal
duty ≈ 25 J per shock, ≈ 10 shocks in 1,300 s; ideally a stated failure mode (opens, withstands ≥ 2.5 kV).

Working figures [CALC]: a full dump from 2,200 V through ≈ 4.7 Ω total (R_S 3.9 Ω + ≈ 0.8 Ω rest of path) peaks at
≈ 468 A; R_S itself sees ≈ 2,200 × 3.9 / 4.7 ≈ 1,830 V at the first instant; energy time constant ≈ 0.24 ms
(RC/2 with 100 µF); energy into R_S ≈ 0.83 × ½ C V² ≈ 200 J at 2,200 V. If R_S is opened, it holds the full
capacitor voltage (≈ 2.2 kV). Normal duty: 10 × 25 J in 1,300 s ≈ 0.19 W average.

### The drawn part, for reference

Ohmite OY39GKE: **80 J** "for a single impulse", **400 V** max working, 20 kV max pulse voltage, pulse tolerance
"1640V @ 52µF, 70J/35 sec" (100 pulses), TCR −1300 ±300 ppm/°C. PUBLISHED. Source: Ohmite OW/OX/OY data sheet,
Digi-Key copy <https://mm.digikey.com/Volume0/opasdata/d220001/medias/docus/7182/ow-ox-oy-series.pdf>.

### Candidates, ranked

| Rank | Part | R | Joule rating (single pulse) | Pulse width the rating applies to | Voltage rating | Peak current | Size | Mass | Tol. | Failure mode | Lifecycle |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | **3 × Ohmite 251AS120JDS in parallel** (ex-Kanthal Globar 200 series, type AS) | 3 × 12 Ω = **4.0 Ω** | **400 J each** (1,200 J total) PUBLISHED | **"Energy ratings are based on pulse < 10 milliseconds"** PUBLISHED | **2,500 V** rated peak PUBLISHED | **190 A** each, "presume energy approaching rated peak energy values. Allowable current can be higher for lower energy values" PUBLISHED | Ø 11.1 × 28.6 mm max each, axial #20 AWG | **3.0 g** typical body each (excludes caps/leads/coating) | J = ±5 % | **NOT FOUND** | Range 8–2,300 Ω published; this exact code composed from the scheme, **not seen on a listing** |
| 2 | **Ohmite AZ39GKE** (A series "PulsEater", bulk ceramic) | 3.9 Ω | **2,800 J** PUBLISHED ("Single Impulse") | **NOT stated** in the 2022 sheet; the 2005 sheet's test was "capacitor discharge at Rated Energy; … 650VDC for AY and AZ sizes" (a long, low-voltage pulse) | **2,500 V** ("In Air") PUBLISHED | NOT FOUND | 30 × 26 × 27 mm, radial | **33 g** PUBLISHED | ±10 % | NOT FOUND | Digi-Key: **Active** |
| 3 | **Ohmite AY39GKE** | 3.9 Ω | **1,400 J** PUBLISHED | as AZ (not stated) | **2,000 V** PUBLISHED: below the 2.2 kV / 2.5 kV wanted | NOT FOUND | 25 × 21 × 28 mm, radial | **19 g** PUBLISHED | ±10 % | NOT FOUND | Code seen only in an Ohmite clip document; **no distributor listing found** |
| 4 | **3 × Ohmite 234AS120 or OC3K120E in parallel** | 3 × 12 Ω = 4.0 Ω | **275 J each** PUBLISHED | 234AS: < 10 ms (as rank 1); OC3: not stated, but a "Pulse Limiting Power, one pulse" graph (0.01 ms–10 s) is given | **2,500 V** PUBLISHED | 234AS: **150 A** each (see rank 1 note) | Ø 7.9 × 28.6 mm | **1.9 g** each | J or K | NOT FOUND | OC series sheet rev 11/22-1 lists 12 Ω in all three sizes |

Sources:

- Ohmite **100 & 200 Series** Bulk Ceramic Axial Lead Resistors, rev 6/21-1 (a Mouser-hosted copy, read from the
  chipdip mirror <https://static.chipdip.ru/lib/036/DOC028036599.pdf>; ohmite.com refused automated access, HTTP 418).
  The older Kanthal Globar "Series 100 & 200" sheet (Form AXIAL 09/07, ©2011,
  <https://storage.sea.com.ua/tech_info/misc/kanthal_axial.pdf>) gives the same table. Ohmite bought Kanthal's
  Globar ceramic resistor business on 1 November 2018 (<https://passive-components.eu/ohmite-acquires-ceramic-resistor-and-maxcap-capacitor-businesses-from-kanthal/>).
- Ohmite **A Series** PulsEater, 2022 PDF (Digi-Key copy
  <https://mm.digikey.com/Volume0/opasdata/d220001/medias/docus/7182/res-a.pdf>) for ratings, sizes and weights; the
  2005 version (<https://mm.digikey.com/Volume0/opasdata/d220001/medias/docus/4846/DS_273_A%20Series.pdf>) for the
  energy test condition. AZ39GKE status: Digi-Key product page
  <https://www.digikey.de/en/products/detail/ohmite/AZ39GKE/4298250> ("Active", 30.00 × 26.00 mm).
- Ohmite **OC Series** rev 11/22-1 (LCSC copy
  <https://atta.szlcsc.com/upload/public/pdf/source/20241101/CC0A7FCB01D2DB109307F197C26B1DC9.pdf>).

Why rank 1 [CALC, from the published figures]:

- Energy sharing between three ±5 % parts: the lowest one takes at most ≈ 36 % of the energy, ≈ 89 J of a 250 J
  event, against 400 J each. With 3.0 g of body and a specific heat of 0.23–0.25 cal/g·°C (published), that is a
  rise of about 30 °C in the hottest element.
- Peak current per element ≈ 458 A × 0.36 ≈ 163 A, inside the published 190 A (which the maker ties to near-rated
  energy; we are at about a quarter of it).
- Each element sees ≈ 1,830 V in the dump, against 2,500 V rated peak. If all three opened, the 28.6 mm body would
  hold ≈ 2.2 kV against the same 2,500 V rating (no maker statement that an *opened* element withstands it).
- Normal duty: ≈ 0.06 W average per element against 3.5 W; ≈ 9 J per shock in the hottest one (≈ 3 °C).
- Costs: R_S becomes 4.0 Ω (+2.6 %) and three parts instead of one; one element opening raises R_S to 6.0 Ω, which
  changes the shock (a design question for the design authority, not a maker figure). Type AS TCR "+0.0 to −0.08
  %/°C" (published), much smaller than the drawn OY's −0.13 %/°C.
- Two 251AS at 8.2 Ω (4.1 Ω) would need ≈ 230 A each, above the published 190 A: not recommended on paper.

Not pursued: HVR Advanced Power Components disc resistors (smallest disc 32 mm, 5 kJ, 2.0 Ω–10 kΩ; rating defined as
"single impulse to cause 125 °C temperature rise", 2014 sheet via Hill Technical Sales
<https://www.hilltech.com/pdf/Resistors/disc-resistors.pdf>) and HVR rods (≥ 10 Ω, ≥ 50 mm long): far heavier than
needed. Ohmite EY (400 J) starts at 10 Ω and its working voltage is 550 V (search-result summary of the Ohmite page,
not read directly). Cressall, Metallux, TE/CGS, Vishay AC/PR, EBG: not reached this round.

**What stays unverified:** a maker statement of failure mode (open vs arc) for any of these; the joule rating of the
A series at short pulses and 1.8–2.2 kV; whether the 251AS 12 Ω code is orderable. These are questions for Ohmite.

## 2. MSC090SDA330B2 pinout (N-4)

**Answer: drawing matches.** PUBLISHED. Source: Microchip data sheet **DS00004450C** (revision C, 01/2025; PDF
dated January 2025, modified January 2026), "MSC090SDA330B2 3300V, 90A mSiC Diode T-MAX Datasheet",
<https://ww1.microchip.com/downloads/aemDocuments/documents/sic/ProductDocuments/DataSheets/MSC090SDA330B2-SiC-Schottky-Diode-Datasheet.pdf>
(found via the product page <https://www.microchip.com/en-us/product/msc090sda330b2-diode>, which shows
"Status: In Production"). The URL in the specs (`…/SCBU/…DS00004450.pdf`) now returns "Access Denied".

- Front page pin diagram: **"CATHODE (PIN 1, BACKSIDE)"**, **"ANODE (PIN 2)"**. Package outline: "NOTCH - CATHODE".
- Package: **T-MAX®** 2-lead (Microchip's TO-247 MAX), pitch 10.88 mm, body 20.80–21.10 × 15.75–16.13 mm, thermal pad
  on the back = cathode.
- Weight: **6.2 g typical** (TYPICAL ONLY).
- Capacitance: Q_C **927 nC typ** at V_R = 1,650 V; C_J **6,326 pF** at 1 V, **361 pF** at 1,100 V, **256 pF** at
  2,200 V (all f = 1 MHz, TYPICAL ONLY).
- Ratings (PUBLISHED): V_RRM 3,300 V; I_F 144 A at T_C 25 °C, 75 A at 135 °C, 64 A at 145 °C; I_FRM 258 A and
  I_FSM 615 A (8.3 ms half sine, 25 °C); T_J −55…175 °C; R_θJC 0.10 typ / **0.15 max** °C/W.
- Leakage: I_RM **≤ 95 µA** at 3,300 V, 25 °C (typ 15 µA); 150 µA typical at 175 °C.
- **Out of date in the specs:** "IR <= 200 uA at 3,300 V / 25 C" (now ≤ 95 µA in rev C); "IFRM 258 A" and "IFSM 615 A"
  still hold. Revision history: A 03/2022, B 07/2024 (updated outline drawing), C 01/2025 (I_F, P_TOT, R_θJC).
- The data sheet's legal notice says use in life support or safety applications is "entirely at the buyer's risk".

## 3. INA240 speed (K-3)

Drawn variant: **INA240A1DR** (gain 20). Source: TI data sheet **SBOS662C** (July 2016, revised December 2021),
<https://www.ti.com/lit/ds/symlink/ina240.pdf>, §7.5 (T_A = 25 °C, V_S = 5 V).

| Parameter | Figure | Status |
|---|---|---|
| Bandwidth (−3 dB, all gains) | 400 kHz | TYPICAL ONLY |
| Bandwidth at 2 % THD+N | 100 kHz | TYPICAL ONLY |
| Settling to 0.5 %, INA240A1 | 9.6 µs | TYPICAL ONLY |
| Slew rate | 2 V/µs | TYPICAL ONLY |
| Output swing to V_S | V_S − 0.05 typ, **V_S − 0.2 V max** (R_L 10 kΩ, −40…125 °C) | PUBLISHED |
| Minimum slew rate / minimum bandwidth | none | NOT FOUND |
| Overload (saturation) recovery | none | NOT FOUND |
| Common-mode step recovery | only typical plots (Figures 7-21, 7-22) | TYPICAL ONLY (graph) |

TI staff: a TI moderator ("TI__Mastermind", Carolus Andrews) on E2E thread 1052620, *INA240: any issues operating in
saturation*, says "the device will need some time to recover to the linear region when a proper input is applied";
no figure (<https://e2e.ti.com/support/amplifiers-group/amplifiers/f/amplifiers-forum/1052620/ina240-any-issues-operating-in-saturation>,
read in the browser pane). Other E2E threads (e.g. 596335 on settling min/max) refused access. For a related part,
TI's app note **SLYA047** (Nov 2019) shows a simulated **184 µs** overload recovery for an INA180-Q1 with a 1 mΩ
shunt, which shows recovery can be far longer than small-signal settling (different part, simulated, not INA240
data). Search-result summaries of E2E threads on INA293 mention ≈ 15 µs and ≈ 70 µs measured by TI for that part
(not read directly; different part).

**Conclusion:** K-3 cannot be closed from TI data. Review 3's T-3 fix (arm the slow path later) is the route.

## 4. LT3751 refresh clock in charge mode (K-7)

**NOT FOUND (no new source).** ADI's data sheet URL and product page timed out (WebFetch and curl, three tries); the
chipdip mirror the project used before reset the connection; dtsheet, datasheetq, elcodis and radiolocman mirrors
refused or served images only. No EngineerZone answer from ADI staff on the refresh clock in charge mode turned up in
searches. The text already in the project (`hardware/aed-main/capture-notes/WP-E.md` R4.3, from rev D p.14) is the
only reading: "When the LT3751 enters regulation, the internal circuitry deactivates switching when the internal
one-shot clock is high." A search-engine summary of the data sheet also describes a DCM counter of about 500 µs after
which the part re-enters start-up mode (not checked against the PDF). K-7 stays open: ask ADI.

## 5. MSC080SMA330B4N (K-1, K-4)

Source: Microchip data sheet **DS00005914A** (revision A, 04/2025, "Initial revision"; PDF modified January 2026),
"MSC080SMA330B4N 3300V, 80 mOhm mSiC MOSFET TO-247-4 Notch Datasheet", read from RS's copy
<https://docs.rs-online.com/a067/A700000015733917.pdf>.

- **Lifecycle:** NOT CONFIRMED on the maker's site (Microchip's product page for this part redirected to the home
  page in the browser pane). Distributors list it (RS, Digi-Key; Digi-Key "18 weeks" lead time per a search
  summary). The data sheet is a 2025 first issue, which suggests a current part.
- **Short-circuit withstand time:** NOT FOUND (no such entry anywhere in the 12 pages).
- **Turn-off / RBSOA:** NOT FOUND. Only a **Forward** SOA (Figure 1-17, T_C 25 °C): the 10 µs line falls to about
  3–4 A at 3,300 V (read from the graph); an outer 107 A envelope is unlabelled.
- **I_DM 107 A** pulsed, "Repetitive rating: pulse width and case temperature are limited by the maximum junction
  temperature" PUBLISHED. V_GS 23 to −10 V (transient 25 to −12 V) PUBLISHED. T_J max **150 °C**.
- **R_DS(on)** 85 typ / **106 mΩ max** at V_GS 20 V, 30 A; R_θJC 0.22 typ / **0.28 max** °C/W; weight 6.2 g typ.
- **Transient thermal impedance (Figure 1-18):** x-axis from 1 µs, but the single-pulse curve leaves the bottom of
  the chart (0.01 °C/W) at about **10–15 µs** (read from the graph). So **no figure below ≈ 10 µs** is published;
  above it the curve is a maximum curve.

## 6. Quick checks (K-20)

| Item | Finding | Status | Source |
|---|---|---|---|
| TPS22917DBVR production status | **"Active", "Production"**, −40 to 125 °C (package addendum) | PUBLISHED | TI SLVSDW8B (Sep 2017, rev Dec 2021), <https://www.ti.com/lit/ds/symlink/tps22917.pdf> |
| TPS22917 QOD resistance | **150 Ω** in the TYP column, "Disabled", −40…105 °C; no min or max. Front-page feature bullet says "Optional QOD resistance ≥ 150 Ω (internal)", which reads as a floor but is not a characterised limit | TYPICAL ONLY | same |
| TPS259850 insertion delay | **t_INSDLY 13.7 ms typ** (no min/max), measured "VDD > VUVP(R) to SWEN↑". §8.3.2: the device "remains off for an additional delay of tINSDLY irrespective of the EN/UVLO pin condition" after V_DD rises above UVP. Pulling EN below V_SD(F) (0.5–0.8 V) is "full shutdown … retains no digital state memory"; **whether the delay repeats on re-enable is not stated** | TYPICAL ONLY; repeat NOT FOUND | TI SLVSGG3A (May 2022, rev Sep 2022), <https://www.ti.com/lit/ds/symlink/tps25985.pdf> |
| TPS259850 turn-on | t_D,ON 0.34 / 1.54 ms, t_ON 1.38 / 10.35 ms (two test cases, table 7.8) | as printed | same |
| GP02-40 replacement | **Yangjie R4000**: V_RRM 4 kV, I_F(AV) 0.2 A, I_RM1 5 µA at V_RRM (25 °C), **I_RM2 50 µA at T_A 100 °C, V_R = V_RRM**; T_J max 125 °C; ≈ 0.37 g. The table column is headed "VALUE" (not explicitly "max"). Meets the sheet-11 Verify wording (≤ 50 µA at 100 °C, ≥ 2 kV) exactly at the limit | PUBLISHED (column not labelled max) | Yangjie R4000 Rev 2.0, 23-Jan-15, LCSC copy <https://atta.szlcsc.com/upload/public/pdf/source/20200709/C698635_5951D8E6C072E4FC6B044E36DACE3205.pdf> |
| GP02-40 other candidates | Diotec HV4 (4 kV, 3 µA at 25 °C, hot figure not seen), Rectron R4000G (data sheet not reachable), Sanken UX-A5B (4 kV, 10 µA at 25 °C only) | NOT FOUND (hot leakage) | search summaries only |
| SMF15CA leakage at 70 °C, ≈ 3.5 V | Littelfuse data sheet download refused (403 to curl; in the browser pane it came as a file download, not opened) | NOT FOUND | — |
| TLV9031 power-up output state | **TI deleted the "Power-on Reset (POR) feature throughout"** in revision H (Nov 2025, change list). The data sheet now gives only P_ON "power on-time" 20 µs (30 µs one variant) typ. **No output state during power-up is promised.** Input bias I_B 5 pA typical only, no maximum | NOT FOUND (state); TYPICAL ONLY (I_B) | TI SNOSDA3H (Jun 2020, rev Nov 2025), <https://www.ti.com/lit/ds/symlink/tlv9031.pdf> |

The TLV9031 change matters for the charger's own stop (sheet 10) and `CHILD_V_OK` (sheet 08): any design argument that
relied on a guaranteed output state while the comparator's supply comes up now rests on nothing published.

## Still unverified after this round

- R1301: failure mode of any candidate; A-series joule rating at short pulse and high voltage; orderability of a
  251AS 12 Ω part.
- INA240 minimum speed and overload recovery (TI publishes neither).
- LT3751 refresh clock in charge mode (ADI unreachable).
- MSC080SMA330B4N lifecycle on Microchip's own page; short-circuit, RBSOA and Z_θ below ≈ 10 µs (not published).
- TPS259850 delay after each enable; TPS22917 QOD minimum; SMF15CA hot leakage; TLV9031 power-up state (feature
  withdrawn by TI).
