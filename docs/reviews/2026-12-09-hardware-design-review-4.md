# Fourth independent review of the hardware design (revision 0.5, design document v0.5.1)

| | |
|---|---|
| Reviewed | `docs/HARDWARE_DESIGN.md` v0.5.1 (§V5, §B13, §B14, notes for the qualified reviewer); `hardware/aed-main/contract.md` issue 7; `system-figures.toml` issue 5; `capture-notes/rev5-changes.md`, `03-rev5-integration.md` (K-28…K-37), `02-rev4-integration.md` (K-1…K-27, by title); the pin tables `specs/04`, `07`, `09`, `12`, `13` along the new nets (read net by net, not every part); `sim/rev5-wpb`, `rev5-wpd`, `rev5-wpg` (summaries, and the SIM-D1/SIM-D2 result lines), `rev5-da`, `rev5-wpc`, `rev5-wpe`, `rev5-wpf` (notes and summaries, read in part); `firmware/REV5_NOTES.md` (batches 1–3) and the firmware it describes (`readback.rs`, `sequencer.rs`, `supervisor.rs`, `level_tests.rs`, `schedule.rs`, `hal.rs`, the `aed-sim` tests named below); `DECISIONS.md` D-73…D-77 and Q-64; review 3 |
| Commit reviewed | `dc0d773` ("Firmware revision 0.5 batch 3"); drawn circuit from `3804fc2`, documents from `b78b4e7` |
| Date | 9 December 2026 |
| Reviewer | an independent reviewer who did not take part in the design (AI) |

> **NOT FOR CONSTRUCTION — unreviewed design.** This review covers a design that has **not been built or measured**. Its simulations use hand-built models. **This is an AI review, not a review by a qualified high-voltage or medical-device engineer, and it does not satisfy SAFETY.md §2a.** It finds errors on paper; it cannot show that anything is safe. Nothing here is an instruction to build, power or test anything, and nothing here is safe or ready for use on a person or animal (SAFETY.md, CLAUDE.md rule 2).

Severity, as in the earlier reviews: **Blocker** = the design as drawn cannot do its job or is unsafe, or the paper design is not internally consistent enough to hand to a qualified engineer; **Major** = fix before the design is called complete; **Minor**; **Note**.

Every number is tagged: **[SIM-R4]** = simulated or run by this reviewer (files in `hardware/aed-main/sim/review-4/`, how to reproduce stated); **[CALC-R4]** = this reviewer's arithmetic (`sim/review-4/calc_r4.py`, output `calc_r4.txt`); **[SPEC]** = read in the pin tables (file and part or net named); **[TABLE]** = `system-figures.toml` issue 5; **[REPO]** = a figure the project's documents or firmware notes give, taken on trust unless stated; **[EST]** = an estimate with its basis; **[BK]** = background knowledge not re-checked against a source.

---

## 1. Plain-language summary for the owner

**Verdict: READY WITH CONDITIONS** — meaning only that the *circuit drawings* of revision 0.5 hang together well enough to be shown to a qualified high-voltage engineer once a short list of corrections to figures and documents is made (§2). It does **not** mean the device works, and it says nothing about safety. Nothing here may be built above 50 V.

**What I was asked to do.** Check whether the three problems the last review called serious are really fixed in the drawings, whether the fixes cost anything nobody wrote down, whether the new parts bring new hidden faults, and whether the firmware and the documents now agree with the drawings.

**What I found, in one paragraph.** The three serious problems of the last review are fixed in the drawings, and I checked each myself rather than trusting the notes. **The main controller can now see the two gates and the low-voltage signal** that could previously fail unseen; I followed each wire from chip to chip and checked the voltage levels, and every single fault I tried is caught by one of the new checks, except the ones the project already lists as hidden. **The series resistor is now four parts each rated 400 J**; my own arithmetic gives at most about 68 J in the busiest one in the worst known fault (90 J if one has already broken), the same as the project's simulation. **The pause between the two halves of the shock is longer**, so the second half no longer hangs on the unpublished speed of one amplifier. The firmware has caught up with the figures table this time: its own check that the two agree passes, and its whole test set passes (§6). I found **no fault in the drawn circuit that would give a shock when it should not, or adult energy to a child.**

**What is not right yet (all smaller than last time).**
- **The pause is not quite as long as the table says** (U-1). The calculation behind it leaves out a small leakage current the maker allows in the logic chip, the same kind of leakage the project took into account elsewhere this round. Counting it, the shortest pause is about 35 millionths of a second, not 39, which is shorter than the 36 the design asks the current detectors to settle in. The detectors are still about five times faster than that in simulation, so the fix of the last review still works in substance, but the stated margin is not real. A change of two part values would restore it.
- **The daily charger test cannot see one particular broken resistor in every unit** (U-2). If one of the fourteen resistors that set the charger's stopping point fails short, every adult and child shock is refused (the device says "fault, give CPR"), and the daily test, which the documents say finds this, does not find it in a unit whose voltage sensor reads at the high end of its allowed error. The weekly full-energy test does find it. So such a unit could be unable to shock for up to a week without knowing. The project already accepts weekly detection for a similar fault (one of the new gate faults), so I rate this Minor, but the documents must stop claiming the daily test finds it.
- **The weekly test assumes the adult/child switch is in the adult position**, and nothing says what happens if the device is stored in the child position (U-3).
- **Several figures in the documents are out of date** since the firmware work and the redraw (U-6): the design document still says the firmware work is not done, and still says "three 12-ohm resistors" in places; two sheet notes still give old values.
- The firmware work raised two questions the documents have not answered (the self-test's low-voltage charge briefly goes higher than the documents say, about 63–70 V rather than below 60 V; and its lowest accepted test voltage is not guaranteed if the sensor is as noisy as the table allows) (U-4, U-5). Neither puts energy anywhere it should not go.

**What you need to decide.** Nothing new. Q-64 (asking the makers) is still open and still the right next step; the corrections in §2 are work for the design authority.

---

## 2. Verdict

**READY WITH CONDITIONS** for review by a qualified high-voltage engineer, as a paper design. No Blocker found in the drawn circuit or in the firmware/table interface. Conditions, all figure or document work, no circuit change required:

1. **U-1:** restate `leg_lockout`, `idle_clear_requirement` and K-35 with the Schmitt inputs' maximum leakage, and either change the lockout RC (lower R, larger C, same τ) or lower the idle-clear requirement to what the restated band supports. Say which in §V5.3.
2. **U-2 / U-3:** correct every claim that T-10 finds a shorted charger-string element (WP-E failure table, §B14.5 T-10 row, review 3 §8 is mine to correct here); state that it is found weekly, and state what the weekly test does with the switch in CHILD.
3. **U-6:** bring HARDWARE_DESIGN (version-0.5 summary, notes for the qualified reviewer, §V5 opening, §V5.11), `03-rev5-integration.md` ("Firmware: not yet moved"), the contract header and the two sheet notes listed into line with the drawings and with firmware batches 1–3.
4. **U-4, U-5:** answer firmware requests R5-9 and R5-10 in the table (or record them as open K-items), so that the low-voltage test's true peak and its floor have one source.

If these are not done, the verdict stays READY WITH CONDITIONS only if the brief to the qualified engineer lists them explicitly; none of them changes whether the drawn circuit delivers or refuses a shock in the fault-free case.

Counts: **0 Blocker, 0 Major, 7 Minor, 5 Notes.**

---

## 3. Findings

### Minors

#### U-1 — Minor — The leg-lockout band leaves out the Schmitt inputs' leakage; with the maker's maximum it is 34.9–71.4 µs, below the 36 µs the detectors are required to meet

**Where.** Sheet 12 R1254/R1256 (33.2 kΩ 0.1 %), C1232/C1234 (1.5 nF ±2 %), U1224/U1225 SN74LVC1G14 [SPEC]; `[timing.sequencer] leg_lockout` 39.0–62.3 µs and `idle_clear_requirement` 36 µs [TABLE]; HARDWARE_DESIGN §V5.3, K-35; `sim/rev5-wpd/notes.md` ("no gate leakage in SIM-D1"); `sim/rev5-da/notes.md` (same).

**What is wrong.** The lockout is an RC discharging from the gate output through 33.2 kΩ into the LVC1G14's input. The project's own part list for these gates gives **II ≤ ±5 µA** (`capture-notes/WP-D.md` line 91, SCES351Y, for the same family; and the rev 0.3 timing bands of WP-D §11.3 *included* "±5 µA input leakage"). In rev 0.4 the resistor was 10 kΩ, so 5 µA moved the asymptote by 0.05 V and nobody needed it. At 33.2 kΩ it moves it by **0.166 V**, against a threshold of 0.98–1.45 V. The rev 0.5 calculation (40.1–62.0 µs) and both simulations (DA5 SIM-DA1, WP-D SIM-D1) model the gate inputs with no leakage. This round the project adopted the rule "use the maker's maximum leakage" for the readback pull-ups (DEP-B5-1, DEP-R5-1); applied here:

| Leakage at the RC node | Lockout, short corner / long corner | Source |
|---|---|---|
| none (as the design) | 40.1 / 61.9 µs | [CALC-R4]; [SIM-R4] 40.08 µs |
| ±1 µA | 39.0 / 63.7 µs | [CALC-R4]; [SIM-R4] 38.98 µs |
| **±5 µA (maker maximum)** | **34.9 / 71.4 µs** | [CALC-R4]; [SIM-R4] 34.89 µs |

[SIM-R4] `sim/review-4/lockout_leak.cir` (ngspice 42: ideal driver, BAS116 as a 5 nA diode, R and C at their low tolerance, VT− = 0.438 × 3.3 V; result in `lockout_leak.txt`). The whole-sheet models run ≈ 1 µs earlier than the RC formula at −20 °C (WP-D: 39.0 µs against 40.1 µs), so the short corner may be ≈ 34 µs.

**Why it matters.** `idle_clear_requirement` (36 µs) is *derived from* the lockout (both detectors must clear before it ends). With the maker's maximum leakage the requirement is not met by the drawing, and K-35's "3–4 µs of margin" is ≈ −1 to −2 µs. In substance T-3 is still resolved: the slowest simulated detector is 7.0 µs (a quarter of the INA240's typical slew), so a 34 µs lockout is still ≈ 5 × that. But the figure the qualified engineer will be given is wrong in the direction that matters, and the long end (71 µs) moves `done_after_phase2_end` and the phase-2 high side's lead (still ≥ 428 µs, inside the 500 µs gap; `interphase_gap_min` unchanged at 364 µs).

**Resolve.** Either (a) keep τ and cut R: e.g. 10.5 kΩ thin film with 4.7 nF C0G ±2 % gives 38.0–64.2 µs with ±5 µA [CALC-R4] (cost: the BAS116 now charges 4.7 nF at the start of each phase, a few ns of extra edge load on U1234/U1235, and K-34's short-circuit current is unchanged in kind); or (b) keep the parts and restate the band (34.9–71.4 µs) and the requirement (≤ 33 µs, both paths), then re-run SIM-D1's T_*_fine cases with a leakage source on `LAO_RC`/`LBO_RC`. Either way, add the leakage line to `leg_lockout`'s source.

#### U-2 — Minor — T-10 does not find one shorted charger-string element at the high reading corner; that fault refuses every adult and child shock until the weekly full charge

**Where.** Sheet 10 R1027–R1040 (14 × 2.87 MΩ, `CHG_VS` string) [SPEC]; `capture-notes/WP-E.md` failure table line 773 ("One string element shorted … T-10 (test stop 326 V)"); HARDWARE_DESIGN §B14.5 T-10 row ("Newly reveals: charger string"); review 3 §8 (my predecessor agreed); `firmware/REV5_NOTES.md` R5-F7; `aed-sim/tests/level_tests.rs` (`t10_finds_an_adult_stop_8_percent_low_at_the_high_corner`, ignored).

**What is wrong.** [CALC-R4] One string element shorted moves the test stop from 351.5 V to **326.6 V true (−7.1 %)**. At the high reading corner (main reading +1 % + 7 V) that reads **336.8 V**, above the lag-corrected window edge the firmware's plant reports (≈ 331 V): it **passes T-10**. The firmware's own run says the same thing one step further: an adult test stop 8 % below the band minimum (320 V) passes at that corner (R5-F7); T-10's guaranteed resolution there is ≈ −8 % from the band minimum, and its fault test (`t10_fails_for_each_fault_it_exists_to_find`) uses shifts of ×0.92 / ×1.08 precisely because "smaller shifts can hide inside the sensor error". The same fault moves the **full adult stop to ≈ 1,833 V true**: the highest reading it can give is 1,858 V, below the adult at-plan window (1,879–2,023 V reading) at every corner, so **every adult shock is refused**; the child stop moves to ≈ 1,070 V, below the child window (1,085 V): every child shock too [CALC-R4, WP-E line 773 for the child figure].

**Why it is Minor and not Major.** The weekly full charge checks the adult stop (`LevelFailure::FullChargeOffTarget`, `level_tests.rs`) and finds it, so the fault is latent for ≤ 7 days, the same exposure the project accepted for U939 stuck low (RB-5, weekly). It is visible at the rescue (the device says "fault, give CPR") rather than delivering a wrong shock. But the documents claim daily detection, and R5-F7 is recorded only in the firmware notes.

**Resolve.** Correct WP-E line 773, §B14.5 T-10 and the K-16 latent list ("found weekly, not daily, at the high reading corner"); record R5-F7 as a K-item. If daily detection is wanted, compare the T-10 stop against **both** controllers' readings and fail if either reads it outside its own widened window (the two chains' errors are independent, so a unit at the high corner of both is the only escape), or move the T-10 window's lower edge up and accept the false-failure rate that brings; either needs the noise figures of K-21.

#### U-3 — Minor — The weekly level test (T-6, T-11, RB-5, adult stop) needs the switch in ADULT; nothing specifies the CHILD case

**Where.** HARDWARE_DESIGN §B14.5 (T-6, T-11 rows), §B14.6 RB-5 ("weekly full charge in ADULT"); `firmware/crates/aed-core/src/level_tests.rs` (`WeeklyLevelTest`: "The capacitor must start empty with the switch in the ADULT position"); `schedule.rs` (the weekly run starts `WeeklyLevelTest::new()` without reading the position; T-10 is given `hw.patient_mode()`).

**What is wrong.** In CHILD the hardware selector ends every charge at the child stop (≈ 1,152 V), so the weekly charge can reach neither the child gate (≈ 1,251 V, T-11), nor the adult window, nor the T-6 level (≈ 1,503 V). Neither the design nor the firmware says what happens then. As coded the run will either fail (a unit stored in CHILD reports "not ready" every week) or, if a later change skips it, leave RB-5 (U939 stuck low: no adult shock), the latch level (T-6), the child gate level (T-11) and U-2's fault unseen for as long as the unit is stored in CHILD. No `aed-sim` test runs the weekly test in CHILD (grep of `aed-sim/tests`).

**Resolve.** Decide (design authority, perhaps the owner): storage position ADULT required and a CHILD-stored unit reports "move the switch" (not "fault"); or the weekly test is deferred and the deferral is counted. Add the case to §B14.5 and a firmware scenario.

#### U-4 — Minor — The low-voltage bridge test's charge goes to ≈ 63 V true (bound ≈ 70 V), above `LOWV_OK`'s band and §B14's "below 60 V"; the table's bound leaves out the reading lag (R5-F12)

**Where.** `firmware/REV5_NOTES.md` R5-F12, figure request R5-10; `[charger.stop] rate_low_voltage` max 4,840 V/s, `cycle_overshoot_low_voltage`, `bridge_test_true` max 39 V [TABLE]; HARDWARE_DESIGN §B14.1 ("only when the capacitor is below 60 V"), §B14.4 ("At 60 V (the hardware ceiling)"), §V5.6 ("≈ 10 V (bound)").

**What is wrong.** The firmware stops the charge when its *lagging* reading reaches 31 V; at the fast-charger corner the capacitor is then 4.5 ms × 4,840 V/s ≈ 22 V higher, plus 2 ms of actuation. The firmware's plant reached **62.9 V true** [REPO SIM]; with the main reading *low* by its full error I get a bound of **70.5 V true, 0.26 J at 105 µF** [CALC-R4]. §V5.6 counts only the 10 V after the decision.

**Consequence checked.** No energy goes anywhere: the test permit is given only after the bleed-back to ≤ 28 V reading (≤ 39 V true), and `TEST_MODE` needs `LOWV_OK`, which is low during the peak. RB-2 is not disturbed: the monitor judges "charged" only at ≥ 68 V reading (then `LOWV_OK` is certainly low) and "emptied" only at ≤ 39 V reading on the falling side, where the lag makes the reading *higher* than the capacitor (`readback.rs` `GateMonitor::observe`). So this is a statement error, not a hazard.

**Resolve.** Either add the lag to the bound and correct §B14.1/§B14.4/§V5.6 ("the self-test charge may briefly reach ≈ 70 V before it is bled back; the bridge rail cannot rise above `LOWV_OK`'s 50.4–57.0 V"), or have the firmware stop the low-voltage charge at a reading lowered by rate × lag (it measures the rate). Answer R5-10.

#### U-5 — Minor — The bridge-test floor: the table says 18 V, the firmware uses 24 V, and 24 V is not guaranteed with the table's 3 V reading noise (R5-F1, R5-F9, R5-F14)

**Where.** `[bridge] bridge_test_reading` min 18 V, `bridge_test_true` min 18 V, `internal_resistance` min 4.7 Ω [TABLE]; `config::bridge_test_floor_from_figures()` (24 V); REV5_NOTES R5-F1, R5-F14, R5-9, R5-12; DECISIONS D-77 ("18–39 V true").

**What is wrong.** (a) The table and D-77 state an accepted floor (18 V reading, 18 V true) that the firmware has replaced with 24 V, computed from the table; two sources now disagree. (b) [CALC-R4] at 24 V reading with the main reading high by its error the capacitor is 16.8 V true and a healthy unit drives 51.0 mA after the 20 mA offset; with 3 V of reading noise on the same sample, 13.9 V and **38.5 mA**, under the 50 mA threshold (R5-F14 agrees). The table's `main_reading_noise_allowed` is defined "while the charger switches"; at this check the charger is off, but no figure says what the noise is then. Consequence of a wrong guess: a healthy unit fails its daily test ("not ready"), not a hidden fault. (c) `internal_resistance` min 4.7 Ω predates the bank: R_S alone is now 3.8–4.2 Ω (one open 5.07–5.60 Ω) [TABLE], and the floor uses the nominal 5 Ω.

**Resolve.** Put the firmware's floor in the table with its derivation, add a charger-off reading-noise figure (or state that 3 V applies), restate `internal_resistance` from the bank plus the rest of the path, and correct D-77's wording when the owner confirms it.

#### U-6 — Minor — Stale figures and statements after the redraw and firmware batches 1–3

None changes a part. [SPEC]/[REPO]:

| Where | Says | Is |
|---|---|---|
| `03-rev5-integration.md` "Result of the merge", row Firmware; K-table "FW5 … not done" | firmware "not yet moved (FW5-1…FW5-12 not done)" | all twelve done in batches 1–3 (`REV5_NOTES.md`; 685 pass, 0 fail, 7 ignored reported; see §6 for my run) |
| HARDWARE_DESIGN §V5.11 | "The firmware items FW5-1…FW5-11 are not done" | done (and there are twelve) |
| HARDWARE_DESIGN §V5 opening, item 1; summary v0.5 paragraph; version table row 0.5 | "the packages have not drawn it yet"; "three 12-ohm" resistors | drawn (3804fc2); four 16 Ω |
| HARDWARE_DESIGN "Notes for the qualified reviewer", heading of the rule-break table | "revision 0.5 orders the resolution below …, not yet drawn or simulated" | drawn and simulated; the T-2 row also still says "ordered" |
| `contract.md` header paragraph | "is in `system-figures.toml` (issue 2)" | issue 5 |
| `contract.md` §0 issue-6 table row "R_S (§2)" | "R1301, R1397, R1398 … (Ohmite 251AS 12 Ω)" | superseded by the issue-7 row (four 16 Ω); harmless but confusing |
| `specs/09_interlock.toml` group `sw2a_gate` note (line 191) and U944 description | "pull-ups R436/R437 100 k" | 47 kΩ (R436, R437 on 04) |
| `specs/13_hv_bridge.toml` line 199 (idle-path note) | "arms it only after both low sides have been off for 9 us" | 39–62 µs (U-1: 35–71 µs) |
| `firmware/REV5_NOTES.md` §R5-1 "What changed" item 5 | "One of the three new 12 Ω resistors open (6 Ω …) 6.3 % weaker" | superseded by batch 2 (four × 16 Ω, DS-12 rerun); mark it historical |
| `[bridge] bridge_test_reading` min, D-77 | 18 V | firmware 24 V (U-5) |
| `[bridge] internal_resistance` | 4.7–5.0 Ω | R_S 3.8–4.2 Ω plus path (U-5) |
| R5-F12…R5-F16, R5-5…R5-12 | only in `REV5_NOTES.md` | not in the K-list or §V5.11 |

**Resolve.** One pass, as T-5's: grep the documents for the superseded values in this table, and copy the firmware's open findings and figure requests into the K-list.

#### U-7 — Minor — The supervisor's own limits leave 3.7 V (adult) and 0.8 V (child) with no allowance for the supervisor's reading noise or rounding

**Where.** `[windows.*] overvoltage_limit_reading_supervisor`, `[limits] firmware_ov_child` max 1,234.2 V, `child_delivery_gate` min 1,235.0 V, `ovp_latch` min 2,065.8 V [TABLE]; HARDWARE_DESIGN §V5.9 K-28.

**What is wrong.** [CALC-R4] I reproduce the tops exactly: adult (2,025 + 7)/0.99 + 304 V/s × (13.5 + 18) ms = **2,062.1 V**; child **1,234.2 V**. The main's bands include its noise allowance (3 V) and confirmation samples; the supervisor's include neither noise nor the 1 V rounding the `rounding_and_staleness` figure assumes. With 3 V of reading noise on the supervisor (the same allowance the main gets) the tops become 2,065.1 V (0.7 V under the latch) and **1,237.2 V (2.2 V inside the child gate's band)**. The consequence is only *which* protection acts first (in either case no shock is delivered above its limit, and the main's stop-miss acts first whenever the main reads correctly), so this is the same kind of finding as K-28 itself, not a hazard. **Resolve.** Add a supervisor reading-noise figure to the table and either lower the child supervisor limit by 3–5 V (the child window top is 1,197 V reading, so 1,195–1,197 V still clears it) or state that the order may invert by a few volts.

### Notes

- **N-1 — The readback checks, traced as drawn, do what §B14.6 says** (§4, §7). I agree with the two corrections the design authority made to review 3's suggestion (inverting '2G06 so that a dead readback reads "blocking"; RB-4 in a charge, because at switch-on `LOWV_OK` alone holds `DRY_OK` high). Two small additions: (a) a **readback pull-up open** (R436 or R437) leaves the line floating; nothing then reliably reads "blocking", so RB-5 and RB-6 lose their ability to see a blocking gate (a second fault is then needed to matter). The STM32's internal pull-up on PE8/PE10 (≈ 40 kΩ [BK]) in parallel would make that single fault benign; `hal::PERMIT_GATE_INPUTS` currently selects no internal pull. (b) The three new inputs sit on LQFP pins **59, 63, 65, each next to a TIM1 shock-command output** (60 `CMD_HA`, 64 `CMD_LB`, 66 `CMD_HB`) [SPEC 04]. I traced the three adjacent-pin shorts: `CHILD_OK_RB_N`–`CMD_HA` and `DRY_OK_RB_N`–`CMD_LB` drag the command low whenever the gate passes (U944 sinks), so the daily bridge test fails; `LOWV_OK_M`–`CMD_HB` makes the main read `CMD_HB` as `LOWV_OK`, which RB-1 sees. All are found; worth one line in §13 and a layout note (keep these pins' traces apart from the command traces).
- **N-2 — The R_S bank figures check out** [CALC-R4]: hottest element (one at −5 %, three at +5 %) 26.9 % of the bank's energy; with the rest of the path taken as 0 Ω (an upper bound the simulation cannot exceed) **68.4 J and ≤ 145 A** at 2,200 V, 105 µF (90.4 J, ≤ 145 A with one open); with 0.6 Ω, 59.7 J / 126 A (81.4 J / 130 A), against [REPO SIM G3] 63.5 J / 128 A (85.5 J / 132 A). Dump time constant 0.42 ms, inside the < 10 ms rating. Rated 400 J / 190 A / 2,500 V: the energy rule of T-4 is met with margin; the failure-mode rule is not (Q-64), as the documents say. One addition: **a single shorted element shorts the whole bank**, so the "shorted R_S" entry of §B14.5's hidden list now has four parts behind it; bulk ceramic rarely fails short [BK], but say so.
- **N-3 — K-29's trades, beyond those stated.** I checked every reader of `LA_OFF10`/`LB_OFF10` in the pin tables (U1212 P1D clock, U1213 DONE clock, U1222/U1223 high-side enables, U1246 idle arming) and the firmware's timing (`sequencer.rs`: `CMD_HA` falls 20 µs after `CMD_LB`, `CMD_HB` rises at 40 µs; P-7 counts from `SEQ_ACT_M_N`; `DONE_AFTER_PHASE2_MAX_US` 63 µs). All are as §V5.3's table says. One trade not stated: the **idle paths are now blind for 39–62 µs (35–71 µs, U-1) after each low side opens, instead of 11–18 µs.** For a low side that fails short *at its own turn-off* while the diagonal high side is still on, current through the patient used to be ended by the idle kill at 11–18 µs; it is now ended by the normal high-side turn-off (firmware 20 µs + ≈ 10 µs carrier decay) or, if the main froze in the gap with `CMD_HA` high, at the end of the lockout. [CALC-R4, simple RC: adult 25 Ω, ≈ 717 V after phase 1, 24 A] the extra patient energy is **≤ ≈ 0.6 J** (≈ 0.3 J at 175 Ω). Small; state it in §V5.3 for completeness.
- **N-4 — 5V0_SYS "good" is inferred from U944 (R5-5).** The firmware starts FW5-3's 10 ms when `DRY_OK_RB_N` first reads low, which U944 can do from ≈ 1.65 V of supply. On a slow ramp `CHG_RUN` can therefore rise before 5V0_SYS is good, which contract issue 7 forbids. WP-E's SIM-E5 shows it harmless as drawn (LT3751 VCC lockout, unpowered test ratio), so this is a contract-wording or a pin matter: either relax the contract to "after U944 conducts + 10 ms, with the SIM-E5 reasoning", or bring a 5V0_SYS power-good to a main input.
- **N-5 — One typed constant duplicates a table figure:** `supervisor.rs` `OVP_FIRST_RESET_AFTER_MS = 10` is `limits.ovp_first_reset_delay` (10 ms) typed by hand; the permit delay next to it is read from the table. Same value today; read it from the table. `OVP_TEST_AFTER_RESET_MS` (20 ms) and `DRY_RUN_PULSE_MAX_MS` (50 ms) are typed because the table lacks them (R5-6, R5-11); fine until the table has them.

---

## 4. The new nets, traced as drawn [SPEC]

Built with `sim/review-4/nets.py` (a cross-sheet net index from the pin tables; read-only).

| Net | Connections (sheet) | Check | Result |
|---|---|---|---|
| `CHILD_OK` | U940 pin 4 (LV1T32 out, 09); U943 pin 3 (LVC1G11 in); U944 pin 1 (LVC2G06 1A); R984 47 k to GND | U944 on the same 5V0_SYS as U940: VIH 0.7 VCC met by VOH ≥ VCC − 0.1 V | OK |
| `DRY_OK` | U942 pin 4; U943 pin 6; U944 pin 3 (2A); R986 47 k to GND | as above | OK |
| `CHILD_OK_RB_N` | U944 pin 6 (1Y, open drain, 09); U401 pin 59 PE8 (04); R436 47 k to 3V3_MAIN (04) | inverting: low = gate passes; Ioff: unpowered U944 high-impedance → reads high (blocking); levels per WP-B CALC-B1 (high ≥ 2.65 V vs VIH 2.19 V at maximum leakage; low ≤ 0.1 V) | OK; one pull per net (R8) |
| `DRY_OK_RB_N` | U944 pin 4 (2Y); U401 pin 63 PE10; R437 47 k to 3V3_MAIN | as above | OK |
| `LOWV_OK` | U703 pin 4 (LMV761 push-pull, 07); R707 1.62 M (hysteresis, 07); R949 100 k to GND (09); U916 pin 2, U942 pin 2 (09); R438 100 k (04) | one default (R949); R438 series to the reader (R7) | OK |
| `LOWV_OK_M` | R438 pin 2; U401 pin 65 PE12 | — | OK |
| U944 pins | 1 `CHILD_OK`, 2 GND, 3 `DRY_OK`, 4 `DRY_OK_RB_N`, 5 5V0_SYS, 6 `CHILD_OK_RB_N` | matches the DBV pinout used for U1012 ('2G07) on sheet 10; the '2G06 pinout was not re-read by me | OK as drawn (`Verify` stays) |
| Sheet 12 lockout | `G_LA_I` → R1254 33.2 k / D1206 (A→K) → `LAO_RC` → C1232 1.5 nF to GND, U1224 pin 2 (LVC1G14) → `LA_OFF10` (R1255 100 k to GND) → U1213 C, U1222 pin 6, U1246 pin 3; mirror for B with R1256, D1207, C1234, U1225, R1257 → U1212 C, U1223, U1246 pin 6 | diode charges at once when the low side turns on; R discharges after; dead gate holds the lockout (R1255/R1257 pull `*_OFF10` low) | OK; band: U-1 |
| R_S | R1301, R1397, R1398, R1399 each `HV_CAP_P`–`HV_BUS_RS`; `HV_BUS_RS` → L1301 | four in parallel, nothing else on the node | OK |
| R1327 | `LSD_0V`–`LSD_N5V`, 1.0 k | 5.0 mA nominal, 4.75 mA at −4 % / +1 % [CALC agrees with WP-G] | OK |

**Logic, end to end.** `SW2A_EN` = `PERMIT_OK` · `CHILD_OK` · `DRY_OK`; `CHILD_OK` = `MC_ADULT` OR `CHILD_V_OK`; `DRY_OK` = `DRY_N` OR `LOWV_OK`; `CHILD_OK_RB_N` = NOT `CHILD_OK`; `DRY_OK_RB_N` = NOT `DRY_OK`. Supply-absent: 5V0_SYS off → U940/U942/U944 unpowered, both readbacks read blocking, `SW2A_EN` off; 3V3_MAIN off → main off, `MC_ADULT` and `LOWV_OK` low (R983, R949), gate blocks. None enables a shock.

---

## 5. Figures recomputed independently

| Figure | Documents / table | Mine | Basis |
|---|---|---|---|
| Leg lockout | 39.0–62.3 µs [TABLE]; 40.1–62.0 [CALC DA5] | 40.1–61.9 µs without leakage; **34.9–71.4 µs with ±5 µA** | [CALC-R4], [SIM-R4] `lockout_leak.cir` (U-1) |
| R_S hottest element, full dump 2,200 V / 105 µF | 63.5 J, 128 A [SIM G3] | 59.7 J / 126 A (0.6 Ω rest); ≤ 68.4 J / 145 A (bound) | [CALC-R4] (N-2) |
| … one element open | 85.5 J, 132 A | 81.4 J / 130 A; ≤ 90.4 J (bound) | [CALC-R4] |
| … from the latch top 2,140 V | 60.1 J; 80.9 J one open | 56.5 / 77.0 J (0.6 Ω); ≤ 64.7 / 85.6 J | [CALC-R4] |
| Dump time constant | < 10 ms rating | 0.42 ms | [CALC-R4] |
| Adult band order: stop max / stop-miss top / main OV top / supervisor OV top / latch min | 1,990.9 / 2,055.3 / 2,060.3 / 2,062.1 / 2,065.8 V | **same** to 0.1 V | [CALC-R4] from the table's lags, confirmations, actuation latencies |
| Child band order: stop max / stop-miss top / main OV top / supervisor OV top / child gate min | 1,165.5 / 1,223.5 / 1,228.5 / 1,234.2 / 1,235.0 V | **same**; 2.2 V inversion with 3 V supervisor noise (U-7) | [CALC-R4] |
| Latch max against rating | 2,140.0 V / 2,200 V | agree | [TABLE] |
| LT3751 primary trip | 2,116–2,316 V (2,409 V overdrive) | inside the latch band at its low end (last resort; acts only on the charger), as review 3 | [TABLE] |
| `LOWV_OK` certainly low / high (main reading) | 65 / 43 V; firmware 68 / 39 V with 3 V noise | agree | [CALC-R4] |
| Bridge-test true peak | "≤ 10.3 V" overshoot (table); 62.9 V [REPO SIM] | ≤ 70.5 V, 0.26 J | [CALC-R4] (U-4) |
| Bridge-test floor 24 V | 51.0 mA (firmware) | 51.0 mA without noise, 38.5 mA with 3 V | [CALC-R4] (U-5) |
| One string element shorted | test stop 326 V; "T-10 finds" | 326.6 V true, **336.8 V reading at the high corner: passes**; adult stop 1,833 V → every adult shock refused | [CALC-R4] (U-2) |
| R1327 preload | 4.75 mA ≥ 4.0 mA | agree | [CALC] |
| Readback levels | CALC-B1 | read and agree with the method; not re-derived | [REPO] |

---

## 6. Firmware against the table and the drawings

- **Figures issue.** `cargo run --offline -p aed-figgen -- --check`: "figures.rs is current" (exit 0) [SIM-R4, at dc0d773]. The guard test requires issue ≥ 5. **T-1 is resolved**: the firmware is on the current table.
- **Whole suite.** `cargo test --offline --workspace` at dc0d773 [SIM-R4]: **685 passed, 0 failed, 7 ignored** over 57 test binaries, the same as REV5_NOTES batch 3 reports. The 7 ignored are those REV5_NOTES lists, including R5-F7's T-10 case (U-2). These are simulation results against the firmware's own plant, which takes its figures from the table; with U-1 the plant's lockout is kinder than the drawing at maximum leakage.
- **Typed constants the table holds:** one duplicate (N-5). Every other number I checked in `readback.rs` (68 / 39 V, 1,212 V), `sequencer.rs` (`DONE_AFTER_PHASE2_MAX_US` 63 µs, `RELAY_HOLD_MAX_AFTER_DONE_US` = `seq_hold_off_after_done` max), `config.rs` (supervisor limits, power-up waits, bridge floor) is computed from `aed_types::figures`.
- **R5-F1…R5-F16:** handled in firmware or recorded as below; **none is a Blocker**.

| Finding | What it is | Status |
|---|---|---|
| R5-F1, F14 | bridge-test floor | firmware 24 V; noise case open (U-5) |
| R5-F2 | `CHILD_V_OK` power-up check waits for a settled reading | handled; consequence (stuck-OK found weekly, not at power-up) correctly stated |
| R5-F3 | child stop stuck "at stop" now a fault in an adult rescue | intended; agree |
| R5-F4, F8 | one R_S element open: plant −4.5…−7.2 % vs table | inside ±15 %; table range should quote WP-G line by line (minor, U-6) |
| R5-F5 | DS-9 0.1 V margin to the stop-miss band top | band top is a calculated bound, not a limit; 10.5 V under the latch; agree it is fine |
| R5-F6, F13 | firmware defects, fixed | agree |
| R5-F7 | T-10 resolution ≈ −9 % | **U-2** (the consequence is larger than the notes say: a single string short) |
| R5-F9, F10, F11 | readback consequences and choices | agree; F10's "after the stop" meets §B14.6 |
| R5-F12 | bridge-test charge peak ≈ 63 V | **U-4** |
| R5-F15 | relay opens under 1–2.5 A before the firmware's report | consistent with D-76; agree |
| R5-F16 | plant now models the lockout | agree; with U-1 the plant's `leg_lockout` min (39.0 µs) is the table's, so the plant is kinder than the drawing at maximum leakage — re-run `fw5_10_…` after U-1 |

---

## 7. Single faults of revision 0.5 parts (sample, against the pin tables)

| Part / fault | Effect as drawn | Seen by | My check |
|---|---|---|---|
| U944 dead, unpowered, VCC pin open | both readbacks high (blocking) | RB-1 | agree |
| U944 1Y stuck low | `CHILD_OK_RB_N` always "passes" | latent; harmless alone (K-37) | agree |
| U944 2Y stuck low | `DRY_OK_RB_N` always "passes" | RB-4 (during the pulse) | agree |
| U944 pin 1–2 short (`CHILD_OK` to GND) | no adult shock | RB-1 | agree |
| U944 pin 2–3 short (`DRY_OK` to GND) | no rescue shock | RB-1 | agree |
| U944 pin 4–5 or 5–6 short (readback to 5V0_SYS) | reads blocking; ≤ 45 µA back into 3V3_MAIN through 47 k (harmless) [CALC-R4: (5.25 − 3.135) V / 47 kΩ] | RB-1 | **new**, agree it is seen |
| R436/R437 open | readback floats when the gate blocks | not reliably; second fault needed (N-1) | **new**; internal pull-up suggested |
| R436/R437 short to 3V3_MAIN | U944 output overloaded when sinking; reads blocking | RB-1 | agree |
| R438 open | PE12 floats | RB-1 or RB-2 (a stuck level fails one of them) | agree |
| R438 short | loses R7 isolation only (same rail) | latent, harmless | agree |
| R984/R986 short | `CHILD_OK`/`DRY_OK` low | RB-1 | agree |
| R984/R986 open | default lost; needs U940/U942 dead too | latent (double) | agree |
| R1254/R1256 open, short; C1232/C1234 open, short | as §V5.3 (corrected in v0.5.1): none latent; C short overloads the gate (K-34) | bridge test / phase cap | agree with WP-D's SIM-D1 lines (read) |
| R1254/R1256 drift or Schmitt leakage high | lockout below 36 µs | not tested by anything | U-1 |
| One R_S element open | −5.1…−5.8 % at 25 Ω | latent (K-1b) | agree |
| One R_S element short | R_S shorted | latent (§B14.5 hidden list) | N-2: now four parts behind it |
| R1327 open | −5 V preload lost; MGJ2 below minimum load, −5 V may drift up | latent (as rev 0.4 K-9 before the change) | **new note**: not listed |
| R4000 open / short | as GP02-40 (stack faults, latent with one shorted device) | latent (listed) | agree |
| One CHG_VS string element short (unchanged part, new evidence) | every shock refused | weekly, not daily | **U-2** |

No single fault I checked delivers a shock when it should not, delivers adult energy to a child, or leaves the capacitor charged.

---

## 8. Status of review 3's findings

| Item | Status | Comment |
|---|---|---|
| T-1 firmware one issue behind | **Resolved** | figgen check clean at dc0d773; suite re-run (§6) |
| T-2 silent permit-gate faults, `LOWV_OK` unread | **Resolved as drawn** | readbacks traced (§4); RB-1…RB-6 in firmware; child-gate-absent faults latent and listed (K-37); N-1 additions |
| T-3 phase 2 on unpublished amplifier speed | **Resolved in substance**; stated margin wrong | U-1 |
| T-4 R1301 rating | **Energy resolved** (four × 400 J; ≤ 68 J bound); failure mode open (Q-64) | N-2 |
| T-5 stale figures | **Resolved for issue 2's list; new stale items** | U-6 |
| T-6 `LSD_OK` overlap 0.1 V | **Open**, stated honestly in the notes for the reviewer | unchanged |
| T-7 stop-miss single sample | **Resolved** (3 confirmations, `main_reading_noise_allowed`, ADS1220 rate named) | noise not established (K-21) |
| T-8 DS-7 worst corner | **Resolved** (child window holds both paths) | — |
| T-9 DS-7 lag | **Resolved** (`child_band_firmware_stop` +13.3 %) | — |
| T-10 70 °C stack leakage | **Resolved** (τ min 188 s) | — |
| T-11 relay operate time | **Resolved** (`patient-relay.md` v0.3/v0.4) | relay still does not exist |

## 9. The open list K-1…K-37

| K | My view |
|---|---|
| K-1 / K-1b | Energy met; failure mode and opened-element withstand open (Q-64). Agree: show the engineer first |
| K-2 | Resolved (T-2) |
| K-3 | Resolved in substance; band restated per U-1 |
| K-4 | Major-class, open (Microchip); unchanged |
| K-5 | Minor; HB lead ≥ 428 µs even with U-1's long end |
| K-6 | Major in a stack with a failed device; unchanged |
| K-7 | Minor; unchanged |
| K-8 | Minor (layout); add review 3's ground-offset limit, still not added |
| K-9 | Resolved (R1327 1.0 k) |
| K-10…K-15 | Unchanged, Minor |
| K-16 | Accept, plus R1327 open (§7), R436/R437 open (N-1), the string short weekly (U-2) |
| K-17, K-18 | Owner / firmware; unchanged |
| K-19 | Firmware items of rev 0.4 now done except as REV5_NOTES lists; restate |
| K-20 | Partly closed (diode pinout confirmed, R4000 drawn); rest open |
| K-21 | Rate named; latency table and noise still not shown (U-5) |
| K-22 | Recorded in the relay requirement; resolved on paper |
| K-23 | Resolved (CI runs the figures check, `92b43e6`) |
| K-24 | Decided; floor and peak open (U-4, U-5) |
| K-25 | Decided; firmware done (FW5-7); relay requirement 4 A |
| K-26 | Decided; firmware done (FW5-8); 20 ms not yet a table key |
| K-27 | Resolved except R5-5…R5-12 |
| K-28 | Resolved; noise not counted (U-7) |
| K-29 | Adopted; trades in N-3 and U-1 |
| K-30 | Open (other comparators' power-up statements) |
| K-31 | Agree; move the ten older pull-ups to 47 kΩ next revision |
| K-32 | Agree; Q-64 (5) |
| K-33 | Agree; and N-4 (the firmware's "5V0 good" is earlier still) |
| K-34 | Agree; if U-1 is fixed by a larger C, size the proposed series resistor for the larger charging current |
| K-35 | **Restate**: with maximum leakage the margin is negative (U-1) |
| K-36 | Agree (Minor) |
| K-37 | Agree; complete as listed |

---

## 10. What I checked and what I did not

**Checked:**
- The new nets of sheets 04, 07, 09 and the lockout and R_S nets of sheets 12 and 13 from the pin tables, with a script (§4), including drawn values, pins, polarity, defaults and supply-absent behaviour.
- The lockout band with and without input leakage (calculation and a small ngspice run), the R_S bank's energy, current and time constant, R1327, the band order adult and child from the table, the bridge-test peak and floor, and the string-short case (`sim/review-4/calc_r4.py`, `calc_r4.txt`, `lockout_leak.cir`, `lockout_leak.txt`).
- Every consumer of `LA_OFF10`/`LB_OFF10` in the pin tables and in the firmware's sequencer.
- The firmware: figures check and full test suite at dc0d773; `readback.rs` (levels, RB-2 monitor logic), the sequencer's command timing and P-7, the supervisor's T-6 timing, the T-10 and weekly level tests' scope; typed constants in `aed-core`.
- The summaries of `sim/rev5-wpb`, `rev5-wpd` (SIM-D1 result lines, the fine-step cases), `rev5-wpg`.

**Not checked:**
- SIM-D2's 32 fault rows line by line (sampled, §7); SIM-C5, SIM-E5, SIM-F5 and DA5's G1/G3 netlists (read the notes only); no re-run of the packages' simulations.
- Sheets 01–03, 05, 06, 08, 10, 11, 14–16 pin by pin (only the nets named here); footprints, layout, creepage; IEC 60601 clauses.
- Any maker datasheet: the SN74LVC1G14 input leakage (±5 µA) is taken from the project's own part notes (WP-D.md) for the same family, the SN74LVC2G06 pinout and leakage from WP-B/WP-D; Ohmite, Yangjie, Microchip figures from the notes.
- The behaviour of the high side with its PNP turn-off failed open (sheet 13 note: 0.98 ms bleed) in the gap before phase 2 — an older item I noticed but did not trace.

**Verified independently:** lockout band (with and without leakage), R_S bank figures, band order, `LOWV_OK` reading levels, bridge-test peak and floor, the string-short case, the firmware/table agreement and test run. **Taken on trust:** every datasheet figure; the packages' simulations; the firmware's plant results quoted from REV5_NOTES.

No repository file was changed except this review and the new folder `hardware/aed-main/sim/review-4/`. `aed-figgen` was run only with `--check`.
