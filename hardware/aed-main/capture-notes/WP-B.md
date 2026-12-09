# WP-B capture notes — controllers (sheets 04 and 05)

> **NOT FOR CONSTRUCTION — unreviewed design.** These notes and the pin tables they describe were written with AI
> assistance and have not been reviewed by a qualified electronics or medical-device engineer. Nothing here tells
> anyone to build, power or program anything (SAFETY.md §2a, CLAUDE.md rule 2). Nothing here is safe or ready for use
> on a person or animal.

Captured 27 November 2026 against contract issue 2 and `docs/HARDWARE_DESIGN.md` v0.2. Pin tables:
`hardware/aed-main/specs/04_main_mcu.toml`, `hardware/aed-main/specs/05_supervisor_mcu.toml`. Custom symbols:
`hardware/lib/src/aed_mcu.toml` (MCXA153VLH, CY15B104QN-50SXI). Build: `bash tools/build.sh` passes with zero ERC
errors; every accepted ERC finding is listed with its reason in the two specs (§13 below).

Tags as in the design document: **[CALC]** arithmetic shown, **[EST]** estimate with its basis, **[UNVERIFIED]**
looked for and not confirmed.

Revised 27 November 2026 to design revision 0.3 / contract issue 3: see the next section. Sections 1–13 below
describe the issue-2 capture; where they disagree with "Revision 0.3", the revision section wins.

Revised 4 December 2026 to design revision 0.4 / contract issue 4: see "Revision 0.4" directly below. Where the
older sections disagree with it, "Revision 0.4" wins.

Revised 9 December 2026 to design revision 0.5 / contract issue 6: see "Revision 0.5" directly below. Where the
older sections disagree with it, "Revision 0.5" wins.

---

## Revision 0.5 (contract issue 6, change order `rev5-changes.md` section WP-B, rows B5-1…B5-8)

**NOT FOR CONSTRUCTION — unreviewed design.** Paper design only; nothing here was built, powered or measured. The
one check ordered (CALC-B1) is a calculation from the makers' maximum figures, in `sim/rev5-wpb/` (`run.sh`,
`calc_b1.py`, `notes.md`, `out/summary.txt`). Sheet 05 (supervisor) does not change in this revision.

### In plain language

Review 3 found that two parts of the shock-permission circuit on sheet 09 could fail in a way that silently stops
every shock, and that the "capacitor is nearly empty" signal `LOWV_OK` was read by nobody, so its failure would never
be noticed. Revision 0.5 lets the main controller **see** those three signals so its self-checks can catch the
failures:

- `CHILD_OK_RB_N` (pin PE8): **low** means the child-energy gate is letting a shock through; **high** means it is
  blocking — or the read-back chip is dead, missing, or unpowered. A broken read-back therefore looks like
  "blocking", which the switch-on check notices, rather than "fine", which would hide the very fault it is there for.
- `DRY_OK_RB_N` (pin PE10): the same for the self-test ("dry run") gate.
- `LOWV_OK` (pin PE12, through a 100 kΩ resistor): **high** means the capacitor is below about 50–57 V.

Each of the two read-back lines needs a resistor on this sheet to pull it high when the chip on sheet 09 lets go.
The change order said 100 kΩ. Checking it against the chip maker's worst-case figure showed that 100 kΩ could leave
the "high" level just short of what the controller is guaranteed to read as high at the bottom of its supply range,
so in the worst case a "blocking" gate might not read clearly as blocking. I used **47 kΩ** instead, which reads
clearly in every case (details below, departure DEP-B5-1).

### Read-through against the sheet before drawing ("cannot be drawn as written")

Every row was read against `specs/04_main_mcu.toml` at 3f0238f before drawing.

- B5-1…B5-3: pins 59 PE8, 63 PE10, 65 PE12 were `NC` ("unused") on the sheet: free. Confirmed.
- B5-4…B5-6: R436, R437, R438 are free numbers (R435 is the highest drawn). Confirmed.
- B5-7: `LOWV_OK` is already a global net on 07 and 09 (R949 on 09); `CHILD_OK_RB_N`, `DRY_OK_RB_N` are new.
- **Nothing that cannot be drawn.** One row draws but does not meet its own check (B5-4/B5-5 with 100 kΩ fails
  CALC-B1 at the makers' maximum leakage): drawn differently, see departures.

### Changes applied

| # | What | As drawn |
|---|---|---|
| B5-1 | U401 pin 59 PE8 `NC` → `CHILD_OK_RB_N`, plain GPIO input (never AF1 = TIM1_CH1N) | done |
| B5-2 | U401 pin 63 PE10 `NC` → `DRY_OK_RB_N`, plain GPIO input (never AF1 = TIM1_CH2N) | done |
| B5-3 | U401 pin 65 PE12 `NC` → `LOWV_OK_M` (local), plain GPIO input (never AF1 = TIM1_CH3N, never AF5 = SPI1_NSS) | done |
| B5-4 | R436 `CHILD_OK_RB_N`–3V3_MAIN | **47 kΩ** 1 % 0603 Yageo RC0603FR-0747KL (departed from 100 kΩ, DEP-B5-1) |
| B5-5 | R437 `DRY_OK_RB_N`–3V3_MAIN | **47 kΩ** as R436 (DEP-B5-1) |
| B5-6 | R438 100 kΩ RC0603FR-07100KL in series `LOWV_OK`–`LOWV_OK_M` (R7); no pull on 04 (R949 on 09) | done |
| B5-7 | `[nets] global` += `CHILD_OK_RB_N`, `DRY_OK_RB_N`, `LOWV_OK`; `LOWV_OK_M` local | done |
| B5-8 | group notes `mcu`, `pulls`: the three lines, polarity, checks RB-1…RB-6, pin budget 84 → 87 of 114 | done; header and `source` now cite v0.5 / issue 6 |

### Pin check against DS13086 (Rev 10, July 2024, Table 27 pp. 116–117, LQFP144 non-SMPS column; Table 28)

| Pin | Name | I/O structure | After reset | "(boot)" | Alternate / additional functions of note |
|---|---|---|---|---|---|
| 59 | PE8 | **FT_h** | "-" (analog) | **none** | TIM1_CH1N (AF1), MDF1_CKI2, FMC_D5, SAI1_SCK_B; additional **WKUP7** (wake-up pin; disabled unless firmware enables it) |
| 63 | PE10 | **FT_hav** | "-" | **none** | TIM1_CH2N (AF1), ADF1_SDI0, MDF1_SDI4, TSC_G5_IO1, OCTOSPIM_P1_CLK, FMC_D7, SAI1_MCLK_B |
| 65 | PE12 | **FT_ha** | "-" | **none** | TIM1_CH3N (AF1), **SPI1_NSS (AF5, not marked "(boot)"**: the bootloader's SPI1_NSS(boot) is on PA4), MDF1_SDI5, TSC_G5_IO3, OCTOSPIM_P1_IO0, FMC_D9 |

All three are 5 V-tolerant (FT), none has a bootloader role, all were free. The full list of "(boot)" functions in
the data sheet (DM, DP, FDCAN1, I2C1–3, SPI1–3, USART1–3) contains none of them. **Firmware rule:** TIM1 drives
`CMD_HA/LB/HB/LA` on PE9/PE11/PE13/PE14; its complementary outputs CH1N–CH3N must never be enabled (TIM1 `CCxNE` = 0)
and these three pins must stay in GPIO input mode, or the timer would drive the read-back lines.

### CALC-B1 results (`sim/rev5-wpb/out/summary.txt`) [CALC from SPEC maxima]

Receiver: STM32U585 VIL ≤ 0.3 × VDD, VIH ≥ 0.7 × VDD (DS13086 Table 95, tested rows; 0.94 / 2.19 V at 3.135 V);
input leakage ≤ 150 nA for FT_h/FT_ha/FT_hav at VIN ≤ VDD (Table 95; "specified by design, not tested").

| Line | Corner | Level at the pin | Threshold | Margin |
|---|---|---|---|---|
| `CHILD_OK_RB_N` / `DRY_OK_RB_N`, **47 kΩ as drawn**, high (U944 off, worst leakage 10 µA + 0.15 µA) | 3.135 / 3.300 / 3.465 V | ≥ 2.651 / 2.816 / 2.981 V | VIH 2.194 / 2.310 / 2.425 V | ≥ 0.46 V |
| same, low (U944 on, sinks ≤ 75 µA, inside the 100 µA row) | all | ≤ 0.100 V | VIL 0.940–1.039 V | ≥ 0.84 V |
| same with the change order's **100 kΩ**, high | 3.135 / 3.300 / 3.465 V | 2.105 / 2.270 / 2.435 V | 2.194 / 2.310 / 2.425 V | **−0.089 / −0.040 / +0.010 V** |
| same with 100 kΩ and DA5's assumed 1 µA leakage, high | 3.135 V | 3.018 V | 2.194 V | 0.82 V |
| `LOWV_OK_M`, high (LMV761 VOH ≥ V+ − 0.35 V at 2 mA; load ≤ 40 µA) | 3.135–3.465 V | ≥ 2.770 V | ≤ 2.425 V | ≥ 0.57 V |
| `LOWV_OK_M`, low (VOL ≤ 0.25 V) | all | ≤ 0.265 V | ≥ 0.940 V | ≥ 0.67 V |

Sources: SN74LVC2G06 SCES307K (rev. Nov 2026) §5.5 (VOL ≤ 0.1 V at 100 µA; Ioff ±10 µA, the only published bound on
an off output's leakage); LMV761 SNOS998I §6.6 (2.7 V table, 25 °C limits); resistor 1 % + 100 ppm/K × 45 K.

### Problems found (most serious first)

1. **The ordered 100 kΩ pull-ups do not meet CALC-B1 at the makers' maximum leakage** (above). The SN74LVC2G06
   data sheet gives no leakage figure for an "off" output while powered; the only published bound is Ioff ±10 µA.
   DA5 used 1 µA, which is not a maker figure. In the failing case a "blocking" gate (or a dead read-back) would sit
   in the controller's undefined band, between "passing" and "blocking". Fixed on this sheet by 47 kΩ (DEP-B5-1).
   Real parts leak far less (nanoamps typical); the failure is of the guarantee, not a predicted behaviour.
2. **The same arithmetic applies to the older 100 kΩ pull-ups on this sheet that read SN74LVC1G07/2G07 open-drain
   outputs** (same family, same Ioff ±10 µA as the only bound): R408/R409/R431/R432 (`HOLD_RB_*_N`, U915/U935 on 09),
   R433/R434 (`CHG_STOP_*_N`, U1012 on 10), `MODE_HW_RB_N` (U1006 on 10), R415/R416/R417 (`SEQ_*_M_N`,
   `BR_FAULT_N`, U1260/U1262 on 12). For those, a false "low" would read "held / stop acted / done / fault": not
   changed here (outside the revision-0.5 scope, "nothing else changes"); **integrator to decide** whether to move
   them to 47 kΩ as well or to accept a stated leakage assumption (contract and WP-D/E models would change).
3. **SN74LVC2G06 pin table typo in SCES307K Table 4-1** (WP-D's part, for information): it lists pin 3 "2A" as
   "Ground Pin" and pin 2 "GND" as "Input channel 2"; the pinout figures (DBV/DCK/DRY/DSF) show 1 = 1A, 2 = GND,
   3 = 2A, 4 = 2Y, 5 = VCC, 6 = 1Y, which matches the change order's D5-1.
4. **Supply current:** with 47 kΩ each read-back line draws ≤ 75 µA (≤ 0.26 mW) while its gate passes and 5V0_SYS is
   up, against ≤ 35 µA with 100 kΩ; nothing flows while 5V0_SYS is off (U944 Ioff) [CALC].

### Departures from the change order

- **DEP-B5-1 (B5-4, B5-5): R436 and R437 are 47 kΩ (Yageo RC0603FR-0747KL), not 100 kΩ.** Reason: CALC-B1 with
  the data sheets' maximum leakages (SN74LVC2G06 Ioff 10 µA + STM32 150 nA) leaves 2.105 V at 3V3_MAIN = 3.135 V
  against VIH 2.194 V. With 47 kΩ the high level is ≥ 2.651 V and the low-state current ≤ 75 µA stays inside the
  data sheet's VOL ≤ 0.1 V row (100 µA). Open, unpowered or U944 dead still reads high = "blocking" (R11);
  one pull-up per net on the reader's sheet (R8) unchanged. **Consequences for others:** contract issue 6 §0 and §5
  rows (R436/R437 "100 kΩ"), HARDWARE_DESIGN §V5.2, WP-D's SIM-D2 model of the pull-ups, and FW5-2's plant model
  (R436/R437) should read 47 kΩ. 32 kΩ or less would push the sink current past the 100 µA VOL row; 47 kΩ is the
  standard value with margin both ways.

### Figures to change in system-figures.toml

None. No figure in `system-figures.toml` is set by sheet 04 (the pin budget, 87 of 114, is not a figure there;
contract issue 6 already states 87).

### Temporary ERC acceptances (integrator: remove when the far sheets are redrawn)

None added. `CHILD_OK_RB_N` and `DRY_OK_RB_N` each meet two pins on this sheet (U401 pin + pull-up), so ERC does not
flag them while 09 lacks U944; `tools/xcheck.py` lists them as single-sheet nets until WP-D's sheet 09 lands.
`LOWV_OK` already exists on 07 and 09. (Build result below.)

### Unverified items

- SN74LVC2G06: no powered off-state output leakage is published; 10 µA (Ioff) is assumed as the bound.
- STM32U585 input leakage 150 nA and the VIL/VIH "by design" rows: specified by design, not production tested.
- LMV761 output swing: 25 °C limits from the 2.7 V table only; applied at 3.1–3.5 V and −20…70 °C (load ≤ 40 µA
  against a 2 mA test condition).
- Yageo RC0603FR-0747KL: code composed from the RC series scheme (same scheme as the drawn RC0603FR-07100KL); not
  looked up on a listing.
- RM0456 (reference manual) not opened: TIM1 complementary outputs inactive by default (CCxNE reset value 0) is the
  usual STM32 behaviour, not checked here.

### Sources read for this revision

| Document | Revision | Parts read |
|---|---|---|
| ST DS13086, STM32U585xx | Rev 10, July 2024 (copy fetched 4 Dec 2026) | Table 27 rows PE7–PE13 and PA4, every "(boot)" marking; Table 28 PE8/PE10/PE12; Table 95 (I/O static characteristics) |
| TI SN74LVC2G06 | SCES307K, revised Nov 2026 (fetched 9 Dec 2026 from ti.com) | §4 pinout, §5.3, §5.5, §7.3 |
| TI LMV761/762 | SNOS998I, Oct 2015 | §6.4, §6.6 |
| `rev5-changes.md`, `contract.md` issue 6, HARDWARE_DESIGN v0.5 §B14.6, §V5.2, `sim/rev5-da/out/summary.txt` (K-2 levels) | — | WP-B rows, CALC-B1 |

### Build

`bash tools/build.sh`: **BUILD OK** (exit 0); whole-design ERC 0 errors, 0 unaccepted warnings (25 accepted, all
pre-existing: 24 footprint links, 1 pin-to-pin); netlist round trip 843 nets, 4,511 pin connections match the specs;
sheet 04 now 82 parts. `python3 tools/xcheck.py` (exit 0) lists `CHILD_OK_RB_N` and `DRY_OK_RB_N` as single-sheet
nets on 04, as expected until sheet 09 gains U944 (WP-D). `sim/rev5-wpb/run.sh`: 0 level failures as drawn.

---

## Revision 0.4 (contract issue 4, change order `rev4-changes.md` section WP-B)

**NOT FOR CONSTRUCTION — unreviewed design.** Paper design only; nothing here was built, powered or measured.
No simulation is listed for this package and none was run. Pin facts below were read from the makers' datasheets
on 4 December 2026 (sources at the end of this section).

### In plain language

The two controllers each get a handful of new wires so that the safety changes of revision 0.4 can be checked by
software as well as enforced by hardware:

- The **main controller** can now see when the charger's own hardware has stopped the charge, once for the adult
  stop (`CHG_STOP_A_N`) and once for the child stop (`CHG_STOP_C_N`); a broken wire reads "not stopped yet", which
  the firmware turns into a fault if the voltage keeps rising. It gets one new output, `CHG_TEST`, which shrinks
  the charger's stop points to about 349 V / 204 V for a daily low-voltage check of the stops. And it can read the
  supervisor's new `DRY_RUN` line, so it will not ask for a real shock while the supervisor is in a test.
- The **supervisor** gets four new outputs: `DRY_RUN` (a self-test step is running) and three test-injection lines
  `BTI_OC`, `BTI_IF`, `BTI_IS` that make the shock bridge's three over-current detectors fire on purpose during a
  low-voltage self-test. It gets one new input, `CHILD_V_OK`, so its weekly test can see the voltage at which the
  new child delivery gate switches.
- The three sequencer timing lines into the main controller are now all measured by the **same hardware timer**
  (TIM5), so the self-test can time the shock phases from the hardware edge to better than a microsecond instead
  of relying on software reaction time. Two of the three were already on pins of that timer, so they did not move.
  The third, the fault line `BR_FAULT_N`, must stay where it is as well, because its pin is also the emergency
  "stop all bridge commands" input of the timer that drives the bridge, and a pin can only do one of those jobs.
  So `BR_FAULT_N` now goes to **two** pins: the existing one (emergency stop) and a new one on the timer (timing).
  That costs one more pin than the change order counted (see the departure below).
- Every new output is "off" while its controller is starting up or held in reset: the controller's pins float
  then, and a resistor on the receiving sheet holds each line in its harmless state. Those resistors are all named
  in the contract (checked below).

### Changes applied

| # | Sheet | What | Designators and pins |
|---|---|---|---|
| B-1 | 04 | New inputs `CHG_STOP_A_N`, `CHG_STOP_C_N`, pull-ups 100 kΩ to 3V3_MAIN | **U401 pin 28 PC2**, **pin 29 PC3**; **R433** (`CHG_STOP_A_N`), **R434** (`CHG_STOP_C_N`), Yageo RC0603FR-07100KL (0603, as R431 is actually drawn; see departure DEP-B2) |
| B-2 | 04 | New output `CHG_TEST`, push-pull; default 100 kΩ to GND on 10 (R1046) | **U401 pin 116 PD2** |
| B-3 | 04 | New input `DRY_RUN` through **R435 100 kΩ** series (R7); no pull here (default R982 on 09) | `DRY_RUN` → R435 → local net `DRY_RUN_M` → **U401 pin 100 PA8** |
| B-4 | 04 | `SEQ_ACT_M_N`, `SEQ_DONE_M_N`, `BR_FAULT_N` on input-capture channels of one timer, **TIM5** | `SEQ_ACT_M_N` stays **pin 20 PF8 = TIM5_CH3**; `SEQ_DONE_M_N` stays **pin 21 PF9 = TIM5_CH4**; `BR_FAULT_N` **added on pin 35 PA1 = TIM5_CH2** and **kept on pin 68 PE15 = TIM1_BKIN** (departure DEP-B1) |
| B-5 | 05 | New push-pull outputs `DRY_RUN`, `BTI_OC`, `BTI_IF`, `BTI_IS` on 3V3_SUP | `DRY_RUN` **U501 pin 31 P3_30**; `BTI_OC` **pin 23 P2_13**; `BTI_IF` **pin 24 P2_16**; `BTI_IS` **pin 30 P3_31** |
| B-6 | 05 | New input `CHILD_V_OK` through **R519 100 kΩ** series (R7); default R981 on 09 | `CHILD_V_OK` → R519 → local net `CHILD_V_OK_S` → **U501 pin 15 P2_1**; R519 Yageo RC0603FR-07100KL |
| B-7 | 05 | `OVP_TEST` keeps P3_13 (pin 37); pin comment and the "ovp" group note now give the issue-4 meaning (high = threshold lowered to ≈ 302 V; two series BSS138 gates + R813 on 08) | — |
| B-8 | 04, 05 | Pin budget (below) | — |
| — | 04, 05 | Headers and `source` lines cite design v0.4, contract issue 4, `rev4-changes.md`; new nets added to each sheet's `global` list under the exact contract names | — |

### Final pin assignments for the firmware (issue-4 lines and the B-4 timer)

| Net | Controller | Pin (package pin) | Peripheral function | Direction, active level, reset state |
|---|---|---|---|---|
| `SEQ_ACT_M_N` | main U401 | PF8 (20) | **TIM5_CH3**, AF2, input capture, falling edge = sequence started | in; low = active; analog/high-Z from reset, R415 100 kΩ up |
| `SEQ_DONE_M_N` | main U401 | PF9 (21) | **TIM5_CH4**, AF2, input capture, falling edge = done | in; low = done; R416 100 kΩ up |
| `BR_FAULT_N` (timing) | main U401 | PA1 (35) | **TIM5_CH2**, AF2, input capture, falling edge = fault latch | in; low = fault; R417 100 kΩ up (same net) |
| `BR_FAULT_N` (stop) | main U401 | PE15 (68) | **TIM1_BKIN**, AF1 (forces TIM1 CH1–CH4 = `CMD_*` inactive) + EXTI15 | in; low = fault; unchanged |
| `CHG_STOP_A_N` | main U401 | PC2 (28) | GPIO input (polled; EXTI2 is taken by PB2) | in; low = adult stop acted; R433 100 kΩ up |
| `CHG_STOP_C_N` | main U401 | PC3 (29) | GPIO input (polled; EXTI3 is taken by PE3) | in; low = child stop acted; R434 100 kΩ up |
| `CHG_TEST` | main U401 | PD2 (116) | GPIO output, push-pull | out; high = test ratio; high-Z from reset, R1046 100 kΩ to GND on 10 |
| `DRY_RUN` (read-back) | main U401 | PA8 (100) via R435 | GPIO input (polled) | in; high = supervisor dry run; R982 100 kΩ to GND on 09 |
| `DRY_RUN` | supervisor U501 | P3_30 (31) | GPIO output (ALT0), push-pull | out; high = dry run; Default DIS, R982 on 09 |
| `BTI_OC` | supervisor U501 | P2_13 (23) | GPIO output (ALT0), push-pull | out; high = inject 80 A comparator; Default DIS, R1390 on 13 |
| `BTI_IF` | supervisor U501 | P2_16 (24) | GPIO output (ALT0), push-pull | out; high = inject fast 3 A comparator; Default DIS, R1391 on 13 |
| `BTI_IS` | supervisor U501 | P3_31 (30) | GPIO output (ALT0), push-pull | out; high = inject slow 5 A comparator; Default DIS, R1392 on 13 |
| `CHILD_V_OK` | supervisor U501 | P2_1 (15) via R519 | GPIO input (ALT0) with GPIO interrupt on the falling edge (T-11); CT_INP17 (ALT4) available if a timer capture is wanted | in; high = below the child ceiling; R981 100 kΩ to GND on 09 |
| `OVP_TEST` | supervisor U501 | P3_13 (37) | GPIO output (ALT0), push-pull (unchanged pin) | out; high = OVP threshold ≈ 302 V; R813 on 08 |

Firmware notes that follow from this table (for FW-9, FW-11, FW-15, FW-16; nothing in firmware is edited here):

1. TIM5 is a 32-bit general-purpose timer (DS13086 Table 20). Any timer clock ≥ 1 MHz gives ≤ 1 µs per count,
   ten times better than the 10 µs the change order asks [CALC]; at 1 MHz the 32-bit counter wraps after
   2³² µs ≈ 71.6 min [CALC], far beyond a 25 ms sequence. The input synchroniser and digital filter add a few
   timer-clock periods of delay, the same on all three channels, so they cancel in a difference of two edges
   [EST; RM0456 timer chapter not opened].
2. All three FW-9 timings are between **falling** edges (active-low lines pulled low by the open-drain outputs on
   12), which are driven and fast. Rising edges (release) are set by the 100 kΩ pull-up and the line
   capacitance: τ ≈ 100 kΩ × ≈ 20 pF ≈ 2 µs [EST: pin + trace + driver output capacitance, not measured].
   Measure from falling edges only.
3. **PF7 (`MODE_CHILD_N`) is also TIM5_CH2 in AF2.** It must stay a plain GPIO input, or TIM5_CH2 would have two
   pin sources. Likewise PA1 must never be set as an output (it shares `BR_FAULT_N` with PE15) and its extra
   functions TAMP_OUT4 / WKUP3 must stay disabled.
4. The TIM1 break on PE15 is unchanged: a sequencer fault still forces `CMD_HA/LA/HB/LB` inactive in hardware,
   independent of the capture.
5. `CHG_STOP_A_N`/`CHG_STOP_C_N` are polled (their EXTI lines are shared with `PWR_BTN_M_N` and `CHGR_INT_N`).
   A 1 ms poll during the T-10 ratio test charging at a few hundred V/s puts < 1 V of timing error on the recorded
   voltage [EST: charging rate order of magnitude from the charge-time figures, not recomputed here].

### Checks against the datasheets

**B-4, main controller timer (ST DS13086 Rev 10, July 2024; Table 28 "Alternate function AF0 to AF7", Table 27
"pin definitions", Table 20 "Timer feature comparison").**

- Table 28: PF8 AF2 = TIM5_CH3; PF9 AF2 = TIM5_CH4; PA1 AF1 = TIM2_CH2, **AF2 = TIM5_CH2**; PA0 AF2 = TIM5_CH1
  (taken: `RTC_INT_M_N`); PF6 AF2 = TIM5_CH1 (taken: `HOLD_RB_B_N`); PF7 AF2 = TIM5_CH2 (taken: `MODE_CHILD_N`,
  stays GPIO); PA2/PA3 AF2 = TIM5_CH3/CH4 (bootloader pins, avoided). PH10–PH12 and PI0 also carry TIM5
  channels but are not bonded in LQFP144 (U401's pin table has only PH0, PH1, PH3). PE15 AF1 = TIM1_BKIN
  (unchanged).
- Table 27: PA1, LQFP144 pin 35, I/O type FT_hat, function after reset "-" (analog), **no "(boot)" marking**;
  PF8 pin 20 and PF9 pin 21, FT_h, no "(boot)".
- Table 20: TIM2, TIM3, TIM4, TIM5 are 32-bit, 4 capture/compare channels.
- Why not another timer: every candidate three-channel set on free pins either touches a bootloader pin or needs
  a pin already used. TIM2/TIM5 on PA1–PA3: PA2 is USART2_TX(boot) and PA3 USART2_RX(boot). TIM4 on PB6–PB9:
  I2C1(boot) and FDCAN1(boot). TIM3 on PA6/PA7: SPI1(boot); PB4/PB5: PB4 is NJTRST (pulled up from reset) and PB5
  SPI3_MOSI(boot). TIM5 with PF8/PF9 already in place needs only PA1, which has no boot or debug role.
- **No pin clash:** PA1, PC2, PC3, PA8 and PD2 were all NC in revision 0.3 (spare list above); no existing net
  moved.
- **Can the three share one timer without a second `BR_FAULT_N` pin?** No. A pin selects one alternate function at
  a time (AF1 = TIM1_BKIN or AF2 = a TIM5 channel), and no pin carries both TIM1_BKIN and a TIM5 channel (Table 28:
  the TIM1_BKIN pins are PA6, PB12, PE15). Dropping the TIM1 break to free the pin would remove the hardware path
  that forces the bridge commands off on a sequencer fault, which is worse than one extra pin. Best arrangement:
  two pins on one net (done).

**New main-controller pins (Table 27, LQFP144 column).** PC2 (28) and PC3 (29): FT_ha, function after reset "-";
PA8 (100): FT_hv, "-" (MCO is AF0, not active from reset); PD2 (116): FT, "-" (TRACED2 is AF0, used only if trace
is enabled). None carries "(boot)". All port pins are in analog mode (high-Z, no pull) from reset (DS13086 §3.13,
as recorded in the revision-0.3 notes). So `CHG_TEST` is not driven while U401 is in reset, and R1046 on 10 holds
it low = normal stop ratio. `CHG_TEST` stuck high only lowers both stops (no adult shock, seen at once): harmless
in the direction that matters. All four lines stay at or below 3V3_MAIN or go through R435, so FT tolerance is not
relied on.

**New supervisor pins (NXP MCXAP064M096F30 Rev. 5.2, 26 May 2026, Table 41 "Pin Assignments", LQFP64 column).**

| Pin | Table 41 | Fit |
|---|---|---|
| P2_1 (15) | ALT0 GPIO; also TRIG_IN7, LPUART0_TXD, CT_INP17, CT2_MAT1; analog ADC0_A1; IO supply VDD; pad SLOW; **Default DIS**; no ISP | `CHILD_V_OK` input |
| P2_13 (23) | ALT0 GPIO; TRIG_IN8, LPSPI1_SDO, LPUART1_TXD, CT0_MAT1; VDD; SLOW; **Default DIS**; no ISP | `BTI_OC` |
| P2_16 (24) | ALT0 GPIO; LPSPI1_SDI, LPUART1_RTS_B, CT0_MAT2; analog ADC0_A6; VDD; SLOW; **Default DIS**; no ISP | `BTI_IF` |
| P3_31 (30) | ALT0 GPIO; TRIG_IN10, CT0_MAT3; analog ADC0_A12; VDD SYS LPTMR0_ALT2; VDD; SLOW; **Default DIS**; no ISP | `BTI_IS` |
| P3_30 (31) | ALT0 GPIO; TRIG_OUT6, CT0_MAT2; analog ADC0_A13; VDD; SLOW; **Default DIS**; no ISP | `DRY_RUN` |

Avoided: P2_12 (ISP USB0_VBUS_DET), P0_3 (ISP UART), P1_8/P1_9 (ISP I²C labels), P2_7 (VREFI, the ADC's optional
external reference input), P3_8 (CLKOUT on ALT12), P3_1 (high-drive pad, kept spare).

"Default DIS" = input buffer disabled, no pull. That the output driver is also off from reset (port direction =
input) is the usual reset value but comes from the reference manual, which I did not open **[UNVERIFIED]** (same
caveat as revision 0.3). The harmless state does not depend on it, because every new output has its default
resistor on the receiving sheet, all stated in contract issue 4:

| Line | Default (contract issue 4) | State while U501 is in reset | Why harmless |
|---|---|---|---|
| `DRY_RUN` | **09: 100 kΩ to GND (R982)**; 04 reads via R435 | low | low = rescue rules; with the supervisor in reset there is no `PERMIT_CLK`, so no permit anyway; the main sees low and the supervisor's absence through the link |
| `BTI_OC`, `BTI_IF`, `BTI_IS` | **13: 100 kΩ to GND each (R1390–R1392)** | low | no injection; and injection acts only with `TEST_MODE` high (AND gate on 13) |
| `OVP_TEST` | **08: 100 kΩ to GND (R813)** | low | normal threshold |
| `CHG_TEST` (main) | **10: 100 kΩ to GND (R1046)** | low | normal ratio |

`DRY_RUN` R7: with 3V3_MAIN off and `DRY_RUN` high, at most 3.3 V / 100 kΩ = 33 µA flows into U401's pin through
R435 [CALC]; with 3V3_SUP off, `DRY_RUN` is held at 0 V by R982 and nothing flows. `CHILD_V_OK` is a 3V3_SUP line
into a 3V3_SUP reader; R519 is the contract's R7 series anyway (≤ 33 µA if U501's supply were the one missing).

### Pin use after revision 0.4 (B-8)

| | Main U401 STM32U585ZIT6 | Supervisor U501 MCXA153VLH |
|---|---:|---:|
| Change-order count (design §B2.2 method) | 79 + 4 + **1** = **84 of 114** (the +1 is the second `BR_FAULT_N` pin) | 28 + 5 = **33 of 52** |
| Every port pin not left unconnected (counted from the spec files) | **86 of 114** (28 spare) | **36 of 52** (16 spare) |
| Parts on the sheet | 79 (+R433, R434, R435) | 41 (+R519) |

Remaining main spares: PC13, PA2–PA7, PA9–PA12, PA15, PB4–PB10, PB12–PB15, PC10, PC11, PE8, PE10, PE12 (most are
bootloader or debug pins). Remaining supervisor spares: P1_5–P1_9, P2_2, P2_7, P2_12, P3_1, P3_8, P3_27, P3_28,
P0_3, P0_6, P0_16, P0_17.

### Problems found (most serious first)

1. **DEP-B1 (B-4 needs one more pin than counted).** See "Departures". Harmless, but the design document's pin
   budget (§B2.2) and B-8's "83 of 114" should read 84.
2. **The contract still has stale text from issue 3 (J-14)** about the `OVP_RST` pulse; the WP-B/WP-C line of
   contract §"interfaces" now says ≥ 1 ms through R518, which matches this sheet. Nothing to change on 04/05.
3. **Reference-manual reset values not opened** (GPIO direction on MCX A; timer synchroniser delay on STM32U5).
   The design does not depend on either (defaults are resistors; synchroniser delay cancels in a difference).

### Departures from the change order

- **DEP-B1 (B-4, B-8).** `BR_FAULT_N` is not *moved*: it stays on PE15 (TIM1 break input, which forces the bridge
  commands off in hardware on a sequencer fault) and is *also* connected to PA1 (TIM5_CH2) for the timing capture.
  Reason: no pin can be TIM1_BKIN and a TIM5 channel at once, and giving up the break input would remove a hardware
  safety path. `SEQ_ACT_M_N` and `SEQ_DONE_M_N` did not move because PF8/PF9 are already TIM5_CH3/CH4. Pin count
  becomes 84 of 114, not 83.
- **DEP-B2 (B-1, minor).** The change order says "0402 100 kΩ as R431"; R431 is drawn as 0603 Yageo
  RC0603FR-07100KL (revision 0.3, P-2). R433–R435 and R519 use that same 0603 part, so no new part number appears.

### Figures to change in system-figures.toml

None. No figure in `system-figures.toml` is set by sheets 04 or 05 (the pin budget is not a figure there).

### Temporary ERC acceptances (integrator: remove when the far sheets are redrawn)

- 04: `isolated_pin_label` for `CHG_TEST` (far end and R1046 on 10, WP-E).
- 05: `isolated_pin_label` for `BTI_OC|BTI_IF|BTI_IS` (far end and R1390–R1392 on 13, WP-G).
- 05: `isolated_pin_label` for `CHILD_V_OK` (driver on 08, WP-C; default R981 on 09, WP-D).

`CHG_STOP_A_N`, `CHG_STOP_C_N` and `DRY_RUN` meet two pins on these sheets (pin + resistor), so ERC is silent for
them; `tools/xcheck.py` lists them as single-sheet until 10 and 09 are redrawn.

### Unverified items

- MCX A reference manual: GPIO output driver off from reset (Default DIS covers the input buffer only).
- RM0456 (STM32U5 reference manual): timer input synchroniser/filter delay; TIM5 kernel-clock limit. Not opened.
- Line capacitance on the open-drain timing lines (≈ 20 pF) [EST].
- MCXA153VLH custom symbol: still `PinoutVerified = NO` (revision 0.2 item, unchanged).

### Sources read for this revision

| Document | Revision | Parts read |
|---|---|---|
| ST DS13086, STM32U585xx datasheet | Rev 10, July 2024 (fetched from st.com 4 Dec 2026) | Table 20; Table 27 rows PA1, PA2, PA8, PC2, PC3, PD2, PF7–PF9, PE15 and every "(boot)" marking; Table 28 ports A, B, C, D, E, F |
| NXP MCXAP064M096F30, MCX A13x/14x/15x data sheet | Rev. 5.2, 26 May 2026 (fetched 4 Dec 2026) | Table 41 rows P0_3, P0_6, P0_16, P0_17, P1_5–P1_9, P2_1, P2_2, P2_7, P2_12, P2_13, P2_16, P3_1, P3_8, P3_30, P3_31 |
| `contract.md` issue 4 | — | §0, §5.4, §5.5, §5.7 rows for every new line |

### Build

`bash tools/build.sh`: **BUILD OK** (exit 0; ERC 0 errors, 0 unaccepted warnings, 28 accepted of which the three
entries above are temporary; netlist round trip 799 nets, 4,168 pin connections match the specs). `python3
tools/xcheck.py` ran without error.

---

## Revision 0.3 (contract issue 3, change order `rev3-changes.md` section WP-B)

### In plain language

Revision 0.3 gives the two controllers five new wires and nothing else changes on these two sheets.

- The **main controller** gets one new output, `K_SUPPLY_EN`, which switches on the patient relay's coil supply a
  fraction of a second before the relay is needed (so the battery is not hit with a 9 A surge). It also gets two new
  inputs, `HOLD_RB_A2_N` and `HOLD_RB_B2_N`, so that its self-test can read the new second "held" sensor on each of
  the two capacitor-emptying paths separately. Each new input has a resistor that makes a broken or unconnected wire
  read "not held".
- The **supervisor** gets two new outputs to the over-voltage alarm, which now stays tripped until it is reset:
  `OVP_RST` (a short pulse resets it) and `OVP_TEST` (holding it high forces a trip, so the self-test can prove the
  alarm works at low voltage).
- One thing the change order did not ask for: the reset wire feeds a capacitor on the other sheet, and switching a
  bare controller pin straight into a capacitor can briefly draw more current than the pin is rated for. I put a
  small 220 Ω resistor in series on the supervisor sheet. The wire's name, direction and meaning are unchanged, but
  the reset pulse now has to be at least 0.1 ms long instead of 10 µs. The design authority should confirm (P-1).
- The shock-current reading keeps its filter; only its scale (24.0 mV per amp) is written on the sheet.

Every new pin was checked in the controller datasheets: what it can do, which supply it belongs to, and what it does
while the chip is held in reset (it floats, so the resistor on the far sheet holds the line in its safe state).

### Changes applied

| # | Sheet | What | Designators and pins |
|---|---|---|---|
| B-1 | 04 | New output `K_SUPPLY_EN` (push-pull GPIO on 3V3_MAIN; default 100 kΩ to GND is on 14) | **U401 pin 123, PD7** |
| B-2 | 04 | New inputs `HOLD_RB_A2_N`, `HOLD_RB_B2_N` with 100 kΩ pull-ups to 3V3_MAIN | **U401 pin 56, PG0** and **pin 57, PG1**; **R431** (`HOLD_RB_A2_N`–3V3_MAIN), **R432** (`HOLD_RB_B2_N`–3V3_MAIN), Yageo RC0603FR-07100KL |
| B-3 | 05 | New outputs `OVP_RST`, `OVP_TEST` (push-pull GPIO on 3V3_SUP; defaults on 08) | `OVP_TEST`: **U501 pin 37, P3_13**. `OVP_RST`: **U501 pin 38, P3_12** → local `OVP_RST_S` → **R518 220 Ω** (Yageo RC0603FR-07220RL, as R513) → `OVP_RST` (departure, P-1) |
| B-4 | 04, 05 | Pin totals updated (below) | — |
| B-5 | 04 | `I_SHOCK` RC (R423 1 kΩ, C432 4.7 nF) unchanged; group note now states 24.0 mV/A, ≤ 3.20 V saturated, full scale 3.20 / 0.024 = 133 A [CALC] | R423, C432 |
| B-6 | 05 | Piezo LS501 unchanged (Q-55 open) | LS501 |
| — | 04, 05 | Header and `source` lines now cite design v0.3 and contract issue 3; one accepted ERC warning per sheet for the new labels whose far end is not yet drawn (below) | — |

The three new main-sheet nets and the two supervisor nets are added to each sheet's `global` list under exactly the
contract names. No net was renamed. `hardware/lib/src/aed_mcu.toml` needed no change (no new custom symbol).

### Pin checks against the datasheets

| Net (contract need) | Pin | Datasheet facts | Fits? |
|---|---|---|---|
| `K_SUPPLY_EN`: 3.3 V push-pull out; low = safe; must not drive during reset | PD7 (123) | DS13086 Table 27: I/O, **FT_h**, alternate functions incl. USART2_CK, OCTOSPIM_P1_IO7, SDMMC2_CMD, FMC_NE1, LPTIM4_OUT; **no "(boot)" marking**, so the bootloader never drives it. Reset: analog mode, high-Z, no pull (§3.13) → R1421 100 kΩ on 14 holds it low = coil supply off. Load on 14: R1403 1 kΩ into a FET gate plus 2 × 100 kΩ, ≤ 3.3 mA peak [CALC] | yes |
| `HOLD_RB_A2_N`, `HOLD_RB_B2_N`: inputs from open-drain outputs on 09, pulled up here; open = not held | PG0 (56), PG1 (57) | Table 27: I/O, **FT_ha** (ADC4_IN7/IN8 as extra functions), no boot role. power-supply section: "VDDIO2 is the external power supply for 14 I/Os (port G[15:2])", so **PG0/PG1 are on VDD**, not VDDIO2 (irrelevant here because VDDIO2 is tied to 3V3_MAIN, but it means these pins work even if VDDIO2 were separated). Reset: analog, high-Z → R431/R432 read "not held". Line never exceeds 3V3_MAIN (pull-up there), so FT tolerance is not relied on. EXTI0/EXTI1 are shared with PA0/PB1, so these two are polled inputs, not interrupts (the self-test reads them) | yes |
| `OVP_TEST`: 3.3 V push-pull level; low = no injection | P3_13 (37) | NXP Table 41: ALT0 GPIO (also LPUART2_CTS_B, CT1_MAT3, PWM0_X1), IO supply VDD, pad SLOW, **Default DIS** (input buffer disabled), no ISP function. Not 5 V tolerant (datasheet note: only P3_27, P3_28 are 5 V tolerant); the line is 3V3_SUP-only. 100 kΩ on 08 holds it low during reset. Load 22 kΩ + diode ≤ 0.12 mA [CALC] | yes |
| `OVP_RST`: rising edge = reset; low at rest; edge ≥ 10 µs per contract §10 | P3_12 (38) | Table 41: ALT0 GPIO (also LPUART2_RTS_B, CT1_MAT2, PWM0_X0), IO supply VDD, pad SLOW, **Default DIS**, no ISP function. Table 8: single digital output pin limit **±25 mA**. Table 11: VOL ≤ 0.5 V at 4 mA (normal drive). Driving 100 nF directly → see P-1; fitted R518 | yes, with R518 |

"Default DIS" says the input buffer is off; that the output driver is also off from reset (port direction = input)
is the usual GPIO reset value but comes from the reference manual, which I did not open **[UNVERIFIED]**. The
safe state does not depend on it being driven: every one of the four new outputs has its 100 kΩ pull-down on the far
sheet. The STM32's "all GPIOs in analog mode after reset" is DS13086 §3.13 (read for the issue-2 capture).

Not used, and why: P1_8/P1_9 on the supervisor are listed in Table 41 with ISP I²C functions; a table note says the
SPI and I²C ISP interfaces are "not available in MCXA14x and MCXA15x", so they would have been usable, but P3_12/P3_13
sit next to the other sheet-08 pins (P3_9–P3_11). (The same note means the existing `SBZ_*` pins P1_0–P1_3, listed
with ISP SPI functions, have no boot role on the A153 either.) On the main, PE8/PE10/PE12 were avoided because they
are TIM1 complementary outputs next to the phase commands; the bootloader pins (PA9/PA10, PC10/PC11, PB12–PB15 …)
stay unused.

### Datasheets consulted for this revision

| Document | Revision | Status |
|---|---|---|
| ST DS13086, STM32U585xx datasheet | **Rev 10, July 2024** | opened (local copy of the PDF fetched for the issue-2 capture; Table 27 rows for PD7, PG0, PG1 and the VDDIO2 supply paragraph re-read for this revision). A fresh fetch from st.com timed out twice |
| NXP MCXAP064M096F30, MCX A13x/14x/15x data sheet | **Rev. 5.2, 26 May 2026** | opened (fetched again; Table 41 rows P3_12, P3_13, P1_8, P1_9 and notes; Table 8; Table 11) |
| NXP MCX A reference manual (GPIO/PORT reset values) | — | **not opened [UNVERIFIED]** |
| TI SN74LVC2G07 (U935 on 09, drives `HOLD_RB_*2_N`) | — | not opened by me; WP-D's part. Open-drain output, so a pull-up to 3V3_MAIN only is the contract's arrangement |

### Pin use after revision 0.3

| | Main U401 STM32U585ZIT6 | Supervisor U501 MCXA153VLH |
|---|---:|---:|
| Contract signal pins | 70 + 3 = **73** | 22 + 2 = **24** |
| Other port pins (SWD 3, crystals, boot strap; supervisor also RESET_B) | 8 | 7 |
| Port pins used / available | **81 of 114** | **31 of 52** |
| Spare | 33 | 21 |
| Parts on the sheet | 76 (+R431, R432) | 40 (+R518) |

The change order (B-4) gives "73 + 6 = 79 of 114" and "24 + 4 = 28 of 52"; those use the design document's own
count of non-signal pins (§B2.2). Counting every port pin that is not left unconnected gives the figures above; both
agree on the signal-pin counts.

Spare main pins: PC13, PC2, PC3, PA1–PA8, PE8, PE10, PE12, PB10, PB12–PB15, PA9–PA12, PA15, PC10, PC11, PD2, PB4–PB9
(several are bootloader or debug pins: see §4). Spare supervisor pins: P1_7–P1_9, P2_1, P2_2, P2_7, P2_12, P2_13,
P2_16, P3_27, P3_28, P3_30, P3_31, P3_8, P3_1, P0_3, P0_6, P0_16, P0_17, P1_5, P1_6.

### Problems found with the change order

- **P-1 (`OVP_RST` drive current; departure, needs the design authority).** On 08 (rev3 C-3) `OVP_RST` drives
  C812 100 nF directly, AC-coupled into the BSS138 gate. With nothing in series, the first instant of each edge is
  limited only by the pin's output resistance: Table 11 guarantees VOL ≤ 0.5 V at 4 mA (≈ 125 Ω at that point, and
  typically lower), which allows a peak above the **25 mA single-pin limit** of Table 8 [CALC: 3.3 V / 125 Ω = 26 mA,
  more for a stronger pin]. I added **R518 220 Ω** on 05 between the pin and the `OVP_RST` label: peak ≤ 15 mA
  [CALC]. Cost: the edge into C812 now has τ = 22 µs, so a reset pulse must be **≥ 100 µs** (4.5 τ, gate ≥ 3.2 V;
  BSS138 V_GS(th) 0.8–1.5 V [BK, onsemi datasheet not re-read by me]) instead of the contract §10 "pulse ≥ 10 µs". FW-17 should state a
  pulse of ≥ 1 ms [EST: ample margin, still ≪ the 10 ms R809·C812 decay]. Net name, direction, level and default are
  unchanged. Alternative the design authority may prefer: put the series resistor on 08 with WP-C.
- **P-2 (minor).** The change order specifies R431/R432 as 0402; I used 0603, the same part as the sensor-1 pull-ups
  R408/R409, so no new part number is introduced.
- **P-3 (to note).** "VDDA min 3.26 V" in B-5 is the simulation notes' figure for the 3.3 V regulator's low limit
  (LR §5.1), not a datasheet limit of the STM32; the ADC simply reads full scale above VREF+ = VDDA. The 3.20 V
  saturated level stays below it [SIM, LR §5.1].
- **Single-ended nets until the other sheets are revised (expected):** `K_SUPPLY_EN` (other end on 14),
  `OVP_RST`, `OVP_TEST` (08) appear on one sheet only and carry one accepted ERC `isolated_pin_label` warning each;
  `HOLD_RB_A2_N`, `HOLD_RB_B2_N` (09) are single-sheet in `tools/xcheck.py` but meet two pins here (U401 + pull-up),
  so ERC is silent. Remove the two `erc_accepted` entries once 08 and 14 are at revision 0.3.

### Still needs simulation or measurement

1. The `OVP_RST` edge through R518 into C812/R809 and the BSS138 (WP-C's S-10 netlist): minimum pulse length that
   clears the latch at −20 °C with the BSS138's highest threshold.
2. The pin's real short-circuit/edge current (not in the NXP datasheet; Table 11 gives only guaranteed points).
3. `K_SUPPLY_EN` timing ≥ 0.2 s before `RELAY_CMD` is a firmware rule (FW-12); nothing on 04 enforces it.

### Build

`bash tools/build.sh`: **BUILD OK** (ERC 0 errors, 24 warnings all accepted with reasons; netlist round trip 725
nets, 3,680 pin connections match). `python3 tools/xcheck.py` lists the five new nets as single-sheet, as expected.

---

## 1. What is on each sheet

**Sheet 04 — main controller.** The ST STM32U585ZIT6 (U401), the chip that runs the rescue: it listens to the heart
signal, charges the capacitor, asks for the shock and times its two phases. Around it: a 16 MHz crystal for its main
clock and the shock timer, a 32.768 kHz crystal for its own clock-keeping, a reset capacitor, a resistor that makes
it start from its own program memory, and six programming pads (nothing fitted). Two memories share one wire bundle:
a 16 MB flash chip for the event record and a 4 Mbit F-RAM for the small store that must survive every power loss.
Four small buffer chips let signals from parts that stay powered when the main controller is off (the always-on
wake lines and the supervisor's message line) reach the controller without leaking power into it. Thirty resistors
set the default state of every line the contract makes this sheet responsible for: "not held", "not armed", "no
fault", "relay not at rest" and so on whenever the far end is open, unpowered or unsoldered. Two small filters feed
the shock-current and pad-temperature readings into the analog inputs.

**Sheet 05 — supervisor controller.** The NXP MCXA153VLH (U501), a different chip from a different maker, powered
only from the supervisor's own regulator. It has its own 16 MHz crystal (from a different crystal maker than the
main's), its own programming pads, its own reset and start-up resistors, two buffers on the lines that come from
other parts (the main's message line and the over-voltage alarm), its own bias resistor for the capacitor
temperature sensor, the pull-ups the contract gives it, and its own alarm: a piezo sounder driven from both ends by a
two-channel buffer, and a red fault light. Nothing on this page is powered from the main controller's supply.

---

## 2. Parts

Datasheets opened on 27 Nov 2026 unless marked "not opened". Where a manufacturer site refused automated download the
source used is named.

| Ref | Part | Maker / MPN | Datasheet (opened version) |
|---|---|---|---|
| U401 | Main controller, LQFP144, LDO version, −40…+85 °C | ST STM32U585ZIT6 | https://www.st.com/resource/en/datasheet/stm32u585zi.pdf — DS13086 **Rev 10, July 2024**, opened (st.com; first attempts timed out, a browser user-agent worked). KiCad stock symbol `MCU_ST_STM32U5:STM32U585ZITx` used |
| U402 | 128 Mbit SPI NOR flash, SOIC-8 208 mil, −40…+85 °C | Winbond W25Q128JVSIQ | https://www.winbond.com/resource-files/W25Q128JV%20RevM%2012242024%20Plus.pdf — **Rev M, 24 Dec 2024**, opened. Stock symbol `Memory_Flash:W25Q128JVS` |
| U403 | 4 Mbit SPI F-RAM, 8-SOIC 208 mil (EIAJ), −40…+85 °C | Infineon CY15B104QN-50SXI | Infineon 002-19436 **Rev \*O, 2023-06-05** (file name v12_00), opened (infineon.com). Custom symbol |
| U404–U407, U502, U503 | Single Schmitt buffer with Ioff, SOT-23-5, −40…+125 °C | TI SN74LVC1G17DBVR | https://www.ti.com/lit/ds/symlink/sn74lvc1g17.pdf — **SCES351Y, Oct 2025**, opened |
| U504 | Dual Schmitt buffer with Ioff, ±24 mA, SOT-23-6, −40…+125 °C | TI SN74LVC2G17DBVR | https://www.ti.com/lit/ds/symlink/sn74lvc2g17.pdf — **SCES381O, Nov 2026**, opened |
| U501 | Supervisor controller, LQFP64, TA −40…+125 °C | NXP MCXA153VLH | https://www.nxp.com/docs/en/data-sheet/MCXAP064M096F30.pdf — **Rev 5.2, 26 May 2026**, opened (nxp.com refused curl; fetched through the web-fetch tool, which saved the PDF). Custom symbol |
| Y401 | 16 MHz crystal, CL 10 pF, ESR ≤ 70 Ω, C0 ≤ 3 pF, ±10 ppm / ±20 ppm −40…+85 °C, 3.2 × 2.5 mm | Abracon ABM8-16.000MHZ-10-D1X-T | https://abracon.com/Resonators/abm8.pdf — revised 07-29-20, opened. Ordering code **built from the maker's option guide** |
| Y402 | 32.768 kHz crystal, CL 7 pF, ESR ≤ 70 kΩ, −40…+85 °C, 3.2 × 1.5 mm | Abracon ABS07-32.768KHZ-7-T | https://abracon.com/Resonators/ABS07.pdf — revised 08-10-22, opened |
| Y501 | 16 MHz crystal, CL 10 pF, ESR ≤ 80 Ω, C0 ≤ 5 pF, ±25 ppm / ±30 ppm −40…+85 °C, 3.2 × 2.5 mm | ECS ECS-160-10-33-AGN-TR (ECX-32) | https://ecsxtal.com/store/pdf/ECX-32.pdf — Rev. 2017, opened. Ordering code **built from the maker's numbering guide**; availability not confirmed |
| LS501 | Piezo sounder 4 kHz, 12 × 12 mm SMD (**provisional, WP-C's choice**) | Murata PKLCS1212E4001-R1 | https://www.murata.com/en-us/products/productdetail?partno=PKLCS1212E4001-R1 — **not opened** (Murata's PDF endpoint returned HTML) |
| D501 | Red LED 0805 | Kingbright APT2012SURCK | https://www.kingbrightusa.com/images/catalog/SPEC/APT2012SURCK.pdf — **not opened** |
| FB401, FB501 | Ferrite bead 220 Ω @ 100 MHz, 0603 | Murata BLM18PG221SN1D | Murata product page — **not opened** |
| J401, J501 | SWD pads for Tag-Connect TC2030-IDC-NL (footprint only, DNP) | Tag-Connect | **not opened**; pinout = KiCad stock symbol |
| R (1 %) | Thick film 0603 | Yageo RC0603FR-07…L | https://www.yageo.com/upload/media/product/products/datasheet/rchip/PYu-RC_Group_51_RoHS_L_12.pdf — **not opened** (generic series) |
| R424, R506 | 10.0 kΩ 0.1 % 25 ppm/K thin film 0603 | Panasonic ERA-3AEB103V | Panasonic ERA-xA series PDF — **not opened** |
| C | MLCC: 100 nF 50 V X7R 0603, 1 µF 16 V X7R 0603, 4.7 µF 10 V X7R 0805 (VDDIO2), 4.7 µF 16 V X7R 1206 (VCAP), 10 µF 10 V X7R 0805, C0G 0402 (4.7 pF, 10 pF, 12 pF, 4.7 nF), 10 nF X7R 0402 | Murata GRM series | Murata product pages — **not opened**; the MPN suffixes of the 4.7 µF, 10 µF and C0G values are built from the GRM numbering scheme and carry a `Verify` field |

**Machine-readable aid (not a manufacturer source):** the alternate-function map of the STM32U585ZI was first pulled
from the embassy-rs `stm32-data-generated` JSON (derived from ST's CubeMX database), then **every alternate function
used was checked by hand against DS13086 Tables 28/29**, and every pin number and name of the stock KiCad symbol was
checked by script against DS13086 Table 27 (135 of 144 rows matched automatically; the other 9 — PC14, PC15, PH0,
PH1, VREF−, VREF+, PA13, PA14, PB3 — have wrapped names in the PDF text and were checked by eye).

---

## 3. Available pins: verified against the exact packages

| | Design §B2 said | Verified | Used here | Spare |
|---|---|---|---|---|
| STM32U585ZIT6 (LQFP144, no SMPS) | "about 110 I/O" [UNVERIFIED] | **114 GPIOs** (DS13086 Table 2 "GPIOs (without SMPS / with SMPS)" 114/111; KiCad symbol and Table 27 agree: 144 pins − 9 VDD − 11 VSS − VBAT − VDDA − VSSA − VREF+ − VREF− − VCAP − 2 VDDIO2 − VDDUSB − NRST = 114) | **78** port pins: 70 signal pins + SWDIO, SWCLK, SWO + 2 HSE + 2 LSE + PH3-BOOT0 (strap); plus NRST | **36** (incl. PA15/PB4 with debug pull-ups and PC13 backup-domain pin) |
| MCXA153VLH (LQFP64) | "about 50 I/O" [UNVERIFIED] | **52 GPIO-capable pins** (NXP Table 1 ordering information: 52; Table 41 lists 52 port pins: 64 − 4 VDD − 4 VSS − VDD_ANA − VDD_USB − USB0_DM − USB0_DP). Of these, RESET_B, the two crystal pins and the two SWD pins are used for their reset functions, leaving 47 general pins (P3_29 must be high at reset: ISP strap) | **29** port pins: 22 signal pins + SWDIO, SWCLK, SWO + RESET_B + 2 crystal + ISPMODE_N (strap) | **23** GPIO (+ USB0_DP/DM unused) |

The design's own sum in §B2.2 is off: its group rows add up to **70** signal pins, so the total is 70 + 6 = **76**,
not "76 + 6 = 82" (contract issue C-1). The supervisor's 22 + 4 = 26 is correct.

---

## 4. Main controller pin assignment (U401 STM32U585ZIT6)

Pin numbers: DS13086 Table 27, LQFP144 (non-SMPS) column. Mux: alternate-function number from Tables 28/29 (`-` =
plain GPIO, `analog` = analog function from Table 27's additional-functions column). Reset state: DS13086 §3.13
("after reset, all GPIOs are in analog mode") and Table 27 note 5 (debug pins).

| Pin | Name | Function used | Mux | Net | Reset state | Note |
|---:|---|---|---|---|---|---|
| 1 | PE2 | GPIO out | - | `AMP_SD_N` | analog, high-Z, no pull | 100k to GND on 06 |
| 2 | PE3 | GPIO in, EXTI3 | - | `CHGR_INT_N` | analog, high-Z, no pull | 100k up here |
| 3 | PE4 | SAI1_FS_A | AF13 | `I2S_LRCLK` | analog, high-Z, no pull | MAX98357A (06, 4.7k series there) |
| 4 | PE5 | SAI1_SCK_A | AF13 | `I2S_BCLK` | analog, high-Z, no pull | MAX98357A (06) |
| 5 | PE6 | SAI1_SD_A | AF13 | `I2S_SD` | analog, high-Z, no pull | MAX98357A (06) |
| 8 | PC14 | OSC32_IN | analog | `LSE_IN` | analog (oscillator off until enabled) | Y402 |
| 9 | PC15 | OSC32_OUT | analog | `LSE_OUT` | analog (oscillator off until enabled) | Y402 |
| 10 | PF0 | GPIO out | - | `CHG_SESSION` | analog, high-Z, no pull | 100k to GND on 09 |
| 11 | PF1 | GPIO out | - | `CHG_RUN` | analog, high-Z, no pull | 100k to GND on 09 |
| 12 | PF2 | GPIO in | - | `CHG_DONE_N` | analog, high-Z, no pull | 100k up here |
| 13 | PF3 | GPIO in | - | `CHG_FAULT_N` | analog, high-Z, no pull | 100k up here |
| 14 | PF4 | GPIO in | - | `MODE_HW_RB_N` | analog, high-Z, no pull | 100k up here |
| 15 | PF5 | GPIO in | - | `HOLD_RB_A_N` | analog, high-Z, no pull | 100k up here |
| 18 | PF6 | GPIO in | - | `HOLD_RB_B_N` | analog, high-Z, no pull | 100k up here |
| 19 | PF7 | GPIO in | - | `MODE_CHILD_N` | analog, high-Z, no pull | 10k up here |
| 20 | PF8 | GPIO in, EXTI8 | - | `SEQ_ACT_M_N` | analog, high-Z, no pull | 100k up here |
| 21 | PF9 | GPIO in, EXTI9 | - | `SEQ_DONE_M_N` | analog, high-Z, no pull | 100k up here |
| 22 | PF10 | GPIO in, EXTI10 | - | `K_REST_N` | analog, high-Z, no pull | 100k up here |
| 23 | PH0 | OSC_IN | analog | `HSE_IN` | analog (oscillator off until enabled) | Y401 |
| 24 | PH1 | OSC_OUT | analog | `HSE_OUT` | analog (oscillator off until enabled) | Y401 |
| 25 | NRST | reset | - | `NRST_M` | input, 30-50 kOhm pull-up | 100 nF (C421) + SWD |
| 26 | PC0 | ADC1_IN1 (fast channel) | analog | `ISHOCK_ADC` | analog, high-Z, no pull | I_SHOCK after R423/C432 anti-alias |
| 27 | PC1 | ADC1_IN2 (fast channel) | analog | `NTC_PADS_ADC` | analog, high-Z, no pull | NTC_PADS after R425/C433 |
| 34 | PA0 | GPIO in, EXTI0 / WKUP1 | - | `RTC_INT_M_N` | analog, high-Z, no pull | from U406 (Ioff receiver of RTC_INT_N) |
| 44 | PC4 | GPIO in, EXTI4 | - | `HVM_DRDY_N` | analog, high-Z, no pull | ADS1220 DRDY (07) |
| 45 | PC5 | GPIO in, EXTI5 / WKUP5 | - | `DOCK_DET_M_N` | analog, high-Z, no pull | from U407 (Ioff receiver of DOCK_DET_N) |
| 46 | PB0 | GPIO out | - | `CHGR_CE_N` | analog, high-Z, no pull | contract 5.2; default from 100k to GND on 02 |
| 47 | PB1 | GPIO in, EXTI1 | - | `GAUGE_ALRT_N` | analog, high-Z, no pull | contract 5.2; 100k up here |
| 48 | PB2 | GPIO in, EXTI2 / WKUP1 (alt.) | - | `PWR_BTN_M_N` | analog, high-Z, no pull | from U405 (Ioff receiver of PWR_BTN_N) |
| 49 | PF11 | GPIO in, EXTI11 | - | `BRIDGE_ARMED_N` | analog, high-Z, no pull | 100k up here |
| 50 | PF12 | GPIO in, EXTI12 | - | `PAD_PRESENT_N` | analog, high-Z, no pull | 100k up here |
| 53 | PF13 | GPIO in | - | `MODE_ADULT_N` | analog, high-Z, no pull | 10k up here |
| 54 | PF14 | I2C4_SCL | AF4 | `I2C_M_SCL` | analog, high-Z, no pull | 4.7k up here |
| 55 | PF15 | I2C4_SDA | AF4 | `I2C_M_SDA` | analog, high-Z, no pull | 4.7k up here |
| 58 | PE7 | GPIO in, EXTI7 / WKUP6 | - | `CANCEL_M_N` | analog, high-Z, no pull | 10k up here |
| 60 | PE9 | TIM1_CH1 | AF1 | `CMD_HA` | analog, high-Z, no pull | advanced timer TIM1; 100k to GND on 12 |
| 64 | PE11 | TIM1_CH2 | AF1 | `CMD_LB` | analog, high-Z, no pull | phase 1 low side |
| 66 | PE13 | TIM1_CH3 | AF1 | `CMD_HB` | analog, high-Z, no pull |  |
| 67 | PE14 | TIM1_CH4 | AF1 | `CMD_LA` | analog, high-Z, no pull | phase 2 low side |
| 68 | PE15 | TIM1_BKIN (break input, active low) + EXTI15 | AF1 | `BR_FAULT_N` | analog, high-Z, no pull | forces TIM1 outputs inactive on a sequencer fault |
| 77 | PD8 | USART3_TX (synchronous master) | AF7 | `LCD_SI` | analog, high-Z, no pull | memory LCD data (06) |
| 78 | PD9 | GPIO out | - | `LCD_SCS` | analog, high-Z, no pull | memory LCD chip select, active high (06; 1M to GND there) |
| 79 | PD10 | USART3_CK (synchronous master) | AF7 | `LCD_SCLK` | analog, high-Z, no pull | memory LCD clock (06) |
| 80 | PD11 | GPIO out | - | `LCD_BLANK` | analog, high-Z, no pull | high = blank (06; 1M to GND there) |
| 81 | PD12 | GPIO out toggled by the control loop (TIM4_CH1 available for one-pulse mode) | AF2 optional | `HOLD_M_CLK` | analog, high-Z, no pull | F-1: never free-running |
| 82 | PD13 | GPIO out | - | `SHOCK_REQ` | analog, high-Z, no pull | 100k to GND on 09 |
| 85 | PD14 | GPIO out | - | `RELAY_CMD` | analog, high-Z, no pull | 100k to GND on 12 |
| 86 | PD15 | GPIO out | - | `BTEST_CMD` | analog, high-Z, no pull | 100k to GND on 12 |
| 87 | PG2 | SPI1_SCK | AF5 | `AFE_SCLK` | analog, high-Z, no pull | ADS1292R (15) |
| 88 | PG3 | SPI1_MISO | AF5 | `AFE_MISO` | analog, high-Z, no pull |  |
| 89 | PG4 | SPI1_MOSI | AF5 | `AFE_MOSI` | analog, high-Z, no pull |  |
| 90 | PG5 | GPIO out (software chip select) | - | `AFE_CS_N` | analog, high-Z, no pull | 100k up on 15 |
| 91 | PG6 | GPIO in, EXTI6 | - | `AFE_DRDY_N` | analog, high-Z, no pull |  |
| 92 | PG7 | LPUART1_TX | AF8 | `DOCK_TX` | analog, high-Z, no pull | 100k up here |
| 93 | PG8 | LPUART1_RX | AF8 | `DOCK_RX` | analog, high-Z, no pull | from Ioff buffer on 02 |
| 96 | PC6 | GPIO out | - | `EN_5V0` | analog, high-Z, no pull | contract 5.1; 100k to GND on 03 (5 V off) |
| 97 | PC7 | GPIO out | - | `BAT_LOAD_EN` | analog, high-Z, no pull | contract 5.2; 100k to GND on 01 |
| 98 | PC8 | GPIO out | - | `MAIN_KEEP` | analog, high-Z, no pull | contract 5.1; 100k to GND on 03 |
| 99 | PC9 | GPIO out | - | `SUP_WAKE` | analog, high-Z, no pull | contract 5.1; 100k to GND on 03 |
| 105 | PA13 | SWDIO (JTMS/SWDIO) | AF0 | `SWDIO_M` | AF0 SWDIO, internal pull-up | debug; reset state AF0 with internal pull-up |
| 109 | PA14 | SWCLK (JTCK/SWCLK) | AF0 | `SWCLK_M` | AF0 SWCLK, internal pull-down | debug; reset state AF0 with internal pull-down |
| 113 | PC12 | UART5_TX half-duplex open drain (1-Wire) | AF8 | `PAD_ID_1W` | analog, high-Z, no pull | contract 5.8; 2.2k up here |
| 114 | PD0 | GPIO out (SPI2 chip select by software) | - | `HVM_CS_N` | analog, high-Z, no pull | 100k up on 07 |
| 115 | PD1 | SPI2_SCK | AF5 | `HVM_SCLK` | analog, high-Z, no pull | ADS1220 (07) |
| 117 | PD3 | SPI2_MISO | AF5 | `HVM_MISO` | analog, high-Z, no pull | ADS1220 DOUT (07) |
| 118 | PD4 | SPI2_MOSI | AF5 | `HVM_MOSI` | analog, high-Z, no pull | ADS1220 DIN (07) |
| 119 | PD5 | USART2_TX | AF7 | `LINK_M2S` | analog, high-Z, no pull | link 1 Mbit/s to 05 |
| 122 | PD6 | USART2_RX | AF7 | `LINK_S2M_RX` | analog, high-Z, no pull | from U404 (Ioff Schmitt receiver of LINK_S2M) |
| 124 | PG9 | SPI3_SCK | AF6 | `MEM_SCK` | analog, high-Z, no pull | flash + F-RAM |
| 125 | PG10 | SPI3_MISO | AF6 | `MEM_MISO` | analog, high-Z, no pull |  |
| 126 | PG11 | SPI3_MOSI | AF6 | `MEM_MOSI` | analog, high-Z, no pull |  |
| 127 | PG12 | GPIO out | - | `FLASH_CS_N` | analog, high-Z, no pull | 10k up (R427) |
| 128 | PG13 | GPIO out | - | `FRAM_CS_N` | analog, high-Z, no pull | 10k up (R428) |
| 129 | PG14 | GPIO out | - | `AFE_START` | analog, high-Z, no pull | 100k down on 15 |
| 132 | PG15 | GPIO out | - | `AFE_RESET_N` | analog, high-Z, no pull | 100k down on 15 |
| 133 | PB3 | TRACESWO (JTDO) | AF0 | `SWO_M` | AF0 JTDO/SWO (no pull) | debug trace out |
| 138 | PH3 | BOOT0 (sampled at reset) | - | `BOOT0_M` | BOOT0 sampled at reset; analog afterwards | 10k to GND (R426) |
| 141 | PE0 | GPIO out | - | `READY_D` | analog, high-Z, no pull | 1M to GND on 03 |
| 142 | PE1 | GPIO out | - | `READY_CLK` | analog, high-Z, no pull | 1M to GND on 03 |

Unused (NC): PC13 (7), PC2 (28), PC3 (29), PA1 (35), PA2 (36), PA3 (37), PA4 (40), PA5 (41), PA6 (42), PA7 (43), PG0 (56), PG1 (57), PE8 (59), PE10 (63), PE12 (65), PB10 (69), PB12 (73), PB13 (74), PB14 (75), PB15 (76), PA8 (100), PA9 (101), PA10 (102), PA11 (103), PA12 (104), PA15 (110), PC10 (111), PC11 (112), PD2 (116), PD7 (123), PB4 (134), PB5 (135), PB6 (136), PB7 (137), PB8 (139), PB9 (140)

**Choices that matter for safety:**
- **Phase commands on one advanced timer:** TIM1 CH1–CH4 on PE9/PE11/PE13/PE14, all AF1 (DS13086 Table 28). Phase
  1 = CH1 (`CMD_HA`) + CH2 (`CMD_LB`); phase 2 = CH3 (`CMD_HB`) + CH4 (`CMD_LA`). Resolution [CALC]: TIM1 is 16-bit
  on a 160 MHz kernel clock; with prescaler 64 (2.5 MHz, 0.4 µs per count) one counter period is 65,536 × 0.4 µs =
  26.2 ms, which covers the whole sequence (lead 0.1 ms + phase 1 ≤ 12 ms + gap 0.5 ms + phase 2, config ≤ 20 ms)
  with 0.4 µs steps — 25 times finer than the shortest hardware lockout (10 µs). (Phase-length limits from DECISIONS
  D-02/D-23 as quoted in design §0; config.rs ≤ 20 ms from §B13.3.)
- **`BR_FAULT_N` on TIM1's break input** (PE15, AF1): when the sequencer reports a fault latch, TIM1 forces its four
  outputs inactive in hardware without waiting for code. This costs no extra pin (the net had to reach the main
  anyway) and adds no contract change.
- **No safety output on a bootloader pin.** DS13086 Table 27 marks the system-bootloader pins "(boot)": USART1
  PA9/PA10, USART2 PA2/PA3, USART3 PC10/PC11, SPI1 PA4–PA7, SPI2 PB12–PB15, SPI3 PG9/PG10/PG12/PB5, I2C1 PB6/PB7,
  I2C2 PB10, I2C3 PC0/PC1, FDCAN1 PB8/PB9, USB PA11/PA12. If the chip ever started its bootloader (BOOT0 high), a
  UART transmit pin would idle **high**: none of the shock, consent, charger, relay or power-control outputs is on one
  of them. The only overlaps are inputs (`ISHOCK_ADC`, `NTC_PADS_ADC` on I2C3 open-drain pins) and the memory bus
  (SPI3 slave: its MISO drives only while `FLASH_CS_N` is low, which R427 prevents). The I²C bus was deliberately put
  on I2C4 (PF14/PF15), not the bootloader's FDCAN pins PB8/PB9.
- **UCPD dead-battery pull-downs** (Table 27 note 4: a high level on PB5/PB14 can switch 5.1 kΩ pull-downs onto
  PA15/PB15): none of these four pins is used.
- **Debug pins with reset pulls** (PA13 up, PA14 down, PA15 up, PB4 up, PB3): only SWD uses them; PA15 and PB4 are
  unused.
- **Consent clock** `HOLD_M_CLK` is a plain GPIO (PD12) that the control loop toggles (F-1). TIM4_CH1 is on the same
  pin if firmware prefers a one-pulse timer re-armed by the loop; never a free-running timer.
- **Wake-capable inputs:** `RTC_INT_N` (via U406 → PA0, WKUP1), `PWR_BTN_N` (via U405 → PB2), `DOCK_DET_N` (via U407
  → PC5, WKUP5), `CANCEL_M_N` (PE7, WKUP6). In this design the main is woken by its regulator being switched on
  (§B1.7), so wake pins only matter for Stop modes; each interrupt source has its own EXTI line number (0, 1, 2, 3,
  4, 5, 6, 7, 8, 9, 10, 11, 12, 15).
- **ADC inputs:** `I_SHOCK` → PC0 (ADC1_IN1), `NTC_PADS` → PC1 (ADC1_IN2): ADC1 fast channels (Table 27 additional
  functions). VREF+ is tied to VDDA (3.3 V) because `I_SHOCK` spans 0–3.2 V; the 2.5 V internal reference would clip it.
- **Buses that do not collide:** SPI1 = front end (PG2–PG4), SPI2 = voltage ADC (PD1/PD3/PD4), SPI3 = flash + F-RAM
  (PG9–PG11), USART3 synchronous = memory LCD (PD8/PD10), USART2 = link (PD5/PD6), LPUART1 = dock (PG7/PG8), UART5
  half-duplex = pad 1-Wire (PC12), I2C4 = gauge/charger/RTC (PF14/PF15), SAI1 block A = amplifier (PE4–PE6), TIM1 =
  phases, TIM4 (optional) = hold clock. Port G is on VDDIO2, tied to 3V3_MAIN.
- **5 V tolerance:** every signal on this sheet is a 3.3 V signal; the FT pins' tolerance is not relied on.

---

## 5. Supervisor pin assignment (U501 MCXA153VLH)

Pin numbers: NXP Table 41, LQFP64 column. Mux: ALT number from Table 41's "Pinmux Assignment" column. Reset state:
Table 41 "Default" column ("DIS" = input buffer disabled, no pull) and Table 42 (JTAG/SWD pins default to the debug
function with pull-up, SWCLK with pull-down).

| Pin | Name | Function used | Mux | Net | Reset state | Note |
|---:|---|---|---|---|---|---|
| 4 | P1_10 | ADC0_A8 | analog | `NTC_CAP_S_ADC` | input buffer disabled, no pull ("DIS") | NTC_CAP_S after R507/C512 |
| 5 | P1_11 | GPIO in, WUU0_IN11 | ALT0 | `OVP_TRIP_S` | input buffer disabled, no pull ("DIS") | from U503 (Ioff receiver of OVP_TRIP) |
| 6 | P1_12 | GPIO in, WUU0_IN12 | ALT0 | `CANCEL_S_N` | input buffer disabled, no pull ("DIS") | 10k up here |
| 7 | P1_13 | GPIO out | ALT0 | `SUP_KEEP` | input buffer disabled, no pull ("DIS") | 100k to GND on 03 |
| 8 | P1_29/RESET_B | RESET_B | ALT1 (reset default) | `RESET_S_N` | ALT1 RESET_B (RST pad) | 10k up + 10 nF + SWD |
| 9 | P1_30/XTAL48M | XTAL48M (system oscillator) | analog | `XTAL_S` | input buffer disabled (analog) | Y501 |
| 10 | P1_31/EXTAL48M | EXTAL48M (system oscillator) | analog | `EXTAL_S` | input buffer disabled (analog) | Y501 |
| 14 | P2_0 | GPIO in, WUU0_IN18 | ALT0 | `SEQ_ACT_S_N` | input buffer disabled, no pull ("DIS") | 100k up here |
| 17 | P2_3 | GPIO in, WUU0_IN19 | ALT0 | `SEQ_DONE_S_N` | input buffer disabled, no pull ("DIS") | 100k up here |
| 18 | P2_4 | GPIO out toggled by the control loop (CT1_MAT0 available) | ALT0 (ALT5) | `HOLD_S_CLK` | input buffer disabled, no pull ("DIS") | F-1; 100k to GND on 09 |
| 19 | P2_5 | GPIO out toggled by the control loop (CT1_MAT1 available) | ALT0 (ALT5) | `PERMIT_CLK` | input buffer disabled, no pull ("DIS") | F-1; 100k to GND on 09 |
| 20 | P2_6 | GPIO out toggled by the control loop (CT1_MAT2 available) | ALT0 (ALT5) | `TEST_PERMIT_CLK` | input buffer disabled, no pull ("DIS") | F-1; 100k to GND on 09 |
| 32 | P3_29/ISPMODE_N | ISPMODE_N (boot strap) | ALT1 (reset default) | `ISPMODE_S_N` | ALT1 ISPMODE_N, sampled at reset | 10k up (R503): boot from flash |
| 35 | P3_15 | LPUART2_TXD | ALT2 | `LINK_S2M` | input buffer disabled, no pull ("DIS") | link to 04 |
| 36 | P3_14 | LPUART2_RXD, WUU0_IN25 | ALT2 | `LINK_M2S_RX` | input buffer disabled, no pull ("DIS") | from U502 (Ioff Schmitt receiver of LINK_M2S) |
| 39 | P3_11 | GPIO out | ALT0 | `HVS_PDRST_N` | input buffer disabled, no pull ("DIS") | 100k to GND on 08 |
| 40 | P3_10 | LPSPI1_SCK | ALT2 | `HVS_SCLK` | input buffer disabled, no pull ("DIS") | AD7171 (08) |
| 41 | P3_9 | LPSPI1_SDI (GPIO interrupt for DOUT/RDY) | ALT2 | `HVS_DOUT` | input buffer disabled, no pull ("DIS") | AD7171 (08) |
| 43 | P3_7 | PWM0_B0 | ALT5 | `PIEZO_B_DRV` | input buffer disabled, no pull ("DIS") | to U504 channel 2 (complementary) |
| 44 | P3_6 | PWM0_A0 | ALT5 | `PIEZO_A_DRV` | input buffer disabled, no pull ("DIS") | to U504 channel 1 |
| 46 | P3_0 | GPIO out (high-drive pad) | ALT0 | `FAULT_LED_S` | input buffer disabled, no pull ("DIS") | red fault light via R513 |
| 49 | P0_0/SWDIO | SWDIO | ALT1 (reset default) | `SWDIO_S` | ALT1 SWDIO, pull-up | debug; reset default ALT1 with pull-up |
| 50 | P0_1/SWCLK | SWCLK | ALT1 (reset default) | `SWCLK_S` | ALT1 SWCLK, pull-down | debug; reset default ALT1 with pull-down |
| 51 | P0_2/SWO | SWO | ALT1 (reset default) | `SWO_S` | ALT1 TDO/SWO, pull-up | debug trace out |
| 56 | P1_0 | LPSPI0_SDO | ALT2 | `SBZ_MOSI` | input buffer disabled, no pull ("DIS") | MAX30009 (16) |
| 57 | P1_1 | LPSPI0_SCK | ALT2 | `SBZ_SCLK` | input buffer disabled, no pull ("DIS") |  |
| 58 | P1_2 | LPSPI0_SDI | ALT2 | `SBZ_MISO` | input buffer disabled, no pull ("DIS") |  |
| 59 | P1_3 | LPSPI0_PCS0 (or GPIO) | ALT2 | `SBZ_CS_N` | input buffer disabled, no pull ("DIS") | 100k up on 16 |
| 62 | P1_4 | GPIO in, WUU0_IN8 | ALT0 | `SBZ_INT_N` | input buffer disabled, no pull ("DIS") | 100k up here |

Unused (NC): P1_7 (1), P1_8 (2), P1_9 (3), P2_1 (15), P2_2 (16), P2_7 (21), P2_12 (22), P2_13 (23), P2_16 (24), USB0_DM (26), USB0_DP (27), P3_31 (30), P3_30 (31), P3_28 (33), P3_27 (34), P3_13 (37), P3_12 (38), P3_8 (42), P3_1 (45), P0_3 (52), P0_6 (53), P0_16 (54), P0_17 (55), P1_5 (63), P1_6 (64)

**Choices that matter for safety:**
- **Consent clocks** `HOLD_S_CLK`, `PERMIT_CLK`, `TEST_PERMIT_CLK` on P2_4/P2_5/P2_6: plain GPIOs toggled by the
  control loop (F-1); CTIMER1 match outputs 0/1/2 (ALT5) are on the same pins for a one-pulse variant. At reset the
  pins are high-impedance, so sheet 09's 100 kΩ pull-downs make them static low = no consent.
- **No safety output on a boot or debug pin.** The ISP-mode pin P3_29 is held high by R503; P0_2/P0_3 (the ROM's
  UART ISP pins) carry only SWO and nothing.
- **Wake-capable inputs (WUU0):** `SEQ_ACT_S_N` (IN18), `SEQ_DONE_S_N` (IN19), `OVP_TRIP` via U503 (IN11),
  `CANCEL_S_N` (IN12), `SBZ_INT_N` (IN8), link receiver (IN25).
- **Peripheral instances:** LPSPI0 = pad-impedance chip on 16 (P1_0–P1_3), LPSPI1 = AD7171 on 08 (P3_9 SDI, P3_10
  SCK; the AD7171's DOUT/RDY falling edge is caught as a GPIO interrupt on the same pin before the read), LPUART2 =
  link (P3_14/P3_15), FlexPWM0 A0/B0 = sounder (P3_6/P3_7), ADC0 channel A8 = NTC (P1_10).
- **Not 5 V tolerant:** VDIO max = VDD + 0.3 V (Table 8); only P3_27/P3_28 are 5 V tolerant and they are unused.
  Every input from another domain enters through an Ioff buffer (U502, U503) or is an open-drain/contact line pulled
  up to 3V3_SUP on this sheet.

---

## 6. How neither controller can power the other (back-powering)

The two controllers sit on separate regulators (`3V3_MAIN`, `3V3_SUP`), and either may be off while the other runs
(§B2.7). A powered chip must not feed the other's rail through an input pin's protection diode. On these two sheets:

| Path | Powered side | Unpowered side | Why no current flows into the dead rail |
|---|---|---|---|
| `LINK_M2S` | main TX (PD5) idles high | supervisor off | The line ends on sheet 05 in R504 (100 kΩ to GND) and R505 (1 kΩ) into U502, an SN74LVC1G17 on 3V3_SUP whose input is specified for partial power-down (Ioff ≤ ±10 µA at VCC = 0, SCES351Y). U501's pin is behind U502's output, which Ioff also makes high-impedance. Load on the main: 33 µA into R504 |
| `LINK_M2S` | supervisor on | main off | R504 holds the line low = continuous break; nothing on 05 drives the line |
| `LINK_S2M` | supervisor TX (P3_15) | main off | Mirror image: R406 + R407 + U404 on 3V3_MAIN |
| `LINK_S2M` | main on | supervisor off | R406 holds it low; U501's pin sees 0 V |
| `OVP_TRIP` into U501 | — | — | Through U503 (Ioff); the comparator on 08 shares 3V3_SUP anyway |
| `PWR_BTN_N`, `RTC_INT_N`, `DOCK_DET_N` (pulled up to 3V3_AON on 03) | always-on rail | main off | Only U405–U407 inputs (Ioff) touch these lines; U401 sees only the buffer outputs |
| Open-drain status/readback lines into either controller | — | — | Pulled up on the reader's own rail; an open-drain driver cannot source current |
| SWD | — | — | Separate pads J401/J501, no shared conductor |

---

## 7. Arithmetic

All [CALC] unless marked.

**Main HSE load capacitors (C422, C423 = 10 pF).** CL = C1·C2/(C1+C2) + Cstray. Cstray [EST]: STM32 OSC pins about
5 pF each → 2.5 pF in series, + ~2 pF board = 4.5 pF. CL = 10·10/20 + 4.5 = **9.5 pF** against the crystal's 10 pF
(−0.5 pF; pulling ≈ +5 ppm at ~10 ppm/pF [EST], inside the ±10 ppm tolerance budget). Oscillator margin:
gm_crit = 4·ESR·(2πf)²·(C0+CL)² = 4 · 70 Ω · (2π·16 MHz)² · (3 pF + 10 pF)² = 4 · 70 · 1.011×10¹⁶ · 1.69×10⁻²²
= **0.48 mA/V**, below Gmcritmax = 1.5 mA/V (DS13086 Table 80).

**Main LSE load capacitors (C424, C425 = 4.7 pF).** CL = 4.7/2 + Cstray, Cstray = CS_PARA 3–5 pF (Table 81, depends
on silicon revision) + ~1 pF board = 4–6 pF → **6.4–8.4 pF** against 7 pF. gm_crit = 4 · 70 kΩ · (2π·32,768 Hz)² ·
(2 pF + 7 pF)² = 4 · 7×10⁴ · 4.24×10¹⁰ · 8.1×10⁻²³ = **0.96 µA/V** → firmware must set LSEDRV = "medium high"
(Gmcritmax 1.7 µA/V; "medium low" at 0.75 µA/V is too weak).

**Supervisor crystal load capacitors (C508, C509 = 12 pF).** Cstray = EXTAL/XTAL parasitics 2 pF typ each (Table 23)
→ ~1 pF in series, + ~2 pF board = ~3 pF [EST]; worst case with the 8/10 pF maxima ≈ 4.4 + 2 = 6.4 pF. CL = 6 + 3 =
**9 pF typ** (up to 12.4 pF worst case) against 10 pF. The crystal's ESR ≤ 80 Ω equals Table 24's 16 MHz example
(Rm 80 Ω, Cload 8 pF); its C0 maximum (5 pF) is higher than Table 24's examples (1–2 pF) — reviewer item.

**VCAP (C420).** DS13086 §5.1.6: 4.7 µF ±20 % (3.76–5.64 µF), ESR < 20 mΩ at 3 MHz, ≥ 10 V. An 0805 10 V X7R keeps
only ≈ 60–70 % of nominal at a few volts of bias [EST, typical DC-bias curves] — below the limit — so C420 is a
**1206 16 V X7R** (GRM31CR71C475KA01L), which at the ≈ 1.2 V core voltage on VCAP keeps ≈ 90 % [EST] ≈ 4.2 µF.
Not checked against Murata's DC-bias curve.

**I_SHOCK anti-alias filter (R423 1 kΩ, C432 4.7 nF C0G).** fc = 1/(2π · 1 kΩ · 4.7 nF) = **33.9 kHz**; at a
≥ 100 kS/s sampling rate the Nyquist frequency is ≥ 50 kHz. Full scale: 3.2 V / 26.7 mV/A = 120 A. Settling: τ = 4.7 µs.
Charge-sharing error with the ADC sample capacitor (≈ 5 pF [EST]) = 5 pF / 4.7 nF ≈ 0.1 %.

**NTC bias (R424, R506 = 10.0 kΩ 0.1 %).** With a 10 kΩ NTC at 25 °C, V = VREF · 10/(10+10) = VREF/2, maximum
sensitivity at 25 °C; ratiometric to the ADC reference, so the regulator's tolerance cancels. Bias current ≤ 3.3 V /
10 kΩ = 330 µA (only while the controller is powered). Filter 1 kΩ + 100 nF: τ = 0.1 ms; the 100 nF supplies the
sample charge (error ≈ 5 pF/100 nF = 0.005 %).

**Pull-up currents.** 100 kΩ to 3.3 V: 33 µA when the line is held low. 10 kΩ (contacts): 330 µA while pressed.
I²C 4.7 kΩ: 0.7 mA sink. 1-Wire 2.2 kΩ: 1.5 mA sink.

**Fault light (R513 = 220 Ω).** I = (3.3 V − 1.9 V [EST red AlGaInP Vf]) / 220 Ω = **6.4 mA**, inside the P3_0
high-drive pad's limit (ID ≤ 25 mA per pin, Table 8).

**Sounder drive.** Bridge drive from one 3.3 V rail gives **6.6 V peak-to-peak** across the element. R516/R517 33 Ω:
an element of ≈ 10–20 nF [EST] charges with τ = 66 Ω · 20 nF = 1.3 µs, far shorter than the 125 µs half-period at
4 kHz; peak current ≤ 3.3 V / (66 Ω + buffer ≈ 2 × 12 Ω) ≈ 37 mA for < 1 µs, within the buffer's ±24 mA continuous /
±50 mA absolute output rating [EST: absolute maximum not re-read].

**Reset networks.** Main NRST: internal 30–50 kΩ + 100 nF → τ ≈ 4 ms on power-up (the internal POR holds the core in
reset meanwhile). Supervisor RESET_B: 10 kΩ + 10 nF → τ = 0.1 ms.

**Supply decoupling.** Main: 9 × 100 nF (one per VDD pin) + 10 µF; VDDIO2 2 × 100 nF + 4.7 µF; VDDA and VREF+
100 nF + 1 µF each; VDDUSB, VBAT 100 nF each (all from DS13086 Figure 24). Supervisor: 4 × 100 nF + 10 µF, VDD_ANA
100 nF + 1 µF — **[EST], the NXP datasheet gives no decoupling figure.**

---

## 8. Unverified pins, ratings and assumptions

1. **MCXA153VLH custom symbol** — drafted by script from Table 41's text extraction; four rows (P1_7, P1_13, P3_11,
   P3_15) needed manual reading of wrapped cells. `PinoutVerified = NO` until a person checks it against the PDF.
2. **CY15B104QN-50SXI custom symbol** — from Figure 2 and Table 1; `PinoutVerified = NO`.
3. **Crystal pad assignment** of Y401 (ABM8: pads 1/3 crystal, 2/4 case) taken from the outline drawing, which is a
   graphic; the ECX-32 table states it in text (1 and 3 crystal, 2 and 4 ground).
4. **Crystal ordering codes** Y401 (ABM8-16.000MHZ-10-D1X-T) and Y501 (ECS-160-10-33-AGN-TR) were assembled from the
   makers' ordering guides, not found as catalogue listings.
5. **Murata MLCC suffixes** for 4.7 µF/10 µF X7R and the C0G values (fields `Verify` on each part).
6. **Not opened:** piezo, LED, ferrite bead, Tag-Connect, Yageo and Panasonic resistor datasheets.
7. **Sounder loudness:** the D-26 target (≥ 85 dB at 10 cm, design §B10 [EST]) is **not** shown to be met by a
   12 mm piezo at 6.6 V p-p (contract issue C-2).
8. **MCXA153 boot behaviour:** I assumed that ISPMODE_N high at reset is the only strap needed to run from flash. The
   reference manual's boot chapter was not opened.
9. **MCXA153 decoupling** values are common practice, not from NXP.
10. **PB2 as a WKUP pin** (WKUP1 alternative) comes from the stm32-data map; DS13086's wrapped Table 27 cell was not
    read for it. Not needed for function (EXTI2 is enough).
11. **AN2606 (bootloader) not opened**; the bootloader pin list used is the "(boot)" marking in DS13086 Table 27.
12. **VCAP capacitance under DC bias** (§7) — estimated from typical curves, not from the Murata curve for the part.
13. **MAX30009 logic level** on the `SBZ_*` lines (contract issue C-3).

---

## 9. Departures from the design specification

| Design said | Captured | Why |
|---|---|---|
| §B2.2 pin total 82 of about 110 | 76 (70 + 6) of 114 | arithmetic corrected; package verified |
| Memory LCD on an SPI (implied) | USART3 in synchronous master mode (CK + TX) + GPIO chip select | the U585 has three SPIs and they are taken by the front end, the voltage ADC and the memories; a transmit-only display works on a synchronous USART |
| Not stated | `BR_FAULT_N` also drives TIM1's break input | a sequencer fault stops the phase commands in hardware; no new net |
| §B2.4 "supervisor crystal frequency per the MCX A153 range" | 16 MHz, CL 10 pF, different maker from the main's | inside Table 23 (8–50 MHz); Table 24 example |
| Not stated | VBAT and VDDUSB tied to 3V3_MAIN; VDDA/VREF+ through a ferrite bead | DS13086 §3.9.1 prefers tying unused supplies to VDD; the RV-3028 on 03 keeps time |
| §B10 "piezo driven differentially by two supervisor pins" | through the contract's dual buffer U504 with 33 Ω per side | buffer as listed in contract §8; series resistors limit the element's charging current |
| §B10 red fault light | LED driven directly from a high-drive pin (P3_0) | 6.4 mA is within the pin's rating; no transistor needed |

No inter-sheet net was renamed, added or deleted; all 65 contract nets of sheet 04 and all 19 of sheet 05 are
present (checked by script against contract §5).

---

## 10. Contract issues

- **C-1 (minor, design document):** §B2.2's total reads "76 + 6 = 82 of about 110"; its rows sum to 70, so it should
  read "70 + 6 = 76 of 114". The supervisor's "about 50" is 52. **Proposed change:** correct both numbers.
- **C-2 (sounder part and loudness):** contract §8 puts the piezo on sheet 05, but §9 gives the speaker **and piezo**
  part choice to WP-C. I captured a provisional part (Murata PKLCS1212E4001-R1) so the sheet is complete. A small
  piezo driven at 6.6 V p-p is unlikely to reach the ≥ 85 dB at 10 cm of §B10 [EST: this class of part is typically
  specified near 65–75 dB at 10 cm]. **Proposed change:** WP-C chooses the sounder **and** says what drive it needs
  (higher-voltage bridge, or a transducer with an integrated driver on 3V3_SUP); WP-B then updates LS501 and U504.
  Until then LS501 carries a `Verify` field marking it provisional.
- **C-3 (cross-sheet, `SBZ_*` levels):** the MAX30009 on 16 runs from 1V8_SUP. If its logic interface runs at 1.8 V,
  `SBZ_MISO` (≤ 1.8 V high) does not reach U501's VIH (0.7 × 3.3 V = 2.31 V, Table 9), and the contract's 100 kΩ
  pull-up of `SBZ_INT_N` **to 3V3_SUP** (on 05) would hold a 1.8 V part's pin above its rail. I did not open the
  MAX30009 datasheet. **Proposed change:** WP-H confirms the MAX30009's I/O supply; if it is 1.8 V, either power its
  I/O from 3V3_SUP (if the part allows) or add level translation on 16 and move `SBZ_INT_N`'s pull-up target.
- **C-4 (`I_SHOCK` headroom):** full scale 3.2 V against an ADC reference that is the 3.3 V regulator itself (needed,
  since the 2.5 V internal reference would clip). A −3 % regulator leaves 0 V headroom. A failed-open divider leg on
  13 puts up to 5 V on the line; R423 limits the injected current to ≈ 1.7 mA. **Proposed change:** WP-G scales
  `I_SHOCK` to ≤ 3.0 V full scale and clamps it on 13 (or the contract adds a clamp on 04).
- **C-5 (none blocking):** every net of contract §5 that names 04 or 05 is captured with its default resistor; I found
  no R11 violation on these two sheets. Every open-drain/contact line read here reads the non-permissive state when
  open (§4, §5 tables).

---

## 11. Firmware requirements arising from this capture (for design §F)

1. **Main option bytes:** program nSWBOOT0 = 0 and nBOOT0 = 1 so that BOOT0 (and a lifted R426) cannot start the
   system bootloader.
2. **LSE drive:** LSEDRV = medium high (§7).
3. **TIM1:** prescaler 64 or equivalent; break input enabled, active low, on `BR_FAULT_N`; outputs' idle and
   break states low.
4. **I/O state:** I²S lines low whenever `EN_5V0` is low (already F-2); the memory chip selects are driven high
   before SPI3 is enabled.
5. **Supervisor:** keep P3_29 (ISPMODE_N) as an input; consent clocks from the control loop only (F-1).

---

## 12. Things a reviewer should check first (my top five doubts)

1. **MCXA153VLH pin table** against NXP Table 41 (custom symbol drafted from a text extraction of a rotated, wrapped
   table) — especially pins 1, 7, 35, 39 and the mux numbers used.
2. **VCAP capacitor** (C420): effective capacitance and ESR at the core voltage against DS13086 §5.1.6, and the
   other MLCC MPNs built from the Murata scheme.
3. **Sounder loudness and driver** (C-2): the D-26 alarm may be too quiet as captured.
4. **`SBZ_*` logic levels** with the MAX30009 (C-3).
5. **Bootloader and option-byte reasoning** (§4): that no safety output can be driven high if the main ever runs its
   bootloader, which rests on DS13086's "(boot)" marks, not on AN2606.

---

## 13. Totals and build result

| | Sheet 04 | Sheet 05 |
|---|---:|---:|
| Parts | **74** (7 U, 30 R, 33 C, 2 Y, 1 FB, 1 J DNP) | **39** (4 U, 16 R, 14 C, 1 Y, 1 FB, 1 J DNP, 1 LS, 1 D) |
| Nets on the sheet | 92 (65 inter-sheet + 2 rails + 25 local) | 42 (19 inter-sheet + 2 rails + 21 local) |
| No-connect pins | 41 | 27 |

Both sheets together: 113 parts, 131 distinct nets, 408 pin connections — the netlist round trip matches the pin
tables exactly. ERC: 0 errors; 7 errors accepted **until the driver sheet is captured** (GND → 01, 3V3_MAIN/3V3_SUP
→ 03, Ioff-receiver inputs → 03 and 08); 54 `isolated_pin_label` warnings accepted, each naming the placeholder sheet
that holds the other end (they disappear at the merge).

**Generator observation (tools/ not modified):** KiCad's `power_pin_not_driven` item text names only the power
symbol's reference (`#PWR4000`), not the net, so an acceptance that must expire at a different sheet for GND than for
3V3_MAIN has to match the generated `#PWR` number. Those numbers follow part order, so adding a part before U401 would
silently move them. A `net` field on `erc_accepted` would be more robust.

**Generator observation 2:** the KiCad integration test writes to a fixed directory (`~/.cache/ws-schgen-itest`), so
two worktrees running `tools/build.sh` at the same moment can make each other's test fail ("Schematic file does not
exist"). It happened once during this capture; the rerun passed. A per-process temporary directory would avoid it.
