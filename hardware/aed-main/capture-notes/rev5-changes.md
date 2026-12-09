# Change order for capture: design revision 0.5, contract issue 6

**NOT FOR CONSTRUCTION — unreviewed design.** Written 9 December 2026 with AI assistance by the design authority for
the paper design. Nothing here has been built or measured; simulated figures are marked [SIM] and come from
hand-built models; calculated figures [CALC]; estimates [EST]; maker figures [SPEC] with their source. Nothing here
is an instruction to build, power or test anything, and nothing in this project is safe or ready for use on a
person or animal.

Sources: `docs/HARDWARE_DESIGN.md` **v0.5** (§V5 gives the reasons for every row below), `contract.md` **issue 6**,
`system-figures.toml` **issue 4**, `capture-notes/02-rev4-integration.md` (open list K-1…K-27), the third review
`docs/reviews/2026-12-05-hardware-design-review-3.md` (T-1…T-11), `firmware/REV4_NOTES.md` §000 (choices C-1…C-8,
figure requests R-1…R-6), `research_notes/rev5-maker-data.md` (maker data, 9 Dec 2026), the design authority's
checking runs `sim/rev5-da/` (**DA5**: `out/summary.txt`).

## How to use this document (plain language)

Each table below is one work package's list of changes to its own sheets. Every row names the sheet, the part or
net, what it was and what it becomes, why, and the simulation or calculation the package must run **on its sheet as
drawn** before the change is accepted. As contract rules R12 and R13 require, every new net's **drawn polarity** and
every receiving part's **input thresholds** are stated. New reference designators continue each sheet's numbering
(contract §2). Every new node gets a default resistor to its blocking state (R10, R11) unless R14 forbids it. Every
new part carries `MPN`, `Manufacturer`, `Datasheet`, `DocRef` and, where a figure is unconfirmed, `Verify`.

**As drawn (9 December 2026, merge 3804fc2):** the packages departed from this order in four places — R_S four × 16 Ω (WP-G R5.10), R436/R437 and R984/R986 47 kΩ (WP-B DEP-B5-1, WP-D DEP-R5-1), R4000 in DO-15 (WP-F W5-1) — and corrected several figures by simulating their sheets; all are listed in `capture-notes/03-rev5-integration.md`, which governs where it differs from the rows below. The firmware items FW5-2, FW5-3 and FW5-11 are amended in place.

**Read-through against the sheets (rule R16, done 9 December 2026).** Every part reference, pin number and net named
below was checked against `specs/*.toml` at commit 92b43e6 (the corrections this found are listed at the end, §R16).
"new" marks a reference or net that does not exist yet. **Before drawing, each package reads its own rows against
its sheet once more and reports "cannot be drawn as written" items first (RC.4 process change 10).**

Scope of revision 0.5 (nothing else changes): K-1 (R1301), K-2 / T-2 (three readbacks), K-3 / T-3 (by the K-29 form:
both leg lockouts lengthened, integrator decision 9 Dec 2026), K-28 (supervisor's own over-voltage limits), K-9 (R1327), TLV9031 power-up (research §6), K-24 (low-voltage bridge test), K-25 (relay release),
K-26 (T-6 step, firmware choices C-1…C-8), K-27 / K-21 (figures), K-20 small items. Packages with no rows: WP-A,
WP-H.

---

## WP-B controllers (sheet 04)

| # | Sheet | Part / net | Old → new | Reason | Check to run as drawn |
|---|---|---|---|---|---|
| B5-1 | 04 | U401 pin 59 **PE8** | `NC` → **`CHILD_OK_RB_N`** (new net), GPIO input, no alternate function (PE8 is TIM1_CH1N in AF1: firmware must keep it a plain input). **Drawn polarity: low = `CHILD_OK` high (the child delivery gate passes); high = gate blocking, or the readback dead / 5V0_SYS off.** Receiver: STM32U585 I/O, VIL ≤ 0.3 × VDD, VIH ≥ 0.7 × VDD (0.94 / 2.19 V at 3.135 V) [SPEC DS13086, as used for R431–R434; not re-read] | K-2 / T-2: U939 or U940 stuck low blocks every adult shock unseen | CALC-B1 (below) |
| B5-2 | 04 | U401 pin 63 **PE10** | `NC` → **`DRY_OK_RB_N`** (new net), GPIO input, no AF (PE10 = TIM1_CH2N in AF1). **Low = `DRY_OK` high (dry-run gate passes); high = blocking or readback dead.** Receiver as B5-1 | K-2 / T-2: U941 stuck low blocks every rescue shock unseen | CALC-B1 |
| B5-3 | 04 | U401 pin 65 **PE12** | `NC` → **`LOWV_OK_M`** (new local net), GPIO input, no AF (PE12 = TIM1_CH3N in AF1). Reads **`LOWV_OK`** (existing contract net, 07 U703 LMV761 push-pull on 3V3_MAIN): **high = capacitor below 50.4–57.0 V** | T-2: `LOWV_OK` had no reader; its stuck-high failure was latent for life | CALC-B1 |
| B5-4 | 04 | **R436** (new) | 100 kΩ 1 % 0603 `RC0603FR-07100KL` (as R433), `CHILD_OK_RB_N`–3V3_MAIN | Contract R8: open-drain readback pulled up on the reader's sheet to the reader's rail; open/unpowered reads "blocking" (R11) | — |
| B5-5 | 04 | **R437** (new) | 100 kΩ as R436, `DRY_OK_RB_N`–3V3_MAIN | as B5-4 | — |
| B5-6 | 04 | **R438** (new) | 100 kΩ as R436, **in series** `LOWV_OK`–`LOWV_OK_M` (R7, like R435 on `DRY_RUN`). No pull on 04: the default (R949 100 kΩ to GND) is on 09, so a dead U703 reads "not low voltage" | R7 | — |
| B5-7 | 04 | `[nets] global` | add `CHILD_OK_RB_N`, `DRY_OK_RB_N`, `LOWV_OK`; `LOWV_OK_M` is local | contract issue 6 | build: 0 errors |
| B5-8 | 04 | group notes `mcu`, `pulls` | add the three lines, their polarity and their check (HARDWARE_DESIGN v0.5 §B14.6); **pin budget 84 → 87 of 114** | — | — |

**CALC-B1 (WP-B):** at 3V3_MAIN 3.135–3.465 V: low level = U944's VOL at 31–35 µA (≪ 0.1 V) against VIL 0.94 V;
high level = 3V3_MAIN − (STM32 input leakage + U944 off-state leakage) × 100 kΩ against VIH; `LOWV_OK_M` = U703's
VOH − leakage × R438. Use the data sheets' maximum leakages; DA5 `out/calc.txt` gives ≤ 0.1 V at 1 µA [CALC]. Also
confirm from DS13086 Table 27 that PE8, PE10, PE12 have no "(boot)" role and are FT.

## WP-C sense (sheets 07, 08)

| # | Sheet | Part / net | Old → new | Reason | Check to run as drawn |
|---|---|---|---|---|---|
| C5-1 | 07 | group `lowv` note, U703 | note only: `LOWV_OK` is now also read by the main controller (04, through R438 100 kΩ series): + ≤ 1 µA load on the push-pull output | T-2 | — |
| C5-2 | 08 | U805 `Verify`, group `cvk` note | add: "TLV9031 SNOSDA3H rev H (Nov 2025) deleted the power-on-reset feature: no output state is promised while 3V3_SUP rises. With the capacitor charged above the ceiling, `CHILD_V_OK` can read OK for the power-on time (20–30 µs typical, no maximum) **plus** the time CVK_SNS needs to pass CVK_REF through R820/C814: ≤ 3.3 ms at 1,300 V, 0.9 ms at 2,140 V [CALC DA5]. Harmless because a start needs SW2a closed for ≥ rail_ready (21.6 ms) + XFER (≥ 11 ms) and SW2a opens again when `CHILD_V_OK` settles; the supervisor also gives no permit for 10 ms after 3V3_SUP is up (FW5-3)." No part change | TLV9031 POR removed (research §6) | SIM-C5: `sim/rev4-wpc/cvk_gate.cir` with 3V3_SUP ramped 0 → 3.3 V in 0.1 ms and in 5 ms, capacitor tap at 1,300 V and 2,140 V, output forced HIGH for the first 30 µs above 1.65 V: report how long `CHILD_V_OK` reads high (expect ≤ 3.3 ms) |
| C5-3 | 08 | U803 group `ovp` note | no change (the note already records the POR deletion and the 10 ms first-reset rule); add the reference "HARDWARE_DESIGN v0.5 §V5.5" | — | — |

## WP-D logic (sheets 09, 12)

### Sheet 09: readbacks of the SW2a gate (K-2, T-2)

| # | Sheet | Part / net | Old → new | Reason | Check to run as drawn |
|---|---|---|---|---|---|
| D5-1 | 09 | **U944** (new) | **SN74LVC2G06DBVR** (TI, dual **inverting** buffer, open-drain outputs, Ioff), group `sw2a_gate`, on **5V0_SYS**. Pins (DBV, as U1012's SN74LVC2G07 on sheet 10: 1 = 1A, 2 = GND, 3 = 2A, 4 = 2Y, 5 = VCC, 6 = 1Y — `Verify` against the SN74LVC2G06 data sheet): **1 = `CHILD_OK`**, **3 = `DRY_OK`**, **6 = `CHILD_OK_RB_N`**, **4 = `DRY_OK_RB_N`**, 5 = 5V0_SYS, 2 = GND. Inputs: `CHILD_OK`, `DRY_OK` are SN74LV1T32 push-pull outputs on the same 5V0_SYS (VOH ≥ VCC − 0.1 V at ≤ 1 µA); LVC input at VCC 4.75–5.25 V: VIH = 0.7 × VCC = 3.33–3.68 V, VIL = 0.3 × VCC = 1.43–1.58 V: same rail, R12 met. Outputs: open drain, 5.5 V tolerant, high-impedance with VCC = 0 (Ioff), pulled up on 04 to 3V3_MAIN (R436, R437) | **Inverting, not the '2G07 of contract issue 5's plan:** a dead, unsoldered or unpowered readback then reads "blocking" (high), which the switch-on check sees, instead of "passing", which would hide the very fault it exists to find | SIM-D2 (below) |
| D5-2 | 09 | **C974** (new) | 100 nF X7R 16 V 0603, 5V0_SYS–GND at U944 | decoupling | — |
| D5-3 | 09 | `[nets] global` | add `CHILD_OK_RB_N`, `DRY_OK_RB_N` (09 → 04) | contract issue 6 | build |
| D5-4 | 09 | group `sw2a_gate` note | add: "Readbacks (rev 0.5, K-2): U944 inverts `CHILD_OK` and `DRY_OK` onto open-drain `CHILD_OK_RB_N`, `DRY_OK_RB_N` (low = that gate passes) to the main controller; pull-ups on 04. They load `CHILD_OK`/`DRY_OK` by ≤ 1 µA each (R984/R986 unchanged). `LOWV_OK` is now also read by the main (04, R438)." No default resistor is added on 09: the two inputs already have R984/R986, the outputs are pulled up on 04 (R8) | — | — |

**SIM-D2 (WP-D, extend `sim/rev4-wpd/gate09.py`):** read U939–U944 and R981–R987 from the drawn pin table; for every
single fault (each output stuck high/low, each resistor open/short, U944 dead, 5V0_SYS off) report the three readback
levels at three supply corners against the receivers' thresholds, and **which check of HARDWARE_DESIGN v0.5 §B14.6
(RB-1…RB-6) finds it**, or "latent". Expected [DA5 reasoning, not yet run]: every fault that blocks a shock is found
by RB-1, RB-4 or RB-5; latent: `CHILD_OK` stuck high in the CHILD position (gate absent; needs a child charge above
1,251 V, which never happens) and U944's 1Y stuck low together with a second fault.

### Sheet 12: both leg lockouts lengthened to 39–62 µs (K-3, T-3, by the K-29 form; integrator decision 9 Dec 2026)

**What changes (provisional D-75, K-29 form):** no new part. The two existing leg-lockout RCs, `LA_OFF10` (R1254 /
C1232 / D1206 / U1224) and `LB_OFF10` (R1256 / C1234 / D1207 / U1225), get a 3.3 × longer discharge resistor, so that
**both idle paths, the opposite high side's turn-on, P1D and DONE all wait 39–62 µs** after a low-side enable falls
instead of 11–18 µs. The phase-2 high side therefore starts only when both idle paths are already armed. The net names
`LA_OFF10`/`LB_OFF10` stay as drawn (renaming is not worth a contract change; the sheet note states the new band). The
scoped separate-arming design (U1280–U1282, R6240–R6243, C6204–C6207, D1219, U1246 pin 1 → `IDLE_SEL`) is **withdrawn**:
its simulation (DA5 SIM-DA1 D2/D3, SIM-DA2) is kept as the reason (HARDWARE_DESIGN v0.5 §V5.3).

| # | Sheet | Part / net | Old → new | Reason | Check to run as drawn |
|---|---|---|---|---|---|
| D5-5 | 12 | **R1254** (`G_LA_I`–`LAO_RC`) | 10 kΩ 1 % 100 ppm/K thick film → **33.2 kΩ 0.1 % 25 ppm/K thin film**, 0603, **Vishay TNPW060333K2BEEA** (`Verify`: code composed from the TNPW scheme, not seen on a listing). Description: "LA_OFF10 timing resistor (rev 0.5 K-29: 39–62 µs lockout)" | thin film so that the band is set by the Schmitt threshold spread, not by the resistor (thick film would add ±1.95 %) | SIM-DA1 (below) |
| D5-6 | 12 | **R1256** (`G_LB_I`–`LBO_RC`) | as D5-5 | as D5-5 | SIM-DA1 |
| D5-7 | 12 | **C1232** (`LAO_RC`–GND), **C1234** (`LBO_RC`–GND) | value unchanged **1.5 nF C0G 50 V 0603**; MPN made definite and tolerance tightened to **±2 %**: **Murata GRM1885C1H152GA01D** (`Verify` code; the drawn MPN field reads "example; exact code per value UNVERIFIED") | the band below assumes ±2 % + 30 ppm/K × 45 K = ±2.2 % | — |
| D5-8 | 12 | D1206, D1207 (BAS116), U1224, U1225 (SN74LVC1G14), R1255, R1257 (100 kΩ pull-downs) | unchanged. Receivers: U1224/U1225 VT− = 0.297–0.438 × BRIDGE_3V3 (SCES351Y, 3.0 V row, as WP-D's models); D1206/D1207 still set the lockout within nanoseconds when a low side turns on | — | — |
| D5-9 | 12 | group notes `high_side`, `faults`, `latches`, `low_side` | "9–20 us" / "9 us" → **"39–62 µs"** wherever it describes `LA_OFF10`/`LB_OFF10` (G_HA/G_HB lockout, `IDLE_F` arming, P1D and DONE clocks); add: "rev 0.5 (K-3 by K-29): lockout 33.2 kΩ × 1.5 nF = 49.8 µs × ln(1/VT−) → 40.1–62.0 µs [CALC], 39.2–62.3 µs [SIM DA5]; the opposite high side starts only after both idle paths are armed, so phase 2 no longer depends on the INA240 clearing within 9 µs (both paths must clear within 36 µs) and a low side shorted after phase 1 is caught as the high side starts" | — | — |

**Band [CALC]:** τ = 33.2 kΩ × 1.5 nF = 49.8 µs; R ±0.31 % (0.1 % + 25 ppm/K × 45 K + 0.1 % life), C ±2.2 %; t = τ ×
ln(1/VT−) with VT− 0.438–0.297 → **40.1–62.0 µs**; nominal (VT− 0.38) 48 µs. **[SIM DA5 SIM-DA1, A1–A3, D4, D5]:** 39.2 µs
at −20 °C (narrow thresholds, short RC, thick-film tolerance on R: pessimistic), 45.4–46.5 µs at 27 °C, 59.6–62.3 µs at
70 °C.

**What else uses the lockout timing, and what the longer lockout does [CALC from the drawn sheet; SIM DA5]:**

| User of `LA_OFF10`/`LB_OFF10` | Effect of 39–62 µs instead of 11–18 µs |
|---|---|
| G_HB (G_HA) turn-on after phase 1 | G_LB off → G_HB on: **11.3–18.5 µs → 39.3–62.4 µs** [SIM]. HB lead before phase 2 = 500 µs firmware gap − this = **≥ 437 µs** (was ≥ 481 µs); `HB_ON50` needs 41–77 µs: met |
| Interphase gap (G_LB off → G_LA on) | **unchanged: set by the firmware's 500 µs** (CMD_LA 500 µs after CMD_LB falls). The hardware minimum the firmware must respect becomes max(lockout + `HB_ON50` = 62.4 + 77 = 139 µs, `HA_OFF150` 364 µs) = **364 µs, unchanged** (was max(18.5 + 77, 364) = 364 µs) |
| `IDLE_F` (both idle paths) | armed 39–62 µs after each low side opens; both detectors must read "no current" within **36 µs** (`idle_clear_requirement`): 38 µs passed at −20 °C [SIM A2], i.e. 5 × the slowest simulated INA240 path (7.0 µs) and 16 × the fast path (2.2 µs) |
| P1D (clocked by `LB_OFF10`) | set 39–62 µs after phase 1 ends instead of 11–18 µs; `G_LA` needs P1D, which is 438 µs before the firmware's CMD_LA; phase-1 cap fault P1F = NOR(P1C_N, P1D) acts only until P1D: a 10.0 ms firmware phase 1 + 62 µs = 10.06 ms < the cap's 10.75 ms min |
| DONE (clocked by `LA_OFF10`), and everything after it (RUN_L, RUN_D20, RUN_D1M coil, RUN_D15M `SEQ_HOLD`, `SEQ_DONE_*_N`) | DONE after CMD_LA falls: **12.3–15.6 µs → 39.2–62.4 µs** [SIM: `DONE` 73.239–73.262 ms against 73.214 ms]. Phase-2 cap fault P2F = NOR(P2C_N, DONE): 6.7 ms + 62 µs = 6.76 ms < 7.31 ms min. Coil off and `SEQ_HOLD` off are timed **from DONE**, so `coil_off_after_done` and `seq_hold_off_after_done` are unchanged; measured from the end of the pulse each is ≈ 25–48 µs later |
| `K_HOLD`, `START_OK` (use `IDLE_ANY`, not the lockout) | unchanged |
| Delivered energy, energy bands | unchanged: the pulses are bounded by G_LB/G_LA (the commands), not by the lockouts; the extra ≤ 48 µs between phases is inside the firmware's existing 500 µs gap |
| Firmware timing checks | none uses the lockout directly; anything the firmware times from the end of phase 2 to `SEQ_DONE_M_N` sees ≤ 62.4 µs instead of ≤ 18 µs (`timing.sequencer.done_after_phase2_end`, FW5-10) |

**SIM-DA1 (WP-D re-runs it on the sheet as drawn):** the whole-sheet bench with R1254/R1256 at 33.2 kΩ (DA5 cases A1–A4,
D4, D5): both phases at 27 °C and 70 °C; both phases at −20 °C with **both** detectors at 38 µs; shorted low side at the
phase-1 lead caught in 0.18 µs; fast path dead + QLA shorted in the gap: high side into the short for 2.9 µs (as rev 0.4,
against 33–41 µs with the withdrawn design). WP-D adds: single faults R1254/R1256 open (lockout held: the high side
never turns on, no phase 2 — seen at the daily bridge test), shorted (lockout ≈ 0: rev 0.3 behaviour), C1232/C1234 open or
shorted, at both corners.

**SIM-G1 / SIM-DA2 same-side double fault (WP-G runs it on sheet 13 as drawn; DA5 ran it):** with the K-29 form the
phase-2 high side starts as the slow path is armed (`tarm` = 0), so the same-side case (QLB shorted in phase 1, fast path
dead, QHB turning on at the phase-2 lead) is caught by the slow path: **69.5 mJ / 102.5 mJ** in the high side at 1,950 /
2,200 V, 263 / 340 °C pessimistic, 98 / 110 °C physical, patient < 0.1 mJ [SIM DA5 SIM-DA2 cases
`S_V1950_fastDEAD_tarm0_oc`, `S_V2200_fastDEAD_tarm0_oc`, 80 A comparator included] — the rev 0.4 result, against
13.0–14.5 J (destroyed) with the withdrawn design. WP-G: re-run `sim/rev5-da/g1_arm.cir` with `tarm=0 oc=1` for the
D and S cases on the drawn sheet 13.

## WP-E charger (sheet 10)

| # | Sheet | Part / net | Old → new | Reason | Check to run as drawn |
|---|---|---|---|---|---|
| E5-1 | 10 | U1008, U1009 `Verify`; group `stop` note | add: "TLV9031 rev H: no power-up output state. While 5V0_SYS rises, `SA_OK`/`SC_OK` may read 'below the stop' for the power-on time (20–30 µs typ, no max). CHARGE cannot follow: `CHG_G1` needs VTRANS good and the ≥ 1 ms delay (group `vtgood`), `CHARGE_EN` needs `HOLD_OK` from 09 (both held sensors, ≥ ms after 5V0_SYS), and VREF_C (4.7 µF) rises after the comparators so the stops first read 'at the stop'. The main also waits 10 ms after 5V0_SYS before `CHG_RUN` (FW5-3)." No part change | TLV9031 POR removed (research §6) | SIM-E5: `sim/rev4-wpe/stop_e1.cir` power-up: 5V0_SYS 0 → 5 V in 1 ms and in 20 ms with the capacitor at 0 V, 1,000 V and 2,000 V, both comparator outputs forced HIGH for their first 30 µs above 1.65 V; `CHG_RUN` and `CHG_SESSION` high from t = 0 (worst case): show `CHARGE` stays below 0.3 V until VTRANS-good + delay, and stops at once when the capacitor is above the stop |

## WP-F storage (sheet 11)

| # | Sheet | Part / net | Old → new | Reason | Check to run as drawn |
|---|---|---|---|---|---|
| F5-1 | 11 | **D1127, D1128, D1129, D1130, D1131, D1132** (gate-steering diodes, stacks A and B) | GP02-40 (`GP02-40-E3/54`, Vishay, "Not for New Designs") → **Yangjie R4000** (4,000 V, 0.2 A, I_RM ≤ 5 µA at 25 °C and **50 µA at 100 °C at V_RRM**, T_J 125 °C, ≈ 0.37 g; data sheet R4000 Rev 2.0 23-Jan-15, LCSC copy `https://atta.szlcsc.com/upload/public/pdf/source/20200709/C698635_5951D8E6C072E4FC6B044E36DACE3205.pdf`). Same DO-41 footprint `Diode_THT:D_DO-41_SOD81_P12.70mm_Horizontal`, same pins (1 = K, 2 = A). `Verify`: the leakage column is headed "VALUE", not explicitly "max"; the maker's own site not reached; Yangjie order code | J-10 / K-20: replacement with a published hot leakage (research §6); meets the sheet's own Verify wording exactly at its limit | SIM-F5: re-run the hold and "held" margin checks of `sim/rev4-wpf` with 50 µA per steering diode at 70 °C and 100 °C (expected unchanged: the GP02-40 was modelled with the same 50 µA at 100 °C) |

## WP-G bridge (sheet 13)

| # | Sheet | Part / net | Old → new | Reason | Check to run as drawn |
|---|---|---|---|---|---|
| G5-1 | 13 | **R1301** (R_S) | OY39GKE 3.9 Ω ±10 % 2 W (80 J) → **Ohmite 251AS120JDS 12 Ω ±5 %** (bulk ceramic, type AS, 400 J single pulse "< 10 ms", 2,500 V rated peak, 190 A "approaching rated energy", 3.5 W, Ø 11.1 × 28.6 mm max, 3.0 g body; Ohmite 100 & 200 Series rev 6/21-1). `between` unchanged (`HV_CAP_P`–`HV_BUS_RS`). `Verify`: failure mode (open vs arc) and withstand of an opened element at 2.2 kV — NOT published; joule rating at 1.8–2.2 kV across the element not separately stated; order code composed from the scheme, not seen on a listing; footprint to be drawn (axial, body Ø 11.1 × 28.6 mm, #20 AWG leads, HV creepage §B12) | K-1 / T-4: the drawn part is rated 80 J against 147–180 J [SIM] (up to 213 J [CALC] at 2,200 V, 105 µF) | CALC-G1 and SIM-G3 (below) |
| G5-2 | 13 | **R1397** (new) | as G5-1, `HV_CAP_P`–`HV_BUS_RS` | three in parallel = **4.0 Ω (3.8–4.2 Ω)**; hottest element ≤ 79 J of 400 J, ≤ 168 A, ≤ 1,917 V [CALC DA5] | as G5-1 |
| G5-3 | 13 | **R1398** (new) | as G5-1, `HV_CAP_P`–`HV_BUS_RS` | as G5-2 | as G5-1 |
| G5-4 | 13 | group `series` note | R_S = R1301 ∥ R1397 ∥ R1398 = 4.0 Ω; per adult shock at 25 Ω ≈ 24.2 J into the bank, ≤ 8.6 J in the hottest element [CALC]; one element open → 6.0 Ω (5.7–6.3 Ω): shock energy −6.3 % at 25 Ω … −1.1 % at 175 Ω, latent (no self-test sees it; HARDWARE_DESIGN v0.5 §V5.1); a later case-B dump then puts ≤ 121 J into each remaining element [CALC]. TCR "+0.0 to −0.08 %/°C" (type AS) replaces the OY's −0.13 %/°C | — | — |
| G5-5 | 13 | **R1327** | 1.2 kΩ → **1.0 kΩ** 1 % 0603 (`LSD_0V`–`LSD_N5V`) | K-9: −5 V preload 4.75 mA at −4 % rail and +1 % resistor (was 3.96 mA) against the MGJ2's 10 % minimum load (4.0 mA); 25 mW nominal, 39 mW at 1.25 × rail, 0603 100 mW [CALC] | update the preload note in group `lssupply`; the WP-G preload arithmetic re-run |
| G5-6 | 13 | **D1301, D1302** (MSC090SDA330B2) | datasheet URL → `https://ww1.microchip.com/downloads/aemDocuments/documents/sic/ProductDocuments/DataSheets/MSC090SDA330B2-SiC-Schottky-Diode-Datasheet.pdf` (DS00004450C, rev C 01/2025); description: **I_RM ≤ 95 µA** at 3,300 V / 25 °C (was "≤ 200 µA"); 6.2 g typ; C_J 361 pF at 1,100 V, 256 pF at 2,200 V (typ). `Verify`: **pinout CONFIRMED** (data sheet front page: "CATHODE (PIN 1, BACKSIDE)", "ANODE (PIN 2)"; drawn 1 = K, 2 = A, tab = K: matches); remaining `Verify` = T-MAX footprint only | N-4 / K-20 (research §2) | none (no electrical change) |
| G5-7 | 13 | `[contract §2]` | R_S row: R1301 → R1301, R1397, R1398 | — | build |

**CALC-G1 (WP-G):** from the drawn parts: energy share of the lowest-resistance element (three ±5 % parts), its peak
current and voltage in a full dump from 2,200 V and from the latch top 2,140.0 V with C = 105 µF and 0.6–0.8 Ω of
other path resistance, with all three present and with one open; per-shock energy at 25 and 175 Ω. DA5 `out/calc.txt`
gives 71–79 J / 157–168 A / ≤ 1,917 V (three present), 111–121 J / 166–175 A / ≤ 2,000 V (one open) [CALC].
**SIM-G3 (WP-G):** re-run `sim/rev4-wpg/g3_dump.cir` (case B) with the three-element bank (and with one element open):
report energy into each element, peak current per element, and the patient energy (expected < 1 nJ, unchanged).
**SIM-G1 is unchanged by rev 0.5 at the phase-1 lead** (no low side has been on before it, so both lockouts are already released);
the phase-2-lead double faults (D and S cases, `tarm=0 oc=1`) are ordered in the WP-D sheet-12 section above (HARDWARE_DESIGN v0.5 §V5.3).

---

## Firmware changes (FW5-1 … FW5-12)

**Status (9 Dec 2026): all twelve done in firmware batches 1–3** (`firmware/REV5_NOTES.md`; 685 passed, 0 failed, 7 ignored on the integrator's run of main). Follow-ups from the fourth review (K-38, K-42, K-44, K-47, K-48) are in `03-rev5-integration.md`.

Each item is small enough for one agent. Figures come only from `system-figures.toml` issue 4 through
`aed_types::figures` (regenerated in this change; the firmware's guard tests will fail until FW5-1 is done, as
intended). Simulation only; nothing here touches hardware.

| No. | What the firmware must do | Source |
|---|---|---|
| FW5-1 | Move to figures issue 4: update the issue guard, replace every typed constant the table now holds (actuation latencies, `seq_hold_off_after_done`, the three injection-node thresholds, `i_shock_offset_noise_low`, `current_present`, `rate_low_voltage`, `test_load` band, `bridge_test_reading`/`_true`), and re-run the "does it shock" set with the new limits. Un-ignore DS-9 against the new `stop_miss_adult` max 2,055.3 V | K-27, R-1…R-6 |
| FW5-2 | HAL: three new main inputs `CHILD_OK_RB_N` (PE8), `DRY_OK_RB_N` (PE10), `LOWV_OK` (PE12), plain GPIO inputs (never AF1); plant (`aed-sim`): model U944 (inverting open drain, high when 5V0_SYS is off), R436/R437, and `LOWV_OK` to the main | K-2 **Amended 9 Dec 2026 (as drawn):** the plant's pull-ups R436/R437 are **47 kΩ** and the gate defaults R984/R986 **47 kΩ** (contract issue 7) |
| FW5-3 | Power-up waits (TLV9031 POR removed) — **amended 9 Dec 2026 to the drawn sheets' simulations (WP-C SIM-C5, WP-E SIM-E5; figures issue 5 `[timing.powerup]`)**: the **supervisor** gives no `PERMIT_CLK`, `TEST_PERMIT_CLK` or `OVP_RST` edge until ≥ 10 ms (`supervisor_permit_delay`) after 3V3_SUP is up, and makes its cross-check of `CHILD_V_OK` against its own reading (high below 1,235 V, low above 1,268 V) **no earlier than 15 ms** after 3V3_SUP is up (`supervisor_child_v_ok_check_delay`; the false-OK window is up to 10.4 ms, `child_v_ok_powerup_window`). The **main** raises no `CHG_RUN` until ≥ 10 ms after **5V0_SYS is good** (`main_chg_run_delay`; counted from the rail, not from `EN_5V0`) and checks `CHG_STOP_A_N`/`CHG_STOP_C_N` against its own reading before every charge (the FW-5 check; they may read "not stopped" for `stop_readback_valid_after_5v0`). | §V5.5 |
| FW5-4 | Readback checks RB-1…RB-6 exactly as HARDWARE_DESIGN v0.5 §B14.6 (switch-on, every charge above 65 V reading, daily T-10 with a ≤ 50 ms `DRY_RUN` pulse by the supervisor and no permit, weekly full charge in ADULT after `CHILD_V_OK` fell, before every rescue `SHOCK_REQ`); each failure → not ready / "fault, give CPR" as the other gate faults | K-2 |
| FW5-5 | Supervisor: the ≤ 50 ms `DRY_RUN` pulse of RB-4 on a new link request (no permit or test permit may be given while it is high and the capacitor reads ≥ 50 V; lowered on link loss) | K-2, C-2 |
| FW5-6 | Low-voltage bridge test (FW-14) from `bridge.bridge_test_reading` (31 V, accept 18–34 V) and `thresholds.bridge.current_present` (50 mA); keep the bleed-back through the main's own path; the charge stop on this test may overshoot by ≤ 2 ms × `rate_low_voltage` + `cycle_overshoot_low_voltage` (≤ 10.3 V bound) | K-24, C-5 |
| FW5-7 | Rule P-7 (relay release, K-25): lower `RELAY_CMD` at the **earlier** of (`SEQ_DONE_M_N` + 2 ms with `I_SHOCK` < 1 A) and `SEQ_DONE_M_N` + `seq_hold_off_after_done` max (16.2 ms); withdraw both consents at the end as now (never hold them to extend the coil). If `I_SHOCK` ≥ 1 A at done + 2 ms: record "current after the end", release both discharge holds at once, no further shock, not ready. Re-enable the set-aside test with this expectation (the hardware, not the firmware, opens the relay below the idle threshold; the firmware must report it) | K-25 |
| FW5-8 | T-6 with `OVP_RST` held high (already built, C-3): keep; add the timing rule: `OVP_RST` rises at the re-hold and `OVP_TEST`/`CHG_RUN` rise **≥ 20 ms later** (the 8–14 ms coupling decay must be over, or a healthy latch is held clear at the trip); `OVP_RST` low only after `OVP_TEST` is low; the reset edge afterwards only after both readings read empty for `OVP_RESET_EMPTY_MS` | K-26 |
| FW5-9 | ADS1220 (main chain): continuous conversion at ≥ 1,000 SPS (`sensors.main_adc_data_rate`); the plant's main reading lag from `main_reading_lag_calc` (4.5 ms) instead of the 5 ms requirement | K-21 |
| FW5-10 | Plant: sheet 12's leg lockouts as ordered (K-29 form): `timing.sequencer.leg_lockout` 39.2–62.3 µs for the opposite high side, both idle paths, P1D and DONE; `done_after_phase2_end` 39.2–62.4 µs; the firmware's 500 µs inter-phase gap stays ≥ `interphase_gap_min` (364 µs); any check timed from the end of phase 2 to `SEQ_DONE_M_N` uses the new figure. Confirm T-12's lead runs still trip (their injections come ≥ ms after any low side) | K-3 / K-29 |
| FW5-11 | "Does it shock" set — **amended 9 Dec 2026 (R_S drawn as four 251AS 16 Ω)**: add a scenario with R_S = `series_resistor_one_open` (**5.33 Ω, 5.07–5.60 Ω**) at 25 Ω and 175 Ω; expected energy **−5.1 … −5.8 % (25 Ω), −1.1 … −1.2 % (175 Ω)** against the plan [SIM WP-G G6], inside ±15 %; no firmware detection is required. (The −6.3 / −1.1 % first written here were for three elements and had the pulse-length effect's sign wrong.) | K-1 |
| FW5-12 | K-28: the **supervisor's own** firmware over-voltage limits become **2,025 V (adult) / 1,200 V (child) reading** (`windows.*.overvoltage_limit_reading_supervisor`); the main keeps 2,030 / 1,205 V. Re-run the band-ordering and "does it shock" tests (the `fault_always_leads_to_continue_cpr_prompt` expectation of review 3 T-1 may change again: which protection acts first) | K-28 |

---

## §R16 What the read-through against the sheets found and corrected (9 December 2026)

1. **The planned readback part was a non-inverting SN74LVC2G07 (contract issue 5 "Planned for issue 6").** With it, a
   dead or unpowered readback reads "passing", the very state the check looks for, so a dead readback would hide
   the fault it exists to find. Changed to the inverting **SN74LVC2G06** (D5-1); the net names `…_RB_N` then mean
   "low = passing", like `HOLD_RB_*_N` (low = held).
2. **Review 3's check "at switch-on with `DRY_RUN` low, `DRY_OK` must read high (finds U941 stuck low)" cannot find
   it.** At switch-on the capacitor is empty, so `LOWV_OK` is high and `DRY_OK` = `DRY_N` OR `LOWV_OK` is high even
   with U941 stuck low. The check must run with the capacitor above ≈ 65 V reading (`LOWV_OK` low): moved to the daily
   T-10 charge (RB-4).
3. **Pin choice:** the pins free in `specs/04` are listed "unused"; PA9–PA12, PB6/PB7, PB10, PB12–PB15, PC10/PC11 are
   bootloader pins of the STM32U5 family [BK, AN2606 not re-read] and PA15/PB4 carry debug pulls, so PE8, PE10, PE12
   were taken (their only alternate function of note is TIM1_CHxN in AF1, which the firmware never selects there).
4. **Reference designators:** 04 R435, 09 U943 / R991 / C973, 12 U1279 / R6239 / C6203 / D1218, 13 R1396 are the
   highest drawn; the new numbers follow them. `R1301` keeps its contract number.
5. **`LOWV_OK` default:** R949 100 kΩ to GND on 09 already exists; 04 therefore reads through R438 in series with no
   pull of its own (R8: one default per net).
6. **The K-3 change (K-29 form) adds no part and no net**: R1254, R1256, C1232, C1234 exist with the values quoted (10 kΩ, 1.5 nF) and the nets quoted (checked by `sim/rev5-da/r16_check.py`); the withdrawn separate-arming rows (U1280–U1282, R6240–R6243, C6204–C6207, D1219) are no longer ordered.
7. **The integrator's scope named the second K-24 bound "≈ 18–39 V true"**; the firmware's accepted reading band
   (18–34 V) is added to the table as `bridge_test_reading` so that both numbers have one source.
