# Third independent review of the hardware design (revision 0.4, design document v0.4.1)

| | |
|---|---|
| Reviewed | `docs/HARDWARE_DESIGN.md` v0.4.1 (§V4, §RC and the sections they point to); `hardware/aed-main/contract.md` issue 5; `hardware/aed-main/system-figures.toml` issue 2; `capture-notes/rev4-changes.md`, `02-rev4-integration.md` (K-1…K-20) and the WP-C, WP-D, WP-E, WP-F, WP-G "Revision 0.4" notes (read in part); the pin tables `hardware/aed-main/specs/*.toml` for sheets 06, 07, 08, 09, 10, 11, 12, 13 (read net by net along the shock chain, not every part); `sim/rev4/`, `sim/rev4-wpc`, `rev4-wpd`, `rev4-wpe`, `rev4-wpf`, `rev4-wpg` (notes, summaries, netlists); `firmware/REV4_NOTES.md` and the parts of `aed-core` (`config.rs`, `rescue.rs`) and `aed-types/src/figures.rs` that implement the hardware/firmware interface; reviews 1 and 2 |
| Commit reviewed | `3fe8dcc` (design v0.4.1, contract issue 5, figures issue 2); drawn circuit from `ce98078` |
| Date | 5 December 2026 |
| Reviewer | an independent reviewer who did not take part in the design (AI) |

> **NOT FOR CONSTRUCTION — unreviewed design.** This review covers a design that has **not been built or measured**. Its simulations use hand-built models. **This is an AI review, not a review by a qualified high-voltage or medical-device engineer, and it does not satisfy SAFETY.md §2a.** It finds errors on paper; it cannot show that anything is safe. Nothing here is an instruction to build, power or test anything, and nothing here is safe or ready for use on a person or animal (SAFETY.md, CLAUDE.md rule 2).

Severity, as in the earlier reviews: **Blocker** = the design as drawn cannot do its job or is unsafe, or the paper design is not internally consistent enough to hand to a qualified engineer; **Major** = fix before the design is called complete; **Minor**; **Note**.

Every number is tagged: **[SIM-R3]** = simulated or run by this reviewer (files in the reviewer's scratch directory, not in the repository; how to reproduce is stated with each one); **[CALC]** = arithmetic shown here; **[EST]** = an estimate, with its basis; **[SPEC]** = read in the pin tables (file and part or net named); **[REPO]** = a figure the project's own documents give, taken on trust unless stated.

---

## 1. Plain-language summary for the owner

**Verdict: READY WITH CONDITIONS** — meaning: the *circuit drawings* of revision 0.4 hang together well enough to be put in front of a qualified high-voltage engineer, once a short list of document and interface corrections is made (§2). It does **not** mean the device works, and it says nothing about safety; nothing here may be built above 50 V.

**What I was asked to do.** Find what is still wrong, especially anything that would stop the device, as drawn, from charging, arming, delivering a two-part shock to an adult and a child, or refusing when it should.

**What I found, in one paragraph.** I followed the shock path through the drawings myself, wire by wire across the sheets, and checked the voltage levels where one sheet's signal enters another sheet's chip (the kind of mistake that was made twice in the change order). **I found no new mistake in the drawn circuit that would stop a shock or deliver one wrongly.** The charger now stops itself where the documents say (I re-ran its simulation and got the same stopping voltages), the leak figure is right (I recomputed it from every resistor on the board and got the same 3.57 MΩ), and the energy figures are right (I recomputed them). Two blockers from the last review are fixed in the drawings.

**But the firmware has not caught up with the latest documents.** On the day of this review the design document says the firmware's safety limits were moved (to 2,025 / 2,030 / 1,205 V) and that the firmware now ends a child charge at 1,152 V in a fault case. The firmware still uses the older numbers (2,040 / 2,070 / 1,215 V and 1,139 V), its own check that its numbers match the table **fails**, and the "601 tests pass" result was obtained with the older table. This is the same kind of gap that caused the last two failures (one side's picture of the other side out of date), so it must be closed and the tests re-run before anyone relies on them. This is finding **T-1**.

**Other important points.**
- The new hardware gates added in this revision (the child check and the self-test check) bring back a kind of fault the project had worked hard to remove: **a single chip failing in a way no self-test notices, which then blocks every shock** (adult, or all). The project knows this (K-2) and has chosen a fix for the next revision; I agree with it and add one more signal, `LOWV_OK`, that nothing reads, although the new self-test protection now depends on it (**T-2**).
- **The second half of every shock still depends on how fast one amplifier chip recovers**, which its maker does not publish (K-3). I suggest a circuit change that removes that dependence instead of waiting for the maker (**T-3**).
- **One resistor (R1301) is drawn with a rating less than half of what one known single fault puts into it** (K-1; **T-4**).
- Smaller: one supply-voltage alarm still overlaps the converter's own worst-case output by 0.1 V although the documents say it was fixed (**T-6**); several sheet notes and the contract still carry superseded numbers, including a self-test level of "≈ 302 V" that is now 1,503 V (**T-5**).

**What you need to decide.** Nothing new beyond Q-61 and Q-62, which are still open. The corrections in §2 are work for the design authority and the firmware work.

---

## 2. Verdict

**READY WITH CONDITIONS** for review by a qualified high-voltage engineer, as a paper design. The conditions, all document or interface work, no circuit change:

1. **T-1:** regenerate the firmware's figures from `system-figures.toml` issue 2, implement the v0.4.1 limits and FW-7's 1,152 V stop, re-run the whole firmware suite and the "does it shock" set, and correct every document that states these as done (integration notes, HARDWARE_DESIGN §V4.4, K-18) until they are.
2. **T-5:** bring the contract (issue 5 rows for `OVP_TRIP`, `OVP_TEST`, `CHG_STOP_A_N`, `CHG_STOP_C_N`) and the sheet notes named in T-5 into line with issue 2 of the figures table.
3. **T-2, T-3, T-4** stay open, but each must be listed in the brief to the qualified engineer as an item where the drawn circuit does **not** meet the project's own rule (no silent shock-blocking single fault; no dependence on unpublished data for every shock; every part rated for its worst single-fault stress). They are not reasons to withhold the drawings from that engineer; they are what that engineer must look at first.

I did not find a Blocker in the drawn circuit. If condition 1 is not met before the drawings are sent, the verdict becomes NOT READY, because the project's own release rule (HARDWARE_DESIGN §RC.3: "a failing scenario blocks the revision") has then not been applied to the figures the design now states.

Counts: **0 Blocker, 4 Major, 7 Minor, 4 Notes.**

---

## 3. Findings

### Majors

#### T-1 — Major — The firmware and its figures are one issue behind the design; the v0.4.1 limits, the FW-7 child stop and the T-6 level exist only in the documents

**Where.** `firmware/crates/aed-types/src/figures.rs` (generated, committed); `aed-core/src/rescue.rs` line 1783; `system-figures.toml` issue 2; HARDWARE_DESIGN v0.4.1 §V4.3, §V4.4; `capture-notes/02-rev4-integration.md` ("Result of the merge" table, K-18); `firmware/REV4_NOTES.md` §1, §5.

**What is wrong.**
- [SIM-R3] At commit `3fe8dcc`, `cargo run -p aed-figgen -- --check` reports `figures.rs is out of date`, and the project's own test `aed-sim/tests/figures.rs::the_committed_figures_file_matches_the_system_figures_table` **fails** (run in a scratch target directory, `cargo test --locked --offline -p aed-sim --test figures`).
- The committed `figures.rs` still holds issue 1: adult `stop_miss_reading` **2,040 V** (table issue 2: 2,025), adult over-voltage limit 2,070 V (2,030), child 1,215 V (1,205), at-plan half-widths 73 / 53 V (71 / 51), `ovp_test_trip` **295.5–309.5 V** (1,486.2–1,520.8 V), and no `firmware_stop_reading` [SPEC: `figures.rs` lines 720–722, 914–917].
- FW-7 (pole A child, pole B adult): `rescue.rs` line 1783 still ends the charge at `window.centre` = 1,139 V reading. HARDWARE_DESIGN §V4.4 says "FW-7 now stops it at the child stop's nominal reading (1,152 V)" and K-18 says "the firmware now ends it at 1,152 V reading". Neither is true in the code.
- The integration notes' table reports "601 passed, 0 failed" as the revision 0.4 result. That run used issue 1. The strict band order of §V4.3, which v0.4.1 introduced precisely because the firmware's DS-9 found v0.4's order did not hold, has **not** been run in the firmware's scenario set.
- The contract (issue 5) still describes `OVP_TEST` as "trips at ≈ 302 V" (T-5). A firmware author reading the contract would write T-6 at the old level, which WP-C showed cannot tell a healthy unit from a broken one.

**Why it matters.** This is root cause RC-1 again, one level later: the design text moved, the firmware's picture of it did not, and the documents say it did. The new limits leave margins of 4.1–7.1 V (§V4.3); whether the firmware with those limits still shocks at every corner has not been shown.

**Evidence of consequence.** [SIM-R3] I regenerated `figures.rs` from issue 2 in a scratch copy of the firmware (no repository file kept changed) and ran the whole workspace (`cargo test --locked --offline --no-fail-fast`). **The "does it shock" scenarios (`does_it_shock.rs`) all passed with the issue-2 limits** (13 passed, DS-4 ignored as before), which is good news for the v0.4.1 ordering. Two tests failed: (a) `figures.rs::the_figures_come_from_the_table_issue_this_firmware_was_written_for`, a deliberate guard against exactly this situation; (b) `aed-core` `rescue_tests::fault_always_leads_to_continue_cpr_prompt`, case "the two voltage readings disagree while charged": with the supervisor reading 80 V high at the 1,973 V stop, the new 2,030 V limit now trips first (`Overvoltage`) instead of `VoltageDisagreement`. That is a test expectation made stale by the lower limit, not a safety failure, but it shows the new limits change which protection acts first. This run still used FW-7's 1,139 V stop, because 1,152 V is not in the code, so DS-7 at v0.4.1 has not been run by anyone.

**Resolve.** Regenerate, implement FW-7 at `windows.child.firmware_stop_reading`, implement the T-6 band from `limits.ovp_test_trip`, re-run the suite, and restate the integration notes and §V4.4/K-18 from the new run. Add a CI step that runs `aed-figgen --check` on every commit that touches the table (the test exists; it was simply not run after the table changed).

#### T-2 — Major — The new permit gates add silent single faults that block every shock, and the one hardware signal the S-6 fix rests on (`LOWV_OK`) is read by nothing

**Where.** Sheet 09 group `sw2a_gate` (U939–U943, R981–R987) [SPEC]; sheet 07 U703; `sim/rev4-wpd/out/sim_d2.txt`; K-2; HARDWARE_DESIGN §13 row 32, §B14.5.

**Traced as drawn [SPEC].** `SW2A_EN` (U943, LVC1G11 on 3V3_SUP) = `PERMIT_OK` · `CHILD_OK` · `DRY_OK`; `CHILD_OK` (U940, LV1T32 on 5V0_SYS) = `MC_ADULT` (U939 LVC1G17 on 3V3_MAIN, buffering `MODE_CHILD_N`) OR `CHILD_V_OK` (sheet 08 U805); `DRY_OK` (U942) = NOT `DRY_RUN` (U941) OR `LOWV_OK`. Polarities and levels check out: every 3.3 V signal enters an SN74LV1T part (VIH ≤ 2.03 V at 5 V), the 5 V outputs enter an LVC part on 3.3 V (5.5 V-tolerant inputs), U902's ON needs 1 V. With one rail absent, SW2a stays off. **The logic is right; the problem is what can fail unseen.**

- **U939 output stuck low** (or `MC_ADULT` shorted low): `CHILD_OK` = `CHILD_V_OK`, which is low above ≈ 1,251 V, so **no adult shock ever**. At switch-on the capacitor is empty, `CHILD_V_OK` is high, T-2 passes. SIM-D2 lists it "LATENT (no self-test sees it)" [`sim_d2.txt` line 20].
- **U941 output stuck low**: `DRY_OK` = `LOWV_OK`, low whenever the capacitor is charged: **no rescue shock ever**; T-2 runs with `DRY_RUN` high, where `DRY_N` is meant to be low anyway, so it passes [line 26].
- These are exactly the faults the real-permit self-tests (D-62, §B14.5 "Why") were introduced to remove: "single faults … hidden until the first rescue shock and then block every shock". Revision 0.4 re-introduces two.
- **`LOWV_OK` has no reader in either controller** [SPEC: net `LOWV_OK` reaches only 07 U703, 09 R949, U916, U942]. It is now the *only* hardware condition that stops a self-test real permit (relay moved, bridge commanded in T-5) into a charged capacitor (S-6), as well as the test-mode limit. Its stuck-high failure is never tested, so it is latent for the life of the unit. §13 row 32 still says "patient relay still blocked in test mode" — true for the test permit, **not** for the D-62 dry run, where the relay does move. With `LOWV_OK` stuck high, S-6's protection reduces again to the shared firmware rule it was meant to back up.

**Resolve.** Draw K-2's readbacks (`CHILD_OK_RB_N`, `DRY_OK_RB_N`) and add a third: `LOWV_OK` to one main-controller input (through the usual 100 kΩ). Then test: (a) at switch-on, with `DRY_RUN` low, `DRY_OK` must read high (finds U941 stuck low); (b) in the weekly full charge, in the adult position, `CHILD_OK` must still read high once `CHILD_V_OK` has fallen above ≈ 1,251 V (finds U939/U940 faults on the adult path), and `LOWV_OK` must read low above ≈ 57 V and high again when empty (finds `LOWV_OK` stuck). Correct §13 row 32 for the dry-run case.

#### T-3 — Major — Phase 2 of every shock rests on an amplifier recovery the maker does not publish; a circuit-side fix is available

**Where.** Sheet 12 groups `faults` (`IDLE_F` = `IDLE_ANY` · `LA_OFF10` · `LB_OFF10`) and `high_side` (lockout 9–20 µs [CALC], 11.1–18 µs [REPO SIM]); sheet 13 D-G7 (R1357 13.3 k, R1396 20.0 k, C1338 22 pF); `sim/rev4-wpg` SIM-G5; `sim/rev4-wpd` N3; K-3.

**What is right.** I confirmed from the pin tables that the drawn slow idle input now comes from its own divider on `INA_OUT` and no longer sees sheet 04's 4.7 nF [SPEC]. SIM-G5's model is fair for what it covers: it replays a full-bridge shunt waveform, includes the real filters on both paths, and sweeps the INA240 slew rate down to a quarter of typical.

**What is not settled.** SIM-D1 shows the sharp edge: slow-detector delay 12 µs passes, 15 µs loses phase 2 [`rev4-wpd/out/summary.txt` N3]. The sheet-12 note itself gives the lockout as **9–20 µs** by calculation; the 11.1 µs lower end comes from the nominal-temperature whole-sheet run (all SIM-D1 lines print `temp_set=27`). So the real margin at the low corner may be 2 µs, not 4, against a part whose slowest behaviour is unknown. Every shock, not only faulted ones, depends on it.

**Resolve (suggestion, for the design authority).** Remove the dependence instead of waiting for TI: arm the **slow** idle path with its own, longer delay after a low side opens (for example 40–60 µs from a second RC on `LB_OFF10`/`LA_OFF10`), and keep the 9–20 µs arming for the **fast** path only. The slow path exists for faults the fast path also sees (a shorted switch; SIM-G1's "fast path dead" cases are double faults), so delaying it by tens of microseconds costs little; simulate SIM-G1 with the new delay to confirm. Also run SIM-D1's N3 sweep at −20 °C and 70 °C with the Schmitt corners together.

#### T-4 — Major — R1301 is rated 80 J against 147–180 J in a known single fault; its failure mode at 2 kV is unknown (K-1)

**Where.** Sheet 13 R1301 (3.9 Ω OY 2 W, `Verify` "≥ 200 J at 2,200 V in ≤ 2 ms") [SPEC]; `sim/rev4` case B; WP-G SIM-G3; HARDWARE_DESIGN §V4.6 S-4.

I agree with the project's own analysis of case B (a low-side switch failing short while blocking under a fully-on high side of the same leg destroys that high side). The drawn part does not meet the requirement the design states for it, and nobody has named a part that does. If R1301 opens cleanly the remaining charge stays on the capacitor until the stacks empty it (they do: the faults release the holds), which is acceptable; if it arcs at 2 kV the energy goes into an arc inside the enclosure. The patient side of the analysis (no extra energy, < 1 nJ) rests on the two low sides holding both pads at `LS_SRC`; that is a model result (the switch model has no short-circuit or saturation behaviour, S-7) and should be stated as such in §13.

**Resolve.** As K-1 says: identify a pulse-rated part (or a series pair) with a published single-pulse energy rating at 2.2 kV; until then, state in §13 that the drawn R1301 does not meet the device's own single-fault rule. Do not draw the island pull-down until Microchip's turn-off data exists (agreed).

### Minors

#### T-5 — Minor — Superseded figures remain in the contract and in sheet notes

Contract issue 5 claims to be in line with the drawn sheets, but [SPEC/REPO]:
- `contract.md` line 97: `OVP_TRIP` "2,105 V nominal (2,071–2,141 V)" (issue 2: 2,104.4, 2,065.8–2,140.0 V); line 98: `OVP_TEST` "trips at ≈ 302 V" (**drawn: ≈ 1,503 V**, R818 22.6 kΩ); line 363: `CHG_STOP_A_N` "1,954.9–1,993.5 V" (1,955.8–1,990.9); `CHG_STOP_C_N` "1,136.4–1,167.7 V" (1,138.5–1,165.5).
- `specs/09_interlock.toml` group `sw2a_gate`: child ceiling "1,236–1,264 V" (1,235.0–1,267.6).
- `specs/10_hv_charger.toml` U1011 description: firmware limits "2,043–2,098 V true" and L2 "2,071–2,141 V" (2,003–2,061.7 and 2,065.8–2,140.0).
- `specs/11_hv_storage.toml` group `ovp`: "2,071–2,141 V".
- `specs/08_sense_sup.toml` group `ovp`: "top of the rev-0.4 adult stop (1,993.5 V)" (1,990.9).
- HARDWARE_DESIGN §13 rows (lines 983, 1014): "≤ 2,141 V", "firmware (≤ 2,098 V)".

None changes a part. The `OVP_TEST` row matters most (T-1). **Resolve:** one pass with a script that greps the specs, contract and design for every number in `system-figures.toml`'s superseded values.

#### T-6 — Minor — The `LSD_OK` upper limit still overlaps the converter's own worst-case output

`system-figures.toml`: `lsd_ok_high` min **21.95 V**; `mgj2_rail_high` max **22.05 V** [REPO; I re-did the trip arithmetic: 1.827 V × 108.87/8.87 = 22.42 V nominal, CALC]. The lower edge of the trip band is 0.10 V **below** the healthy converter's worst-case top, so at that stacked corner `LSD_OK` can fall in a healthy unit: every start is refused (`RAIL_OK` in `START_OK`) or a running shock ends on `SEQ_UV`. WP-G D-G1 and HARDWARE_DESIGN §V4.6 S-12 say the departure from 9.09 kΩ removed the overlap; it reduced it from 0.6 V to 0.1 V. It is not latent (the daily bridge tests run with `LSD_OK` in the start condition and would refuse), so the cost is a unit taken out of service, not a silent failure. **Resolve:** the band is wide (±2.3 %) mostly because `LSD_TH` is taken from `BRIDGE_3V3` (±1.5 %); a threshold from a reference would let the window sit between 22.05 V and 23.0 V. Simply moving R1384 down would push the top above the switches' +23 V gate rating. Alternatively tighten the MGJ2 line term (the +5 % allowance on a regulated 5V0_SYS looks generous), or keep the circuit and state "overlaps by 0.1 V at a stacked corner" instead of "fixed".

#### T-7 — Minor — The adult stop-miss check fires on one sample with 6.2 V of reading margin and no stated noise allowance

`rescue.rs` line 656: `if i.v > i.stop_miss && !stop_acted` on a single reading [SPEC firmware]. With issue 2 the margin between the highest normal fresh reading (2,018.8 V) and the stop-miss reading (2,025 V) is 6.2 V (§V4.3). That reading is taken while the charger switches 21–23 A primary peaks on the same board; D-28's ±(1 % + 7 V) is a static error. A false stop-miss empties the capacitor and faults (`ChargerStopMissing`) — the S-5 pattern (one spurious event ends a rescue) by another route. The 5 ms reading-lag requirement on the main chain that the ordering relies on is also stated as a requirement only (`sensors.main_reading_lag`), with no ADC data-rate choice behind it. **Resolve:** require two or three consecutive readings (costs ≤ 1 V of rise per ms at 304 V/s, well inside the 11.8 V to the latch); add a noise figure for the main reading while charging to the table and to the margin arithmetic; name the ADS1220 data rate that meets 5 ms.

#### T-8 — Minor — The "does it shock" corners do not include each scenario's own worst combination; DS-7 can refuse at a corner not run

RC.3 fixes four corners. For DS-7 (pole B open in the child position, firmware-ended charge) the worst case is main reading **high** (true voltage low), supervisor reading **low**, τ short, 4 s countdown — mixed-i has main low, mixed-ii has τ long and 3 s. [CALC] With the code's 1,139 V stop (T-1): true at stop (1,139 − 7)/1.01 = 1,120.8 V; after 4.10 s at τ 199 s 1,098.3 V; supervisor reading 1,098.3 × 0.99 − 7 = 1,080.3 V, **below** the child at-plan window bottom (1,139 − 53 = 1,086 V in the code; 1,088 V in issue 2): no child shock in that mode-fault case. With v0.4.1's 1,152 V stop: pulse 1,110.6 V, reading 1,087.4 V with the 5 V rounding/staleness the window derivation uses — 0.6 V below 1,088 V. The child window was derived from the hardware-stop path (1,112.7 V), not the DS-7 path (1,110.5 V, `bands.txt`). Needs a mode-switch fault first, hence Minor. **Resolve:** derive the child window from the lower of the two paths (half-width ≈ 52 V), and run each DS scenario at its own worst corner as well as the four shared ones.

#### T-9 — Minor — DS-7's energy band leaves out the main reading's lag

`bands.py` gives DS-7's pulse as 1,110.5–1,158.3 V. The firmware acts when its reading reaches 1,152 V; with the 5 ms lag at 477 V/s the true voltage can be 2.4 V higher (the same lag §V4.3 adds to every other firmware action). [CALC, my re-implementation of `bands.py`'s planner and delivery] upper pulse 1,160.7 V; DS-7 band with C ±5 % **−9.8 … +13.3 %** (table: +12.8 %). **Resolve:** add the lag; still inside the ±15 % placeholder.

#### T-10 — Minor — The standing load's hot end uses 60 °C for the stack leakage; the table's own rule says parts up to 70 °C

`[standing_load] stack_leakage_hot` interpolates the IXTT2N170D2's 25 µA (25 °C) to 500 µA (125 °C) at 60 °C: 70 µA per stack. [EST, same exponential interpolation] at 70 °C ≈ 97 µA per stack → G ≈ 0.504 µS with the other low-corner terms → τ min ≈ **189 s** (table 199 s); adult pulse low end 1,911.2 V (table 1,913.3 V); adult energy low end −3.9 % instead of −3.7 % (voltage chain). Small, but the low τ end sets the drift and the at-plan window bottom. Note also that `I_DSX(off)` is specified at rated voltage; in a 4-device stack each device sees ≈ 490 V, so the estimate is pessimistic in that direction. **Resolve:** state the temperature used, or use 70 °C; O-24's measurement settles it.

#### T-11 — Minor — The relay-start window has ≈ 11 ms of margin only with the reservoir pre-charged; the slow case refuses

[CALC from the table] start must come ≤ `coil_start_window` min 43.4 ms after `K_EN`. Normal: relay 18.4 ms + firmware's 14 ms settle + lead ≈ 32.5 ms (margin ≈ 11 ms). Reservoir not pre-charged (`relay_transfer_slow` 31.8 ms): ≈ 46 ms → start refused. The documents treat the slow case as a `K_SUPPLY_EN` fault; that is fine, but the relay does not exist (D-64) and every relay figure is a target. **Resolve:** record in `patient-relay.md` that operate time ≤ 18.4 ms over life and temperature is a hard requirement of the start window, not only of the time budget.

### Notes

- **N-1 — The charger-stop simulation is fair to the drawn circuit for what it models.** [SIM-R3] I re-ran `sim/rev4-wpe/stop_e1.cir` for the adult nominal and high corners and one extra case with 5V0_SYS at 4.6 V: stops 1,973.42 V, 1,990.79 V and 1,973.21 V, one clean `CHARGE` fall each, overshoot 0.007–0.008 V — the committed figures. It has no ground bounce: the hysteresis is 3.33 mV at `CHG_VS` (2.6 V true) and "1 mV of ground offset = 0.79 V true" [REPO]; with 21–23 A primary pulses on the board, ground offset between the bottom leg, `VREF_C` and the comparators' V− is as important as the 4 fF stray-capacitance rule (K-8). Make the ground-offset limit a numbered layout requirement beside K-8.
- **N-2 — SIM-D1 (sheet 12 whole) is a real advance but runs at 27 °C only, with ideal gates, an idealised bridge current and a pure-delay relay.** Its timing conclusions inherit the corner bands of `logic-relay` and `rev3-wpd`; its logic conclusions (K_HOLD polarity, edge start, caps, kill latch) are what it is good for, and I agree with them.
- **N-3 — The hold-path simulations (SIM-D3, `rev4-wpf`) are thorough** (cold/aged/4.0 V clock to hot/fresh/strong driver, every release mode, temperature proofs printed). Not re-run.
- **N-4 — `MSC090SDA330B2` is drawn with a pinout (1 = K, 2 = A) from a datasheet nobody has opened** (K-20). A reversed freewheel diode on a 2 kV bus is not a subtle error; it must be checked before the drawings go to the engineer, not left as a `Verify` field.

---

## 4. The shock chain as drawn, traced net by net [SPEC]

Each step: what I checked, and the result. "OK" means the drawn connection, polarity, logic level and default do what the documents say.

| Step | Nets / parts | Result |
|---|---|---|
| Mode switch | SW604 (DPDT): pole A common GND → `MODE_CHILD_SW` (child) / `MODE_ADULT_SW`; pole B common 5V0_SYS → `MODE_HW_SW` (child) / NC. Pins 1 and 4 are the same throw | OK: child position grounds `MODE_CHILD_N` (10 k pull-up on 04) and drives `MODE_CHILD_HW` to ≈ 4.95 V (1 k / 100 k R1042), which meets the 3.5 V VIH of U1010/U1005 on 5V0_SYS |
| Charge start | `CHG_RUN` · `HOLD_OK` · `TM_N` (U922, U923 LV1T08, 5V0_SYS) → R959 → `CHARGE_EN` → U1004 (LVC1G97 Schmitt AND with `VTG_DLY`) → `CHG_G1`; `CHG_SESSION` · `HOLD_OK` · `TM_N` → `VTRANS_EN` | OK; both enables need `HOLD_OK` |
| Charger stop | `HV_CAP_P` → 14 × 2.87 MΩ → `CHG_VS` → R1041 ∥ R1044 → `CHG_VSB` → Q1003 ∥ Q1004; U1008 (IN− `CHG_VS`, IN+ `THA`), U1009 (IN+ `THC`); U1010 selector; U1011 AND → R1061/C1040 → `CHARGE` | OK. [CALC] ratio 1 + 40.18 M/51.0 k = 788.84; adult 2.50167 V × 788.84 = 1,973.4 V while charging, re-arm 2.63 V lower; child 1.46019 V × 788.84 = 1,151.9 V; test ratio 1 + 40.18 M/288 k = 140.5 → 351.5 / 205.2 V. All agree with the table |
| Stop readbacks | U1012 (LVC2G07, open drain) → `CHG_STOP_A_N`/`_C_N`, 100 k to 3V3_MAIN on 04; U1005/U1006 → `MODE_HW_RB_N` | OK |
| Holds | `HOLD_x_CLK` → filter → LVC1G17 on the controller's rail → LVC1T45 (VCCA controller rail, VCCB 5V0_SYS) → R990/R991 15 Ω → sheet 11 pump | OK; either rail lost releases that path |
| Over-voltage latch | sheet 08 U803; `OVP_REF` 1.0512 V; Rin 99.99 k, Rf 100 k; filter R817/C813 outside the loop | OK. [CALC] 1.0512 × (1 + 0.9999) × 1,001.0 = 2,104.4 V; with R818 ∥ R808: `OVP_REF` 0.7508 V → 1,503 V. Force path (Q1111 → optos) pulls both bottom gates to ≈ −0.6 V; the "held" sensors then go dark, so `HOLD_OK` also stops the charger |
| Child gate | sheet 08 U805: `CVK_REF` = 2.5 × 10 k/20 k = 1.25 V (+ R823 hysteresis) vs `CVK_SNS` (R820/C814, R824 10 M to 3V3_SUP) | OK. [CALC] 1.25 × 1,001.0 = 1,251.3 V |
| Permit | `PERMIT_CLK` → pump detector → `PERMIT_OK` (TLV7031, 3V3_SUP) → U943 with `CHILD_OK`, `DRY_OK` → `SW2A_EN` → U902 | OK as logic; latent faults in T-2 |
| Rail | SW1 (`REQ_B`) – SW2a ∥ SW2b – SW3 (`HOLD_OK`) – SW4 (TPS22917, `WIN_OPEN_I`) → `BRIDGE_5V`; SW5 (`SEQ_HOLD` · NOT `TEST_MODE`) in parallel | OK |
| Relay | `K_EN` = `RELAY_CMD` · NOT `TM` · `KCAP_N` · `K_HOLD` · `RDY`, `K_HOLD` = `RUN_D1M` OR `IDLE_ANY` (U1278) | OK: the drawn OR form holds the coil while current flows; the change order's AND-NOT form would have dropped it at every pulse, as WP-D found |
| Start | `ACT` clocked by `CMD_LB` rising, D = `START_OK` (incl. NOT `IDLE_ANY`, `RDY`, `WIN`, `RAIL_OK`, `MODE_OK`) | OK (edge start, self-holding) |
| Phase 1 → 2 | `G_LB` → `LB_OFF10` (9–20 µs) clocks `P1D`; `G_HB` needs `LB_OFF10`; `G_LA` needs `P1D`, `HB_ON50`, `HA_OFF150`; `IDLE_F` = `IDLE_ANY` · `LA_OFF10` · `LB_OFF10` | OK as logic; timing margin in T-3 |
| Turn-off | `RUN_L` → low sides; `RUN_D20` → high sides; `RUN_D1M` → coil; `RUN_D15M` → `SEQ_HOLD`; `HOLDCAP_N` backstop | OK |
| Injection gates | U1321–U1323 LVC1G08 on `BRIDGE_3V3`, inputs `BTI_x` (3.3 V) and `TEST_MODE` (5 V) | OK (5.5 V-tolerant inputs; no 3.3-into-5 V error) |
| `LSD_OK` window | U1316, U1319 (TLV7031) → U1320 AND | OK as logic; band overlap T-6 |

**Supply-absent cases checked:** 3V3_MAIN off (no request, `MC_ADULT` and `LOWV_OK` low, path A released); 3V3_SUP off (no permit, `CHILD_V_OK` low via R981, path B released, latch unpowered = accepted latent fault 33); 5V0_SYS off (both paths released, charger and comparators off, `CHILD_OK`/`DRY_OK` low). None enables a shock or charging. Sequencing: U943's inputs see 5 V while 3V3_SUP may be off — LVC Ioff/5.5 V-tolerant, no back-powering.

---

## 5. Figures recomputed independently, and where I differ

| Figure | Table (issue 2) | Mine | Basis |
|---|---|---|---|
| Standing load, board | 3.574 MΩ (0.2798 µS) | **3.574 MΩ**, 116 resistors, 90 nodes | [SIM-R3] my own nodal solve over every two-terminal resistor in the 16 pin tables, rails and `HV_RTN` at 0 V (independent script, not `standing.py`) |
| … with the capacitor's 10 MΩ; τ at 100 µF | 2.633 MΩ; 263 s | 2.633 MΩ; 263.3 s | same |
| τ low end | 199 s | ≈ 189 s if stack leakage is taken at 70 °C | T-10 [EST] |
| Adult stop | 1,955.8 / 1,973.4 / 1,990.9 V | nominal 1,973.4 V [CALC]; corners 1,973.42 and 1,990.79 V [SIM-R3] | stop_e1 re-run |
| Child stop | 1,138.5 / 1,151.9 / 1,165.5 V | nominal 1,151.9 V [CALC] | — |
| Test stops | 351.5 / 205.2 V nominal | 351.5 / 205.2 V [CALC] | ratio 140.5 |
| Over-voltage latch | 2,104.4 V nominal, 2,065.8–2,140.0 V | nominal 2,104.4 V [CALC]; my quick root-sum of the same terms gives ≈ ±32 V, inside their linear band | — |
| Latch test level | 1,503.5 V | 1,503.1 V [CALC] | R818 ∥ R808 |
| Child delivery gate | 1,251.3 V, 1,235.0–1,267.6 V | nominal 1,251.3 V [CALC]; band not re-derived | — |
| `LSD_OK` upper | 22.42 V, 21.95–23.0 V | 22.42 V [CALC]; **overlaps the 22.05 V converter maximum** | T-6 |
| Phase-1 cap | 11.37 ms nominal | 11.37 ms [CALC] | 113 k × 100 nF × ln(1/0.3655) |
| Band order, adult | margins +7.1 / +11.8 / +4.1 V | agree with the arithmetic; the firmware does not yet implement it (T-1); stop-miss noise not budgeted (T-7) | `bands.txt` |
| Energy, adult, 25–175 Ω | −3.7…+4.5 % (−7.2…+8.7 % with C) | **−7.2…+8.7 %** (with C) | [CALC] my own planner/delivery script (planned at 1,950 V, 100 µF; delivered at 1,913.3 / 1,969.8 V, 95/100/105 µF, every 5 Ω) |
| Energy, child | −9.4…+11.8 % | **−9.4…+11.8 %** | same |
| Energy, DS-7 | −9.8…+12.8 % | **−9.8…+13.3 %** with the reading lag | T-9 |
| Relay start margin | — | ≈ 11 ms (normal), negative with a cold reservoir | T-11 |

Where I agree, I used the drawn part values from the pin tables, not the notes' arithmetic.

---

## 6. Simulations: what I re-ran, and whether the models are fair

| Simulation | Re-run? | Judgement |
|---|---|---|
| Charger stop, SIM-E1 (`rev4-wpe/stop_e1.cir`) | **Yes**, three cases (N-1) | Fair for the comparator path. Behavioural LT3751 ("a started cycle completes"); no ground offset; noise coupled only through a stray capacitance onto `CHG_VS`. Would change the conclusion: a ground offset of a few mV during switching (N-1) |
| Sheet 12 whole, SIM-D1 (`rev4-wpd`) | Read, not re-run | Logic fair; 27 °C only; ideal bridge current; relay a pure delay; slow idle detector a pure delay. Passes because the INA240 behaviour is assumed (T-3) |
| Idle clearing, SIM-G5 (`rev4-wpg`) | Read the netlist | Fair: real filters, replayed full-bridge shunt waveform, slew swept. Leaves out the INA240's (unpublished) overload recovery, relevant only above 107 A |
| Hold / release, SIM-D3 and `rev4-wpf` | Read the outputs | Thorough; translator strength at the strong corner is an [EST] (6 Ω); otherwise fair |
| Over-voltage latch and child gate, `rev4-wpc` | Read | Not re-run; arithmetic re-done (§5) |
| Firmware "does it shock" | **Yes**, with figures issue 2 regenerated in a scratch copy | See T-1 |
| S-4 cases A and B, `sim/rev4` | Read | Case A plausible; case B's "destroyed" is the only robust conclusion (no short-circuit model) |

I found no failed operating point or temperature trap in the folders I read: every result line I saw prints a temperature proof, and the run scripts grep for fallbacks. I did not re-check every folder for these traps.

---

## 7. Status of every S- and J- item

"Resolved" = present in the drawn pin tables (or firmware, where it is a firmware item) and, where I checked, doing what is claimed. It does not mean it works on a real board.

| Item | Status | Comment |
|---|---|---|
| S-1 charger set point | **Resolved** in the drawings | stop re-simulated (N-1); firmware limits behind (T-1) |
| S-2 drain + blanking | **Resolved** on paper | drain re-computed (§5); one final top-up (D-69) in firmware |
| S-3 cap self-test bands | **Resolved** (firmware, input capture) | not re-checked on the pins |
| S-4 low side short mid-phase | **Partly**: case A resolved; relay current-hold drawn correctly; case B open | T-4 |
| S-5 latch noise / reset | **Partly**: filter drawn; policy waits for Q-62; `OVP_SENSE` itself unfiltered (K-14, layout) | — |
| S-6 diversity, dry-run gate | **Partly; new hazard** | gate drawn correctly, but `LOWV_OK` unread and latent, two new silent shock-blocking faults (T-2); FW-11(b), (c) not done |
| S-7 survival claims | **Open** (O-1) | restated honestly in §13 |
| S-8 figures | **Resolved** (board figure confirmed); τ low end slightly optimistic (T-10) | — |
| S-9 end-of-life parts | **Partly**: diode replaced by a part whose datasheet is unread (N-4); switch lifecycle open | — |
| S-10 overstated summary | Resolved | — |
| S-11 firmware claims | **Re-opened** | the integration notes repeat "601 pass" for an out-of-date table (T-1) |
| S-12 gate-supply over-voltage | **Partly** | window drawn, still overlaps by 0.1 V (T-6); −5 V preload K-9 |
| S-13 refused start | Resolved (firmware FW-12) | — |
| S-14 comparator offsets | Resolved | — |
| S-15 depletion ratings | Resolved (text) | not re-read |
| S-16 SW4 reverse current | Resolved on paper (TPS22917) | production status unverified (K-20) |
| S-17 50 V test permit | Resolved (firmware) | — |
| J-1 temperature trap | Resolved | proofs printed in every rev-0.4 run I read |
| J-2 hold at −20 °C | Resolved on paper (SIM-D3) | availability cost: a 5V0_SYS dip below ≈ 4.0 V dumps the charge |
| J-3 bridge-protection test | **Partly**: drawn; FW-16 not written; proves "trips", not "where" (K-11) | — |
| J-4 | = S-2 | — |
| J-5 latch level | **Partly**: drawn at 1,503 V; T-6 not written; contract still says 302 V (T-5) | — |
| J-6 open film | Requirement (cable ≤ 0.2 µH) | layout |
| J-7 held margin | Resolved | — |
| J-8 shorted-switch survival | **Open** | K-4 |
| J-9 XFER leakage | Resolved on paper; C1253 1 µF ±2 % C0G not identified | — |
| J-10 GP02-40 | **Open** (supply) | — |
| J-11 gate clamp | Resolved; **new open requirement** K-6 (clamp leakage) | — |
| J-12 battery load | Resolved; on-time 239.7 ms vs 250 ms limit (K-10) | — |
| J-13 refresh clock | **Open** (ADI) | 6.21 or 7.43 s |
| J-14, J-15, J-16 | Resolved in substance; contract rows stale (T-5) | — |
| J-17 relay coil rise | Requirement | no relay exists |
| J-18 515 kΩ | **Open** (TI) | — |
| J-19 noise margin | **Open**; FW-20 bounds the consequence | — |
| J-20 cap bands | Resolved | — |
| J-21 bounce | Resolved on paper (stretcher) | — |
| J-22 latch noise, power-up | Resolved on paper | — |
| J-23 battery protector | **Open** (ADI minimum) | — |
| J-24 net class, coating | Requirements | layout |
| J-25 tests at 40–50 V | **Partly**: edge start simulated; FW-14 not done | — |
| J-26 sheet 12 whole | Resolved (SIM-D1), at 27 °C (N-2) | — |

---

## 8. Single faults of parts added in revision 0.4 (sample checked against the pin tables)

| Part / fault | Claimed effect | My check |
|---|---|---|
| U1011 output stuck high (charger AND) | `CHARGE` ignores stops and `CHG_RUN`; caught by firmware limits and L2; `VTRANS_EN` still removes supply | Agree. The L2 force also darkens the "held" sensors, so `HOLD_OK` drops both enables — the charger stops even if firmware fails. Description's figures stale (T-5) |
| U1010 output stuck high (child uses adult stop) | latent; firmware child limits, child gate | Agree; needs firmware failure **and** a gate fault to deliver adult energy to a child |
| One `CHG_VS` string element shorted | stops ≈ 7 % low; at-plan refuses; T-10 finds it | Agree; [CALC] test stop then ≈ 326 V, outside 347.8–358.2 V |
| One bottom-leg resistor open | stops at ≈ 987 V; T-10 finds | Agree; [CALC] test stop ≈ 299 V |
| One test FET shorted | test stop = normal stop; firmware's 375 V test ceiling ends it | Agree (firmware not written, FW-15) |
| `CHG_TEST` stuck high | every charge stops at 351 V → "stops early" fault | Agree; visible, blocks shocks |
| U939 / U941 output stuck low | blocks adult / all shocks, latent | **Agree it is latent; I rate it Major (T-2)** |
| `LOWV_OK` stuck high | not tabulated for the dry-run path | **New: latent; defeats S-6 and the test-mode limit together (T-2)** |
| R824 open / R820 open (child gate) | +2 V / "above ceiling" within ≈ 1 s | Agree from the drawn network |
| Q802/Q803 one shorted | harmless; both shorted (double) = every adult charge trips | Agree |
| R1357 open (slow idle) | slow path dead, fast remains (latent) | Agree |

No single fault I checked delivers a shock when it should not, delivers adult energy to a child, exceeds the capacitor rating (L2 ≤ 2,140 V, L3 ≤ 2,316 V / 2,409 V with overdrive inside the 2,420 V surge rating), or leaves the capacitor charged (the stacks conduct whenever their hold is lost).

---

## 9. Do the self-tests detect what the documents say?

- **T-10 (charger stops), T-6 (latch level), T-11 (child gate level), T-12 (bridge injections), FW-14 (switch tests at 40–50 V):** the hardware supports them as drawn; **none is written in firmware** (K-19). Until they are, the charger stop drift, the latch level, the child-gate level and the bridge comparators are latent.
- **T-6 sequence works as described in §B14.5** (release one path, re-hold near 1,450 V, recharge with `OVP_TEST` high, trip near 1,503 V); §V4.3's sentence "the T-6 step lowers the latch threshold only after the full charge has been checked" is consistent with it. The sheet 08 note's "raise `OVP_TEST` before the charge" reads as if it were the whole weekly charge; reword it to match §B14.5.
- **Latent faults no test finds** (in addition to K-16): U939/U941 stuck low (block shocks); `MC_ADULT`/`CHILD_OK`/`DRY_N`/`DRY_OK` stuck in the "allow" direction (gates absent); **`LOWV_OK` stuck high** (T-2); the high-side kill latch stuck clear (sheet 12 note); `LSD_OK` stuck high; one shorted test FET (harmless); C813, C1028 open (filters lost); the "held" sensor not-held level at 70 °C (0.12 V above VIH at the worst dark current, sheet 09 `held` note — unchanged from rev 0.3, Minor).

---

## 10. Parts

- **Not identified or not a catalogue part:** the storage capacitor and T1001 (made to order); the patient relay (D-64, no part exists); R1004 (fusible, ≥ 3 kV); **R1301 with a ≥ 200 J single-pulse rating (T-4)**; C1253 1 µF ±2 % C0G; HVCR2512 4.02 MΩ (not in Stackpole's standard list) and the composed 100 MΩ order code.
- **Resting on unread or unpublished data:** MSC090SDA330B2 (datasheet never opened; pinout drawn, N-4); INA240 minimum speed and overload recovery (T-3); MSC080SMA330B4N Zθ below 10 µs, turn-off and short-circuit behaviour (K-4, T-4); SMF15CA hot leakage at 3.5 V (K-6); MGJ2 output envelope (from a mirror's graph; T-6); TPS259850 insertion delay after each enable; TLV9031 power-up state; LT3751 refresh clock in charge mode (K-7); BSS138 off-leakage at 1–2 V (K-12).
- **Lifecycle:** GP02-40 NRND (J-10); MSC080SMA330B4N listings only; TPS22917 production status.
- **Stress:** the TPS22917's QOD (tied to `VOUT`) has no stated resistance limit; at the 150 Ω typical it draws ≈ 33 mA from SW5 while the window is closed and the sequence hold is on — fine at that value; ask TI for the minimum.

---

## 11. The open list K-1…K-20

| K | My view |
|---|---|
| K-1 | **Major** (T-4); not a blocker for review: the engineer must see it |
| K-2 | **Major** (T-2); extend with `LOWV_OK` |
| K-3 | **Major** (T-3); a design-side fix is available now |
| K-4 | Major (= J-8, O-1); needs Microchip |
| K-5 | Minor; slower high-side turn-on is inside the 100 µs lead |
| K-6 | Major in a stack with one already-failed device; requirement is right |
| K-7 | Minor; the 7.43 s case was shown to still shock in the firmware plant (REV4 §5b.2) |
| K-8 | Minor; add the ground-offset limit (N-1) |
| K-9 | Minor; R1327 1.0 kΩ is a cheap fix — do it in the next revision |
| K-10 | Minor |
| K-11 | Minor; inherent in a trip-only injection |
| K-12 | Minor |
| K-13 | Minor |
| K-14 | Minor (layout) |
| K-15 | Minor |
| K-16 | Accept the list; add the T-2 items |
| K-17 | Owner (Q-58) |
| K-18 | **Restate**: DS-7's 1,152 V stop is not implemented (T-1) |
| K-19 | Firmware; see T-1 for the part that is an interface error, not unfinished work |
| K-20 | Accept; MSC090SDA330B2 pinout should be checked before the engineer's review (N-4) |

**Is anything a blocker for "internally consistent, ready for a qualified engineer"?** Not in the drawings. The firmware/table mismatch (T-1) and the stale contract rows (T-5) are consistency defects between documents and must be fixed first; that is why the verdict carries conditions.

---

## 12. What I checked and what I did not

**Checked:**
- The shock chain net by net across sheets 06, 07 (net `LOWV_OK` only), 08, 09, 10, 11 (group notes, OVP force, hold), 12 (group notes and logic), 13 (idle, `LSD_OK`, injection gates), with a script that builds the cross-sheet netlist from the pin tables (§4).
- Logic levels at every crossing in §4.
- Standing load (own nodal solve), charger stops (calc and re-run simulation), test stops, latch and its test level, child gate nominal, `LSD_OK`, phase-cap nominal, band order arithmetic, delivered energy (own script), relay start margin.
- The committed firmware figures against the table (`aed-figgen --check`, the figures test), FW-5 and FW-7 in `rescue.rs`, and a full firmware test run with issue 2 figures in a scratch copy.

**Not checked:**
- Sheets 01–05, 14, 15, 16 pin by pin; footprints; layout, creepage and clearance; IEC 60601-2-4 clauses (standard not in the repository).
- The bands (min/max) of the latch, child gate and `LSD_OK` term by term (only nominals and the structure).
- Re-running SIM-D1, SIM-D3, SIM-F1, SIM-G1…G5, `rev4-wpc` and S-4; the bridge thermal models.
- Battery, dock, power-on logic, front ends, compression and rhythm algorithms.
- Maker datasheets: I read none myself in this review; every datasheet figure is taken from the project's notes.

**Verified independently:** standing load; adult/child/test stops (calc + SIM); latch nominal and test level; child gate nominal; `LSD_OK` upper nominal and its overlap; phase-1 cap nominal; energy bands (own code); the firmware/table mismatch and its test failure; the logic and level of every crossing in §4; the absence of any reader of `LOWV_OK`.

**Taken on trust:** every datasheet figure; the tolerance bands' min/max; SIM-D1, SIM-D3, SIM-G1…G5 and `rev4-wpc` results; relay figures (targets); the S-4 case A/B energies; the MGJ2 envelope.

**Process note.** While checking T-1 I ran the firmware's figure generator once from a build directory that pointed back at the repository, and it overwrote `firmware/crates/aed-types/src/figures.rs` in the working tree. I restored it at once with `git checkout -- firmware/crates/aed-types/src/figures.rs` and confirmed `git status` clean; the regenerated run was then made only in a scratch copy. No other repository file was touched apart from this review.
