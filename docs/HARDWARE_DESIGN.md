# Hardware design specification

| Version | Date | What changed |
|---|---|---|
| 0.1 | 27 Nov 2026 | First design specification, written before schematic capture: topology and parts for every block, the arithmetic, the sheet plan (`hardware/aed-main/hierarchy.toml`) and the net contract (`hardware/aed-main/contract.md`). |
| **0.2** | **27 Nov 2026** | **Revised after the independent review** (`docs/reviews/2026-11-27-hardware-design-review.md`, findings R-1 to R-31) and decisions **D-59** (consent starts a shock; hardware finishes it), **D-60** (mode-switch disagreement → adult ceiling, read back) and **D-61** (low-voltage test permit). Main changes: a hardware **shock sequencer** with a non-retriggerable latched time cap, a sequence hold that keeps the bridge powered to the end of the planned pulse, a maximum permit window, defined turn-off order and supply-collapse behaviour (§B13); a **freewheel diode** for the series coil (§B6.5); the SN6505B replaced by a **gated push-pull high-side drive** with no soft-start (§B6.3); the charger's supply switch and CHARGE pin **split**, regulation by the CHARGE pin, FB used only as a child ceiling, a consistent **threshold stack-up** (§B4); "held" now **actively proven** by an optocoupler that needs the negative gate bias (§B5.4); four devices per discharge stack, an active release, gate clamps, hold referenced to the stack; **test-permit mode** (§B14); a patient relay coil supply with on-time cap, hold-up and a position contact (§B7); two rectifiers in series and an eFuse that isolates charger faults (§B4); the bridge logic moved to its own sheet; **16 sheets, 8 capture work packages**; a "Firmware requirements from hardware" section (§F); a "Response to review" section (§R). |
| **0.3** | **27 Nov 2026** | **Revised after the first schematic capture (25 integration issues I-1…I-25, `hardware/aed-main/capture-notes/00-integration.md`) and the first circuit simulations** (`hardware/aed-main/sim/bridge`, `charger-storage`, `logic-relay`, plus the check runs in `sim/rev3`), with provisional decisions **D-62 to D-67**. Main changes: discharge stacks rebuilt on **1,700 V devices with gate steering and a resistor and capacitor across each device** (the v0.2 "727 V with one device shorted" was wrong: 2,141 V simulated); **two independent "held" sensors per path**; hold pump, release and sensor re-valued for −20 °C; **over-voltage limits re-placed** (firmware 2,070 V reading, comparator 2,107 V and **latching**, charger-chip trip moved above the normal range as a last resort); **high sides turned off at once on a current fault**, a **fast 3 A idle-current path**, a **carrier-loss detector** on each high-side island, over-current trip **80 A**, a **local film capacitor**, a **low-side supply monitor**; **per-phase hardware time caps** (D-63); **relay-coil reservoir filled before the shock** (`K_SUPPLY_EN`); **real-permit self-test steps** (D-62); compression sensing given its own resistors and blanked while charging (D-67); patient relay and capacitor requirement sheets in `docs/requirements/` (D-64, D-65); contract issue 3 (10 new nets). §V3 maps every issue and simulation finding to its resolution. |
| **0.4** | **4 Dec 2026** | **Revised after the second independent review** (`docs/reviews/2026-11-28-hardware-design-review-2.md`, S-1…S-17), the 26 integration problems J-1…J-26 (`capture-notes/01-rev3-integration.md`), the simulation audit (`sim/rev3-fix`) and **owner decisions D-68 and D-69**. Main changes: **the charger stops itself at fixed hardware points** (adult ≈ 1,973 V, child ≈ 1,151 V; FB grounded; own sense string, reference and two comparators, read back), controllers only check with widened windows; **charge high, no top-ups, one final top-up** before the countdown; **child delivery gate** in hardware; standing load corrected (2.35 MΩ as drawn) and reduced (2.63 MΩ); **level tests** of the charger stops, the over-voltage latch and the child gate; **test injection** into the bridge's current comparators; hardware gate on the real-permit self-test (`DRY_RUN`/`LOWV_OK`); hold clock at 5 V (J-2); over-voltage latch input filter; `LSD_OK` window; cold-rated eFuse; replacement freewheel diode; band-ordering table; S-4 simulated; **root-cause section and `system-figures.toml`**. Contract issue 4 (8 new nets). §V4 maps every finding to its resolution; §RC explains why it happened. |
| **0.4.1** | **5 Dec 2026** | **Brought into line with the revision 0.4 sheets as drawn and simulated** (merge ce98078; every package's "Revision 0.4" notes and `sim/rev4-wp*`; `firmware/REV4_NOTES.md`). No new circuit change. Every accepted departure folded in (§V4.12); band ordering re-derived from the drawn bands — **v0.4's claimed strict order did not hold** (firmware DS-9): adult stop-miss 2,040 → **2,025 V**, firmware over-voltage limits 2,070 → **2,030 V** adult and 1,215 → **1,205 V** child, reading lag counted (§V4.3); T-6 level test at **≈ 1,503 V inside the weekly full charge**, T-10/T-11 windows as drawn (§B14.5); status of every S-/J- item (§V4.11); root cause extended with the change-order errors this round caught (§RC.4). Contract issue 5; `system-figures.toml` issue 2; open problems K-1…K-20 in `capture-notes/02-rev4-integration.md`. **Corrected the same day after the third review** (`docs/reviews/2026-12-05-hardware-design-review-3.md`, ready with conditions): superseded figures removed from the contract and the sheet notes (T-5); over-confident statements corrected ("firmware is to…" where it has not yet done so; S-12 overlap reduced, not removed; §13 row 32; 27 °C-only timing; unread diode pinout); `system-figures.toml` issue 3 (T-7…T-10); "Notes for the qualified reviewer" added; K-21…K-23. |
| **0.5** | **9 Dec 2026** | **Design authority's revision after the third review's three rule-breaks and the maker data of 9 Dec 2026** (§V5; change order `capture-notes/rev5-changes.md`, contract issue 6, `system-figures.toml` issue 4, checking runs `sim/rev5-da/`). **Ordered, not yet drawn:** R1301 → three 400 J bulk-ceramic resistors in parallel (K-1); readbacks `CHILD_OK_RB_N`, `DRY_OK_RB_N` and a reader of `LOWV_OK` on the main controller with switch-on, daily, weekly and pre-shock checks (K-2, §B14.6); both leg lockouts lengthened to 39–62 µs so phase 2 no longer depends on the INA240 (K-3 by the K-29 form, integrator decision; the scoped twelve-part design was simulated and withdrawn); R1327 1.0 kΩ (K-9); GP02-40 → R4000; diode pinout confirmed. **Decided on paper:** TLV9031 power-up (no part change, firmware waits); low-voltage bridge test at 31 V / 50 mA (K-24); relay release bounded by the sequence hold (K-25); T-6 with `OVP_RST` held high and the firmware's choices C-1…C-8 (K-26); actuation latencies and the missing figures in the table (K-27, K-21). New finding K-28 (supervisor's over-voltage band reached the latch's), resolved by the supervisor's own limits 2,025 / 1,200 V. Provisional decisions D-73…D-77; owner question Q-64. |
| **0.5.1** | **9 Dec 2026** | **Brought into line with the revision 0.5 sheets as drawn and simulated** (merge 3804fc2: 843 nets, 4,525 pin connections, 1,708 parts, ERC 0 errors; packages' "Revision 0.5" notes and `sim/rev5-wp*`; integration notes `capture-notes/03-rev5-integration.md`). Departures folded in: R_S **four** 251AS 16 Ω (one open −5.1…−5.8 % at 25 Ω [SIM]; v0.5's −6.3 % for three had the pulse-length effect's sign wrong); readback pull-ups R436/R437 and the gate defaults R984/R986 **47 kΩ** (maker-maximum leakage); R4000 in DO-15; `CHILD_V_OK` power-up window up to **10.4 ms** (not 3.3 ms) and FW5-3's waits re-timed; the lockout parts' single faults corrected (§V5.3); child-gate-absent latent faults listed in full (§B14.6). New open items K-31…K-37 (older 100 kΩ pull-ups, TLV9031 input above its absolute maximum while unpowered, slow-ramp start-up, lockout-capacitor short, 36 µs margin). Contract issue 7; `system-figures.toml` issue 5. |
| **0.5.2** | **9 Dec 2026** | **Corrections after the fourth review** (`docs/reviews/2026-12-09-hardware-design-review-4.md`, ready with conditions, 0 blockers, 0 majors, U-1…U-7, N-1…N-5); no circuit change (§V5.12). Leg lockout restated with the gates' maximum input leakage (34.9–71.4 µs) and the idle-clear requirement lowered to 33 µs, with a next-revision fix (10.5 kΩ / 4.7 nF); T-10 does not find a shorted charger-string element at the high reading corner (weekly instead); bridge-test floor 24 V and charge peak ≤ 70.5 V stated, both harmless; supervisor's own limits 2,024 / 1,197 V with its noise counted; firmware FW5-1…FW5-12 done (batches 1–3). Contract issue 8, `system-figures.toml` issue 6; owner question Q-65 (weekly test in the CHILD position); open items K-38…K-48. |

> **NOT FOR CONSTRUCTION — unreviewed design.** This document was written with AI assistance. **It has not been reviewed by a qualified high-voltage or medical-device engineer, and nothing in it has been built or measured.** It has had two independent paper reviews, themselves AI-assisted, and parts of it have been simulated (ngspice, with models built by hand from datasheet figures because the makers' models could not be obtained or used); simulated figures are tagged [SIM-done] with their source and are no better than those models. It may contain errors that would make a built circuit dangerous or useless. The storage capacitor in this design holds about 190 joules at about 2,000 volts, far above the level that stops a heart, and keeps it after the power is off. This is a design on paper for review and criticism (SAFETY.md §2a, D-13). It contains no assembly steps and no bring-up procedures, and it does not tell anyone to build or power anything (CLAUDE.md rule 2, D-10, D-18). Nothing here is safe or ready for use on a person or animal.

How to read the tags:
- **[CALC]** arithmetic done for this document; the working is shown.
- **[EST]** an engineering estimate; its basis is stated.
- **[BK]** background knowledge not re-checked against a source this time.
- **[UNVERIFIED]** looked for and not confirmed, or depends on a datasheet that could not be opened.
- **[SIM]** can only be settled by circuit simulation or, later, measurement (§16 lists them all).
- **[SIM-done]** simulated (ngspice 42, hand-built models) in the study named beside it: BR = `sim/bridge/notes.md`, CS = `sim/charger-storage/notes.md`, LR = `sim/logic-relay/notes.md`, R3 = `sim/rev3/notes.md`, FIX = `sim/rev3-fix/notes.md`, R4 = `sim/rev4/notes.md` (all under `hardware/aed-main/`).
- **v0.4:** every as-drawn system figure (bands, timings, thresholds, standing load) is held in `hardware/aed-main/system-figures.toml`; where this document and that file disagree on a number, the file is newer and this document is wrong (§RC).
- **"read 27 Nov 2026"** = datasheet text read that day; **"page only"** = product page, listing or search extract.

Decision numbers (D-xx) and questions (Q-xx) refer to [DECISIONS.md](../DECISIONS.md). Review findings are R-xx.

---

## Plain-language summary

**Version 0.5.2 (9 Dec 2026).** A fourth independent review found no circuit error that needs a change now; it corrected several figures and statements (§V5.12). The most useful: one timing band was a little narrower than the circuit guarantees once the chips' worst-case leakage is counted, so the requirement on the current detectors is tightened (they still have about five times the time they need) and a two-part fix is proposed for the next revision; and one charger fault is found by the weekly test rather than the daily one, as the documents had claimed. The firmware has caught up with revision 0.5.

**Version 0.5.1 (9 Dec 2026).** The packages drew revision 0.5 and simulated their sheets. Nothing they found changes a decision, but several figures move: the series resistor is drawn as four parts instead of three (so that one breaking costs at most about 6 % of a shock's energy, not 8 %); four pull-up resistors are smaller than ordered, because the makers' worst-case leakage figures needed it; and a comparator whose maker withdrew its power-up guarantee can give a wrong answer for up to about 10 thousandths of a second, not 3 (still harmless, but the firmware waits longer before checking it). Seven new open items are listed (`capture-notes/03-rev5-integration.md`).

**Version 0.5 (9 Dec 2026).** The third review found three places where the drawn circuit breaks the project's own rules. This version orders the fixes (not yet drawn): a series resistor rated for the energy it can be asked to take in a known fault; three new signals so the main controller can see two gates that could otherwise block every shock unseen, and the low-voltage safety signal of the self-test; and a longer pause after the first half of the shock, made by changing two resistors, so the second half no longer depends on an amplifier speed nobody publishes. It also settles the firmware's open questions and puts the figures the firmware was typing in by hand into the shared table (§V5).

**Version 0.4.1 (5 Dec 2026).** The eight sheet packages drew revision 0.4 and simulated their sheets as drawn. That found four errors in the design authority's own change order, each of which would have stopped or spoiled shocks (§RC.4), and one old fault that would have cut every shock to its first half since revision 0.3; all are corrected in the drawing. This version describes the circuit as drawn, re-derives the safety-limit ladder from the drawn figures (two firmware limits move down, §V4.3), and lists what is still open (`capture-notes/02-rev4-integration.md`).

**Version 0.4 in one paragraph.** A second independent review found that, as drawn and with the firmware as written, the device would not have delivered an adult shock: the charger had no stopping point of its own, and the capacitor leaked so fast that keeping it topped up blinded compression sensing until every shock decision was thrown away. Revision 0.4 gives the charger its own fixed stopping points for adult and child, charges slightly high and lets the voltage drift during the countdown with no top-ups (owner decisions D-68, D-69), blocks any child charge that has stopped at the adult point in hardware, and makes the self-test check the *levels* of its protections, not only that they act. The worst-case delivered energy across 25–175 Ω is now −3.8 to +4.8 % (adult) and −6.7 to +7.8 % (child) from the voltage chain (calculated). §V4 lists every finding and its resolution; §RC explains why two rounds of design and checking missed it and what changes.

**What this is.** The parts study chose *kinds* of parts. This document turns them into a circuit design that several engineers can draw at the same time. Version 0.2 fixed the problems an independent review found (§R). **Version 0.3 fixes what the first drawing of the circuit and the first computer simulations of it found** (§V3): 25 issues from the drawing and about forty findings from the simulations. Most were fixable with part changes. A few were real design mistakes: the discharge paths could put twice their rating on one transistor after a single failure; a failed bottom output switch could destroy the top one before protection acted; a frozen controller could let up to about 180 J through instead of 150 J. All three are fixed on paper and checked again in simulation. What is still open is listed in §V3.3 and §16.

**How a shock now works (D-59).** Before a shock, three things must all be true: the main controller asks for it, the supervisor permits it, and both discharge paths are held off. Each of the controllers' signals is a constantly changing signal that only running software can make. When all three are true a supply rail for the output stage comes up, a relay moves the pads from the heart-signal electronics to the output stage, and the main controller's timer runs the two-phase shock. **From the first moment current flows, plain hardware takes over the power:** it keeps the output stage's supply up until the pulse ends, whatever the two controllers' consents do next, but never for longer than a fixed hardware limit (about 11 and 8 thousandths of a second for the two halves, 25 overall), which nothing can extend. (v0.4, S-10: the *lengths* of the two halves still come from the main controller's timer; if the main controller resets in the middle of a half, that half ends early and the shock is cut short — an under-dose, reported as a fault.) Then it turns the switches off in a fixed order, returns the pads, and refuses another shock until both controllers have withdrawn their signals. This matters because during a shock the pad reading must go "open" and the capacitor voltage must fall; if those changes could withdraw permission, the pulse would be cut off at a random moment. Cancel, a stopped controller, overheating and over-voltage can still stop a shock **before** it starts; once it has started they cannot, by design, and the worst extra energy that can then reach the patient is worked out in §B13.6.

**The big choices.**

1. **Charging the capacitor.** A transformer-based "flyback" charger (Analog Devices LT3751) lifts the 6–8 V battery to 1,950 V in 3.3–5.3 s in simulation, about 5.9 s at the worst corner once the made-to-order transformer's own losses are included (it must be at least 90 % efficient). **v0.4: the charger stops itself at fixed hardware points (about 1,973 V adult, 1,151 V child, D-68); the software only allows it to run and checks the result.** Behind that, **a firmware limit and an independent hardware comparator** keep the capacitor below its 2,200 V rating, the comparator now **latches** so it empties the capacitor completely, a **last-resort stop inside the charger chip** sits above the normal range, and a fourth layer (D-25) **cuts the charger's power** whenever either discharge path is not proven held off. In child mode a hardware gate refuses to pass a shock permit above about 1,250 V (v0.4; it replaces the charger chip's child ceiling).
2. **Emptying the capacitor by default.** Two parallel paths, each made of four 1,700-volt transistors that **conduct unless actively held off**. The main controller alone holds path A off; the supervisor alone holds path B. If either stops, its path empties the capacitor within about 2 seconds. "Held off" is proven by **two** independent light-coupled sensors per path, each of which can only light up if the holding voltage is really there, so a broken sensor reads "not held" and one failed sensor cannot fake "held".
3. **Delivering the shock.** Four 3,300-volt silicon-carbide transistors. The two "bottom" ones do the precise timing with catalogue drivers. The two "top" ones float up to 2,000 V and are switched slowly through small made-to-order transformers; a buzzing signal on the transformer keeps them on, silence turns them off. If a bottom switch has failed short, a fast detector now notices current within about a tenth of a microsecond and turns the top switches off at once, and a small detector on each top switch's floating supply empties it as soon as the buzzing stops.
4. **A self-test that reaches the shock path (D-61, D-62).** A "test permit" lets the device exercise the interlock and all four output switches **only while the capacitor is below about 60 V, enforced by a hardware comparator**, and **only into an internal test resistor: the hardware makes it impossible for the patient relay to move in test mode.** Version 0.3 adds (provisionally, D-62) steps that use the **real** permit and move the patient relay while both controllers have measured the capacitor below 60 V, because some parts used only by a real shock could otherwise fail unseen and then block every shock (§B14.5).
5. **Protecting the heart-signal electronics.** At rest a relay connects the pads to the heart-signal electronics; only an energised relay connects them to the output stage. The relay now has its own coil supply, a hardware limit on how long its coil can be on, enough stored energy that it cannot drop out in the middle of a shock, and a contact that tells the main controller where it is.
6. **Two controllers that cannot fail together.** ST STM32U585 (main) and NXP MCX A153 (supervisor), different makers (D-39), each with its own regulator, crystal, capacitor-voltage measurement, pad-resistance measurement, capacitor temperature sensor, cancel contact and alarm (supervisor).

**What it costs.** The v0.2 fixes added parts: a 22-chip discrete logic sheet for the shock sequence, an eighth discharge transistor pair, optocouplers, a second rectifier, a freewheel diode, a relay coil supply: **+45–80 g**. Version 0.3 adds about **+30–60 g** more [EST], almost all of it the local film capacitor of the output stage whose size is not yet known (§14). The lower-risk set is now about **910–970 g** [EST], over the 900 g accepted for a first prototype (D-43, Q-56). That is listed as a strained decision (§18).

**What is still unknown.** The same top risks as before (switch pulse ratings — Microchip publishes no turn-off or short-circuit rating —, the made-to-order transformers, the patient relay, spacing at 2 kV); charger interference with compression sensing is now known to be too large to design out, so readings are discarded while charging (D-67, Q-58). Simulation settled most timing questions; §16 lists what it could not settle and the second round of simulations.

**One board or two.** Still expected to be two: a low-voltage board (sheets 01–09) and a high-voltage/patient board (sheets 10–16).

---

## Notes for the qualified reviewer

**Read this first.** Three AI-assisted reviews have checked this paper design; none is a review by a qualified
high-voltage or medical-device engineer (SAFETY.md §2a). This section lists, plainly, where the drawn circuit does
**not** meet the project's own rules, which claims rest on figures no maker has published, and what no review has
checked at all. Nothing here is built or measured.

**Known rule-breaks in the drawn circuit (revision 0.4).** Each is open in the drawing; **revision 0.5 orders the
resolution below (§V5, `capture-notes/rev5-changes.md`); drawn and simulated in revision 0.5 (merge 3804fc2), reviewed in review 4.**

| No. | Rule it breaks | What is drawn | Planned for the next revision |
|---|---|---|---|
| T-2 (K-2) | **No single fault may silently block every shock** (D-62's purpose) | On sheet 09, U939's output stuck low blocks every adult shock; U941's output stuck low blocks every rescue shock; no self-test sees either. `LOWV_OK`, now the only hardware guard of the real-permit self-test (S-6), is read by no controller, so its stuck-high failure is latent for life | **Rev 0.5 (drawn, D-74):** inverting open-drain readbacks `CHILD_OK_RB_N`, `DRY_OK_RB_N` (SN74LVC2G06 U944) and a reader of `LOWV_OK`, main pins PE8/PE10/PE12 (87 of 114); checks RB-1…RB-6 (§B14.6). Still latent: `CHILD_OK` stuck high in the CHILD position |
| T-3 (K-3) | **No shock may depend on unpublished maker data** | Phase 2 of every shock is lost if sheet 13's slow idle-current detector (INA240) has not cleared within ≈ 9 µs of phase 1 ending; TI publishes only typical speeds and no overload recovery. Simulated 1.5–7.0 µs, at 27 °C only on sheet 12 | **Rev 0.5 (ordered, D-75, K-29 form):** both leg lockouts lengthened to 39–62 µs (R1254/R1256 33.2 kΩ, no new parts): the phase-2 high side and both idle paths wait until the INA240 path has had ≥ 39 µs to clear (requirement ≤ 36 µs; 5 × the slowest simulated). Double faults behave as in rev 0.4 [SIM] |
| T-4 (K-1) | **Every part rated for its worst single-fault stress** | R1301 (3.9 Ω, 2 W, 80 J single pulse) must absorb 147–180 J after a same-side bottom-switch short destroys the top switch; its failure at 2 kV (clean open, or arc) is unknown | **Rev 0.5 (drawn, D-73):** four Ohmite 251AS 16 Ω in parallel, 400 J each (< 10 ms), 2,500 V; hottest element ≤ 64 J / 128 A (≤ 86 J / 132 A with one open) [SIM]. **Failure mode and opened-element withstand still not published** (Q-64); one element open is a latent fault (−5.1…−5.8 % energy at 25 Ω [SIM]) |

Also below the project's own bar, smaller: the `LSD_OK` upper band overlaps the converter's worst case by 0.10 V at
a stacked corner (§V4.6 S-12). (The freewheel diode MSC090SDA330B2's pinout is now confirmed from its data sheet,
§V5.10.) **New in revision 0.5:** the supervisor's firmware over-voltage band, counting its 18 ms of action, reaches
1.4 V into the latch's band (adult) and 4.3 V into the child gate's (K-28); rev 0.5 gives the supervisor its own
limits (2,025 / 1,200 V reading), 3.7 / 0.8 V under them.

**Claims that rest on data a maker has not published** (each is a `Verify` field or a K-item):
- MSC080SMA330B4N: thermal impedance below ≈ 7 µs, turn-off safe area, short-circuit and avalanche behaviour —
  every "survives a fault" statement (§13 rows 18, 18a, 18b, 18c, 19, 24a; K-4, K-5).
- INA240: minimum slew rate, bandwidth and overload recovery (T-3, K-3).
- LT3751: whether its refresh clock acts in charge mode (charge time 6.21 s or 7.43 s; K-7).
- SMF15CA: leakage at 3.5 V and 70 °C (stack sharing with a failed device; K-6).
- BSS138: off-state leakage at 1–2 V (test stop levels, latch threshold; K-12).
- MGJ2D052005SC: output envelope (read from a mirror's graph; S-12).
- TPS259850: insertion delay after each enable; PG pull-up level. TPS22917: QOD resistance minimum; production status.
- TLV9031: input bias maximum (typical only). AD7171: offset, gain and noise (typical only).
- IXTT2N170D2: off-state leakage at its working voltage and 70 °C (τ low end; O-24).
- Ohmite 251AS (rev 0.5 R_S bank): failure mode, opened-element withstand at 2.2 kV, joule rating at 1.8–2.2 kV; order
  code. Yangjie R4000: leakage column not headed "max". TLV9031: no power-up state
  (withdrawn by TI, §V5.5), and its inputs above 6 V while unpowered (K-32). SN74LVC2G06: no off-state leakage with
  the supply on (only Ioff ±10 µA). R4000 is DO-15, not DO-41 (no figure changes). `I_SHOCK` offset and noise at
  50–200 mA (≤ 20 mA required, §V5.6). C1253 1 µF ±2 % C0G: no part identified. TPS61089 at 515 kΩ (J-18). Battery protector minimum
  current (J-23). The patient relay, storage capacitor, transformers and series coil do not exist yet (made to order).
- The main controller's reading lag and noise while charging (≤ 5 ms, ≤ 3 V): rev 0.5 names the rate (≥ 1,000 SPS,
  lag ≤ 4.5 ms [CALC], §V5.9) but the ADS1220's latency table was not re-opened; the noise is not measured (K-21).

**What no review has checked:** sheets 01–05 and 14–16 pin by pin; every footprint (24 are still to be drawn);
layout, creepage and clearance (§B12 holds only placeholders); every IEC 60601-1 / 60601-2-4 clause (the standards
are not in the repository); every datasheet figure the notes quote — the reviews took them on trust from the
project's notes; the bands (min/max) of the latch, child gate and `LSD_OK` term by term (review 3 checked nominals);
the battery, dock, power-on logic, front ends, and the compression and rhythm algorithms; and anything measured.

---

## Contents

- **Notes for the qualified reviewer** (known rule-breaks T-2, T-3, T-4 and their rev 0.5 resolutions; unpublished data; what no review checked)
- §0 Requirements baseline; departures from the parts study
- §B1 Power · §B2 Controllers · §B3 Front ends · §B4 Charger · §B5 Storage and discharge · §B6 Output bridge · §B7 Patient relay and pad interface · §B8 Interlock · §B9 Sensing · §B10 User interface · §B11 Durable memory and timekeeping · §B12 Creepage and partitioning · **§B13 The shock sequence (D-59, D-63)** · **§B14 Test-permit mode and self-test (D-61, D-62)**
- §11 Rail tree · §12 Power budget · §13 Single-fault table · §14 Made-to-order parts and weight · §15 Test points · §16 Open technical questions (including everything that needs simulation) · §17 Questions for the owner · §18 Strained decisions · §19 Not verified · §20 Sources
- **§F Firmware requirements from hardware** · **§R Response to review** · **§V3 Revision 0.3: every integration issue and simulation finding, and its resolution**
- **§V5 Revision 0.5: R1301, readbacks, slow idle arming, TLV9031, low-voltage test, relay release, T-6, figures (K-1…K-27)** · **§V4 Revision 0.4: the second review, owner decisions D-68/D-69, band ordering (§V4.3), delivered energy (§V4.4), every S- and J- item (§V4.6, §V4.7)** · **§RC Root cause and process changes**

---

## §0. Requirements baseline

The whole of DECISIONS.md is the baseline. The ones that shape the circuit most:

| Decision | What it requires of the circuit | Where |
|---|---|---|
| D-02, D-23 | Biphasic truncated exponential from one 100 µF capacitor at 1,950 V adult / 1,150 V child; phases 3–12 ms, 0.5 ms gap; about 5 Ω internal resistance assumed | §B5, §B6, §B13 |
| D-03, D-04 | 150 J adult, 50 J child (stored 190.1 / 66.1 J) | §B4 |
| D-05, D-57 | One pad set; the pad connector reports which pad set is fitted | §B7 |
| D-06, D-19 | Fully automatic: no shock button | §B8, §B13 |
| D-07, D-44 | Rechargeable, two cells | §B1 |
| D-09, D-45, D-46 | No radio; sealed dock contacts for charging and records | §B1.4 |
| D-15, D-49 | Weekly full-energy and daily low-voltage self-test into the internal load; battery under load | §B1.3, §B5, §B14 |
| D-25 | Charger cut off in hardware whenever the discharge path is active | §B4.6, §B8 |
| D-26 | Supervisor's own alarm | §B10.2 |
| D-28 | Two voltage sensors, each 1 % + 7 V | §B9.1 |
| D-29 | Charge during analysis, ≤ 7 s | §B4 |
| D-32, D-36 | Pads sensed to about 250 Ω; compression through pad resistance | §B3 |
| D-39 | Two Cortex-M33 controllers from different makers | §B2 |
| D-41, D-53 | Made-to-order capacitor, 100 µF, ≥ 2,200 V | §B5 |
| D-42 | Made-to-order parts get a published specification | §14 |
| D-48, D-51, D-54–D-56 | Six temperature points, one read only by the supervisor; charge limits | §B9.2, §B11 |
| **D-59** | **Consent starts a shock; hardware completes it under a non-extendable cap; lockout until consent is removed** | **§B13** |
| **D-60** | **Mode-switch contacts disagree → hardware ceiling = adult; readback to the main** | **§B4.4, §B10.4** |
| **D-61** | **Low-voltage test permit exercises the interlock and output switches** | **§B14** |
| D-62 (prov.) | Self-test may use the real permit and move the patient relay below 60 V | §B14.5 |
| D-63 (prov.) | Per-phase hardware time caps; firmware phase maxima 10 / 6.7 ms | §B13.3, §B13.6 |
| D-64, D-65 (prov.) | Relay and capacitor made to order with published requirement sheets (internal bleed, surge rating) | §B7.2, §B5.1, §14 |
| D-66 (prov.) | No steady load below 1 MΩ on the battery rail | §B1.1 |
| D-67 (prov.) | Compression sensing: own sense resistors; readings discarded while charging | §B3.4 |
| **D-68** | **Charger stops at fixed hardware points (adult, child); controllers only check with widened windows** | **§B4.4, §V4.2, §V4.3** |
| **D-69** | **Charge high, no top-ups after the stop, one final top-up, none in the countdown** | **§B5.6, §V4.5** |

### Departures from the parts study (version 0.4)

| Parts study | This design | Why |
|---|---|---|
| Charger 44–50 W in, 7.6 A average / 15 A peak | 53 W in, **9.2 A average / 21 A peak** at a cold 5.8 V pack [CALC §B4.2] | LT3751 boundary-mode arithmetic for ≤ 7 s |
| One discharge path, three resistors | **Two independent paths**, each **four** switches and three resistors | No single open part may leave the capacitor charged; four devices keep margin with one shorted (R-22) |
| Patient isolation by two switches in series | A **patient relay** (pads at rest on the front ends) | Charging during analysis (D-29); a shorted high-side switch would otherwise put 2 kV on a pad during CPR (§B7.1) |
| ADS1292R, MAX30009 as upgrade | ADS1292R for the main; **MAX30009 for the supervisor's own reading** | hal.rs requires the supervisor's own pad measurement |
| Appendix B2 gate isolation on all four switches | Made-to-order transformers on the **two high-side switches only** | Low-side drivers' barriers see only volts |
| Voltage-chain budget 0.87 % | 0.92 % (main, thick film) / 0.51 % (supervisor, thin film) | Re-done with chosen parts |

---

## §B1. Power

### B1.1 Pack, protection and fuel gauge (sheet `01_power_battery`)

Two 18650 cells in series (D-44; Molicel P28A class), midpoint tap, an NTC on each cell, **ADI MAX17320** protector and fuel gauge with external protection MOSFETs, main fuse **F101 25 A** time-lag to `VBAT_SYS`.

| Item | Part | Rating vs need | Source |
|---|---|---|---|
| Cells | Molicel INR-18650-P28A × 2, made into a pack by a pack assembler with both NTCs and a keyed connector | 20.2 Wh | parts study §5 |
| Protector + gauge | **ADI MAX17320** (2S–4S, protector with external N-FETs, programmable over-current and short-circuit thresholds and delays, SHA-256, self-discharge detection) | −40 to +85 °C [BK] | analog.com/en/products/max17320.html (page only) |
| Protection MOSFETs | 2 × 30 V N-channel, ≤ 2 mΩ, ≥ 40 A pulse (capture choice) | 9.2 A average, 21 A peak drawn through the charger's bulk capacitors (§B4.3) | — |
| F101 | 25 A time-lag, ≥ 32 V | backup to the protector | [UNVERIFIED part] |

**Protection coordination (R-16).** The order in which protections act on a fault downstream of `VBAT_SYS` must be: **the faulty load's own limiter first, the pack protector never** (except for a short on `VBAT_SYS` itself). So:
- The charger's supply is fed through an **eFuse with a fast current limit** (TPS25982 in v0.3; **TPS259850 in v0.4**, cold-rated, §B4.3) set at about 13 A; a shorted primary switch or an inrush is limited there in microseconds and the eFuse latches off.
- Each regulator has its own small fuse (§B1.6).
- The MAX17320's discharge over-current and short-circuit thresholds are set **above** what any limited branch can draw: over-current ≥ 35 A **or** a delay ≥ 1 ms (v0.3: the charger eFuse can pass up to ≈ 30 A for 0.48 ms before it trips, WP-E C6), short-circuit ≥ 60 A with ≥ 100 µs delay (WP-A set 65 A / 192 µs).
- **v0.3 correction (WP-A C-3, LR §4):** the MAX17320 has no timed auto-retry. It releases a discharge fault when the load is removed: it sources a test current into PCKP (30 µA typical; **no minimum published**, MAX17320 datasheet Rev 5) and releases when PCKP rises above 1 V (1.5 V in another place of the same datasheet). That works only if the battery rail is nearly unloaded. **Rule (D-66): no steady resistive load below 1 MΩ on `VBAT_SYS` from any sheet.** The lowest drawn load is 8.0 MΩ (U304 enable divider). Simulated (LR §4.2): with 30 µA, loads below ≈ 45 kΩ block release; with 15 µA even 100 kΩ blocks it. With the 1 MΩ rule release works down to ≈ 10 µA [CALC: 8 µA modelled leakage + 1.5 V / (1 MΩ ∥ 8 MΩ) = 9.7 µA]. Settling the minimum needs ADI's figure.
- **Residual risk (Q-52, open):** a hard short on `VBAT_SYS` itself (upstream of every branch fuse) trips the pack protector and everything goes dark, including the supervisor's alarm, until the short is removed or the device is docked. Listed in §13 (fault 40). No independent alarm cell is added (D-66).
- **Mid-point (v0.3, I-1):** the pack mid-point is a contract net `VBAT_MID` from 01 to the dock charger on 02 (MID and CBSET), so the charger regulates each cell. Only one of the two balancers (MAX17320, BQ25887) is enabled.

**Reverse and short protection.** Keyed internal connector (no series reverse MOSFET: it would cost 0.2–0.4 W at 21 A peaks for a fault the connector prevents [EST]); short circuits per the coordination above.

### B1.2 Cell temperatures

Cell NTCs → MAX17320 thermistor inputs; the main reads them over I²C (`TempPoint::Cell1/Cell2`).

### B1.3 Battery-under-load test (`MainHardware::battery_under_load`)

A pulse-rated **0.80 Ω** load (two 0.40 Ω resistors, WP-A) switched by an N-MOSFET (`BAT_LOAD_EN`). [CALC] 10.4 A (86 W) at 8.4 V. A **hardware RC time limit** turns the load off after 124–220 ms [CALC, WP-A] even if `BAT_LOAD_EN` sticks. **v0.3 (I-25):** as drawn, a line toggled at 10–100 Hz restarted the limit every cycle and kept 14.5–22.7 W in the resistors [SIM-done LR §4.3]; a BAS116 in series with the timing resistor (now 78.7 kΩ), a 4.7 MΩ recharge resistor and a 100 kΩ input resistor cut that to 1.8–2.2 W [SIM-done for the diode and resistors; the 78.7 kΩ value is CALC, second round]. (Using the charger as the load was rejected: boundary-mode power is low at low capacitor voltage.)

### B1.4 Dock contacts and battery charger (sheet `02_power_dock`)

Flat contacts on the device, springs in the dock: `DOCK_5V`, `DOCK_GND`, `DOCK_DATA` (Q-47 option (a) assumed: the dock is the reader; `DOCK_D2` reserved for option (b)).

| Function | Part | Why |
|---|---|---|
| Input protection | TI **TPS25947** eFuse (2.7–23 V, over-voltage cut-off, reverse-current blocking [BK]) after a 6.0 V TVS | faulty dock; reverse blocking keeps battery voltage off the contacts |
| Charger | TI **BQ25887** 2-cell boost charger, 2 A, cell balancing, JEITA thermistor input, −40 to +85 °C | 2S from 5 V |
| Charge window | BQ25887 TS network for a 0–45 °C hard stop [UNVERIFIED that TS reaches 45 °C; else an external comparator gates CE] | D-48 |
| Data | open-drain driver powered from `VDOCK`, receiver = Ioff Schmitt buffer on `3V3_MAIN`; **pull-up in the dock** | contact dead when undocked |
| Dock detect | `DOCK_DET_N` switched by `VDOCK` | wakes the device |

### B1.5 Battery charging limits

Three layers stop charging outside 0–45 °C: BQ25887 TS (hardware), MAX17320 charge-temperature protection (hardware), firmware via `CHGR_CE_N`, which defaults to *enabled* so a docked, switched-off device still charges.

### B1.6 Rails and their independence (sheet `03_power_rails`)

| Rail | Part | Input | Peak / typical | Notes |
|---|---|---|---|---|
| `3V3_MAIN` | TI **TPS629210** buck (3–17 V, 1 A [BK]) | VBAT_SYS via own 1 A fuse | 80 / 25 mA | main domain |
| `3V3_SUP` | **separate** TPS629210 | VBAT_SYS via own 1 A fuse | 60 / 15 mA | supervisor domain only |
| `5V0_SYS` | TI **TPS62130** buck (3–17 V, 3 A [BK]) | VBAT_SYS via own 3 A fuse | 1.2 A / 50 mA | audio, LT3751 VCC, interlock logic, `BRIDGE_5V` source |
| `3V3_AON` | TI **TPS70933** LDO (to 30 V, ≈ 1 µA quiescent [BK]) | VBAT_SYS | 5 mA / 10 µA | wake timer, ready latch, display |
| `BRIDGE_5V` | output of the interlock (§B8) | 5V0_SYS | 0.6 A for ≤ 150 ms | only while a shock or test is allowed |
| `BRIDGE_3V3` | LDO on sheet 12 with **≥ 2 ms hold-up** | BRIDGE_5V | 60 mA | bridge logic and driver input sides (§B13.5) |
| `1V8_SUP` | LDO on sheet 16 | 3V3_SUP | 5 mA | MAX30009 |

**A loss of `5V0_SYS` is a safe failure:** the charger and bridge lose their supply; the interlock's "held" inputs lose their pull-ups and read "not held". **v0.4 (J-2):** the hold clocks now reach the pumps through translators whose output side is on `5V0_SYS`, so its loss also **releases both discharge paths within ≤ 20 ms** (18.7 ms from the start of a 20 ms fall, 9.6 ms for a 1 ms fall [SIM-done sim/rev4-wpf, v0.4.1]; v0.4 quoted ≈ 11 ms from FIX) — a common cause, accepted because it acts in the default-discharge direction, cannot cause a shock (the bridge rail also comes from `5V0_SYS`), and only costs a charge if `5V0_SYS` is lost (a sag to 4.0 V still holds; at 3.0 V a cold path releases after ≈ 39 ms, sim/rev4-wpf R4.2). Each translator's input side stays on its own controller's rail, so a controller still releases only its own path. The patient relay coil does not hang on `5V0_SYS` (§B7.2).

`5V0_SYS` must stay ≥ 4.9 V down to a pack voltage of 5.2 V so the LT3751's VCC lock-out (4.8 V, §B4.3) does not trip: TPS62130 in 100 % duty drops about 0.5 A × 0.2 Ω ≈ 0.1 V [EST] (R-20).

### B1.7 Power-on and wake logic

| Enable | Turned on by (hardware OR) |
|---|---|
| `3V3_MAIN` | power button **or** wake-timer interrupt latch **or** dock present **or** `MAIN_KEEP` |
| `3V3_SUP` | power button **or** `SUP_WAKE` (main, for scheduled self-tests) **or** `SUP_KEEP` |
| `5V0_SYS` | `EN_5V0` (main; default off) |

The power button enables both controller regulators directly, with no logic between (D-26). How the device is switched on in an emergency is owner question 1 (§17).

### B1.8 Always-on domain

`3V3_AON` powers only the RV-3028-C7 wake timer, the ready latch and LED flasher, the memory display and its blanking buffer, and the wake-line pull-ups. Signals from it into a controller go through ≥ 100 kΩ or an Ioff buffer (contract rule R7).

---

## §B2. Controllers

### B2.1 Choice

| Role | Part | Why |
|---|---|---|
| Main | **ST STM32U585ZIT6** (Cortex-M33 160 MHz, 2 MB flash, **LQFP144**) | Qualified Rust target (D-39); enough advanced timers; **the 144-pin package** gives headroom after the review added nine signals (v0.1 chose LQFP100, which is now full) [UNVERIFIED: I/O count per package; DS13086 not opened] |
| Supervisor | **NXP MCXA153VLH** (Cortex-M33 96 MHz, LQFP64, −40 to +125 °C, 12-bit ADC with a 16-bit mode; NXP datasheet, page only) | Different maker (D-39) |

Both run an independent hardware watchdog (≤ 50 ms timeout, own oscillator), whose reset puts every pin in its reset state, which the contract's default resistors make safe.

### B2.2 Main controller pin budget

| Group | Nets (contract names) | Pins |
|---|---|---:|
| Front end | `AFE_SCLK, AFE_MOSI, AFE_MISO, AFE_CS_N, AFE_DRDY_N, AFE_START, AFE_RESET_N` | 7 |
| Voltage ADC | `HVM_SCLK, HVM_MOSI, HVM_MISO, HVM_CS_N, HVM_DRDY_N` | 5 |
| Flash + F-RAM (local) | — | 5 |
| Display | `LCD_SCLK, LCD_SI, LCD_SCS, LCD_BLANK` | 4 |
| I²C | `I2C_M_SCL, I2C_M_SDA` | 2 |
| Audio | `I2S_BCLK, I2S_LRCLK, I2S_SD, AMP_SD_N` | 4 |
| Link | `LINK_M2S, LINK_S2M` | 2 |
| Dock | `DOCK_TX, DOCK_RX, DOCK_DET_N` | 3 |
| Battery | `GAUGE_ALRT_N, BAT_LOAD_EN, CHGR_INT_N, CHGR_CE_N` | 4 |
| Charger | `CHG_SESSION, CHG_RUN, CHG_DONE_N, CHG_FAULT_N, MODE_HW_RB_N` | 5 |
| Interlock | `HOLD_M_CLK, SHOCK_REQ, BRIDGE_ARMED_N, HOLD_RB_A_N, HOLD_RB_B_N` | 5 |
| Bridge | `CMD_HA, CMD_LA, CMD_HB, CMD_LB` (one advanced timer), `RELAY_CMD, BTEST_CMD, I_SHOCK` (ADC), `SEQ_ACT_M_N, SEQ_DONE_M_N, BR_FAULT_N, K_REST_N` | 11 |
| User interface | `CANCEL_M_N, MODE_ADULT_N, MODE_CHILD_N, PWR_BTN_N` | 4 |
| Ready latch | `READY_D, READY_CLK` | 2 |
| Power | `MAIN_KEEP, SUP_WAKE, EN_5V0, RTC_INT_N` | 4 |
| Pads | `PAD_PRESENT_N, PAD_ID_1W, NTC_PADS` (ADC) | 3 |
| Debug + clocks | SWDIO, SWCLK, HSE ×2, LSE ×2 | 6 |
| v0.3 additions | `K_SUPPLY_EN`, `HOLD_RB_A2_N`, `HOLD_RB_B2_N` | 3 |
| **Total** | | **73 + 6 = 79** of 114 GPIO on LQFP144 (v0.2 said "76 + 6 = 82 of about 110": the rows summed to 70; 114 verified by WP-B from DS13086) |

### B2.3 Supervisor pin budget

| Group | Nets | Pins |
|---|---|---:|
| Consents | `HOLD_S_CLK, PERMIT_CLK, TEST_PERMIT_CLK` | 3 |
| Status in | `SEQ_ACT_S_N, SEQ_DONE_S_N, OVP_TRIP` | 3 |
| Cancel | `CANCEL_S_N` | 1 |
| Link | `LINK_M2S, LINK_S2M` | 2 |
| Pad-impedance front end | `SBZ_SCLK, SBZ_MOSI, SBZ_MISO, SBZ_CS_N, SBZ_INT_N` | 5 |
| Voltage ADC | `HVS_SCLK, HVS_DOUT, HVS_PDRST_N` | 3 |
| Capacitor NTC (ADC) | `NTC_CAP_S` | 1 |
| Power | `SUP_KEEP` | 1 |
| Alarm (local) | piezo A/B, fault LED | 3 |
| Debug + crystal | SWDIO, SWCLK, XTAL ×2 | 4 |
| v0.3 additions | `OVP_RST`, `OVP_TEST` | 2 |
| **Total** | | **28** of 52 GPIO-capable pins on LQFP64 (WP-B, NXP Table 41) |

`SHOCK_REQ` is no longer read by the supervisor (R-31): the supervisor learns the sequence state from `SEQ_ACT_S_N`/`SEQ_DONE_S_N`, which have a HAL purpose (§F).

### B2.4 Clocks

Main: 16 MHz crystal (core and bridge timer) + 32.768 kHz crystal. Supervisor: **its own crystal** (frequency per the MCX A153 oscillator range, WP-B). Neither depends on the wake timer.

### B2.5 Debug and programming

Separate SWD pads per controller, reachable only with the enclosure open; nothing on the dock can program either; no debug path joins the two controllers.

### B2.6 The message link

UART pair `LINK_M2S`, `LINK_S2M`, 1 Mbit/s. Each receiver: Ioff Schmitt buffer on its own rail, 1 kΩ series, 100 kΩ pull-down — an unpowered sender reads as a continuous "break" (no messages), which the 250 ms heartbeat timeout treats as stopped.

### B2.7 What a stuck or dead controller does to each shared line

Rule: the default resistor makes the safe state when the driver is unpowered, in reset or floating; **consent lines are dynamic**, so a stuck pin of either level is "no consent".

| Line | Driver | Default (sheet) | Unpowered / reset / stuck gives |
|---|---|---|---|
| `HOLD_M_CLK`, `HOLD_S_CLK` | M / S | 100 kΩ pull-down (09) | no clock → that path conducts within ≤ 10 ms (§B5.4) |
| `PERMIT_CLK`, `TEST_PERMIT_CLK` | S | 100 kΩ pull-down (09) | no permit, no test permit |
| `SHOCK_REQ` | M | 100 kΩ pull-down (09) | no request |
| `CHG_SESSION`, `CHG_RUN` | M | 100 kΩ pull-downs (09) | charger supply off, CHARGE low |
| `CMD_*`, `RELAY_CMD`, `BTEST_CMD` | M | 100 kΩ pull-downs (12) | no switch, relay, or test relay command; and the sequencer refuses anything out of order (§B13) |
| `EN_5V0` | M | 100 kΩ pull-down (03) | 5 V off: everything shock-related unpowered |
| Main frozen **with its timer still toggling `CMD_*`** (R-4) | — | — | the sequencer allows **one** phase-1 and **one** phase-2 interval per rail cycle and a 25 ms latched cap; no permit is given because the supervisor sees the heartbeat stop |

---

## §B3. Heart-signal and pad-impedance front ends (sheets 15, 16)

### B3.1 Topology

```
 pads ── patient relay K1401 (at rest: pads → PT_FE_A/B) ──┬── main front end (15): ADS1292R
                                                           └── supervisor front end (16): MAX30009
```

Each front end has its own taps on `PT_FE_A`/`PT_FE_B`: per pad a **sense tap** (TT Electronics **DPCR2512 51 kΩ** defibrillator pulse resistor) and a **drive tap** (two **4.7 nF 3 kV C0G** capacitors in series, 2.35 nF / 6 kV, plus a pulse-rated **1 kΩ** resistor). The capacitor-coupled drive is what lets a 3 V chip push 0.3 mA into the patient through defibrillation protection (impedance 1.06 kΩ at 64 kHz; an external 5 kV pulse pushes only 12 µC through it [CALC]).

**Drive-tap resistor (R-28).** A 1 kΩ DPCR may not exist (only 20 kΩ and 51 kΩ found). Requirement instead: 1 kΩ, **≥ 1.5 kV for 10 µs** single-pulse withstand, thick-film anti-surge class (e.g. Vishay CRCW-HP or Bourns CMP class) [UNVERIFIED part]; WP-H names the part with its pulse curve.

### B3.2 Defibrillation protection

External 5 kV / 32 µF / 500 µH test pulse (IEC 60601-1 8.5.5, from MEDTEQ via research notes [UNVERIFIED]): sense resistor 98 mA peak, ≈ 1 J; drive tap ≈ 1.3 A for ≈ 10 µs; energy-reduction share ≈ 4 J of ≈ 360 J [CALC, unchanged from v0.1, confirmed by the review].

**Clamps (R-28).** Diodes "to the analog rails" would push the test current into regulators that cannot sink it. Revised: each tap is clamped **to analog ground by a bidirectional TVS whose breakdown is below the chip's rail** (for example 3.3 V class for the 3 V ADS1292R inputs), with low-capacitance steering diodes only if the TVS capacitance spoils the measurement; and each front-end supply rail carries its own **shunt clamp** (TVS) rated for the worst injected current (98 mA × 2 sense taps). No gas tubes across the pads (they would divert an external shock). The 51 kΩ resistors are service items.

### B3.3 Disconnect during the shock, recovery

The patient relay disconnects the front ends for the whole sequence (§B13). After return, ADS1292R runs at gain 3 (±0.8 V) during recovery; the real recovery time is to be measured against IEC 60601-2-4 201.105 [UNVERIFIED].

### B3.4 Main impedance measurement (D-36)

**TI ADS1292R** (24-bit, internal respiration modulation/demodulation on channel 1, −40 to +85 °C). Channel 2 = ECG, 250/s; channel 1 = impedance, decimated to 125/s. Carrier **64 kHz** [UNVERIFIED option], above the charger's ≈ 43 kHz top fundamental.

**v0.3 correction (I-14).** The v0.2 figures (0.34 mA excitation, ≈ 1 mΩ noise) were wrong: the ADS1292R limits its modulation current to 100 µA (WP-H), and the ECG filter capacitor C1505 shared the impedance input nodes and swallowed ≈ 85 % of the 64 kHz signal. Simulated noise as drawn: **25–34 mΩ RMS** against < 10 mΩ [SIM-done LR §6]. **Fix (D-67):** the ECG branch gets its own 51 kΩ DPCR sense resistors (R1528, R1529), leaving R1507/R1508 for the impedance branch: **4.6–6.2 mΩ RMS** [SIM-done LR §6]. **Charger interference** is a different matter: a charger harmonic within 10 Hz of the carrier gives 0.46 Ω per V·pF at 175 Ω; holding 10 mΩ needs V × C ≤ 0.022 V·pF, i.e. ≤ 0.2 fF for a 100 V harmonic, which no layout can achieve [SIM-done LR §6]. So **impedance readings are discarded while `CHG_RUN` is high and for 100 ms after** (D-67, F-13); the consequence for CPR feedback during charge-during-analysis is owner question Q-58.

**Cross-loading (R-17).** The supervisor's drive taps (≈ 4.2 kΩ across the pads at 64 kHz) make the main read ≈ 6 % low at 250 Ω, and vice versa (≈ 3 kΩ at 128 kHz). Requirement: both chips' drive outputs are **high-impedance when idle**, and **each channel is calibrated with the other chip in a fixed, specified state** (firmware: the other chip running its normal carrier). The supervisor's permit range is widened by this calibration uncertainty in firmware (§F).

### B3.5 Pad presence

Plugged in: the connector's presence loop. On a patient: impedance in range.

### B3.6 Supervisor's own measurement

**ADI MAX30009** (16 Hz–500 kHz drive, 20-bit, SPI, 25-ball WLP), carrier **96 kHz** (v0.3, I-18: at 128 kHz it aliased into the ADS1292R's ECG channel, whose modulator samples at 128 kHz, WP-H §3.3; 96 kHz's odd harmonics stay ≥ 32 kHz from every odd harmonic of 64 kHz, so the two demodulators still reject each other). 1.8 V logic through a level shifter on sheet 16 (I-20). Temperature range [UNVERIFIED]; fallback ADI AD5940 (LFCSP).

### B3.7 Charger noise (a known risk)

The boundary-mode charger's frequency sweeps from a few kHz to ≈ 43 kHz and its harmonics cross both carriers during every charge. v0.3: simulation shows the resulting error is orders of magnitude above the compression signal for any plausible stray coupling (§B3.4), so the impedance channels are **blanked while charging** (D-67). Pausing the CHARGE pin for each reading (≈ 20 % slower charging) or a synchronised fixed-frequency charger remain options for the owner (Q-58). The coupling itself is still **measurement only** (§16).

---

## §B4. High-voltage charger (sheet `10_hv_charger`)

### B4.1 Topology

**ADI LT3751** flyback capacitor charger in **charge mode with FB grounded in both modes (v0.4)**, ended by **its own hardware stop circuit** (adult and child, §B4.4), primary-side output trip as last resort, made-to-order 1:50 transformer. *(v0.3 used FB regulation as a child ceiling; withdrawn, D-68.)* (LT3751 datasheet rev D read 27 Nov 2026 from a distributor mirror.)

### B4.2 Power stage sizing [CALC, confirmed by the review; v0.3: charge time simulated]

| Quantity | Value |
|---|---|
| Turns ratio | 1:50 |
| Peak primary current | **21.2 A** (5.0 mΩ sense, 106 mV typical / 100–112 mV) |
| Primary inductance | **7.5 µH ± 10 %** (window 6.1–8.6 µH) |
| Charge time to 1,950 V (v0.3, simulated, **transformer core and AC winding losses not modelled**) | 7.2 V, 25 °C: **3.74 s**; 8.4 V: 3.32 s; 5.8 V cold: 4.46 s; child 1,150 V: 1.39–2.11 s [SIM-done CS Q3] |
| **Worst corner (v0.3)** | 5.5 V, 100 mV sense, R_sense +1 %, L_pri −10 %, hot switch, slow diodes, C +5 %: **5.29 s** [SIM-done CS Q3]; circuit efficiency 0.87. **With a transformer ≥ 90 % efficient ≈ 5.9 s**; 7 s (D-29) is missed only if the transformer loses more than ≈ 24 % (overall efficiency < 0.66). v0.2's 7.2–7.8 s assumed a lumped efficiency of 0.60–0.65 for everything; the simulation shows the circuit itself loses ≈ 13 %, so the answer now rests on the transformer, whose requirement gets an efficiency figure (§B4.5). Board standing load (v0.4: 2.63 MΩ with the capacitor's bleed, 1.44 W at 1,950 V, §B5.6) adds ≈ 0.1 s [EST, scaled from CS Q3's +0.03 s for 0.4 W]. **J-13 (v0.4):** the LT3751's 32–44 µs refresh clock limits the cycle length (LT3751 rev D p.16); at a cold pack 8.25 µH exceeds it, which lowers power; the charge times here do not model it and must be re-simulated (SIM-E2) |
| Battery current at full charge | 9.2 A average, 53 W in (5.8 V) |
| Primary RMS / switch peak | 11.4 A (12.4 A at 5.5 V and the maximum current limit, WP-E C8) / drain peak **72–79 V** for 0.5–3 % leakage, with the SMCJ45A modelled at its quoted 73–75 V at 22 A [SIM-done CS Q3; clamp figure UNVERIFIED]; clamp 0.31–2.27 W |
| Switching frequency at full charge | 32 kHz (5.8 V) – 43 kHz (8.4 V) |
| Rectifier reverse voltage | 2,111 V (trip) + 50 × 8.4 V = **2,531 V** + ringing |

### B4.3 Parts

| Ref | Part | Notes |
|---|---|---|
| U1001 | **LT3751IUFD** (I grade, −40 to +125 °C) | VCC = `5V0_SYS`; LVGATE + HVGATE tied (VCC ≤ 8 V) |
| Q1001 | **Infineon BSC070N10LS5** (100 V logic-level), one or two in parallel | RDS(on) at 4.5 V [UNVERIFIED] |
| R1001 | 5.0 mΩ, 2 W, Kelvin | |
| T1001 | made-to-order transformer (§B4.5) | |
| **D1001, D1002** | **two Sanken UX-F5B in series** (8 kV, 0.35 A, trr ≤ 150 ns each) | **R-15:** either diode alone blocks the full 2,531 V (3.2× margin), so one shorted diode leaves the capacitor isolated from the secondary |
| **R1004** | **HV fusible resistor, ≈ 10 Ω**, in series with the rectifiers: opens within 10 ms at ≥ 5 J, withstands ≥ 3 kV across the open element | **R-15:** limits and then breaks the discharge into the secondary if both diodes fail [UNVERIFIED part] |
| **U1002** | **v0.4: TI TPS259850** eFuse (SLVSGG3A: 4.5–16 V, TJ −40…125 °C, OCP 10–60 A, latch-off; production status to verify), replacing the TPS25982 (SLVSEI3D: specified only from TJ −15 °C, review R-16) on `VBAT_SYS` → `VTRANS` | **R-5, R-16:** current-limited, soft-started eFuse (limit ≈ 13 A; the 21 A peaks come from the bulk capacitors behind it); its fault timer must trip ≥ 30 A within ≤ 1 ms (WP-A coordination) |
| F1001 | 15 A time-lag fuse in series with U1002 | backup if U1002 fails short |
| U1003 | comparator, `VTRANS_GOOD` > 5.0 V (with hysteresis), plus a ≥ 1 ms delay | **R-5:** CHARGE may rise only after VTRANS is above the LT3751's UVLO1 |
| Bulk, filter | 4 × 47 µF X7R + 2 × 330 µF polymer after U1002, input LC filter | ripple ≈ 6.7 A RMS |
| UVLO/OVLO | VTRANS UVLO1 **4.7 V** (69.8 kΩ), OVLO1 9.0 V (155 kΩ); **VCC UVLO2 4.8 V (71.5 kΩ)** (R-20: above the 4.75 V minimum), OVLO2 5.6 V (87.5 kΩ) | VUVLO = 1.225 V + 50 µA·R |
| RVOUT / RBG / RDCM / RVTRANS | 40.2 kΩ / **876 Ω, 0.1 % (v0.3; was 931 Ω)** / 18.2 kΩ / 40.2 kΩ, all 0.1 % | primary-side trip **2,116–2,316 V** true, 2,409 V with the comparator's maximum overdrive [SIM-done CS Q4]: a last-resort layer above the normal range (§B4.4) |
| FB / charger sense (v0.4) | LT3751 FB tied to GND. The drawn string **14 × 2.87 MΩ TNPV1210 0.1 %** (J-14: not 10 × 4.02 MΩ) is now the charger's own sense: bottom leg 2 × 102 kΩ 0.1 % ∥, ratio 788.8; 237 kΩ test resistor shorted by two BSS138; REF3425; two TLV9031 stop comparators; selector and readbacks (rev4-changes E-1…E-8) | §B4.4 |
| Primary clamp | RCD/TVS at ≈ 75 V | |

### B4.4 How charging is controlled, and the threshold stack-up

**Control split (R-5).**
- `VTRANS_EN` (from the interlock) = `CHG_SESSION` AND `HOLD_OK` AND NOT `TEST_MODE`. It enables the eFuse, whose dV/dt soft start limits inrush into the bulk capacitors. **The firmware does not toggle the session for regulation.**
- `CHARGE_EN` (from the interlock) = `CHG_RUN` AND `HOLD_OK` AND NOT `TEST_MODE`; on sheet 10 it is ANDed with `VTRANS_GOOD` (after its delay) to drive the LT3751 **CHARGE** pin. CHARGE therefore never rises before VTRANS is above UVLO1, so the LT3751 cannot latch its under-voltage fault at start.
- If the LT3751 does latch FAULT (supply out of range), firmware lowers `CHG_RUN` for ≥ 1 ms and raises it again (the datasheet's "toggling the CHARGE pin reactivates switching").
- Both `VTRANS_EN` and `CHARGE_EN` fall immediately when `HOLD_OK` falls (D-25 unchanged).

**Where the charge stops (v0.4, D-68; replaces v0.3's "the main controller regulates on its own reading", which the second review found contradicted by the firmware and fatal to the supervisor's check, S-1).** The LT3751 in charge mode runs while `CHARGE` is high; `CHARGE` = `CHARGE_EN` · VTRANS-good · **adult stop not reached** · (**child stop not reached**, if child is selected). The stops come from the charger's own sense string and reference, not from either controller's measurement: **adult 1,955.8–1,990.9 V, child 1,138.5–1,165.5 V** true [CALC R4], each with ≈ 2.6 V of hysteresis. The firmware allows charging (`CHG_RUN`) and reads the stops back (`CHG_STOP_A_N`, `CHG_STOP_C_N`); it never regulates. Top-ups: §B5.6 and D-69. The full design, its single-fault table and why a child charge stopped at the adult point cannot be delivered: §V4.2. The complete threshold ladder: §V4.3. *(Droop as drawn in v0.3 was 8.3–8.5 V/s, not 7.1 V/s: §V4.5.)*

**The FB pin (R-7) — v0.3 text kept for the record; in v0.4 FB is grounded and the child ceiling below is withdrawn (D-68).** The LT3751's FB pin does not "stop" at a threshold: below 1.16 V (1.12–1.20 V) it is in charge mode; between that and 1.34 V (1.29–1.38 V) it **regulates FB to 1.22 V (1.19–1.25 V)** with reduced current; above 1.34 V it stops switching. FB bias current is up to 300 nA *out of* the pin (datasheet, read). No adult FB setting can keep both its charge-to-regulation hand-over above the operating window (≈ 2,008 V true) and its regulated maximum below 2,200 V (ratio needed 1.16, available 1.096 — the review's arithmetic, confirmed). So:
- **Adult (and default):** FB grounded by the MOSFET → pure charge mode. The ceilings are the primary-side trip and the over-voltage comparator.
- **Child:** FB divider active, ratio k = 1 + 40.2 MΩ / 36.9 kΩ = **1,090** → hand-over ≥ 1,207 V, regulated 1,283–1,377 V, stop ≤ 1,521 V (table below).
- **D-60:** the MOSFET is **on (adult) by default**; only the mode switch's second pole, closed in CHILD, turns it off. Contact open, wire broken or switch between positions → **adult ceiling**. The actual state is read back on `MODE_HW_RB_N` (low = child ceiling active). The main compares it with `MODE_ADULT_N`/`MODE_CHILD_N`; disagreement → recorded, "not ready", and in a rescue the firmware still sets the dose by the position it trusts per D-60.

**Threshold stack-up, v0.3 (superseded by §V4.3 for v0.4; kept because its reasoning still holds for L1–L3).** v0.2's table was wrong in two places that the capture (WP-E C1, WP-C §3.4) and the simulation (CS Q4, 200,000-sample Monte Carlo and worst-case sums, which agree within a few volts) both found: the primary-side trip's band is ≈ 200 V wide before overdrive (comparator ± 2.55 %, turns ratio ± 1 %, **secondary drops 19–48 V**, which v0.2 took as ≈ 5 V), so at 931 Ω its low edge (1,988 V) fell *inside* the normal window; and the over-voltage comparator's band, with the supervisor string's temperature and life terms included, is 2,127–2,193 V, only 7 V under the rating. **No setting of the primary-side trip can fit between 2,008.6 V and 2,200 V** (its band is wider than the 191 V gap). The layers are therefore re-placed as the simulation recommends; I checked its arithmetic for the comparator (below) and adopt its bands.

| Threshold | Adult (true volts) | Child (true volts) | Source |
|---|---|---|---|
| Firmware target (reading) | 1,950 | 1,150 | D-23 |
| **Top of firmware at-plan window, true** = (target + 12 + 7)/0.99 | **2,008.6** | **1,192.4** | config.rs, D-28 |
| Child FB: charge→regulation hand-over (lowest) | — | **1,206** | v0.2 [CALC], unchanged |
| Child FB: regulated point / no-load stop | — | 1,283 – 1,377 / ≤ 1,521 | v0.2 [CALC], unchanged |
| **L1 firmware over-voltage limit, both controllers** (reading **2,070 V**, was 2,200 in config.rs and 2,150 recommended) | **2,043 – 2,098** | same | [SIM-done CS Q4] |
| **L2 over-voltage comparator** (sheet 08), **2,107 V nominal, latching** (Rin = Rf = 100 kΩ 0.1 %, reference 2.5 V × 15.6 k / 37.1 k = 1.0512 V, trip at tap = 2 × 1.0512 V, ratio 1:1,002.0) | **2,073 – 2,142** | same | [CALC here: CS Q4's band 2,076–2,145 V for 2,110 V nominal, shifted by the E192 divider's −3 V] |
| **L3 primary-side trip** (RBG 876 Ω): last resort | **2,116 – 2,316**; 2,409 with maximum overdrive | same (above the child FB) | [SIM-done CS Q4] |
| **Capacitor rating** (D-41, D-65) | **2,200 V continuous; 2,420 V for 10 s on every part; surge ≥ 2,420 V for ≥ 1 s, ≥ 100 events (new requirement, D-65)** | same | docs/requirements/storage-capacitor.md |

Checks: (1) **no hardware layer can stop a normal charge**: L2's lowest value is 64 V above the window, L3's 107 V; the firmware limit L1 is 34 V above. (2) **With any single control layer failed, the capacitor stays below 2,200 V**: L2's top is 2,142 V; L1's top is 2,098 V. (3) Only with **both** L1 and L2 failed does the capacitor rely on L3 and the new surge rating (≤ 2,316 V, 2,409 V with overdrive). **L2 now latches** (I-22): once tripped it holds `OVP_TRIP` high for any capacitor voltage, so both discharge paths are forced on until the supervisor resets it with an `OVP_RST` edge (or `3V3_SUP` is lost); v0.2's comparator released near 1,000 V, so it never emptied the capacitor as §B4.6 claimed. A shorted reset switch (OVP can never trip) is now found by the self-test step T-OVP (§B14.5).

Child-mode energy at the FB regulator's top (1,377 V): ½ × 100 µF × 1,377² = 94.8 J stored, against 66.1 J planned [CALC]; the supervisor refuses a permit outside the at-plan window, so this is a two-fault case.

### B4.5 Transformer T1001 (made to order; refines Appendix B1)

v0.3 additions (I-11, WP-E C2, C8): **efficiency ≥ 90 % (core + AC winding loss ≤ 10 % of throughput) at 20 A peak, 30–45 kHz**; inductance **7.5 µH +10 %/−5 %** (the LT3751's minimum on-time sensing needs ≥ 6.92 µH at 2,284 V); RMS **12.4 A**; secondary winding resistance stated. Otherwise unchanged from v0.1: 1:50 ± 1 %; ≤ 10 % inductance loss at 25 A, 70 °C; 11.4 A RMS for 7 s, 14 charges at 132 s, 20 in 1,300 s; leakage ≤ 1 % of LPRI; secondary self-capacitance ≤ 15 pF; working insulation ≥ 2,200 V DC for 10 years; test ≥ 4.4 kV DC 60 s; partial-discharge inception ≥ 3.3 kV after humidity soak; −20 to +70 °C; class B; ≤ 15 cm³, ≤ 30 g. **Turns-ratio tolerance ±1 % is now load-bearing** (it sets the primary-side trip band).

### B4.6 Summary of charger protections

| Layer | Acts on | Software needed? |
|---|---|---|
| **Charger hardware stop (v0.4)** | ends CHARGE at the adult / child stop; read back | **no** |
| Firmware stop-miss check (v0.4, main) | releases the hold if the stop has not acted by **2,025 V** / 1,200 V reading (v0.4.1; v0.4 said 2,040 V) | yes |
| Firmware over-voltage (both controllers) | release hold → dump | yes |
| ~~Child FB regulator~~ (withdrawn v0.4) → **child delivery gate** `CHILD_V_OK` | refuses the shock permit above ≈ 1,251 V in the CHILD position | no |
| Firmware over-voltage, both controllers (v0.4.1) | **2,030 V** reading adult (was 2,070 V), **1,205 V** child (was 1,215 V) | yes |
| Over-voltage comparator (latching, input filtered v0.4) → both stacks forced on → `HOLD_OK` false → `VTRANS_EN`, `CHARGE_EN` low | trips at **2,065.8–2,140.0 V** as drawn (ratio 1:1,001.0; v0.4.1) and empties the capacitor completely | no |
| Primary-side trip (last resort) | stops a charge at 2,116–2,316 V (2,409 V with overdrive) | no |
| D-25 gate (`HOLD_OK`) | removes CHARGE and VTRANS whenever either path is not proven held | no |
| eFuse U1002 | limits and latches off a charger short or inrush | no |

---

## §B5. Energy storage, discharge by default (sheet `11_hv_storage`)

### B5.1 Capacitor connection

C1101 (Appendix A) off-board on HV terminals J1101; two case NTCs on a separate LV connector J1102 (one per controller, D-56). **The capacitor negative is `HV_RTN`, joined to `GND` at one star point by NT1101 and NT1102 — two parallel net ties built as separate wide bonds** so one open bond does not separate them (R-9). Everything that must keep working if they did separate (the hold pumps, the hold sensing, the over-voltage force) is coupled by capacitors or light, not by a DC connection to `GND` (§B5.4). **v0.3 (I-5, D-65):** the capacitor carries its own **10 MΩ bleed inside its case**, so an open J1101 no longer leaves it charged indefinitely (2,200 → 60 V in 63 min with the capacitor alone [SIM-done CS Q5]; a "no stored charge forever" measure, not "safe to touch").

### B5.2 Why depletion-mode stacks

Unchanged reasoning (v0.1): a normally-closed relay would make onto 2 kV at ≈ 18× its switching rating, needs coil power to hold open, and has a spring; enhancement MOSFETs need power to conduct; a bridge-based dump shares the shock path's failure modes. **Depletion-mode MOSFETs conduct with no power at all.**

### B5.3 Two paths

```
HV_CAP_P ─┬─ R1101–R1103 (3 × 1.5 kΩ) ─ stack A: Q1101–Q1104 (4 × 1,700 V depletion) ─ HV_RTN   held off only by the MAIN
          ├─ R1104–R1106 (3 × 1.5 kΩ) ─ stack B: Q1105–Q1108                          ─ HV_RTN   held off only by the SUPERVISOR
          ├─ bleeder 8 × 2.49 MΩ ─────────────────────────────────────────────────── HV_RTN   always
          ├─ main sense string (40.2 MΩ) ─ VCAP_M_TAP ─ bottom leg ───────────────── HV_RTN
          └─ supervisor sense string (39.8 MΩ) ─ VCAP_S_TAP ─ bottom leg ────────── HV_RTN
   (inside the capacitor: 10 MΩ bleed, D-65)
```

Dump timing [SIM-done CS Q2], from 2,200 V to below 60 V: one path **1.62 s** nominal (1.31–1.97 s at the resistor, temperature and capacitance corners), both paths **0.81–0.99 s** (limit 3 s); peak 0.42–0.57 A per path; each dump resistor takes 77–85 J and up to 419 W peak (Ohmite EY 400 J single impulse). Each resistor starts at 733 V, above its 550 V working rating for ≈ 0.13 s per dump — Ohmite must confirm [UNVERIFIED]. The IXTT2N170D2's 6.5 Ω on-resistance adds 26 Ω to a 4.5 kΩ path (+0.4 %). A failed path is found by the τ fit on every dump, and each path is exercised **alone** in every self-test discharge by releasing the holds one at a time (§F).

### B5.4 Holding a stack off, and proving it (R-6, R-9, R-10, R-22; v0.3: I-3, I-4, I-17, I-24)

**What v0.2 got wrong (I-3).** v0.2 claimed "with one device shorted: 727 V". The simulation (CS Q1) shows that with the drawn gate network a short of the *second* device puts **2,141 V** (cold, at 2,200 V) on the bottom device: the transistor above holds the shorted node near its own tap, the shorted device's 15 V gate clamp then conducts into the tap below, and that current (milliamps, against a 55 µA string) drags the string up. I checked the mechanism against the drawn topology and agree: v0.2's analysis assumed the gate network draws no current. **A fifth device does not help (2,116 V), nor do 1,700 V devices alone (2,138 V)**, so WP-F's and I-3's proposed fix is overturned.

**Devices.** Four **Littelfuse/IXYS IXTT2N170D2** per stack (1,700 V; V_GS(off) −2.0 to −4.0 V; I_DSX(off) ≤ 25 µA at 25 °C, ≤ 500 µA at 125 °C; R_DS(on) ≤ 6.5 Ω; TO-268 like the 10N100D2; DS100418B as read in CS). Cold derating **assumed** 0.94 (1,598 V at −20 °C): Fig 12 not read [UNVERIFIED]. No catalogue depletion MOSFET above 1,700 V was found (CS).

**Static and dynamic sharing (configuration "cfg 5" of CS, adopted).**
- Sharing string **4 × 4.7 MΩ** (was 4 × 10 MΩ); the 3.3 nF C0G capacitors across each string resistor stay.
- Each upper gate is fed from its tap through 100 kΩ and a **steering diode** (Vishay GP02-40, 4 kV, anode at the tap side) **bypassed by 22 MΩ**; the gate–source resistor is **100 MΩ** (was 10 MΩ). The diode stops a shorted device's clamp current from dragging its tap.
- **Across each device, drain to source: 10 MΩ and 3.3 nF / 2 kV C0G.** Essential, not optional: with the gate fed through a diode a leaky device's source can float, and without these one Monte Carlo run reached 1,759 V (CS).
- Simulated [SIM-done CS Q1]: nominal 546–554 V per device at 2,200 V; **any single shorted device ≤ 1,174 V across 100 Monte Carlo runs (0.73 of the assumed cold rating)**; deterministic device-2 short 1,158 V; leakage mismatch hot 704 V; fast 1,000 → 2,200 V step 626 V; release edge 643 V.
- **Not settled:** the GP02-40's reverse leakage (≤ 5 µA at 25 °C, ≤ 50 µA at 100 °C at its 4 kV rating, Vishay doc 88635 Rev 09-Aug-2022) was not in the model; the five-device variant's unexplained 1,464 V Monte Carlo outlier is not investigated because five devices are not adopted (second round S-8, S-9).

**Gate clamps.** A bidirectional 15 V TVS across gate and source of every device, as v0.2.

**Hold bias (bottom device).** Clock `HOLD_A_DRV` / `HOLD_B_DRV` from each controller's own rail, **1.5 kHz ± 10 % (v0.3; was 1–5 kHz), always stopped low**, through the 8 kHz two-pole low-pass at the buffer *input* (WP-D DEP-1). **Four-stage** single-clock pump (WP-F), 2.2 µF stages, 3.3 µF reservoir, 1.01 MΩ gate–source, and **new: 470 Ω between the last pump stage and the gate** (R1194/R1195). Hold level at the cold corner (−20 °C, 3.1 V clock, capacitors at 70 %), **corrected (J-1)**: **−6.70 to −6.73 V** as drawn in v0.3 [SIM-done rev3-wpf Correction, FIX §1] (the earlier −5.9 to −6.1 V was a 27 °C run read during start-up). The fourth stage is kept **because it helps** (−6.55 / −7.28 / −7.50 V for 3 / 4 / 5 stages, CS Correction). **v0.4 (J-2, adopted from FIX §2):** the clock reaches the pump at **5 V** through an SN74LVC1T45 translator per path (input side on that controller's own rail, output side on `5V0_SYS`), pump-input default 1 kΩ, clock series 22 Ω, three 1 MΩ bleeds on each pilot pump: hold **−8.40 to −8.50 V** at the cold aged corner, still holding at a 4.0 V clock; released ≤ 16.9 ms whether the clock stops low, high or its supply is removed; "held" ≤ 21.8 ms from cold [SIM-done FIX].

**Active release (pilot JFET + BSS138, WP-F).** Pilot **MMBFJ270** (onsemi MMBFJ270/D Rev 2: V_GS(off) 0.5–2.0 V; was MMBFJ177, 0.8–2.5 V). With a 2.5 V pilot the path never held at −20 °C (CS Q2). v0.3's own check (R3 §2) found a second trap: with a pilot at 2.0 V the release switch can lock the pump into a short at power-up whenever the clock is faster than ≈ 1.6 kHz in the cold; the 470 Ω pump resistor removes it (a resistor in the release drain or a stronger pilot pump does not). Simulated with the clock **stopped low**: gate past the 2N170D2's cold cut-off **1.4–22 ms**, "not held" 1.4–19 ms after the last edge (slowest with the pilot at its 0.5 V minimum and fresh parts); stopped **high**, not released within 30 ms (the 1.01 MΩ still releases it in 0.7–1.6 s): the firmware rule "stop low" is essential (F-1). v0.2's "conducting within ≤ 10 ms" is withdrawn; firmware allows 25 ms. "Held" after power-up 19–33 ms. *(Corrected, J-1: v0.3 as drawn released in up to 27.3 ms stopped low, 52 ms stopped high, 85 ms with the buffer supply removed, and read held only after up to 41.7 ms [SIM-done FIX §1]; v0.4's 5 V drive gives ≤ 16.9 ms and ≤ 21.8 ms.)*

**Proving "held": two sensors per stack (I-4).** Each sensor: 3.9 kΩ + **MMSZ4687 4.3 V** zener (was 4.7 V; onsemi MMSZ4678T1/D Rev 13: 4.09–4.52 V at 50 µA) + TLP187 photo-Darlington LED ∥ 22 kΩ, from the stack source to the bottom gate; each Darlington on **its own line** to sheet 09 (`HOLD_x_HELD_N`, `HOLD_x_HELD2_N`), each pulled up with **47 kΩ** (was 10 kΩ); `HOLD_OK` needs **all four** lines low. Thresholds (gate magnitude at which a sensor reads "held"), **corrected (J-1, J-7)**: **4.72–5.98 V** with MMSZ4687 (margin over the IXTT2N170D2's worst cut-off, 4.44 V at 70 °C from DS100418B Fig. 12, only **0.28 V**); **v0.4: MMSZ4688 4.7 V, 4.72… 6.35 V → 0.69 V** [SIM-done FIX §3] (v0.3 quoted 4.95 / 5.62 / 6.12 V and 0.71 V from a 27 °C run), so the stack cannot read "held" while conducting; this threshold is **valid only with the 1,700 V devices** (the 10N100D2's 4.77 V would leave 0.18 V). At the cold corner with aged sensors both lines read solidly "held" (HELD_N ≤ 0.76 V) for clocks of 1.35–1.65 kHz, and chatter at 1.0 and 2.0 kHz [SIM-done R3 §2]. A shorted zener makes one sensor read "held" at ≈ 1 V; the other still needs ≥ 4.95 V. Two series zeners were rejected: the intact threshold (≈ 9.5 V) is above anything the pump delivers (CS Q1); two Darlingtons in series on one line give a 1.10–1.13 V low level against a 1.2 V input threshold (CS). Each sensor is read back separately (`HOLD_RB_x_N`, `HOLD_RB_x2_N`), so the self-test proves all four (§B14.5 T-7). Open, unpowered or missing opto, open pull-up: "not held" (R11). Remaining fail-to-"held" fault: a shorted Darlington, now caught by T-7 and needing a second fault to matter.

**Open item, measurement only:** the hold level at −20 °C and the 1.35–1.65 kHz window rest on hand-built models (BAT54 drops at datasheet maxima, X7R at 70 %; the zener temperature coefficient is ignored by ngspice 42); they must be measured at −20 °C.

**Over-voltage force (R-10).** Unchanged: `OVP_TRIP` turns on Q1111, which feeds both OVP-force opto LEDs from `3V3_SUP` (8.5 mA); each Darlington pulls its gate to ≈ −0.35 V and the stack conducts within 1.1–2.4 ms [SIM WP-F §6]. v0.3: because L2 now latches, the force persists until reset.

**Removed (R-9), and partly restored in v0.4:** v0.1 drove pump A from a 5 V buffer on `5V0_SYS`, tying path A to the 5 V rail instead of to its controller. v0.4's translator keeps each path tied to its own controller (the translator's input side) and uses `5V0_SYS` only for the swing; the common cause this brings is stated in §B1.6.

### B5.5 Stresses

| Item | Value | Rating | Source |
|---|---|---|---|
| Peak dump current per path | 0.42–0.57 A | I_D(on) ≥ 2 A is a **pulsed** test minimum at V_DS = 50 V, not a continuous rating (S-15); the dump current is well inside the FBSOA region read in WP-F; gate rating ±20 V continuous, ±30 V transient only (DS100418B) | [SIM-done CS Q2] |
| Volts per device held, 2,200 V | 546–554 V | 1,700 V (1,598 V cold, assumed) | [SIM-done CS Q1] |
| Volts per device, one device shorted | ≤ 1,174 V | 1,598 V cold | [SIM-done CS Q1, Monte Carlo] |
| Energy per dump resistor, 2,200 V dump | 77–85 J one path; 40–42 J both | Ohmite EY 400 J [UNVERIFIED repetition] | [SIM-done CS Q2] |
| Peak power per resistor | 309–419 W | — | [SIM-done CS Q2] |
| Voltage per resistor at the start | 733 V for ≈ 0.13 s | 550 V working, 1,100 V 5 s overload | [SIM-done CS Q2; Ohmite to confirm] |
| Release failed, one path alone | 4.4–5.4 s; 13–27 J in one transistor at ≤ 268 W | FBSOA at mid voltages **not settled** | [SIM-done CS Q2] |
| Repetition | 0.61 W average per resistor at one dump per 132 s; 1.24 W at 20 dumps in 1,300 s | 2.5 W at 25 °C (derating curve not seen) | [CALC CS] |

### B5.6 Permanent bleeder and standing load

8 × 2.49 MΩ HV chip resistors (19.9 MΩ), its own string. **Corrected (S-2, S-8):** v0.3's "3.90 MΩ on the board, 2.80 MΩ with the capacitor" left out the charger's 40.18 MΩ string, the film capacitor's 2 × 10 MΩ balancing pair and the second 10 MΩ of each sharing element. As drawn in v0.3 [CALC R4 `standing.py`, all 114 resistors connected to `HV_CAP_P`]: **3.077 MΩ on the board, 2.353 MΩ with the capacitor's 10 MΩ; τ 235 s; 8.29 V/s at 1,950 V; 1.72 W at 2,008.6 V; 14.5 min to 50 V.** **v0.4** (R1370/R1371 → 100 MΩ, rev4-changes G-1): **3.574 MΩ on the board (as drawn, 116 resistors), 2.633 MΩ in all; τ 263 s nominal (188–286 s with tolerances, temperature and estimated stack leakage at 70 °C — figures issue 3; issue 2 said 199 s); 7.41 V/s at 1,950 V; 1.44 W nominal, 1.92 W hot; 16.2 min from 1,990.9 V to 50 V (11.5 min hot).** The board figure is now a contract maximum (0.300 µS). **Top-ups (D-69):** none after the stop until a shock is advised, then one, then none in the countdown (§V4.5).

### B5.7 Self-test discharge and residual: how measured

Both controllers read the capacitor throughout. The main fits τ after each release. In every self-test discharge the holds are released **one at a time** (supervisor first: path A alone must give τ ≈ 0.45 s and `HOLD_RB_B_N` must go high; then the reverse on the next test), so each path and each hold sensor is proven independently (§F).

---

## §B6. Output bridge power stage (sheet `13_hv_bridge`)

### B6.1 Arrangement

```
HV_CAP_P ─┬─ R_S 3.9 Ω ─ L_S 30 µH ─┬─ HV_BUS ─┬─ QHA ─ HV_OUT_A ─┬─ QLA ─┐
          │                          │          └─ QHB ─ HV_OUT_B ─┴─ QLB ─┴─ LS_SRC ─ shunt 2 mΩ ─ HV_RTN
          └──────── D_FW (cathode) ◄─┘ (anode at HV_BUS)       snubber RC: HV_BUS ─ HV_RTN
Phase 1: QHA on beforehand, QLB times it.   Phase 2: QHB on beforehand, QLA times it.
```

### B6.2 Switches

**Microchip MSC080SMA330B4N** (3,300 V; RDS(on) 85 mΩ typical / 106 mΩ maximum at 25 °C; IDM 107 A; **Tj max 150 °C**; leakage up to 35 µA at 3,300 V; Qgd 51 nC; TO-247-4 Kelvin source; datasheet DS00005914A as read by the reviewer, R-25). **No avalanche or short-circuit rating** — the design must never avalanche them (R-2). The datasheet does publish a forward SOA with a 10 ms line and a transient thermal impedance curve, so the millisecond pulse question can now be partly answered on paper [EST: ≈ 400 W average per conducting device over 10 ms with Zθ ≈ 0.1–0.15 °C/W gives tens of kelvin; to be computed properly from the curves]. Lifecycle (v0.4, S-9, listings read 4 Dec 2026 by a research helper): the -B4**N** is shown in production, the older -B4 obsolete; a Microchip lifecycle statement is still needed [UNVERIFIED]. ~~Alternative: G2R120MT33J~~ (shown obsolete). Fallbacks, not drawn: MSC025SMA330B4N (same maker, larger die), G2R50MT33K (status conflicting).

**v0.3, simulated (BR Q3):** normal shocks heat the switches modestly (QHA ≤ 98 °C at 25 Ω, from the datasheet's Zθ). **Microchip publishes no turn-off (RBSOA), short-circuit or avalanche rating and no Zθ below ≈ 7 µs**, so whether the part survives interrupting ≈ 100 A at 2.4–2.7 kV, and how much microsecond energy it absorbs in its linear region, is **not settled** by simulation (BR "what simulation cannot settle"; §16 rank 1). The simulations use a behavioural electro-thermal model built from DS00005914A.

### B6.3 Gate drive (R-3: SN6505B replaced)

| Switches | Drive | Timing |
|---|---|---|
| QLA, QLB (low side, reference `LS_SRC`) | TI **UCC5350MC** isolated driver with Miller clamp; output side **+20/−5 V** from Murata **MGJ2D052005SC** on `BRIDGE_5V`; input side on `BRIDGE_3V3` (with hold-up) | ≈ 1 µs on/off; gate resistor sets ≈ 1 V/ns at the drain |
| QHA, QHB (high side, floating) | **Gated push-pull transformer drive (new):** a free-running 400 kHz two-phase clock (flip-flop divider from an oscillator on sheet 13, running whenever `BRIDGE_3V3` is up) is ANDed with the gated command (`G_HA` / `G_HB` from sheet 12) and drives a dual N-MOSFET push-pull stage into the centre-tapped primary of the made-to-order transformer T1301/T1302 (centre tap on `BRIDGE_5V`). **No soft-start: energy transfer starts on the first clock half-cycle after the command.** Secondary: full-wave rectifier → 18 V zener-limited → 100 Ω → gate, with **100 nF added gate-source capacitance**, an active **PNP turn-off** (base driven by the collapse of the rectified voltage), and a **10 kΩ gate-source bleed** as backup (R-23) | below |

The flip-flop guarantees equal half-cycles, so the transformer is not driven into saturation; gating is applied to both phases at once on a clock edge.

**v0.3 additions (I-8; BR changes 1–3).**
- **High sides off at once on a current fault.** v0.2 (and the capture, WP-D CI-10) kept the high sides on for 20–36 µs after an over-current or idle-current fault. With a shorted low side that let the opposite high side turn fully on: as drawn it absorbed 0.35 J (diagonal case, 1,950 V, 25 Ω) to **11–12 J at ≈ 240 A** in the same-side case (shorted QLA under QHA at the start of phase 1, a case missing from WP-G's failure table) [SIM-done BR Q1]: destroyed. Sheet 12 now has a **high-side kill latch**, set by the over-current or either idle comparator (after `RDY`) and cleared only by power-on reset, that removes `G_HA`/`G_HB` within ≈ 45 ns [CALC]. Planned ends, cap expiry and rail collapse keep the 20–36 µs delay so that the low side always opens first.
- **A fast idle-current path** directly on the shunt: OPA838 (gain 11, 300 MHz GBW, ≤ ±220 µV offset −40…85 °C, TI SBOS867E) and a TLV3501 at **3.02 A** (band 2.6–3.5 A [CALC]), ≈ 30 ns, as `IDLE_FAST_N`, ORed on sheet 12 with the slower INA240-derived 5 A comparator (kept for redundancy).
- **A carrier-loss detector on each high-side island.** When the carrier stops, the rectified node (1 nF ∥ 2.2 kΩ) used to hold the PNP turn-off back. A second, small rectifier (BAV70) charges 47 pF across 4.7 kΩ (τ ≈ 0.2 µs); while the carrier runs it keeps an MMBT3904 on, which holds a 2N7002 off; when the carrier stops, the NPN turns off and the 2N7002 — its gate fed from the **gate node** through 10 kΩ, clamped at 15 V — empties the rectified node through 100 Ω. Simulated (R3 §3): the detector's node stays ≤ 0.41 V through every 0.19 µs dead time (2N7002 threshold ≥ 1.0 V); after a stop the rectified node is below 1 V in **1.1–1.3 µs** (8.8 µs without) and the gate below 2 V in **3.9–7.0 µs** (7.2–11.5 µs without). (A first version powered from the rectified node stalled at the 2N7002's threshold.)
- **Together (changes 1 + 2 + 3)** the shorted-low-side cases put **10.9–12.3 mJ** into QHA, 93–100 °C on the pessimistic thermal estimate, in both the diagonal and the same-side case at 1,950 and 2,200 V [SIM-done BR Q1, with an ideal 100 Ω switch standing for the detector]. **Disagreement recorded:** R3's circuit-level island model starts the PNP within ≈ 1 µs even as drawn, where BR's behavioural PNP needed ≈ 2.7 µs; both are hand-built. The BR result is the more pessimistic and was used to decide; second-round S-1 re-runs BR Q1 with the circuit-level detector.

**Timing budget [EST from the RC values; v0.3 turn-off simulated as above]:**

| Event | Time |
|---|---|
| High-side turn-on: first rectified pulse ≈ 1.3 µs after `G_H*`; 105 nF through 100 Ω from ≈ 19 V (τ ≈ 10.5 µs) to 15 V | **≈ 20 µs** (≤ 40 µs with tolerances) |
| High-side turn-off: carrier stops; detector empties the rectified node; PNP discharges ≈ 100 nF through 22 Ω | gate < 2 V in **3.9–7.0 µs**, < 1 V in 8–12 µs [SIM-done R3 §3] |
| Same, PNP failed open: 10 kΩ bleed, τ = 1.05 ms | 18 V → 1.5 V in ≈ 2.6 ms (backup only) |
| Low-side on/off | ≈ 1 µs |
| Lead (high side on before its phase starts) | **100 µs** (≥ 2.5 × the worst high-side turn-on) |
| Phase 1 end → `G_HA` off and `G_HB` on | +10 µs (hardware: a high-side command passes only after its own leg's low side has been off ≥ 10 µs) |
| QHA fully off | ≤ T1 + 30 µs |
| QHB fully on | ≤ T1 + 50 µs |
| Phase 2 start (`CMD_LA`), set by firmware | T1 + 500 µs (D-02 gap); hardware lets `G_LA` pass only after `G_HA` has been off ≥ **150 µs** (5× the worst turn-off) |
| Phase 2 end → `G_HB` off | +10 µs |

The 0.5 ms gap is met with ≥ 300 µs margin (QHB on at ≤ 50 µs; lockout lets QLA start at ≥ 160 µs). **No change to D-02's 0.5 ms gap is needed.**

**dv/dt immunity.** At phase 2's start QLA pulls `HV_OUT_A` from ≈ 2 kV to 0 in ≈ 2 µs; the off QHA's gate rises by Qgd / (Cgs + 100 nF) = 51 nC / 105 nF ≈ **0.49 V** [CALC, R-25 figure] against a 1.9 V minimum threshold at 25 °C (lower hot, ≈ 1.5 V [BK]) — adequate. When a high side turns on (slowly, at zero current), the low-side drain sees a slow rise; the low side holds −5 V with an active Miller clamp. QHB turns on during the gap at near-zero drain-source voltage (its output already sits at the bus through the patient loop), so it switches no voltage at all.

**A stuck-on high-side switch.** Shorted QHA: `OUT_A_TAP` reads the capacitor voltage at the next charge → the firmware refuses to shock; if missed, phase 2 (QLA) would short leg A → over-current latch (§B13.4) and coil energy into D_FW. QHA's PNP failed open: QHA still ≈ 10 V gate at 0.5 ms → QLA start = leg short → latch → phase 2 lost. Both are found earlier by the test-permit bridge test (§B14), which turns each high side off and checks that no current flows when the opposite low side then turns on into the test load.

### B6.4 Shoot-through and sequence rules

Moved to the sequencer (sheet 12, §B13.3). The power-stage sheet only receives four gated enables (`G_HA`, `G_LA`, `G_HB`, `G_LB`).

### B6.5 Series element, freewheel path (R-2) and internal resistance

**The v0.1 claim that the coil's energy "returns to the capacitor through the high-side body diodes" was wrong** (an N-channel MOSFET's body diode conducts from source to drain, i.e. from the output *into* `HV_BUS`, the same direction as the coil current; there was no return path, so each phase end would have avalanched a switch). Fix:

- **D_FW (D1301): freewheel diode across R_S + L_S, anode at `HV_BUS`, cathode at `HV_CAP_P`.** When a low side opens, L_S's current circulates HV_CAP_P → R_S → L_S → HV_BUS → D_FW → HV_CAP_P and decays with τ = L/R = 30 µH / 3.95 Ω ≈ **7.6 µs**; `HV_BUS` rises only by the diode's forward drop above `HV_CAP_P`. Part: a **3.3 kV SiC Schottky/MPS diode** (GeneSiC/Navitas 3,300 V 5 A MPS class, Mouser listing, page only [part code and surge rating UNVERIFIED]): no reverse recovery; reverse voltage up to the full capacitor voltage when `HV_BUS` is pulled low in a short (2,182 V against 3,300 V); pulse current = the coil current at turn-off (≤ 65 A normally, ≤ ≈ 130 A at the over-current trip), decaying in ≈ 8 µs.
- **The patient loop** (pad-lead inductance, ≈ 1–2 µH [EST]) freewheels through the opposite high-side body diode (e.g. at phase 1's end: `HV_OUT_B` → QHB body diode → `HV_BUS` → QHA → `HV_OUT_A` → patient) and decays in the patient's resistance.
- **Wiring inductance** between D_FW, the bulk of the capacitor connection and the switches: an **RC snubber `HV_BUS`–`HV_RTN`** (2 × 10 nF X7R in series + 10 Ω, as captured) close to the switches. **v0.3 (BR Q2):** the turn-off spike is set mainly by the **cable to the off-board capacitor**: interrupting a short at 2,200 V gave 2,670–2,890 V, and **3.2–3.7 kV — over the 3.3 kV rating — with 0.5–1 µH of cable** [SIM-done]. A bigger snubber made it worse (47 nF discharged 112–211 A through the switches at every phase start). Fix: a **local film capacitor `HV_CAP_P`–`HV_RTN`** at D1301's cathode, two parts in series so one short cannot short the main capacitor: 470 nF simulated gave 2,497–2,511 V with 0.5 µH; a 1 µF ≥ 2.2 kV part could not be verified, so v0.3 specifies **2 × Cornell Dubilier 940C30P15K-F (0.15 µF, 3,000 V DC each) in series = 75 nF**, each with a 10 MΩ balancing resistor; **75 nF is below the 100 nF simulated** and must be confirmed (second round S-2). No RCD clamp.
- **D_FW is two GC05MPS33J in series** (D1301 + D1302, WP-G), as captured in v0.3. **v0.4 (S-9):** the GC05MPS33J is shown obsolete (last-time buy 31 May 2026, distributor listings); replaced by **two Microchip MSC090SDA330B2** (DS00004450A: 3,300 V, IFSM 615 A, TO-247 MAX) [production status from a listing only]; larger capacitance and ≈ +10 g [EST]; turn-off to be re-simulated (SIM-G2). **Its datasheet has not been opened by anyone; the drawn pinout (1 = K, 2 = A) is unverified and must be checked before the drawings go to a qualified engineer (review 3, N-4): a reversed freewheel diode on a 2 kV bus is a gross error.**
- **v0.4 (J-6):** the capacitor cable loop must be **≤ 0.2 µH**, so that an undetectable open film capacitor still leaves the switches at ≤ 2.73 kV [SIM-done rev3-wpg S-2].
- **Every turn-off case:** normal phase end, over-current trip, idle-current trip, cap expiry and rail collapse all end with the **low side opening first** (§B13.5), so all use the same D_FW path. A high side opening under current happens only in fault cases (a shorted low side); its energy goes into that high side's die, which is stated in §13.
- **Interrupted current at the over-current trip (v0.3):** 92–112 A as drawn (90 A trip), above the switch's 107 A pulse rating; with the trip lowered to **80 A** (band 74–86 A) **≤ 97 A** and 2,430 V with the local film capacitor [SIM-done BR Q2]. Coil energy at 97 A: ½ × 30 µH × 97² ≈ 0.14 J into R_S and D_FW [CALC].

**Internal resistance [CALC].** Other than R_S: capacitor ESR 0.13 Ω; two switches hot 2 × 0.15 Ω; shunt 0.002 Ω; relay contacts 2 × 0.05 Ω [UNVERIFIED]; L_S winding ≈ 0.08 Ω (below); leads/connector/pads ≈ 0.2 Ω [EST] → ≈ **0.81 Ω**. **R_S = 3.9 Ω** → total ≈ **4.7 Ω** (the model's 5 Ω, D-23). Hard short: 2,182 / 4.7 ≈ **465 A**; with the coil the current never gets there before the trip (≈ 130 A peak).

**L_S (R-26, re-derived).** 30 µH, ≥ 450 A without losing more than 20 % of its inductance. Air-core one-layer 55 turns on 20 mm × 30 mm (v0.1) does **not** fit with ≤ 50 mΩ of wire (needs ≈ 88 mm of length — the review is right). Options [CALC by Wheeler's multi-layer formula, EST sizes]: **air-core, two layers, ≈ 43 turns of 1.0 mm² on a 33 mm former, ≈ 35 mm long: ≈ 30 µH, ≈ 75 mΩ, ≈ 35 cm³, ≈ 40 g** (copper ≈ 4.5 m × 8.9 g/m); or **gapped powder-core toroid** (sizing for 450 A without saturation left to the maker): **≈ 10–15 cm³** [EST]. The made-to-order specification (§14) states performance, not construction. The 75 mΩ is inside the internal-resistance budget above.

### B6.6 Outputs, current sense, test load

- **Output dividers** (also the pull-downs): 4 × 249 kΩ + bottom leg per output → `OUT_A_TAP`, `OUT_B_TAP` (1:1,000). Idle outputs sit at ≤ ≈ 35 V (35 µA leakage × 1 MΩ, R-25); a shorted high side reads the full capacitor voltage. **Tap clamps go to `GND` (zener/TVS at the tap), not to a reader's rail** (R-21).
- **Shunt** 2 mΩ (pulse-rated) `LS_SRC` → `HV_RTN`.
- **Fast over-current comparator** directly across the shunt (100 Ω / 1 nF, TLV3501), threshold **80 A** (v0.3: R1351 196 kΩ; 3.3 V × 10.0/206 = 160.2 mV = 80.1 A [CALC]; band ≈ 74–86 A) → `OC_DET_N` to sheet 12. The highest planned peak is 67.4 A (2,000 V, 25 Ω) [SIM-done BR Q3]; at the firmware over-voltage limit's top (2,098 V in v0.3) ≈ 70.7 A [CALC, ∝ V]; v0.4.1 (limit top 2,061.7 V): ≈ 69.5 A.
- **Idle-current comparators** → sheet 12 (current flowing when no low side is enabled = a shorted low side, R-14): the INA240-derived one at **5 A** (`IDLE_I_DET_N`, R1358 267 kΩ for the new scale) and the **fast 3 A** one on the shunt (`IDLE_FAST_N`, §B6.3).
- **Waveform amplifier (R-24):** TI **INA240A1** (gain 20) **powered from `BRIDGE_5V`**, followed by a 13.3 k / 20.0 k divider → `I_SHOCK` = **24.0 mV/A** (v0.3; was 26.7 mV/A). The headroom problem was not the shock current but the saturated amplifier: as drawn it could drive the main controller's ADC pin to 3.55 V, 0.29 V above VDDA; now ≤ 3.20 V [SIM-done LR §5.1]. Self-test current 0.29 A reads 6.7 mV; firmware treats ≥ 0.1 A as "current present".
- **Low-side supply monitor (v0.3, BR change 9):** a TLV7031 compares the MGJ2's +20 V rail (through 100 k / 12.1 k) with 0.554 × `BRIDGE_3V3`: **`LSD_OK` high above 16.9 V** (16.5–17.3 V [CALC]). If the MGJ2 alone failed, the UCC5350 kept driving until its own 10.3–11 V lockout and QLB sagged through its linear region for up to ≈ 0.6 ms at up to 50 A, 158–181 °C [SIM-done BR Q4]; sheet 12 now treats `LSD_OK` low like a `BRIDGE_5V` collapse (≈ 5 µs). MGJ2 output at the lowest `BRIDGE_5V` ≈ 18.8 V [EST, output assumed proportional to input; regulation not read]. **v0.4 (S-12):** Murata's MGJ2 datasheet (KDC_MGJ2_G01) states a 10 % minimum load and an output that can rise to ≈ 1.25 × nominal below 5 % load, against the switch's +23 V gate rating; `LSD_OK` becomes a **window, 16.9–22.4 V (upper band 21.95–23.0 V as drawn, R1384 8.87 kΩ, v0.4.1; v0.4 ordered 21.9 V, which overlapped the MGJ2's own 22.05 V worst case)**, and the preloads must keep ≥ 10 % load.
- **Bridge test load:** cold-switched Cynergy3 **D-HR n/o reed relay** K1301 (10 kV stand-off, 5 V coil [part code UNVERIFIED]) and a **200 Ω** ceramic resistor R1303 across the outputs. Enabled **only in test mode** (§B14). At ≤ 60 V test voltage the current is ≤ 0.3 A (≥ 8 mV on `I_SHOCK`) and the stored energy ≤ 0.18 J. If K1301 were welded during a real shock, R1303 would take 2 kV / 200 Ω = 10 A, ≈ 20 kW for up to 15 ms (≈ 300 J worth of rating needed — it would fail); a welded K1301 is therefore detected in every self-test (outputs joined at rest, §B14.4) and the firmware refuses to shock.

---

## §B7. Patient relay and pad interface (sheet `14_patient_interface`)

### B7.1 Why a relay

Unchanged: with charging during analysis, the outputs sit beside a charged capacitor while the front ends measure; a shorted high-side switch would put up to 2 kV on a pad, through the patient, during CPR (≈ 2 mA through the 1 MΩ pull-down path [CALC]); bridge leakage would reach the front ends. The relay keeps the pads on the front ends at rest and adds a third series element.

### B7.2 The relay and its coil supply (R-12)

**K1401: DPDT HV relay, cold-switched.** At rest: pads → `PT_FE_A/B`. Energised: pads → `HV_OUT_A/B`. Reference candidate **Gigavac G17** (2C, designed as a defibrillator patient relay; coil 12 V, 12 Ω ± 10 % ≈ 12 W, intermittent 100 ms maximum on, 10 % duty — Gigavac datasheet, search extract, figures confirmed by the review). Its contact pulse rating, size and stand-off are **[UNVERIFIED]**. **v0.3 (I-6, D-64): no catalogue relay found publishes a pulse rating or has a position contact linked to both poles, so K1401 is a made-to-order part**; its requirements are in `docs/requirements/patient-relay.md`, and the drawing keeps a clearly marked placeholder symbol.

**Coil supply (new):**
- A **12 V boost on sheet 14, fed from `VBAT_SYS`** (not from `BRIDGE_5V`, which cannot supply ≈ 2.8 A). **v0.3 (I-15):** as drawn, `K_EN` started the input switch, the boost and the coil together; filling the 6.6 mF reservoir drew **8.7–9.9 A for 15–33 ms** and, with a cold nearly empty battery, pulled `VBAT_SYS` to 4.35 V, `5V0_SYS` to 4.24 V and `BRIDGE_5V` below the sequencer's rail-collapse trip; the relay then took up to 31.8 ms to transfer [SIM-done LR §3.1]. Now the **reservoir is filled beforehand**: the input switch and boost are enabled by a separate **`K_SUPPLY_EN`** from the main controller, raised when charging for a shock starts (≥ 0.2 s before `RELAY_CMD`), with the switch's slew capacitor 680 nF and the boost limit ≈ 2.0 A (R1406 515 kΩ): battery peak **2.5–2.6 A**, reservoir at 11 V after 74–99 ms [SIM-done LR §3.2]. `K_EN` from the sequencer (which requires `BRIDGE_5V`, shock mode, `RELAY_CMD`, rail ready and the coil timer not expired, §B13) now enables only the economiser that drives the coil, and its fall opens the coil drive directly (CI-8). **Transfer 15.9 ms after `K_EN` in every battery case** [SIM-done LR §3.2, relay mechanics 10 ms EST].
- **Economiser:** full 12 V for ≤ 20 ms (pull-in), then hold at ≈ 50 % (≈ 3 W) [EST; hold level from the relay maker].
- **Hold-up:** a reservoir on the coil supply so that if the boost or `VBAT_SYS` fails mid-sequence, **the relay stays closed for ≥ 30 ms**. v0.2's 1.7 mF assumed a constant 3 W; WP-H's capture with the pull-in phase included uses **6.6 mF** (2 × 3,300 µF), 48–60 ms of hold-up [CALC WP-H §3.5].
- **On-time cap and start window (as captured, WP-D DEP-6):** one RC with two thresholds: start window **43.4–51.2 ms** and coil cap **83.7–96.4 ms** after the coil is first energised [SIM-done LR §1.3]; the latest sequence end plus coil delay is ≈ 80 ms, so every sequence ends before the coil cap.
- **Fast release:** zener + diode suppression (≈ 24 V) instead of a plain diode, since release time is in the timing budget.
- **Budget (v0.3):** ≈ 2.0 A for ≈ 0.1 s while the reservoir fills, then the economiser's hold current; battery peak 2.5–2.6 A including the other loads [SIM-done LR §3.2].

**Position sense (new).** **The relay must have a force-guided low-voltage auxiliary contact** (a third, mechanically linked changeover or a normally-closed contact closed only at rest) → `K_REST_N` (low = at rest). Read by the main (pull-up on 04) and by the sequencer (Ioff buffer on 12, no pull). If the qualified relay has no such contact, this becomes a made-to-order requirement (§14). The sequencer refuses to start a shock sequence unless the relay has **left** rest for ≥ 10 ms, and refuses a test sequence unless the relay **is** at rest. **v0.3:** a contact bounce while the armature lands let the 10 ms count restart from a few hundred millivolts (shock allowed 4.1–8.4 ms after the last bounce); a 10 kΩ + 1 nF filter and a transistor that empties the timer while the contact is at rest restore **11.0–11.3 ms** [SIM-done LR §1.4]; and the sequencer must have seen the contact **at rest when `K_EN` rose**, so an open or unsoldered contact can never look like a transfer (WP-H C-6).

**Requirements:** `docs/requirements/patient-relay.md` (v0.3): ≥ 70 A peak exponential, ≤ 15.5 ms per shock, ≤ 20 ms in a firmware failure; ≥ 120 A for 10 µs (output short ended by the 80 A trip); 20 shocks in 1,300 s; ≥ 5 kV across open contacts, between poles and to coil and position contact; ≤ 50 mΩ per pole; operate ≤ 10 ms and release ≤ 15 ms at −20…+65 °C; position-contact bounce ≤ 1 ms; ≥ 50,000 mechanical operations (the self-test now moves it, D-62).

### B7.3 Pad connector, identity, presence

J1401 made to order: `PT_PAD_A`, `PT_PAD_B` (HV) and three separated LV contacts `PAD_ID` (1-Wire), `PAD_ID_RTN`, `PAD_PRESENT`. 1-Wire EEPROM in the pad plug (ADI **DS2431** class: 64-bit unique ID = `pad_set_id`, D-57). Series resistor and TVS on each LV pad line. Pad-area NTC `NTC_PADS` on this sheet.

### B7.4 Leakage

At rest the patient touches only the front ends (DC blocked in the drive taps, nanoamps in the sense taps); auxiliary current ≈ 0.34 mA RMS at 64 kHz plus the supervisor's carrier, against an IEC limit of several mA at those frequencies [UNVERIFIED limit]. The bridge reaches the patient only while the relay is energised (≤ 96.4 ms, hardware-capped).

---

## §B8. Hardware interlock (sheet `09_interlock`)

### B8.1 Signals and detectors (R-11)

| Signal | From | Encoding | Detector on 09 |
|---|---|---|---|
| `SHOCK_REQ` | main | static | Ioff buffer on `3V3_MAIN` |
| `PERMIT_CLK` → `PERMIT_OK` | supervisor | dynamic, 1–5 kHz | band-limited pump detector on `3V3_SUP` |
| `TEST_PERMIT_CLK` → `TEST_OK` | supervisor | dynamic, 1–5 kHz | identical, separate detector on `3V3_SUP` |
| `HOLD_M_CLK` → `HOLD_A_DRV` | main | dynamic | buffer on `3V3_MAIN` (pump on 11) |
| `HOLD_S_CLK` → `HOLD_B_DRV` | supervisor | dynamic | buffer on `3V3_SUP` (pump on 11) |
| `HOLD_A_HELD_N`, `HOLD_B_HELD_N`, `HOLD_A_HELD2_N`, `HOLD_B_HELD2_N` (v0.3) | 11 | opto, low = held | 47 kΩ pull-ups (+ 1 MΩ backups) to `5V0_SYS` on 09; `HOLD_OK` = all four low |
| `LOWV_OK` | 07 | static, high = capacitor < 60 V | pull-down on 09 |
| `SEQ_HOLD` | 12 | static, high = sequence running | pull-down on 09 |
| `CHG_SESSION`, `CHG_RUN` | main | static | Ioff buffers on `3V3_MAIN` |

**Dynamic detector specification (each `_CLK`):**
- **Accepted band (permit and test-permit detectors):** 1–5 kHz square (nominal 2 kHz). *The hold clocks run at 1.5 kHz ± 10 % (v0.3, §B5.4).* Two-pole RC low-pass (corner ≈ 8 kHz) then AC coupling (corner ≈ 200 Hz) then a diode pump into a hold capacitor, then a Schmitt buffer.
- **Rejection:** at ≥ 100 kHz (a pin left on a clock or free-running timer output) the pump sees < 1 % amplitude → no output [CALC: two poles at 8 kHz attenuate 100 kHz by ≈ (100/8)² ≈ 156×]; DC gives none.
- **Rise:** output valid ≤ 3 ms after the first edge.
- **Hold-up:** stays valid **≥ 3 ms** after the last edge (3 × the firmware's maximum permitted gap of 1 ms).
- **Collapse:** output invalid **≤ 8 ms** after the last edge.
- **v0.3 (LR §1.2):** as captured, the collapse took up to **8.28 ms** at the hot corner (the pump's coupling capacitors enlarge the hold node while it decays); with the four hold bleeds at **64.9 kΩ** (was 71.5 kΩ): hold ≥ 4.07 ms, collapse ≤ 7.50 ms [SIM-done]. A line that changes level once, a single pulse longer than ≈ 50 µs, or the supervisor powering up gives **up to 7.5 ms of permit that should not exist**; this cannot be designed out with values (one pump stroke must charge the hold node above threshold). It cannot reach the output stage, because the sequencer's rail-ready delay is ≥ 20.7 ms; firmware ignores `BRIDGE_ARMED_N` lows shorter than 10 ms (F-4).
- Supply from the consenting controller's rail, so an unpowered controller gives no output.
- **Firmware rule (§F):** square wave 1–5 kHz from code that stops when the control loop stops; no gap between edges longer than 1 ms; never a free-running timer.

### B8.2 Bridge power

```
5V0_SYS ─ SW1 (EN = SHOCK_REQ) ─ SW2 (EN = PERMIT_OK, or TEST_OK·LOWV_OK·NOT PERMIT_OK) ─ SW3 (EN = HOLD_OK) ─ SW4 (EN = WIN_OPEN) ─┬─ BRIDGE_5V
5V0_SYS ─ SW5 (EN = SEQ_HOLD · NOT TEST_MODE) ─────────────────────────────────────────────────────────────────────────────────┘
```

Six TI **TPS22918** load switches (5.5 V, 2 A, quick output discharge [BK; confirmed by the review]); every EN has a 100 kΩ pull-down. SW2 is two switches in parallel (SW2a permit, SW2b test permit), so each can be proven to block (§B14). SW5 is the D-59 sequence hold (§B13.2).

**Maximum permit window (R-4, R-11).** `WIN_OPEN` is high from power-up until a latch `WIN_EXPIRED` is set **150 ms** (131.8–161.5 ms simulated, LR §1.3) after the rising edge of the consent chain (SW1–SW3 all on); the timer is an RC charged from that edge into a comparator whose output **sets a latch** — non-retriggerable. The latch clears only after **both** `SHOCK_REQ` and the permit/test detectors have been absent **continuously for ≥ 50 ms** (51.2–60.3 ms simulated), so a toggling consent cannot restart the window. **v0.3 (LR §1.4 race B):** the window-start latch's clock is delayed 100 µs (10 kΩ, 10 nF, Schmitt buffer), because a consent-chain edge within 15.7 µs of re-arm was otherwise lost and the window never started for that attempt [CALC; second round S-5]. A shock sequence must **start** while `WIN_OPEN` is high; once started, SW5 carries the rail to the end (§B13).

**`TEST_MODE`** = `TEST_OK` AND `LOWV_OK` AND NOT `PERMIT_OK` (§B14) → to 12.

**Charger gates:** `VTRANS_EN` = `CHG_SESSION` · `HOLD_OK` · NOT `TEST_MODE`; `CHARGE_EN` = `CHG_RUN` · `HOLD_OK` · NOT `TEST_MODE` → to 10.

**Readbacks to the main:** `BRIDGE_ARMED_N` (open drain, low while `BRIDGE_5V` present), `HOLD_RB_A_N`, `HOLD_RB_B_N`, and (v0.3) `HOLD_RB_A2_N`, `HOLD_RB_B2_N`: open-drain copies of each of the four held sensors. `HOLD_OK` = all four sensor lines low.

### B8.3 Truth tables against interlock.rs

Let *m*, *s* = main/supervisor hold clocks running; *r* = `SHOCK_REQ`; *p* = `PERMIT_OK`; *e* = `CHG_RUN` (with `CHG_SESSION`); A_held, B_held = opto lit.

**discharge_path_active(m, s) = NOT(m AND s):** path A conducts unless *m*, path B unless *s*. Hardware `HOLD_OK` = A_held AND B_held, and A_held implies *m* (the LED lights only from the bias that only *m* produces). Same four rows as v0.1: active unless both hold. **Stricter than interlock.rs:** `OVP_TRIP` forces both paths on; a pump, sensor or opto fault reads "not held".

**bridge_may_fire(r, p, discharge_active) = r AND p AND NOT discharge_active — at the START of a sequence:**

| r | p | HOLD_OK | WIN_OPEN | BRIDGE_5V via SW1–SW4 | interlock.rs |
|---|---|---|---|---|---|
| 0 | x | x | x | off | false |
| x | 0 | x | x | off | false |
| x | x | 0 | x | off | false |
| 1 | 1 | 1 | 0 | off | true — **hardware stricter**: the window has expired |
| 1 | 1 | 1 | 1 | **on** | true |

**After the sequence has started (D-59):** SW5 keeps the rail up while `SEQ_HOLD` is high, regardless of r, p and `HOLD_OK`, until the sequence ends or its cap expires. This is a deliberate departure from a level-by-level reading of `bridge_may_fire`: **the function governs the start; the hardware completes the started pulse.** The firmware's `interlock.rs` model and the simulator need the same change (§F).

**charger_may_run(e, discharge_active) = e AND NOT discharge_active:**

| e | HOLD_OK | TEST_MODE | CHARGE_EN / VTRANS_EN | interlock.rs |
|---|---|---|---|---|
| 0 | x | x | off | false |
| 1 | 0 | x | off | false |
| 1 | 1 | 1 | off | true — **hardware stricter**: no charging in test mode |
| 1 | 1 | 0 | **on** | true |

### B8.4 Cancel

Two separate contacts under one cap: `CANCEL_M_N` (pull-up `3V3_MAIN`, sheet 04), `CANCEL_S_N` (pull-up `3V3_SUP`, sheet 05); only `GND` shared. Cancel withdraws consent **before** a sequence starts; after the start it has no effect (D-59, §B13.6).

---

## §B9. Sensing

### B9.1 Capacitor-voltage chains (D-28)

| | Main | Supervisor |
|---|---|---|
| String (sheet 11) | 10 × 4.02 MΩ Stackpole **HVCR2512** (thick film, < 2 ppm/V) | 12 × 3.32 MΩ Vishay **TNPV1206**-class thin film [UNVERIFIED values] |
| Bottom leg | 2 × 80.6 kΩ in parallel | 2 × 79.6 kΩ in parallel |
| Ratio | 1:998 | 1:1,000 |
| Tap clamp (on 11) | **10 kΩ series + 3.6 V zener/TVS to `GND`** (R-21: not to a reader's rail) | same |
| ADC / reference (sheet) | **TI ADS1220 + REF3425** (07) | **ADI AD7171 + ADR3425** (08), behind a zero-drift buffer that also feeds the OVP comparator |
| Extra comparator | **`LOWV_OK`**: capacitor < **60 V** (tap < 60 mV; comparator offset ≤ 1 mV → ±2 %) on `3V3_MAIN`, push-pull, high = low voltage (new, §B14) | **`OVP_TRIP`** at **2,107 V, latching** (v0.3; as drawn in v0.4: 2,104.4 V, band 2,065.8–2,140.0 V; reset by `OVP_RST`, test injection `OVP_TEST`) |

**Bottom-leg fault (R-27 correction).** One open resistor in a two-resistor bottom leg **doubles** the tap voltage (the reading doubles), it does not halve it. On the main chain the reading disagrees with the supervisor's → the supervisor latches. On the supervisor chain the OVP comparator then trips at ≈ 1,054 V true, so every adult charge is dumped: detected, but a "no shock" fault (§13). The clamp keeps the tap below 3.6 V either way.

**Open tap wire (v0.3, I-23).** As drawn, an open `VCAP_M_TAP` read "below 60 V" for ever. A **1 GΩ resistor (R718, Vishay CRHV1206AF1G00FKE5) from `VREF_M` to the follower input** drives an open tap's reading up: `LOWV_OK` falls within 0.16–0.37 s; the intact chain gains a fixed +0.22 V offset at 0–50 V that calibration removes [SIM-done LR §5.2].

**Drift (I-16).** The main chain meets 1 % + 7 V only if its HVCR2512 string drifts ≤ 0.59 % over life [SIM-done LR §5.3, confirming WP-C]; a thin-film string would allow ≈ 0.92 %. Still owner question 4 (§17).

**Error budget [CALC, unchanged]:** main 0.92 % + 1 V; supervisor 0.51 % + 1 V; allowance at 1,950 V 1.36 %. Life drift dominates the main chain (owner question 4). Exact ratios as captured: 1:998.5 (main), **1:1,001.0** (supervisor; v0.3 said 1:1,002.0, J-14) (WP-C C-1).

### B9.2 Six temperature points

Unchanged: cells via MAX17320; `NTC_CAP_M` → ADS1220 (ratiometric to VREF_M); `NTC_PADS` → main ADC; board = main's internal sensor; `NTC_CAP_S` → supervisor's own ADC. NTC: 10 kΩ, B tolerance ≤ 1 %.

### B9.3 Shock status the HAL reports

From `BRIDGE_ARMED_N`, `SEQ_ACT_*_N`, `SEQ_DONE_*_N`, `BR_FAULT_N`, `I_SHOCK` and the two voltage readings (§B13.7).

### B9.4 Q-TI-16

Low-voltage test points on the scaled capacitor and output voltages, `I_SHOCK`, and the request/permit/armed/sequence/command/relay markers (§15).

---

## §B10. User interface (sheet 06; alarm on 05)

- **Speaker:** ADI **MAX98357A** on `5V0_SYS`; **4.7 kΩ series resistors in the three I²S lines** on sheet 06, and a firmware rule that the I²S lines are low whenever `EN_5V0` is low, so a powered main cannot back-power `5V0_SYS` through the amplifier's inputs (R-21).
- **Supervisor alarm (D-26):** piezo driven differentially by two supervisor pins, ≥ 85 dB at 10 cm [EST], and a red fault light, all on `3V3_SUP`.
- **Display:** Sharp **LS013B7DH05** on `3V3_AON`, inversion from `RTC_CLKOUT` (1 Hz) so the last image ("READY"/"NOT READY") stays while off. **Blanking (R-21):** the main drives `LCD_BLANK` (active high) into a **74AUP1G04 inverter powered from `3V3_AON`** (Ioff input, 1 MΩ pull-down) whose output is the display's DISP pin. Main off → input low → display **on**, and nothing back-powers the main.
- **Ready LED:** SN74AUP1G74 latch on `3V3_AON` (`READY_D`, `READY_CLK`), flashed ≈ 3 ms per second from `RTC_CLKOUT` (≈ 20 µW).
- **Cancel:** two sealed tactile switches under one guarded cap.
- **Adult/child switch (D-60):** two-pole changeover. Pole A: `MODE_ADULT_N` / `MODE_CHILD_N` to the main. Pole B: **closes in CHILD only** → `MODE_CHILD_HW` (to `5V0_SYS` through the contact) → sheet 10 turns the FB MOSFET off. Default (open) = adult ceiling. Sheet 10 reads back the actual state on `MODE_HW_RB_N`.
- **Power button:** `PWR_BTN_N`.

---

## §B11. Durable memory and timekeeping

| Function | Part |
|---|---|
| Durable store (standby.rs `DurableStore`, two copies with checksums) | Infineon **CY15B104QN** 4 Mbit SPI F-RAM [BK]; ≈ 70 KB used; **written once per wake: every minute while warm (> 40 °C), every 5 minutes otherwise** (standby.rs cadence; R-29: the budget below uses the 1-minute worst case) |
| Event record | Winbond **W25Q128JV** 16 MB |
| Wake timer | Micro Crystal **RV-3028-C7** (≈ 45 nA, 32-bit seconds counter, interrupt, 1 Hz output [BK]) |

I²C: pull-ups to `3V3_MAIN` on sheet 04; with the main off the bus is held low. **Confirmed (WP-A C-4, I-19):** with `nConfig.COMMSH = 1` the MAX17320 shuts down (FETs off, device dark) when SCL and SDA are held low; it must be configured `COMMSH = 0`.

---

## §B12. Creepage, clearance and partitioning

**Placeholder rule [UNVERIFIED]** (IEC 60601-1 Table 12 above 566 V and 60601-2-4 not available): HV to LV, outer layers uncoated 12.5 mm; inner 5.3 mm; inside one HV string 0.6 mm + 0.005 mm/V of the local difference; `PT_*` 4.0 mm; potted areas per the standard once bought.

**Net classes (R-18 corrected):**

| Class | Nets | Track | Clearance |
|---|---|---|---|
| `HV_PULSE` | `HV_CAP_P`, `HV_BUS`, `HV_OUT_*`, `PT_PAD_*` | 3.0 mm | 12.5 mm (placeholder) |
| `HV` | every other `HV_*` | 0.5 mm | 12.5 mm |
| `HV_FLOAT` | `HSA_*`, `HSB_*` (high-side islands) | 0.3 mm | 12.5 mm |
| **`RTN_PULSE` (new)** | `HV_RTN`, `LS_SRC` (sheet-local), the shunt Kelvin nets | 3.0 mm | 0.3 mm — **they sit at ground potential and carry 65 A pulses** |
| `PATIENT` | `PT_*` | 0.3 mm | 4.0 mm |
| `PWR_HI` | `VBAT_*`, `VTRANS` | 3.0 mm | 0.3 mm |
| `PWR`, `Default` | rails, logic | 0.5 / 0.15 mm | 0.2 / 0.15 mm |

**HV zone and barrier:** as v0.1 (charger transformer, high-side gate transformers, the low ends of the five HV strings, the stacks' bottom devices, the patient relay, the pad connector), **plus** the optocouplers on sheet 11 (hold sense, OVP force), whose LED and transistor sides lie in the same potential domain in normal use but provide separation if NT1101/NT1102 fail. `HV_RTN` = `GND`: spacing, not galvanic isolation; protection of the person holding the device is the enclosure; whether the standard needs a means of protection between the shock circuit and the dock contacts is open (§16).

**Boards:** low-voltage board sheets 01–09; high-voltage/patient board sheets 10–16. The bridge logic (12) sits on the HV board next to the power stage because its outputs drive the gate circuits directly; it is low-voltage logic.

---

## §B13. The shock sequence (D-59)

### B13.1 The sequence, step by step

| Step | Who | What | Hardware condition |
|---|---|---|---|
| 0 | firmware | Pads in range, capacitor at plan, countdown done, not cancelled — checked by each controller **before** consent | — |
| 0a | main | (v0.3) `K_SUPPLY_EN` high when charging for the shock starts, ≥ 0.2 s before step 5: the coil reservoir fills at ≈ 2 A | — |
| 1 | main | `SHOCK_REQ` high | — |
| 2 | supervisor | `PERMIT_CLK` running (its checks done at grant) | — |
| 3 | 09 | SW1–SW4 close → `BRIDGE_5V` up → `BRIDGE_ARMED_N` low; 150 ms window starts | `HOLD_OK`, `WIN_OPEN` |
| 4 | 12 | Power-on reset of every sequencer latch; `RAIL_READY` 21.6–26.7 ms after `BRIDGE_ARMED_N` [SIM-done LR §1.3] | `BRIDGE_3V3` up |
| 5 | main | `RELAY_CMD` high **30 ms after `BRIDGE_ARMED_N`** (v0.3) → 12 raises `K_EN` (only after `RAIL_READY`) → economiser on → K1401 moves (15.9 ms simulated); coil timer starts | shock mode (not `TEST_MODE`) |
| 6 | 12 | waits for `K_REST_N` high (relay left rest; seen at rest when `K_EN` rose) + 10 ms (11.0–12.2 ms); the main waits **14 ms after the last low sample** | aux contact |
| 7 | main | `CMD_HA` high (lead ≥ 100 µs) | 12 passes `G_HA` (leg B low side off) |
| 8 | main | `CMD_LB` high → **phase 1 starts**; 12 passes `G_LB` only if: `RAIL_READY`, `WIN_OPEN`, `BRIDGE_5V` ≥ 4.5 V **and `LSD_OK`**, relay transferred ≥ 10 ms and coil start window open, `G_HA` on ≥ 50 µs, state = idle, no fault. **At this edge 12 sets `SEQ_ACTIVE` (latched) and raises `SEQ_HOLD`; the 25 ms cap and the phase-1 cap start** | — |
| 9 | main | `CMD_LB` low (end of phase 1, T1) → state = gap | — |
| 10 | main | `CMD_HA` low, `CMD_HB` high (≥ 10 µs after LB low) | hardware lockouts |
| 11 | main | `CMD_LA` high at T1 + 0.5 ms → **phase 2**; 12 passes `G_LA` only in state = gap and after `G_HA` off ≥ 150 µs and `G_HB` on ≥ 50 µs; **the phase-2 cap starts at the first `G_LA` edge** | — |
| 12 | main | `CMD_LA` low → 12 sets **`SEQ_DONE`** (latched) and runs the turn-off order (§B13.5) | — |
| 13 | 12 | coil off at +1 ms; `SEQ_HOLD` released at +15 ms | — |
| 14 | both | read `SEQ_DONE`, `BR_FAULT_N`, `I_SHOCK`; withdraw consent | — |
| 15 | 09/12 | rail falls when consent is gone; the lockout persists until the rail has been off (power-on reset) **and** consent absent ≥ 50 ms (window latch) | one sequence per permit |

### B13.2 Consent starts, hardware completes

From step 8 to step 13, **SW5 holds `BRIDGE_5V` up whatever `SHOCK_REQ`, the permit and `HOLD_OK` do**. **(v0.4, S-10: what hardware completes is the *rail*. The phase lengths still come from the main controller's `CMD_LB`/`CMD_LA`; a main watchdog reset or `3V3_MAIN` brown-out mid-phase pulls them low, ending that phase early with no phase 2 — a truncated, monophasic under-dose, reported by the overall cap as a fault (§13 row 45). A main frozen with a command high runs to the per-phase cap.)** A controller that withdraws consent during the pulse — because the pads now read open, the capacitor voltage is falling, or for any other reason — has no effect on the pulse. That is the intended behaviour of D-59 and is stated here plainly: **once current has started, neither controller can stop the shock; only the sequence's own end, the hardware cap, or a hardware fault latch (over-current, idle current, rail under-voltage) end it.** Before step 8, withdrawal of any consent (cancel, heartbeat loss, over-temperature, over-voltage, a supervisor-latched fault) removes the rail and nothing is delivered.

`SEQ_HOLD` is not honoured in test mode (SW5 needs NOT `TEST_MODE`), so a test sequence always ends when its consents or `LOWV_OK` go.

### B13.3 Sequencer rules (sheet 12, discrete logic on `BRIDGE_3V3`)

1. **Order:** idle → phase 1 (`G_LB`) → gap → phase 2 (`G_LA`) → done. One phase-1 interval and one phase-2 interval per rail cycle. Any `CMD_LA` before phase 1, any second `CMD_LB`, any command after done is **ignored**. This bounds a main controller frozen with its timer still toggling (R-4).
2. **Leg lockouts:** `G_HA` blocked while `G_LA` is on or < 10 µs after; `G_HB` likewise against `G_LB`; `G_LA` blocked until `G_HA` has been off ≥ 150 µs; `G_LB` blocked until `G_HB` has been off ≥ 150 µs.
3. **Lead:** `G_LB` (`G_LA`) passes only after `G_HA` (`G_HB`) has been on ≥ 50 µs.
4. **Caps (v0.3, D-63).** **Overall cap 25 ms** from `SEQ_ACTIVE` (23.8–26.2 ms simulated, LR §2), as v0.2: an RC started by a latch into a comparator, **non-retriggerable and not extendable**. **Per-phase caps, new:** phase 1 — an RC from the `SEQ_ACTIVE` latch (113 kΩ, 100 nF C0G ± 2 %, threshold 0.6345 × `BRIDGE_3V3`): **11.37 ms nominal, 10.75–11.85 ms** [CALC: 113 k × 100 n × ln(1/0.3655) = 11.37 ms; band = the −5.4/+4.3 % spread simulated for the identical 25 ms cap, LR §2]; it acts only until phase 1 is latched done. Phase 2 — an RC from a latch set by the first `G_LA` edge (76.8 kΩ, same C and threshold): **7.73 ms nominal, 7.31–8.06 ms**; it acts only until `DONE`. Either sets the fault latch (`BR_FAULT_N`) and the normal turn-off order. The firmware's longest phases drop to **10.0 ms and 6.7 ms** (aed-waveform; the design table's longest are 9.01 and 6.01 ms), so the caps' lowest values leave ≥ 0.6 ms margin. Why per phase: no single cap holds the energy near plan, because a 50 Ω patient reaches 150 J in ≈ 5.5 ms of uninterrupted pulse while a 175 Ω patient legitimately needs 9 ms of phase 1 (BR Q3); a cap on voltage drop or charge cannot do it either (BR Q3). The overall cap now only matters if a per-phase cap has failed; the self-test exercises it separately (§B14.5 T-9). **(The v0.1 part, SN74LVC1G123, is retriggerable — R-4 is right.)**
5. **Start window:** a sequence may start only while `WIN_OPEN`, `RAIL_READY`, and the relay has been transferred ≥ 10 ms and energised ≤ 60 ms.
6. **Fault latches** (cleared only by power-on reset): over-current (`OC_DET_N`, **80 A**); **idle current** (`IDLE_I_DET_N` > 5 A **or `IDLE_FAST_N` > 3 A** while no low-side enable is on — a shorted low side, R-14); overall or per-phase cap expired; `BRIDGE_5V` under-voltage (< 4.5 V, 4.39–4.60 V) **or `LSD_OK` low** during a sequence. Any of them → `BR_FAULT_N` low, `SEQ_DONE`, turn-off order. **v0.3: an over-current or idle fault also sets the high-side kill latch, which removes both high-side enables at once** (§B6.3); the other faults keep the low-side-first order.
7. **Relay coil:** `K_EN` = `RELAY_CMD` · `RAIL_READY` · NOT `TEST_MODE` · NOT coil-cap-expired · NOT (done + 1 ms) (WP-D DEP-7). Coil cap 83.7–96.4 ms, latched. `K_EN` drives only the economiser; the coil supply is `K_SUPPLY_EN` (§B7.2).
8. **Test relay:** `BTEST_EN` = `BTEST_CMD` · `TEST_MODE`.
9. **Mode checks:** in shock mode `G_L*` require the relay transferred (and seen at rest when `K_EN` rose); in test mode they require the relay **at rest** and the test relay closed ≥ 3.5 ms (v0.3: the drawn timer could expire at 1.88 ms, before the test relay's 3 ms operate time; now 4.74–5.52 ms with a TLV7031, LR §1.3).

### B13.4 What ends a pulse

| End | Trigger | Turn-off |
|---|---|---|
| Planned | `CMD_LA` falls (phase 2 end) | §B13.5 |
| Phase-1 cap | 10.75–11.85 ms after the phase-1 start | §B13.5; `BR_FAULT_N` |
| Phase-2 cap | 7.31–8.06 ms after the phase-2 start | §B13.5; `BR_FAULT_N` |
| Overall cap | 23.8–26.2 ms after start (backstop) | §B13.5; `BR_FAULT_N` |
| Over-current | ≥ 80 A (74–86 A) on the shunt | low sides off within ≈ 65 ns of the comparator; **high sides off at once** (≈ 45 ns); `BR_FAULT_N` |
| Idle current | ≥ 3 A (fast) or ≥ 5 A (INA path) with no low side enabled | **high sides off at once**; `BR_FAULT_N` |
| Rail collapse | `BRIDGE_5V` < 4.5 V or `LSD_OK` low | §B13.5 using `BRIDGE_3V3` hold-up; `BR_FAULT_N` |

### B13.5 Turn-off order and supply collapse

**Order, every case:**
1. `t0`: both low-side enables low → UCC5350 outputs to −5 V, Miller clamp on; current stops within ≈ 1 µs; L_S freewheels through D_FW (§B6.5).
2. `t0 + 20 µs`: both high-side enables low → carriers stop → high sides off (zero current) within ≈ 10 µs.
3. `t0 + 1 ms`: relay coil off → contacts open with no current (≈ 5–15 ms).
4. `t0 + 15 ms`: `SEQ_HOLD` low → rail falls if consent is gone.

**If `BRIDGE_5V` fails mid-phase (any cause):** an under-voltage detector on sheet 12 (4.5 V) triggers step 1 at once. The logic, the UCC5350 input sides and the over-current latch run from **`BRIDGE_3V3`, which has ≥ 2 ms of hold-up** (an LDO with a reservoir sized for the logic's ≈ 60 mA [EST: ≈ 220 µF from 5 V to the LDO's dropout]), so they stay alive long enough to turn the low sides off first. The UCC5350 output sides run from the MGJ2's output capacitors and, if those sag, their own under-voltage lockout pulls the gates low — also "off". The high-side gates are held by their 100 nF capacitors — **so the high sides stay on until after the low sides are off**, which is the safe order. The relay coil has its own ≥ 30 ms hold-up from a different supply (`VBAT_SYS`), so it does not open under current. **[SIM-done BR Q4]:** in every collapse case simulated (BRIDGE_5V in 1 µs, 100 µs, 2 ms; logic supply lost) the low side opened first, 1.1–193 µs after the event, with ≤ 0.15 µs in its linear region and no shoot-through (off-switch gates never above −4.2 V / +0.03 V). The one gap, the MGJ2 failing alone (undetected, QLB partly on for ≈ 0.5 ms, 158–181 °C), is closed by `LSD_OK` (v0.3).

### B13.6 Worst-case energy if consent is withdrawn at any instant

| Withdrawal arrives | Delivered |
|---|---|
| Before `SEQ_ACTIVE` (any time up to step 8) | **0 J** (rail removed; relay returns cold) |
| After `SEQ_ACTIVE` | **the planned pulse**, unchanged (149–154 J adult, 50–54 J child simulated, BR Q3a) — withdrawal has no effect by design |
| After `SEQ_ACTIVE`, **plus** a fault that keeps a low side on (frozen timer output high), **as v0.2 (25 ms cap only)** | **up to 180.0 J** monophasic at 1,950 V (worst load ≈ 100–125 Ω, not 175 Ω as v0.2 said), **≈ 189 J at 2,000 V** [SIM-done BR Q3b]; v0.2's 177 J at 175 Ω is confirmed for that load |
| Same fault, **v0.3 per-phase caps** (D-63) | **≤ 170.9 J at 1,950 V** (50 Ω, phase 1 stuck); **≤ 181.4 J at 2,009 V**, the top of the v0.3 at-plan window [SIM-done R3 §4, caps at the top of their bands]. **v0.4 (J-20): ≤ 179 J** at the top of the hardware stop band (1,990.9 V as drawn) with the widened cap tops (11.92 / 8.10 ms) [CALC: 181.4 × (1,990.9 / 2,008.6)² + ≤ 0.5 J = 178.7 J]. Below ≈ 75 Ω the capacitor's own energy is the limit, so no time cap does better |
| Child mode, same fault, v0.3 | ≈ 60 J at 1,150 V, ≈ 64 J at the top of the child window (1,192 V) [CALC, single-RC model: 66.1 J × (1 − e^(−2 × 11.85/5.48)) × 50/54.8 = 59.5 J; × (1,192/1,150)²], against 50 J |

Holding the frozen-controller case near 150 J would need a **delivered-energy limit independent of the main firmware** (patient voltage × current, integrated, tripping the fault latch at ≈ 160 J, in hardware or by the supervisor). It is **not adopted** in v0.3: owner question Q-57 states the trade-off. The fault row is a single fault (frozen timer) after consent was correctly given; it delivers at most the stored energy, monophasic, ≈ 14 % over plan at the nominal charge.

### B13.7 Status for both controllers

| Net | To | Meaning |
|---|---|---|
| `BRIDGE_ARMED_N` | main | rail up |
| `SEQ_ACT_M_N`, `SEQ_ACT_S_N` | main, supervisor | sequence started (current has been commanded): **consent checks are over** |
| `SEQ_DONE_M_N`, `SEQ_DONE_S_N` | main, supervisor | sequence ended (planned or by a latch) |
| `BR_FAULT_N` | main | ended by a fault latch (over-current, idle current, overall or per-phase cap, rail under-voltage, `LSD_OK`) |
| `I_SHOCK` | main | current waveform |

Open-drain outputs (pulled up on each reader's sheet); with the rail off they read "not active / not done / no fault".

---

## §B14. Test-permit mode (D-61)

### B14.1 What it is

A second permit from the supervisor (`TEST_PERMIT_CLK`, dynamic, its own detector) that can bring up `BRIDGE_5V` **only when the capacitor is below 60 V by a hardware comparator on the main chain** (`LOWV_OK`) and **only when the normal permit is absent**. `TEST_MODE` = `TEST_OK` · `LOWV_OK` · NOT `PERMIT_OK`.

### B14.2 What it can and cannot energise (all enforced in hardware)

| Can | Cannot |
|---|---|
| Bring up `BRIDGE_5V` (with `SHOCK_REQ`, `HOLD_OK`, `WIN_OPEN`) | Energise the patient relay (`K_EN` requires NOT `TEST_MODE`) — **the bridge can never be connected to the pads in test mode** |
| Close the bridge test relay K1301 (only in test mode) | Run with the capacitor ≥ 60 V: `LOWV_OK` falls → `TEST_MODE` falls → SW2's test switch opens → rail off; and SW5 (sequence hold) is disabled in test mode |
| Run a full sequence (both phases) into the 200 Ω test load | Charge: `CHARGE_EN` and `VTRANS_EN` are blocked in test mode (the capacitor is charged to the test voltage beforehand, then the charger stopped) |
| Exercise each series switch's ability to block | Coexist with a real permit (NOT `PERMIT_OK`) |

`LOWV_OK` is on the **main** chain, independent of the supervisor's reading which the supervisor's firmware uses to decide whether to give a test permit: one failed chain cannot enable test mode at high voltage.

### B14.3 What the self-test can now detect

| Fault | How |
|---|---|
| Fault 18: one interlock series switch shorted | **Blocking tests** with the capacitor < 60 V, watching `BRIDGE_ARMED_N`: test permit without `SHOCK_REQ` → must stay off (SW1); `SHOCK_REQ` without either permit → off (both SW2 switches); `SHOCK_REQ` + test permit with **one hold released** (each in turn) → off (SW3 and each stack's sensor); all present → on |
| Fault 16: shorted low-side switch (R-14) | Test sequence into the 200 Ω load at the bridge-test voltage (**rev 0.5: 31 V on the main's reading, 18–39 V true**): current during the high-side lead (before the low-side command) → shorted low side; the hardware idle-current latches (3 A, 5 A) would not see 76–225 mA, the firmware does on `I_SHOCK` against its 50 mA "current present" threshold |
| Each switch turns on and off; high-side turn-off and PNP | Phase 1 and phase 2 current present, correct sign; no current when the opposite low side turns on after a high side was turned off |
| Patient relay position / weld | `K_REST_N` must read "at rest" throughout (and before every analysis); a relay welded in the shock position reads "not at rest" |
| Bridge test relay welded | Outputs joined at rest: with only QHA on (test, relay commanded open), `OUT_B_TAP` follows `OUT_A_TAP` |
| Failed-open discharge path, failed hold sensor | Not test-permit faults: found in every self-test discharge by releasing the holds one at a time (§B5.7) |
| Sequencer order and caps (v0.3) | A long phase-1 command (15 ms) must end at the phase-1 cap; a long phase-2 command at the phase-2 cap; a long gap at the overall cap (§B14.5 T-8, T-9); a second `CMD_LB` must be ignored |

### B14.4 Test energy

At 60 V (the test permit's hardware ceiling, `LOWV_OK` 50.4–57.0 V): ½ × 100 µF × 60² = **0.18 J**; **v0.5.2 (review 4 U-4):** the low-voltage *charge* itself may briefly peak at ≈ 63 V true (firmware plant) and at most **70.5 V (0.26 J)** [CALC-R4], because the main stops it on a lagging reading; nothing is energised then (no test permit before the bleed-back to ≤ 28 V reading, ≤ 39 V true; `TEST_MODE` needs `LOWV_OK`); peak current 60 / (200 + 4.7) = **0.29 A** [CALC]. **Rev 0.5 (K-24, §V5.6):** the firmware runs the test at **31 V on the main's reading (accepted 18–34 V), 18–39 V true** — 40–50 V is not achievable at the sensor corners. Into 168–232 Ω that is **76–225 mA** (`I_SHOCK` 1.8–5.4 mV, ≈ 9–27 counts of a 14-bit 3.3 V ADC) and 16–76 mJ; the firmware's "current present" threshold is **50 mA**, which needs `I_SHOCK` offset + noise ≤ 20 mA (requirement, not yet shown) [CALC DA5].

---

### B14.5 Self-test steps with the real permit (v0.3, D-62 provisional; I-7)

**Why.** The test permit (D-61) cannot reach the parts that only a real shock uses: in test mode the patient relay cannot move and the sequence hold (SW5) is disabled. The capture (WP-D CI-4) listed single faults there that stay hidden until the first rescue shock and then **block every shock**: the real permit's detector or SW2a dead; the coil enable path, its timers, the relay-transfer timer, the position-contact or test-mode buffer stuck; SW5 / `SEQ_HOLD` dead (which would bring back the truncation risk D-59 removed).

**Conditions for every step below (D-62).** **v0.4 (S-6): the supervisor raises `DRY_RUN`, so SW2a also needs the hardware `LOWV_OK` (< 50.4–57.0 V on the main chain) — the real permit cannot power the bridge in these steps unless the hardware agrees the capacitor is empty.** Both controllers have each measured the capacitor **below 50 V** on their own chain (firmware, with independently written checks in the supervisor, FW-11), the charger is off (`CHG_SESSION`, `CHG_RUN` low), the supervisor grants the real permit for ≤ 150 ms per step (F-16), and the bridge switches are commanded only in T-5, which needs both front ends to read the pads open. At < 60 V the capacitor holds ≤ 0.18 J [CALC: ½ × 100 µF × 60²]. Hardware support: `HOLD_RB_A2_N`, `HOLD_RB_B2_N`, `OVP_TEST`, `OVP_RST` (contract issue 3); everything else uses existing nets.

| Step | What the firmware does | Must see | Newly reveals (previously hidden) | When |
|---|---|---|---|---|
| T-1 real permit alone | S runs `PERMIT_CLK`; M no `SHOCK_REQ` | `BRIDGE_ARMED_N` stays high 20 ms | SW1 shorted under the real permit's path (was tested only with the test permit) | switch-on, daily |
| T-2 real permit + request | M raises `K_SUPPLY_EN`, then `SHOCK_REQ`; S `PERMIT_CLK` | `BRIDGE_ARMED_N` low within 10 ms and steady ≥ 10 ms | permit detector dead or drifted; SW2a open; their buffers (CI-4) | switch-on, daily |
| T-3 relay move | 30 ms after armed: `RELAY_CMD`; no `CMD_*` | `K_REST_N` high within 40 ms (transfer time logged; expect ≈ 16 ms); low again within 50 ms of `RELAY_CMD` low | `K_EN` path (`RAIL_READY` gate, coil-window and coil-cap stuck closed, `TM` buffer stuck high), `K_SUPPLY_EN`, input switch, boost, reservoir, economiser, coil, relay mechanism, position contact and its `K_WAS_REST` latch; slow relay | switch-on, daily |
| T-3b coil cap (separate permit) | as T-3, `RELAY_CMD` held 110 ms | `K_REST_N` back to rest 83.7–96.4 ms after `K_EN` (plus release time) | coil cap stuck "never expires" | weekly |
| T-4 refused start | with the relay transferred: `CMD_LB` edge **without** `CMD_HA` | `SEQ_ACT_M_N` stays high; `I_SHOCK` ≈ 0 | lead gate (`HA_ON50`/`LB_LOCK`) stuck in shock mode | daily |
| T-5 dry shock-mode run | only docked, both front ends reading the pads **open**: full shock-mode sequence (1 ms + 0.5 ms + 1 ms); M and S withdraw consent as soon as `SEQ_ACT` goes low | `SEQ_ACT`, `SEQ_DONE` low, `BR_FAULT_N` high, `I_SHOCK` ≈ 0 (open pads); `BRIDGE_ARMED_N` stays low until 13.5–16.2 ms after the end, then high; `K_REST_N` back at rest | **SW5 / `SEQ_HOLD` dead** (truncation), shock-mode start conditions (`XFER`, `MODE_OK`, `SHOCK_OK`), end-of-sequence coil-off | weekly (docked) |
| T-6 T-OVP (**v0.4.1: level test at ≈ 1,503 V, WP-C DEP-C2**) | **inside the weekly full-energy charge**, adult stop, `CHG_TEST` low: (1) charge to the adult stop and check it (T-11 has passed on the way up); (2) release one path (as in the F-7 one-path discharge) and re-hold it when **the main's** reading is ≈ 1,450 V (it settles near 1,400 V); **(2a, rev 0.5, K-26) the supervisor raises `OVP_RST` at the re-hold and holds it high through the trip**; (3) **≥ 20 ms after `OVP_RST` rose** (its coupling's 8–14 ms decay over), raise `OVP_TEST` (the supervisor only once its own reading is ≤ 1,456 V), then `CHG_RUN`; (4) `OVP_TEST` low, then `OVP_RST` low; (5) `OVP_RST` edge when both have read empty for `OVP_RESET_EMPTY_MS` | `OVP_TRIP` rises when the **supervisor's own lag-corrected reading** is **1,486.2–1,520.8 V**; all four `HOLD_RB` lines high within 25 ms; `OVP_TRIP` **stays** high after `OVP_TEST` falls; low after the `OVP_RST` edge | as v0.3, **plus the trip level**, **plus (rev 0.5) a shorted reset coupling capacitor** (it would hold the latch clear: "did not trip"): every single open/short is caught or harmless and no partial leak or drift that lifts the real trip above 2,200 V passes (J-5's leak reads 1,578 V) [CALC/SIM WP-C]. At ≈ 300 V (v0.4 as ordered) healthy units spanned 290–314 V and such partial faults passed | weekly |
| T-10 charger stops (v0.4.1) | `CHG_TEST` high, charge; in the CHILD position too when the switch is there at switch-on (WP-E P4) | `CHG_STOP_C_N` falls at **202.4–211.5 V** true; the charge stops by itself at **347.8–358.2 V** (lag included; compare with both readings ± their error); the firmware ends the charge itself above **375 V** reading; the stop-early fault (FW-5) is suspended during T-10 | charger string, references, comparators, selector input; a shorted test resistor/FET. **v0.5.2 (review 4 U-2): one shorted string element (test stop −7.1 %) is NOT found at the high reading corner; the weekly full charge finds it (meanwhile every shock is refused, K-39)** | daily |
| T-11 child gate (v0.4.1) | during the weekly full-energy charge, on the way up | `CHILD_V_OK` falls when the supervisor's **lag-corrected** reading is **1,243.4–1,259.1 V** (string and reference cancel; v0.4 said 1,251 ± 26 V) | the child delivery comparator's level, and the five faults that leave it stuck "OK" (WP-C R4.6) | weekly |
| T-12 bridge protection (v0.4, J-3) | test mode, bridge-test voltage (rev 0.5: 31 V reading), 200 Ω: `BTI_OC` in phase 1; `BTI_IF` and `BTI_IS` in the high-side lead | `BR_FAULT_N` low; `I_SHOCK` to 0; with `BTI_IF`/`BTI_IS`, `OUT_A_TAP` falls while `CMD_HA` is still high (kill latch); without injection no fault | 80 A, 3 A and 5 A comparators, the high-side kill latch | weekly |
| T-7 four sensors | in the discharge-path step, release M's hold, then S's | both A lines (then both B lines) high within 25 ms; the other pair stays low | a shorted Darlington in any one of the four sensors (fault 9) | every self-test |
| T-8 per-phase caps | test mode, bridge-test voltage (rev 0.5: 31 V reading) into the 200 Ω load: `CMD_LB` held 15 ms; then (new permit) phase 1 = 1 ms and `CMD_LA` held 12 ms | current ends 10.75–11.85 ms after the phase-1 start, then 7.31–8.06 ms after the phase-2 start, each with `BR_FAULT_N` low | a per-phase timer that never expires or has drifted | daily |
| T-9 overall cap | test mode: phase 1 = 1 ms, then wait in the gap (`CMD_HB` on, no `CMD_LA`) for 30 ms | `BR_FAULT_N` low 23.8–26.2 ms after the start; a later `CMD_LA` refused | the overall cap (otherwise masked by the per-phase caps) | weekly |

**Still hidden after v0.4** (each needs a second fault to matter unless stated; v0.4 closes the current comparators and the kill latch by T-12, and the over-voltage *level* by T-6):
- The `DRY_RUN` gate failing to block, and the child gate's selector-side faults (§V4.2).
- A carrier-loss detector failed open (slower fault turn-off only); failed short is found, because its high side then never turns on in the bridge test.
- `LSD_OK` stuck high (the MGJ2-only failure returns to v0.2 behaviour).
- In the discharge stacks: a shorted device, a shorted or open steering diode, an open per-device resistor or capacitor (they matter only when a device has also shorted).
- One of the two output rectifiers shorted; an open freewheel diode; a shorted R_S or L_S (WP-G F-3, F-4). **Rev 0.5: one of the four R_S elements shorted shorts the whole bank (bulk ceramic rarely fails short [BK]); one open costs −5.1…−5.8 % at 25 Ω (K-1b).** One charger-string element shorted, at the high reading corner, until the weekly full charge (K-39).
- A single pole welded at rest while the other transfers, **unless** the made-to-order relay's position contact is linked to both poles (required in docs/requirements/patient-relay.md).

### B14.6 Readback checks of the permit gates and of `LOWV_OK` (rev 0.5, K-2, D-74; drawn in rev 0.5, v0.5.1)

`CHILD_OK_RB_N` and `DRY_OK_RB_N` read **low when that gate passes** (high when it blocks, when U944 is dead, or when
5V0_SYS is off); `LOWV_OK` reads **high below 50.4–57.0 V**. With the D-28 error on the main's reading, `LOWV_OK` is
certainly low above 57 × 1.01 + 7 ≈ **65 V reading** and certainly high below 50.4 × 0.99 − 7 ≈ **43 V reading** [CALC].

| Check | When | Must see | Finds |
|---|---|---|---|
| RB-1 | switch-on, capacitor empty, 5V0_SYS up, `DRY_RUN` low, either switch position | `CHILD_OK_RB_N` low, `DRY_OK_RB_N` low, `LOWV_OK` high | U944 dead or unpowered (reads high); `CHILD_OK` or `DRY_OK` stuck low (U940, U942 outputs; R984/R986 shorted); U703 dead or `LOWV_OK` stuck low |
| RB-2 | every charge, once the main reads ≥ 65 V; and again when emptied below 43 V | `LOWV_OK` low above, high again below | `LOWV_OK` stuck high (the S-6 guard lost) or stuck low |
| RB-4 | daily, in the T-10 charge above 65 V reading, with no permit: first with `DRY_RUN` low, then the supervisor raises `DRY_RUN` for ≤ 50 ms, then low again | `DRY_OK_RB_N` low; then **high**; then low | first part: U941 output stuck low (no rescue shock ever) or U942 stuck low; second part: U941 or U942 stuck high, `LOWV_OK` stuck high at 09, U944 2Y stuck low (the dry-run gate absent) |
| RB-5 | weekly full charge in ADULT, after the supervisor has seen `CHILD_V_OK` fall (T-11, ≈ 1,251 V) | `CHILD_OK_RB_N` stays low | U939 output (`MC_ADULT`) stuck low — no adult shock ever — and U940's A path |
| RB-6 | before every rescue `SHOCK_REQ` | `DRY_OK_RB_N` low; in ADULT also `CHILD_OK_RB_N` low; in CHILD, `CHILD_OK_RB_N` low below the child ceiling | a gate that would refuse the permit is reported as a fault at once instead of a silently refused shock |

(Review 3's switch-on check "`DRY_OK` must read high, finds U941 stuck low" is not used: with the capacitor empty
`LOWV_OK` holds `DRY_OK` high whatever U941 does; hence RB-4 in a charge.)

**Still latent after rev 0.5 (v0.5.1, complete list from WP-D SIM-D2):** every fault that removes the child gate —
`MC_ADULT` stuck high or open, U939 dead, R983 shorted, `CHILD_OK` stuck high — matters only in the CHILD position with
more than ≈ 1,251 V on the capacitor, which a child charge never reaches, so nothing exercises it; `CHILD_OK_RB_N` (U944
1Y) stuck low alone (harmless); U944's 1Y stuck low together with a `CHILD_OK` fault (two faults).
§13 row 32 (`LOWV_OK` stuck high): found by RB-2 and RB-4 once drawn.

## §11. Rail tree

```
Cells (2S, 5.5–8.4 V)
└─ MAX17320 FETs ─ VBAT_PACK ─ F101 25 A ─ VBAT_SYS ─┬─ TPS259850 eFuse (VTRANS_EN, ≈13 A, soft start) ─ F1001 ─ VTRANS ─ LT3751 / T1001 ─ D1001+D1002 ─ R1004 ─ HV_CAP_P
   (BQ25887 charges VBAT_PACK from VDOCK)            ├─ 0.82 Ω load (BAT_LOAD_EN, ≤ 250 ms)
                                                     ├─ 12 V coil supply (K_SUPPLY_EN) + 6.6 mF reservoir ─ economiser (K_EN) ─ K1401 coil
                                                     ├─ fuse ─ TPS629210 #1 ─ 3V3_MAIN ─ main MCU, flash, F-RAM, ADS1292R (filtered), ADS1220, REF3425, LOWV comparator, main consent buffers, HOLD_A_DRV buffer
                                                     ├─ fuse ─ TPS629210 #2 ─ 3V3_SUP ─┬─ supervisor MCU, AD7171, ADR3425, OVP comparator + OVP opto LEDs, alarm, permit/test detectors, HOLD_B_DRV buffer
                                                     │                                 └─ LDO ─ 1V8_SUP ─ MAX30009
                                                     ├─ fuse ─ TPS62130 ─ 5V0_SYS ─┬─ MAX98357A, LT3751 VCC, interlock logic, HOLD_*_HELD pull-ups
                                                     │                            ├─ SW1·SW2·SW3·SW4 (consent chain) ─┐
                                                     │                            └─ SW5 (SEQ_HOLD) ──────────────────┴─ BRIDGE_5V ─┬─ LDO + 2 ms hold-up ─ BRIDGE_3V3 (sequencer, UCC5350 inputs, oscillator)
                                                     │                                                                              ├─ push-pull stages ─ T1301/T1302 (high-side gates)
                                                     │                                                                              ├─ MGJ2D052005SC ─ +20/−5 V (low-side gates)
                                                     │                                                                              └─ INA240, K1301 coil
                                                     └─ TPS70933 ─ 3V3_AON ─ RV-3028-C7, ready latch + LED, memory LCD, blanking inverter, wake logic
HV_RTN ═ NT1101 ∥ NT1102 ═ GND (one star point, sheet 11)
```

| Rail | Peak | Typical in a rescue | Standby |
|---|---:|---:|---:|
| VTRANS | 13 A (eFuse limit; 21 A switch peaks from the bulk capacitors) | 9.2 A while charging | 0 |
| Coil supply input (v0.3) | ≈ 2.0 A for ≈ 0.1 s while the reservoir fills (battery peak 2.5–2.6 A with other loads, SIM-done LR §3.2), then the economiser's hold | per shock | 0 |
| 5V0_SYS | 1.2 A [EST] | 0.15 A | off |
| BRIDGE_5V | 0.6 A for ≤ 150 ms [EST: MGJ2 ≈ 0.4 A, push-pull ≈ 0.1 A, logic] | 0 | off |
| 3V3_MAIN / 3V3_SUP | 80 / 60 mA | 25 / 15 mA | off |
| 3V3_AON | 5 mA | 0.1 mA | ≈ 10 µA |

---

## §12. Power and standby budget [EST unless CALC]

| Standby item | Power at 7.4 V |
|---|---:|
| MAX17320 hibernate (10–30 µA [BK]) | 74–222 µW |
| BQ25887 on battery (5–20 µA [BK]) | 37–148 µW |
| Disabled regulators, eFuse off (≈ 4 µA) | ≈ 30 µW |
| TPS70933 | ≈ 7 µW |
| RV-3028-C7 | < 1 µW |
| Memory LCD + inversion | 10–15 µW |
| Ready LED flash | ≈ 20 µW |
| Logging wakes, worst case once a minute (R-29): 2.5 mJ / 60 s | ≈ 42 µW |
| **Standby subtotal** | **≈ 0.22–0.49 mW** |
| Weekly full-energy test, averaged | 0.42 mW |
| Daily low-voltage check incl. test-permit bridge test (adds ≈ 0.2 J at 50 V and ≈ 1 s of electronics) | ≈ 0.18 mW |
| **Total** | **≈ 0.82–1.09 mW** (0.020–0.026 Wh a day) |

---

## §13. Single-fault table for the shock path (re-derived for v0.2) — v0.4 rows marked

**v0.4 (S-7):** every row that says a switch "survives" a microsecond event (18, 18a, 19, 24a) is **undetermined**: the switch model has no published Zθ below ≈ 7 µs and no turn-off, short-circuit or avalanche rating, and the two thermal estimates differ 2–6×. Design decisions use the pessimistic estimate from a 70 °C start (O-1).

M = main, S = supervisor, H = hardware, ST = self-test (switch-on or daily, §F).

| # | Single failure | What happens | Caught by | Result |
|---|---|---|---|---|
| 1 | M freezes, `SHOCK_REQ` and `CMD_*` static high | S sees heartbeat stop (250 ms), stops `PERMIT_CLK` and `HOLD_S_CLK`; path B conducts | S, H | No shock; dump; S alarm |
| 1a | M freezes with its **timer still toggling** `CMD_*` (R-4) | No permit (as 1). If it froze after `SEQ_ACTIVE`, the sequencer allows one phase 1 and one phase 2, each under its own cap (v0.3), and the latched 25 ms cap | H (sequencer, caps) | ≤ planned pulse, or ≤ 177 J monophasic if a low side stays commanded on (§B13.6) |
| 2 | M freezes with `HOLD_M_CLK` stuck (either level), charger on | No clock → path A conducts within **≤ 17 ms** (v0.4 5 V drive; v0.3 as drawn: up to 52 ms stopped high, 85 ms buffer unpowered [SIM-done FIX]) → `HOLD_OK` false → `CHARGE_EN` and `VTRANS_EN` low (D-25) | H | Dump; S alarm |
| 3 | S freezes, `PERMIT_CLK` stuck | Detector collapses ≤ 8 ms | H | No permit (failure to shock); M reports supervisor lost |
| 4 | S hangs while a **free-running** timer drives `PERMIT_CLK` | If its frequency is outside 1–5 kHz the detector rejects it; inside the band it would look like a permit | Firmware rule (code-generated clock) + S watchdog + M sees heartbeat stop and does not request | Needs M to request as well: two faults. Residual: documented (§16) |
| 5 | M's rhythm analysis wrongly says "shock" | S does not judge rhythm | Two-method agreement in M | **Not caught by S or H** (accuracy limit, unchanged) |
| 6 | Stack device (any of four) fails short | **v0.3:** with gate steering and per-device R/C the others take ≤ 1,174 V (1,700 V parts, 1,598 V assumed cold) [SIM-done CS]. *v0.2's "≤ 727 V" was wrong: as drawn 2,141 V, destroying the bottom device* | Latent, safe | No effect on function |
| 6a | Steering diode, its bypass, or a per-device resistor/capacitor fails (v0.3) | Sharing degrades only if a device has also shorted | Latent | Two faults to matter |
| 7 | Stack A fails open (e.g. bottom device) | Path B still dumps | ST: holds released one at a time (τ); every dump τ fit | Detected at the next self-test discharge |
| 8 | One dump resistor opens | That path open | as 7 | as 7 |
| 9 | One hold-sense opto's **transistor shorted** (reads "held" always) | **v0.3:** the other sensor of that stack still has to read "held", so `HOLD_OK` is still proven | ST T-7: each of the four readbacks must follow its hold | Detected at the next self-test; two faults to matter |
| 9a | Hold-sense opto open / unsoldered / pull-up open (R-6) | Reads "not held" | H (fails safe) | Cannot charge; switch-on self-test fault |
| 10 | Hold pump fails (open capacitor or diode) | No bias → stack conducts; sensor "not held" | H | Cannot charge; detected at switch-on |
| 10a | Release switch fails open, or gate resistor open | Open release switch: the gate decays through 1.01 MΩ × 3.3 µF, so that path starts conducting 0.7–1.6 s late; alone it takes 4.4–5.4 s to empty the capacitor and puts 13–27 J into one transistor [SIM-done CS Q2; SOA not settled]; open gate resistor: the release switch still empties the gate | ST τ check shows a late start of that path's decay | Detected; the other path dumps meanwhile |
| 10b | Hold clock left stopped **high** (firmware fault) | v0.4: released ≤ 16.9 ms (pilot-pump bleeds) [SIM-done FIX]; v0.3 as drawn up to 52 ms | Other path; firmware rule F-1 | Dump |
| 11 | NT1101 opens | NT1102 keeps the star (two bonds); pumps and sensors are AC/opto-coupled anyway (R-9) | — | No effect; both opening is a second fault |
| 12 | **v0.4:** charger sense string opens | no hardware stop; ≈ 2 kV across one 1,000 V element until dumped (WP-E P7) | FW-5 stop-miss (2,025 / 1,200 V reading, v0.4.1), firmware limits, latching comparator (≤ 2,140.0 V); daily T-10 | Dump; no shock; detected (§V4.2 table lists every stop-circuit fault) |
| 13 | Charger primary MOSFET fails short | Battery short through the primary | **eFuse current limit → latch off** before the pack protector (R-16) | Charger dead (charge time-out); rest of device and S alarm unaffected |
| 14 | One output diode fails short (R-15) | The other diode blocks the full voltage | — | No effect; latent (found only by inspection/measurement) |
| 14a | Both output diodes short (second fault) | Capacitor discharges into the secondary | R1004 fusible resistor opens | Charger dead; transformer protected |
| 15 | Main chain reads 10 % low (string resistor shorted) | M would charge high | S disagreement (2 % + 24 V, 500 ms) → S releases, latches | Contained |
| 16 | Main chain bottom leg resistor opens (R-27) | Reading **doubles** | S disagreement → latch | No shock, detected |
| 16a | Supervisor chain bottom leg opens | S reading doubles; OVP trips at ≈ 1,080 V true | OVP dump; disagreement | Every adult charge dumped: no shock, detected |
| 17 | QHA (high side) shorted | `OUT_A_TAP` = capacitor voltage | M refuses to shock; ST bridge test | No shock; fault |
| 18 | QLB (low side) shorted (R-14), diagonal case, **at the start of a sequence** | Test sequence shows current in the lead → found before any rescue. If it fails between tests: as v0.2 drawn, QHA turned fully on for 20–36 µs: 0.35 J (1,950 V) to 2.4 J (2,200 V) in QHA [SIM-done BR Q1]. **v0.3:** fast 3 A idle path + immediate high-side kill + carrier-loss detector: ≈ 11–12 mJ, 93–99 °C (pessimistic estimate) [BR]; **9.3–25.4 mJ, up to 139 °C from 55 °C with the drawn parts** [SIM-done rev3-wpg S-1]. **v0.4 (S-7): "survives" is undetermined** — the two thermal estimates differ 2–6× and the start should be 70 °C (re-run SIM-G1) | ST; H idle latches | Pulse truncated at the start; no shock; `BR_FAULT_N` |
| **18b** | **v0.4 (S-4 case A): QLB fails short *during* phase 1** | nothing until the planned end; then QHA breaks the phase-end current: 6.5–23 A at 0.67–1.18 kV, **1.8–7.4 mJ, ≤ 97 °C pessimistic from 70 °C** [SIM-done R4]; the relay opens cold (coil also held while ≥ 3 A flows, D-5) | H idle latch / firmware `CMD_HA` | Truncated monophasic phase 1; `BR_FAULT_N`; device out of service until repaired |
| **18c** | **v0.4 (S-4 case B): a low side fails short *while blocking*, same-leg high side fully on** (QLA in phase 1, QLB in phase 2) | bus shorted through R_S + L_S; the 80 A trip and kill act in ≈ 0.13 µs but the high-side gate takes ≈ 4 µs to fall; 150–246 A, **0.57–1.57 J in QHA in 10 µs: destroyed on both estimates** [SIM-done R4]; the rest of the stored energy goes into R_S (needs a full-dump rating, rev4-changes G-6), the patient's pads are held at `LS_SRC` | H (trip, kill) | Shock truncated; no extra patient energy (< 1 nJ: a **model result** — the switch model has no short-circuit or saturation behaviour, S-7); device destroyed; **R1301 as drawn (80 J) does not meet the device's own single-fault rule: it must absorb 147–180 J (WP-G SIM-G3); its failure at 2 kV (clean open or arc) is unknown (review 3, T-4; K-1)**; **open O-23** |
| 18a | **QLA shorted, same side (v0.3, missing in v0.2 and WP-G)** | At phase 1 start QHA turns on straight across the capacitor: as drawn ≈ 240 A, 11–12 J in QHA, destroyed [SIM-done BR Q1]; v0.3: 10.9–12.3 mJ, 94–100 °C [BR]; with the drawn parts 12.8–25.4 mJ, up to 139 °C from 55 °C [rev3-wpg]; **v0.4: undetermined (S-7)** | ST bridge test; H idle latches + kill | No shock; `BR_FAULT_N`; R_S may crack if the fix failed |
| 19 | Sequencer lockout gate fails (allows HA + LA) | Leg short | Over-current latch (80 A) and high-side kill; coil energy → D_FW (R-2) | Pulse lost; interrupted current ≤ 97 A [SIM-done BR Q2]; **v0.4: undetermined (S-7): no RBSOA published** |
| 20 | A cap timer fails (never expires) | Only matters with a stuck low side (two faults); with one per-phase cap failed the other caps still bound the energy (≤ 180 J with the 25 ms cap alone) | ST T-8, T-9 | Latent; caught daily/weekly |
| 20a | High-side kill latch stuck clear, or a fast idle comparator "no trip" (v0.3) | Shorted-low-side energy reverts towards the v0.2 figures (row 18) | **v0.4: J-3 injection tests (FW-16) find both** | Detected daily/weekly |
| 20b | Carrier-loss detector open / shorted (v0.3) | Open: fault turn-off ≈ 3–5 µs slower. Shorted (2N7002): rectified node loaded by 100 Ω, high side never on | Open: latent; shorted: ST bridge test | Open: two faults; shorted: no shock, detected |
| 21 | One interlock series switch shorted | Two consents remain | ST blocking tests (§B14.3) | Caught daily |
| 22 | SW5 (sequence hold) shorted | Rail held up without consent; sequencer lockout blocks any second sequence; a new first sequence still needs `WIN_OPEN`, relay transfer, and the main's commands | ST: rail must fall when consent is removed (`BRIDGE_ARMED_N`) | Caught daily; no energy without M commanding |
| 23 | Window latch fails open (window never expires) | Permit can hold the rail indefinitely | ST: a test permit held 200 ms must lose the rail | Caught daily |
| 24 | `BRIDGE_5V` collapses mid-phase | §B13.5: low sides off first on `BRIDGE_3V3` hold-up; high sides held by their gate capacitors; relay held by its own hold-up | H | Pulse truncated; safe order confirmed [SIM-done BR Q4] |
| 24a | MGJ2 low-side supply fails alone (v0.3; v0.4 also over-voltage, S-12; the 158–181 °C figure is **undetermined**, S-7) | As v0.2: undetected, QLB partly on ≈ 0.5 ms, 158–181 °C [SIM-done BR Q4]. v0.3: `LSD_OK` ends the sequence ≈ 5 µs after the rail falls below 16.9 V | H | Pulse truncated; `BR_FAULT_N`. `LSD_OK` stuck high is latent |
| 25 | `BRIDGE_3V3` hold-up capacitor open + rail collapse (two faults) | Order no longer guaranteed | — | Listed |
| 26 | High-side PNP turn-off fails open (R-23) | QHA still ≈ 10 V at phase 2 start → leg A short | Over-current latch; ST bridge test (current when QLA turns on after QHA "off") | Phase 2 lost; caught daily |
| 27 | Patient relay welded in the shock position | Front ends disconnected; `K_REST_N` reads "not at rest" | M checks `K_REST_N` before every analysis | "Attach pads"/fault; no shock |
| 28 | Patient relay fails to transfer (coil, boost, aux contact never opens) | Sequencer refuses to start (relay not transferred) | H | Refused; detected |
| 29 | Relay: one pole welded at rest while the other transfers | If the auxiliary contact is linked to the moving pole the sequencer starts; one pad is still on its front end, so the only current path is through that front end's protection taps (51 kΩ sense, 2.35 nF drive): ≈ 0 A on `I_SHOCK`, ≈ 2 kV across the taps (like the external-defibrillator test) | `I_SHOCK` ≈ 0 → Fault; a force-guided contact linked to **both** poles would catch it before the shock [UNVERIFIED relay construction] | No energy delivered; front-end stress; open item (§16) |
| 30 | Coil supply fails mid-sequence | Hold-up 48–60 ms (6.6 mF, WP-H) > 26.2 ms cap | H | Relay opens only after the sequence |
| 30a | `K_SUPPLY_EN` stuck low / high (v0.3) | Low: reservoir empty, relay too slow → start refused (≤ 40 ms abort); high: boost always on, battery drain, no movement without `K_EN` | ST T-3 (low); standby-current check (high) | Refused or drain; detected |
| 30b | Relay position contact open (v0.3, R11) | Looks "not at rest"; the sequencer requires it to have been at rest when `K_EN` rose, so it never counts as transferred | M (F-6), H | Refused; detected at switch-on |
| 31 | Bridge test relay K1301 welded | Outputs joined through 200 Ω at all times | ST (outputs follow each other) | M refuses to shock; if missed, a real shock would destroy R1303 (≈ 20 kW): listed |
| 32 | `LOWV_OK` comparator stuck "low voltage" (high) | Test mode possible at high voltage only if S also gives a test permit, which S's firmware refuses above 50 V on its own chain; the patient relay stays blocked in **test mode**. **But in the D-62 dry run (real permit, `DRY_RUN` high) the relay does move and the bridge is commanded in T-5: with `LOWV_OK` stuck high the S-6 hardware gate is gone and the step relies on the firmware's "empty" checks alone (review 3, T-2)** | S firmware + H; **no reader of `LOWV_OK` exists: latent for the life of the unit (K-2, planned readback)** | Two faults needed for energy; **latent** |
| 33 | OVP comparator fails "no trip", or its reset switch shorted, or its level drifts (J-5) | One over-voltage layer lost or moved; firmware (≤ 2,061.7 V true, v0.4.1) and the last-resort primary trip (≤ 2,316 V, 2,409 V with overdrive, relying on the capacitor's surge rating D-65) remain | **ST T-6 (v0.4.1: level test at ≈ 1,503 V against the supervisor's own lag-corrected reading)** | Detected weekly |
| 33a | `OVP_TEST` stuck high or `OVP_RST` stuck (v0.3) | Test stuck high: OVP permanently tripped, no charging; reset stuck high: edge-only, the latch still works [SIM-done CS Q4] | ST T-6; charge refused | Detected |
| 34 | Over-current comparator fails "no trip" | Leg short (another fault) not latched fast | Caps, idle-current latches; **v0.4: J-3 injection (FW-16)** | Detected weekly |
| 35 | Mode switch pole B open (D-60) | **v0.4:** adult **stop** selected in the child position | `MODE_HW_RB_N` ≠ pole A → "not ready", recorded; child delivery gate (pole A + `CHILD_V_OK`) refuses any permit above ≈ 1,251 V | Child dose set by the firmware's own stop (FW-7) and checked by S; an adult-level charge cannot be delivered (§V4.2) |
| 36 | ~~FB MOSFET fails short~~ (part removed, v0.4). Now: **stop selector stuck adult** | as row 35 | `MODE_HW_RB_N` reads the selector's input; a stuck selector output is not read back, but the child gate and both firmware checks still refuse delivery | No child overdose; child shocks refused until repaired |
| 37 | Cancel contact to M stuck | D-31 stuck rule; S's contact disagrees | M, S | Fault |
| 38 | `3V3_MAIN` fails | M dead; path A conducts | S heartbeat; S alarm | No shock, loud |
| 39 | `3V3_SUP` fails | S dead; path B conducts; no permit | M link loss | No shock; M speaks the fault |
| 40 | Hard short on `VBAT_SYS` upstream of the branch fuses | Pack protector trips; **everything dark, including the S alarm**, until the short is removed (then release needs no load < 1 MΩ, D-66) or the device is docked | — | **Silent failure** (Q-52, open) |
| 41 | `5V0_SYS` fails | No charger, no bridge rail; held-inputs read "not held"; **v0.4: both discharge paths released within ≤ 20 ms (hold clocks lose their 5 V swing; sim/rev4-wpf)** | M, S | No shock; capacitor emptied; S alarm and M prompts available |
| 42 | Storage capacitor shorts internally | Charger into a short; eFuse limits | Charge time-out | No shock; fault |
| 43 | Battery removed while charged | Both hold pumps stop (rails die) → both paths conduct; bleeder as backup | H | Empties in ≈ 1 s |
| 44 | Shorted relay coil driver (coil on without `K_EN`) | Relay energised at rest → pads on bridge outputs (pulled to `HV_RTN`); front ends disconnected | `K_REST_N` "not at rest" → M fault | No energy (bridge off); detected |
| 45 | **v0.4 (S-10): main controller resets mid-phase** | `CMD_*` fall through their defaults: phase ends early, no phase 2; sequencer waits to the overall cap | H (cap), `BR_FAULT_N` | Truncated monophasic under-dose; fault |
| 46 | **v0.4: `DRY_RUN` stuck high** | real permits need `LOWV_OK`: no rescue shock above ≈ 55 V | M reads `DRY_RUN` before any rescue request (FW-11) | Detected before the request; not ready |
| 47 | **v0.4: a J-3 injection stuck on** (gate output, shorted network) | that comparator trips at every sequence | next self-test; every shock refused | Refused, detected; never a masked comparator |

Gaps carried to §16: 4 (in-band free-running permit), ~~20a and 34~~ (closed in v0.4 by J-3), 29 (relay single-pole weld detection, now a relay requirement), 31 (welded test relay between self-tests), 36 (FB MOSFET short not read back), 40 (silent dark device).

---

## §14. Made-to-order and qualification parts, weight

| Ref | Part | Specification |
|---|---|---|
| C1101 | Storage capacitor | **docs/requirements/storage-capacitor.md** (v0.3, D-65): Appendix A plus a **10 MΩ internal bleed** and a **surge rating ≥ 2,420 V for ≥ 1 s, ≥ 100 events**; fault current ≈ 460 A |
| T1001 | Charger transformer 1:50, 7.5 µH +10/−5 % | §B4.5, **now with an efficiency requirement ≥ 90 %** |
| T1301, T1302 | High-side gate transformers | push-pull primary at 5 V, **400 kHz**, centre-tapped; rectified secondary 18–20 V at ≥ 30 mA; ≥ 2,200 V DC working for 10 years (target 2,750 V), ≥ 5 kV DC 60 s, partial-discharge inception ≥ 3.3 kV after humidity soak; inter-winding capacitance ≤ 10 pF; −20 to +85 °C; ≤ 2 cm³ |
| L1301 | Series coil 30 µH | ≥ 450 A with ≤ 20 % inductance loss; ≤ 80 mΩ; 2,200 V insulation to surroundings; air-core ≈ 35 cm³ or powder core ≈ 10–15 cm³ |
| K1401 | Patient relay | **docs/requirements/patient-relay.md** (v0.3, D-64): made to order; placeholder symbol on sheet 14 |
| C1347, C1348 (v0.3) | Local film capacitor, 2 × 0.15 µF 3 kV in series | catalogue part (CDE 940C30P15K-F, catalogue read by a research agent; size and mass **not read**) |
| J1401 | Pad connector | Appendix B3 + three LV contacts |
| — | Pad set with DS2431-class ID | Appendix B4 |
| — | Battery pack assembly; cancel cap | §B1.1, §B10 |
| R1004 | HV fusible resistor | ≈ 10 Ω, opens within 10 ms at ≥ 5 J, ≥ 3 kV across the open element (catalogue part likely; not found) |
| R1301 (v0.4) | R_S 3.9 Ω | add: single-pulse rating for a full-capacitor dump, ≥ 200 J at 2,200 V in ≤ 2 ms (S-4 case B); the drawn part states 80 J |
| Capacitor cable (v0.4) | J1101–C1101 | loop inductance ≤ 0.2 µH (J-6) |

**v0.4 additions [EST]:** two MSC090SDA330B2 in TO-247 MAX instead of two TO-263-7 diodes ≈ +10 g; stop circuit, child gate, translators, injection channels, second gate clamps ≈ +3–5 g: **≈ +13–15 g → lower-risk set ≈ 925–985 g** (Q-56 more pressing).

**v0.3 additions [EST]:** local film capacitors 2 × 940C (size unread; 20–50 g assumed for two pulse film capacitors of this rating) — the largest uncertainty; second sensors, steering diodes, per-device R/C, detectors, comparators ≈ +5–10 g; heavier 2N170D2 devices: same package. **Total v0.3 ≈ +30–60 g → lower-risk set ≈ 910–970 g** (Q-56).

**Weight against the parts study's lower-risk set (v0.2) [EST]:** second stack pair and extra two devices, pumps, optos, release switches +20–25 g; L1301 +15–40 g (powder vs air core); D1301, D1002, R1004, eFuse +4 g; patient-relay coil supply with 1.7 mF hold-up +6–10 g; sequencer logic (≈ 22 small ICs) +3 g; K1401 heavier than budgeted +5–15 g; gate transformers instead of four isolated supplies −5 g. **Total ≈ +45–80 g → lower-risk set ≈ 880–910 g with pads** (parts study 832 g). Owner question 7.

---

## §15. Test points

All on low-voltage nets; **none on `HV_*`, `HV_FLOAT` or `PT_*`** (contract R9).

| Test point | Net | Sheet |
|---|---|---|
| Capacitor voltage, both chains | `VCAP_M_TAP`, `VCAP_S_TAP` | 11 |
| Output voltages | `OUT_A_TAP`, `OUT_B_TAP` | 13 |
| Shock current | `I_SHOCK` (24.0 mV/A, v0.3) | 13 |
| Consents and window | `SHOCK_REQ`, `PERMIT_OK`, `TEST_OK`, `TEST_MODE`, `WIN_OPEN`, `BRIDGE_5V` | 09 |
| Sequence | `SEQ_ACTIVE`, `SEQ_DONE`, `BR_FAULT`, the four gated enables `G_*`, cap timer node | 12 |
| Relay | `K_EN`, `K_REST_N`, coil supply | 12, 14 |
| Holds | `HOLD_A_HELD_N`, `HOLD_B_HELD_N`; each stack's bottom-gate bias through a 1:3 divider (local, reads ≈ −2.5 V when held) | 11 |
| Charger | `VTRANS_EN`, `CHARGE_EN`, VTRANS_GOOD (local), `CHG_DONE_N` | 10 |
| Faults | `OVP_TRIP`, `LOWV_OK`, `OC_DET_N`, `IDLE_I_DET_N`, `IDLE_FAST_N`, `LSD_OK` (v0.3) | 07, 08, 13 |
| Holds (v0.3) | `HOLD_A_HELD2_N`, `HOLD_B_HELD2_N` | 11 |
| Rails | every rail with GND beside it | 01–03, 09, 12 |

---

## §16. Open technical questions, ranked

| Rank | Question | What settles it |
|---:|---|---|
| 1 | SiC switches: 65 A for 3–15 ms repeatedly (FBSOA 10 ms line and Zθ now known to exist — compute), ≈ 130 A for 2 µs, high side turning off under current in fault 18 | Datasheet curves now; Microchip statement; later low-voltage pulse tests |
| 2 | Gate transformers T1301/T1302 at 2,200 V for 10 years in ≤ 2 cm³; whether the standard counts ≤ 20 ms exposures as working voltage | Makers' quotes and partial-discharge data; the standard |
| 3 | Patient relay: pulse carry rating, a force-guided auxiliary contact, coil, size; single-pole weld detection (fault 29) | Gigavac data or a made-to-order relay |
| 4 | Charger noise in the impedance/ECG channels during D-29 charging | **Measurement** |
| 5 | Spacing at 2.2 kV | Buy the standards |
| 6 | Capacitor density, mass, hot life; fault current 470 A | Maker quotes |
| 7 | Silent dark device on a `VBAT_SYS` short (fault 40) | Owner decision: e.g. a small independent alarm cell, or accept |
| 8 | In-band free-running permit (fault 4) | Firmware discipline; possibly a challenge-response permit (a code pattern the detector checks) — a design change if wanted |
| 9 | FB MOSFET short not read back (fault 36) | Read the FB pin's actual state (a comparator on FB) — cheap addition if wanted |
| 10 | Front-end protection under the 5 kV external test; drive-tap resistor part; DPCR ratings | Datasheets; the standard |
| 11 | ADS1292R drive level, MAX30009 range/package; cross-loading calibration | Datasheets; low-voltage measurement |
| 12 | D-28 over life | Owner decision (recalibration / thin film) |
| 13 | Cold battery at 9.2 A average (Q-39) | Cold tests |
| 14 | LT3751 at 1:50 and 2 kV; primary-trip accuracy depends on N ± 1 % | ADI applications engineering; transformer maker's data |
| 15 | Ohmite EY repeat rating; R1004 part; D1301 surge rating and part code | Makers |
| 16 | Protection between shock circuit and dock contacts | The standard |
| 17 | MAX17320 retry behaviour and communication shutdown | Datasheet |

**Simulation status (v0.3).** v0.2's eight [SIM] items were run (BR, CS, LR) and the answers are folded into the sections above: turn-off spikes and snubber (§B6.5), high-side timing (§B6.3), supply-collapse order (§B13.5), stack sharing and release (§B5.4), pump and detectors (§B5.4, §B8.1), SiC heating per shock (§B6.2). Not run: LT3751 child-mode regulation (item 6). Charger interference (item 8) was bounded by simulation and turned out to need blanking (D-67).

**Still open after v0.3, and what settles each:**

| # | Open item | What settles it |
|---|---|---|
| O-1 | SiC switch: interrupting ≈ 100 A at 2.4–2.7 kV; µs linear-region energy (no RBSOA, short-circuit, avalanche or sub-7 µs Zθ published) | Microchip data; later, low-voltage-scaled pulse measurement by a qualified lab |
| O-2 | Hold-pump level and the 1.35–1.65 kHz window at −20 °C with aged optos (models hand-built) | Measurement at −20 °C (low voltage only) |
| O-3 | IXTT2N170D2 cold breakdown factor (Fig 12 unread); GP02-40 leakage in the stack | Read DS100418B Fig 12; second round S-8 |
| O-4 | The five-device stack's 1,464 V Monte Carlo outlier | Second round S-9 (diagnostic only: five devices not adopted) |
| O-5 | MAX17320 minimum PCKP test current (only 30 µA typical published; release threshold 1 V or 1.5 V) | ADI statement; the 1 MΩ rule covers down to ≈ 10 µA |
| O-6 | Transformer losses (decide whether 7 s is met), leakage inductance, SMCJ45A clamp at 20 A | Maker data against the ≥ 90 % requirement |
| O-7 | Local film capacitor: 75 nF vs the 100 nF simulated; size and mass of the 940C parts | Second round S-2; CDE datasheet |
| O-8 | Charger-to-pad coupling | Measurement (blanking makes it non-critical) |
| O-9 | The carrier-loss detector and fast comparator in the full fault simulation; PNP start 1 µs (R3) vs 2.7 µs (BR) | Second round S-1 |
| O-10 | Current comparators (80 A, 5 A, 3 A) and the high-side kill latch cannot be exercised by the 0.3 A self-test | Design a test injection (WP-G F-6) in a later revision |
| O-11 | LT3751 VOUT-comparator overdrive for 3–5 µs pulses (only 2 µs published) | ADI |
| O-12 | Dump-resistor and stack temperatures under repeated dumps; release-failed 27 J in one device | Thermal data; second round S-11 |
| O-13 | The patient relay itself (no part exists) | Maker quotation against docs/requirements/patient-relay.md |
| O-14 | Battery DC resistance at −20 °C and low charge (relay-supply sag) | Cell data / measurement |
| O-15 | MGJ2 output regulation at 4.7 V input (sets the `LSD_OK` margin, ≈ 1.5 V) | Murata datasheet |
| O-16 | WP-E C3 (LT3751 UVLO2 band against `5V0_SYS`), C4, C6 (eFuse rated from −15 °C) — outside I-1…I-25, carried | WP-E follow-up |

**Second-round simulation list:** `hardware/aed-main/capture-notes/rev3-changes.md` (S-1 … S-15).

## §17. Questions for the owner

1. **Emergency switch-on:** sealed button (assumed), pad-cover pull, or holster switch?
2. **Q-47:** one data contact (assumed) or two?
3. **Second discharge path:** keep (recommended)?
4. **Voltage chains:** thin film on both sides? Accept recalibration at service?
5. **Display size:** 1.26 in (assumed; keeps READY visible while off) or larger (needs a 5 V always-on supply)?
6. **Internal resistance 5 Ω (D-23):** keep R_S = 3.9 Ω?
7. **Weight (Q-56):** v0.2 added ≈ 45–80 g and v0.3 ≈ 30–60 g more; the lower-risk prototype is now ≈ 910–970 g [EST], over the 900 g accepted (D-43). Accept, or look for savings?
8. **Bleeder:** v0.4: ≈ 16 min (12 min hot) to below 50 V with everything connected (2.63 MΩ including the capacitor's own 10 MΩ; v0.3 as drawn 2.35 MΩ, 14.5 min — the v0.3 text's "17 min" was wrong, S-8); acceptable as the last resort?
9. **Silent failure on a battery-bus short (Q-52, open):** accept, or add a small independent cell for the supervisor's alarm?
10. **Q-50:** confirm D-59, D-60, D-61 (in particular: once current starts, cancel cannot stop the shock; worst case with a single fault now ≈ 171 J at the nominal charge with D-63).
11. **Charge time:** v0.3 simulation gives ≤ 5.3 s before transformer losses; ≤ 7 s holds if the transformer is ≥ 76 % efficient (requirement ≥ 90 %). No owner action unless the maker cannot meet it.
12. **Q-53/D-63, Q-54/D-62, D-64–D-67:** confirm the provisional decisions taken for v0.3.
13. **Q-57:** add an independent delivered-energy limiter (≈ 160 J worst case instead of ≈ 171 J, at the cost of parts and new failure modes)?
14. **Q-58:** accept that compression readings are discarded while charging (blind for ≈ 2–6 s during charge-during-analysis)?
15. **Q-55:** speaker loudness — no v0.3 or v0.4 change.
16. **Q-61 (v0.4):** child stop centred about 1.5 % low and/or a ±3 % capacitor (recommended both). *Answered by the owner, 5 Dec 2026: both (D-70).*
17. **Q-62 (v0.4):** one reset of the over-voltage latch per rescue under conditions (recommended). *Answered by the owner, 5 Dec 2026: yes (D-71); the switch-on clearing is counted separately (D-72).*

---

## §18. Decisions in DECISIONS.md that are strained

| Decision | Strain |
|---|---|
| D-29 with D-36/D-37 | Compression readings are discarded while charging (D-67): blind for ≈ 2–6 s during charge-during-analysis (Q-58) |
| D-44 / Q-39 | 9.2 A average / 21 A peak from a cold pack |
| **D-43** | Now ≈ 925–985 g lower-risk set [EST, v0.4]: over the 900 g prototype limit (Q-56) |
| D-69 / D-30 | The countdown drift costs 2.1–4.0 % of energy across temperature (owner accepted about 2.6 %); the worst figure needs a hot device and a countdown stretched to 4 s |
| D-23 | Q-61: the child stop is centred about 1.5 % below 1,150 V so that the child energy band stays inside the ±15 % placeholder |
| D-41 / Appendix A | Fault current ≈ 460 A, not 400 A; v0.3 adds an internal bleed and a surge rating the design now relies on (D-65) |
| D-28 | Main chain life drift |
| D-29 "≤ 7 s" | Met in simulation (≤ 5.3 s) **if** the made-to-order transformer is ≥ 76 % efficient (requirement ≥ 90 %) |
| D-59 / D-63 | A frozen controller after the start can still deliver ≈ 171 J (≈ 181 J at the window top) against 150 J; an energy limiter is Q-57 |
| D-13 vs ARCHITECTURE.md | ARCHITECTURE.md still says HV schematics wait for the patent review |
| D-23 | 5 Ω kept by design choice |
| **D-59** | **The firmware as written** (supervisor.rs re-checking pads and voltage during the permit; rescue.rs aborting `Delivering` on pad/chest readings; `interlock.rs`/`plant.rs` modelling `bridge_may_fire` level-by-level) **contradicts the decision**; the firmware change being made in parallel must follow §F |
| ARCHITECTURE.md "three independent checks" text | Describes the interlock as "bridge drivers powered only while both signals are present"; under D-59 that is true at the start only |

---

## §19. What I could not verify

- ADI documents (servers time out); LT3751 rev D read from a mirror (FB and RVOUT figures confirmed in that text).
- TI parts (UCC5350MC on input-side loss, TPS25982 limits and variants, TPS22918, TPS62130 dropout, INA240 swing, comparators, logic) — background knowledge; the review read some.
- SiC: the full SOA and Zθ numbers; short-circuit withstand; lifecycle.
- IXTT10N100D2 FBSOA; IXTY1R6N100D2 existence; BSS126 figures; optocoupler part and CTR at 1 mA.
- D1301 (3.3 kV SiC MPS) part code and surge rating; R1004 part.
- Gigavac G17 pulse rating, size, auxiliary contacts; D-HR 5 V-coil code.
- Ohmite EY; DPCR ratings and lifecycle; a 1 kΩ pulse-rated drive resistor.
- MAX30009 range/package/idle behaviour; ADS1292R drive level and frequencies.
- Microcontroller I/O counts per package.
- Every IEC clause and limit; prices and stock.
- **Anything about real behaviour**: nothing is measured. v0.3's simulations use hand-built models from datasheet figures (no maker model could be obtained or redistributed); their limits are in each study's notes.
- v0.3 parts confirmed by a research agent on 27 Nov 2026 from makers' PDFs: OPA838 (SBOS867E), MMBFJ270 (MMBFJ270/D Rev 2), GP02-40 (Vishay 88635), MMSZ4687 (MMSZ4678T1/D Rev 13), SN74LVC1G74 (SCES794G), TLV3501 (SBOS321E), CRHV1206 1 GΩ (Vishay 68002), MAX17320 Rev 5 (PCKP 30 µA typical only). From listings or snippets only [UNVERIFIED]: HVCR2512 100 MΩ and 4.7/22 MΩ codes, KEMET C2220Y332JGGACAUTO, CDE 940C30P15K-F dimensions. Not checked: IXTT2N170D2 Fig 12 and pin-out; MMBFJ270 production status; OPA838 orderable code.

---

## §20. Sources

As version 0.1 (LT3751 mirror; Infineon BSC070N10LS5 page; Sanken UX-F5B page; SSDI SDA5000UF page; IXTH/IXTT10N100D2 copies; Microchip MSC080SMA330B4N; G2R120MT33J; UCC21750; Murata MGJ; Cynergy3 D-HR; Gigavac G17 extract; TT DPCR; ADS1292R; MAX30009; STM32U585; MCX A153; MAX17320; BQ25887; HVCR; MEDTEQ via research notes; Sharp memory LCD; the firmware sources), plus, 27 Nov 2026:

| Part / topic | Source | Access |
|---|---|---|
| Independent review | docs/reviews/2026-11-27-hardware-design-review.md (which read the SN6505B, SN74LVC1G123, MSC080SMA330B4N DS00005914A, UCC5350, TPS22918 and G17 documents) | read |
| LT3751 FB pin thresholds, bias current, VOUT comparator band | LT3751 rev D, Electrical Characteristics (mirror https://static.chipdip.ru/lib/439/DOC011439824.pdf) | read |
| 3.3 kV SiC MPS diode (D1301 class) | https://www.mouser.fr/genesic-3300v-5a-sic-schottky-diode | page |
| TPS25982 eFuse | https://www.ti.com/product/TPS25982 | not opened [BK] |
| BSS126 | https://www.infineon.com/ (BSS126 product page) | not opened [BK] |
| v0.3 simulations | `hardware/aed-main/sim/bridge/notes.md`, `sim/charger-storage/notes.md`, `sim/logic-relay/notes.md`, `sim/rev3/notes.md` | run 27 Nov 2026 |
| OPA838 | TI SBOS867E | read (agent) |
| MMBFJ270 | onsemi MMBFJ270/D Rev 2 (May 2022) | read (agent) |
| GP02-40 | Vishay doc 88635 Rev 09-Aug-2022 | read (agent) |
| MMSZ4687 | onsemi MMSZ4678T1/D Rev 13 (Aug 2021) | read (agent) |
| CRHV 1 GΩ | Vishay doc 68002 rev 18-Apr-17 | read (agent) |
| 940C film capacitors | Cornell Dubilier 940C catalogue (cde.com) | read (agent); size of 940C30P15K-F not read |
| IXTT2N170D2 | Littelfuse/IXYS DS100418B (02/12), mirror | read in CS |
| **v0.4 sources (read 4 Dec 2026 by a research helper)** | | |
| LT3751 refresh clock, DONE, FB to ground | LT3751 rev D (mirror https://static.chipdip.ru/lib/439/DOC011439824.pdf) p.12, p.16 | read |
| SN74LVC1T45 | TI SCES515N (Jun 2024) | read |
| TPS22917; TPS22918 reverse current | TI SLVSDW8B; SLVSD76C §9.2.2.2 | read |
| TPS25982 temperature range; TPS25984/TPS25985 | TI SLVSEI3D §6.3; SLVSGX1B; SLVSGG3A | read |
| TLV9031; LMV761; REF3425 | TI SNOSDA3H; SNOSA98I; SBAS804G | read |
| MGJ2D052005SC | Murata KDC_MGJ2_G01 (minimum load, light-load rise; envelopes not readable as numbers) | read |
| GC05MPS33J lifecycle; MSC090SDA330B2 | DigiKey listing (obsolete; LTB 31 May 2026 in listings); Microchip DS00004450A | listing; read |
| MSC080SMA330B4N lifecycle; G2R120MT33J, G2R50MT33K | listings (B4N in production, B4 obsolete; G2R120MT33J obsolete; G2R50MT33K conflicting) | listing only |
| GP02-40 | Vishay 88635 header "Not for New Designs" | read |
| 2N7002K | onsemi 2N7002K/D Rev 21 (IDSS at 125 °C; unit to confirm) | read |
| Stackpole HVCR | catalogue rev 9/22/2025 (10 MΩ and 100 MΩ listed; 22 MΩ not listed) | read |

---

## §F. Firmware requirements from hardware

Everything the firmware must do, or stop doing, for this circuit to work. Written for the parallel firmware change (D-59 points 1–5). "M" = main, "S" = supervisor.

**F-1 Consent signals.**
1. `PERMIT_CLK`, `TEST_PERMIT_CLK`: square waves **1–5 kHz (nominal 2 kHz), duty 30–70 %**; `HOLD_M_CLK`, `HOLD_S_CLK`: **1.5 kHz ± 10 %** (v0.3, item 4 below), produced by code that stops when the control loop stops (a GPIO toggled by the loop, or a timer in one-pulse mode re-armed by the loop); **no gap between edges longer than 1 ms**; **never** a free-running timer, PWM or DMA ring.
2. Watchdogs on both controllers, ≤ 50 ms.
3. A static level on any of these lines means "no consent".
4. **v0.3:** `HOLD_M_CLK` and `HOLD_S_CLK` run at **1.5 kHz ± 10 %** (not anywhere in 1–5 kHz: outside 1.35–1.65 kHz an aged sensor can chatter in the cold, R3 §2) and are **always stopped low**. Allow 25 ms for "not held" after stopping and 35 ms for "held" after starting from cold. The permit clocks keep the 1–5 kHz band.

**F-2 Power-up ordering.** `EN_5V0` at least 10 ms before any consent clock, `CHG_SESSION`, `RELAY_CMD`, `BTEST_CMD` or I²S activity. I²S lines low whenever `EN_5V0` is low.

**F-3 Charging.**
1. Raise `CHG_SESSION` ≥ 5 ms before `CHG_RUN` (eFuse soft start, VTRANS_GOOD delay).
2. **v0.4 (D-68, D-69): do not regulate.** `CHG_RUN` high until the selected `CHG_STOP_x_N` reads low, then low for the rest of the analysis; one final top-up when a shock is advised; none in the countdown (rev4-changes FW-3…FW-7). Do not toggle `CHG_SESSION` for regulation.
3. `CHG_FAULT_N` low → `CHG_RUN` low ≥ 1 ms, then high; count retries; give up and report after 3.
4. Lower `CHG_SESSION` when not charging.
5. **Firmware over-voltage limit 2,070 V** reading (v0.3; was 2,150 V recommended and 2,200 V in config.rs), both controllers; **v0.4.1: 2,030 V adult and 1,205 V child**, and the main's stop-miss check at 2,025 / 1,200 V (§V4.3).
6. Remember (v0.4.1) that the hardware stops are 1,955.8–1,990.9 V (adult) and 1,138.5–1,165.5 V (child), that the child delivery gate refuses permits above 1,235.0–1,267.6 V in the CHILD position, that the latching comparator acts at 2,065.8–2,140.0 V and that the primary trip is a last resort at 2,116–2,316 V.
7. **v0.3:** if the capacitor does not rise for ≥ 200 ms with `CHG_RUN` high, lower `CHG_SESSION` and `CHG_RUN` for ≥ 2 ms and restart; allow ≥ 15 ms after `CHG_SESSION` before expecting a rise (WP-E C7).
8. **v0.3 (D-67):** discard impedance (compression) samples while `CHG_RUN` is high and for 100 ms after; do not count these gaps towards `chest_channel_fail_ms`.

**F-4 The shock (D-59).** The ordering of §B13.1:
1. Checks (pads in range, at plan, countdown, not cancelled, temperature) are made **before** consent: M before `SHOCK_REQ`; S before starting `PERMIT_CLK`.
2. M (v0.3 timings, LR §1.1): `K_SUPPLY_EN` ≥ 200 ms earlier (at charge start) → `SHOCK_REQ` → wait `BRIDGE_ARMED_N` low (≤ 10 ms; **ignore lows shorter than 10 ms**) → wait **30 ms** → `RELAY_CMD` → wait until `K_REST_N` has read high continuously for **14 ms** (restart on any low sample; ≤ 40 ms total from `RELAY_CMD`, else abort) → `CMD_HA` → 100 µs → `CMD_LB` for phase 1 (from the plan) → `CMD_LB` low → 10 µs → `CMD_HA` low, `CMD_HB` high → `CMD_LA` at 0.5 ms after `CMD_LB` low, for phase 2 → `CMD_LA` low → 10 µs → `CMD_HB` low → `RELAY_CMD` low → withdraw `SHOCK_REQ`. All inside the 150 ms window.
3. **S, once the permit is running:** withdraw it only for cancel, heartbeat loss, a latched fault, over-temperature or over-voltage — **not** because its pad reading goes open or its voltage reading leaves the at-plan window. (Change to supervisor.rs.)
4. **M, in `Delivering`:** do not abort on pad or chest readings after `RELAY_CMD` (change to rescue.rs).
5. **Once `SEQ_ACT_*_N` is low**, both controllers treat consent checks as over: withdrawal has no effect, and the expected changes (pads open, voltage falling) are not faults. Until `SEQ_DONE_*_N`.
6. After `SEQ_DONE_*_N`: withdraw consent; consent must be absent **≥ 75 ms** before the next attempt (v0.3; hardware re-arm 51.2–60.3 ms plus detector drop-out ≤ 8.3 ms). Lower `K_SUPPLY_EN` on withdrawal or abort.
6a. **v0.3 (D-63):** phases never longer than **10.0 ms and 6.7 ms** (aed-waveform `phase1_max`, `phase2_max`; `max_total` 17.2 ms). The hardware caps (10.75–11.85 ms, 7.31–8.06 ms) end anything longer as a fault.
7. Status: **Delivered** = `SEQ_DONE` and `BR_FAULT_N` high and `I_SHOCK` shows both phases of the planned sign, size and length; **Refused** = `BRIDGE_ARMED_N` never low, or `SEQ_ACT` never low within the window; **Fault** = `BR_FAULT_N` low, or current wrong, or relay never transferred.
8. Model the same semantics in `interlock.rs`/`aed-sim` (`plant.rs` currently fires the whole shock instantly when `bridge_may_fire` is first true).

**F-5 Mode (D-60).** Compare `MODE_ADULT_N`/`MODE_CHILD_N` with `MODE_HW_RB_N` at switch-on and on every change; mismatch → record, "not ready"; in a rescue set the dose per D-60.

**F-6 Relay.** `K_REST_N` must read "at rest" at switch-on and before every analysis; otherwise fault (relay welded or coil driver shorted).

**F-7 Discharge paths and hold sensors.** In every self-test discharge release the holds one at a time, alternating which goes first: with only path A conducting τ ≈ 0.45 s and `HOLD_RB_B_N` high; with only path B the reverse; both together τ ≈ 0.225 s. Fit τ after every dump; τ ≥ 0.4 s on a both-paths dump = one path failed.

**F-8 Test permit (D-61)** — at switch-on before the first charge, and in the daily test:
1. S gives a test permit only if its own reading is < 50 V, M reports a test state, and for ≤ 150 ms.
2. **Blocking tests** (capacitor < 50 V, both holds on unless stated), each checking `BRIDGE_ARMED_N`: (a) test permit, no `SHOCK_REQ` → must stay high; (b) `SHOCK_REQ`, no permit → high; (c) `SHOCK_REQ` + test permit, M's hold released → high; (d) same, S's hold released → high; (e) `SHOCK_REQ` + test permit + both holds → low; (f) keep (e) for 200 ms → must go high (window expiry).
3. **Bridge test** (capacitor charged to 40–50 V, charger stopped): test permit + `SHOCK_REQ` → wait 30 ms after armed → `BTEST_CMD` → **7 ms** (v0.3; 2 ms was shorter than the test relay's operate time) → the sequence with short phases (e.g. 1 ms each): `I_SHOCK` must be zero during the `CMD_HA` lead; present in phase 1 and 2 with opposite signs; zero after each phase. `K_REST_N` must stay "at rest" throughout. Then the cap tests T-8 and T-9 of §B14.5 (v0.3); a second `CMD_LB` must be ignored.
4. **Test-relay weld check:** with the test relay commanded open, `CMD_HA` alone → `OUT_B_TAP` must stay near 0.
5. Record every result; any failure → "not ready"; a failure at switch-on → no shocks in this rescue (CPR guidance), per D-50.
6. **v0.3 (D-62):** the real-permit steps T-1 … T-7 of §B14.5, only while both controllers read the capacitor < 50 V; the supervisor grants the real permit for ≤ 150 ms per step and only on those conditions. After a real over-voltage trip, pulse `OVP_RST` only once both readings are < 50 V, record it, and stay "not ready" until a self-test passes.

**F-9 Cross-loading.** Calibrate each impedance channel with the other chip running its normal carrier; widen S's permit range by its calibration uncertainty.

**F-10 Logging and memory.** F-RAM written once per standby wake; I²C idle low with the main off — configure the MAX17320 so that does not shut its interface down [UNVERIFIED need].

**F-11 Proposed HAL additions** (for the firmware team to decide): `MainHardware::sequence_status()` (from `BRIDGE_ARMED_N`, `SEQ_ACT_M_N`, `SEQ_DONE_M_N`, `BR_FAULT_N`); `MainHardware::relay_at_rest()`; `MainHardware::mode_hw_ceiling()`; `MainHardware::hold_readback()`; `MainHardware::run_test_sequence(...)` or equivalent primitives; the charger split (`set_charger` implemented with `CHG_SESSION`/`CHG_RUN`); `SupervisorHardware::set_test_permit(bool)`; `SupervisorHardware::sequence_status()` (`SEQ_ACT_S_N`, `SEQ_DONE_S_N`); `SupervisorHardware::overvoltage_tripped()` (`OVP_TRIP`); v0.3: `MainHardware::set_coil_supply()` (`K_SUPPLY_EN`), `hold_readback()` over four sensors, `SupervisorHardware::reset_overvoltage()` (`OVP_RST`), `set_overvoltage_test()` (`OVP_TEST`).

**F-12 Simulator parameters — v0.4: all from `hardware/aed-main/system-figures.toml`, generated, never typed (FW-1, FW-2, §RC).** (v0.3 list, corrected:) Dump 2,250 Ω (4,500 Ω one path; +26 Ω with the 2N170D2), total standing load **2.63 MΩ in v0.4 (τ 188–286 s, figures issue 3); v0.3 as drawn 2.35 MΩ, not 2.80 MΩ**, relay transfer ≈ 16 ms + 14 ms wait, overall cap 25 ms (23.8–26.2), phase caps 11.37 / 7.73 ms (10.75–11.85 / 7.31–8.06), permit window 150 ms (131.8–161.5), re-arm 51.2–60.3 ms. The firmware constant table is in `hardware/aed-main/capture-notes/rev3-changes.md` (FW-1 … FW-20).

---

## §R. Response to review

Every Blocker and Major is fixed; none is rebutted outright. Where I checked the reviewer's claim myself, it says so.

| Finding | Verdict | How (one or two lines) |
|---|---|---|
| **R-1** Consent is continuous power; firmware withdraws it mid-shock | **Fixed** | D-59 sequencer: consent starts, SW5 `SEQ_HOLD` completes; defined turn-off order, rail-UV detector and 2 ms `BRIDGE_3V3` hold-up (§B13); firmware rules F-4 |
| **R-2** No freewheel path for L_S | **Fixed** (checked: an N-MOSFET's body diode conducts source→drain, i.e. output→`HV_BUS`; the reviewer is right) | D_FW across R_S + L_S (3.3 kV SiC MPS); snubber; every turn-off is low-side-first and uses D_FW (§B6.5) |
| **R-3** SN6505B soft-start | **Fixed** (I could not open the SN6505B datasheet; accepted the reviewer's reading — the replacement removes the dependency either way) | Gated push-pull from a free-running 400 kHz clock, no soft start; timing re-derived: on ≈ 20 µs, off ≈ 10 µs, gap margin ≥ 300 µs (§B6.3) |
| **R-4** Retriggerable window | **Fixed** (agreed: the '123 is the retriggerable monostable) | Latched RC cap started from a latch, cleared only by power-on reset; one phase 1 and one phase 2 per rail cycle; 150 ms latched permit window on 09 with a 50 ms absent-consent re-arm (§B8.2, §B13.3) |
| **R-5** CHARGE/supply race; inrush | **Fixed** (checked in the LT3751 text: UVLO trips the FAULT latch, CHARGE toggle resets it) | `VTRANS_EN` (session) and `CHARGE_EN` split; CHARGE only after VTRANS_GOOD + delay; eFuse soft start; regulation by CHARGE only (§B4.4) |
| **R-6** `HOLD_OK` fails to "held" | **Fixed** | "Held" = opto LED lit by the negative bias; open/unpowered = "not held"; AND with pull-ups that mean "not held" (§B5.4) |
| **R-7** FB regulates; tolerances | **Fixed** (checked: 1.12–1.20 / 1.19–1.25 / 1.29–1.38 V, 300 nA, comparator 0.955–1.005 V) | Adult FB grounded; FB is a child-only regulator (1,283–1,377 V); primary trip lowered to 2,111 V nominal with 0.1 % parts (2,033–2,189 V); full stack-up table (§B4.4) |
| **R-8** Mode pole B blocks adult shocks | **Fixed** per D-60 | Default = adult ceiling; `MODE_HW_RB_N` readback; firmware compare (§B4.4, F-5) |
| **R-9** Pump load, release, reference, clamps | **Fixed** | Real load 1.1 mA; 3-stage pump −7.35 V; 3.3 µF reservoir, 0.17 V ripple, 3.5 ms hold-up; 1 MΩ gate resistor; active release ≤ 10 ms; AC/opto-coupled to the stack source; two net ties; TVS on all eight gates; contradiction removed (§B5.4) |
| **R-10** OVP force level shift | **Fixed** | Opto per stack driven by `OVP_TRIP`; transistor across each stack's gate reservoir (§B5.4) |
| **R-11** Detector band, hold-up, margin | **Fixed** | 1–5 kHz band, ≥ 100 kHz rejected, hold-up ≥ 3 ms vs 1 ms firmware gap, collapse ≤ 8 ms; 150 ms hardware permit maximum (§B8.1) |
| **R-12** Relay coil supply, on-time | **Fixed** | 12 V boost from `VBAT_SYS`, economiser, ≥ 30 ms hold-up, 90 ms latched cap, fast release, start window ≤ 60 ms (§B7.2) |
| **R-13** Self-tests cannot run | **Fixed** per D-61 | Test-permit mode with hardware `LOWV_OK`, patient relay blocked, test load only (§B14); firmware F-8 |
| **R-14** Shorted low side cascade | **Fixed** | Daily/switch-on bridge test finds it; hardware idle-current latch (5 A) ends a sequence that starts before its low-side command (§B13.3, fault 18) |
| **R-15** Shorted rectifier | **Fixed** | Two diodes in series, each blocking the full voltage; HV fusible resistor (§B4.3) |
| **R-16** Charger fault darkens everything | **Fixed for charger faults** | eFuse current limit and latch-off ahead of the pack protector; protector thresholds above every branch; residual `VBAT_SYS` short listed (fault 40, owner question 9) |
| R-17 Cross-loading | Fixed | Idle drive high-Z; calibrate with the other chip running (§B3.4, F-9) |
| R-18 Net classes | Fixed | `RTN_PULSE` class for `HV_RTN`, `LS_SRC` (§B12, hierarchy.toml) |
| R-19 Charge time corners | Fixed (stated) | §B4.2; owner question 11 |
| R-20 VCC UVLO | Fixed | 4.8 V; `5V0_SYS` ≥ 4.9 V at 5.2 V pack |
| R-21 Domain crossings | Fixed | `LCD_BLANK` via AON inverter; I²S series resistors + rule; tap clamps to GND; MAX17320 note; EN_5V0 ordering (F-2); push-pull/opto held signals |
| R-22 Upper device margin | Fixed | Four devices per stack |
| R-23 PNP open | Fixed | 10 kΩ bleed backup; consequence and test coverage stated (fault 26) |
| R-24 INA240 full scale | Fixed | INA240 on `BRIDGE_5V` + 2:3 divider: 120 A at 3.2 V |
| R-25 SiC datasheet corrections | Adopted | §B6.2, §B6.3 |
| R-26 Coil size | Fixed | Re-derived (§B6.5) |
| R-27 Table errors | Fixed | §13 re-derived; bottom-leg doubling (§B9.1) |
| R-28 Front-end clamps, 1 kΩ DPCR | Fixed | TVS to analog ground below the rail plus rail shunt clamps; drive resistor by requirement (§B3) |
| R-29 Logging cadence | Fixed | 42 µW in the budget |
| R-30 Firmware OV limit | Adopted | 2,150 V recommended (F-3) |
| R-31 Inputs with no HAL purpose | Fixed | `SHOCK_REQ` dropped from S; `OVP_TRIP` kept with a proposed HAL method (F-11) |

---

## §V5. Revision 0.5: three rule-breaks of the third review, the maker data of 9 December 2026, and the firmware's open questions

**In plain language.** The third review (5 Dec 2026) found three places where the drawn circuit breaks the project's
own rules, and the firmware work left eight questions for the design authority. Revision 0.5 answers them **on
paper**; it was drawn on 9 Dec 2026 (merge 3804fc2; v0.5.1) (change order `hardware/aed-main/capture-notes/rev5-changes.md`, contract
issue 6, `system-figures.toml` issue 4, checking runs `hardware/aed-main/sim/rev5-da/`, **DA5**). Nothing is built or
measured; the simulations use hand-built models.

1. **The series resistor that takes the whole capacitor in one known fault is replaced** (as drawn: four 16-ohm; first ordered as three 12-ohm) by bulk-ceramic
   resistors side by side, each rated 400 J by its maker, where the drawn part was rated 80 J against up to about
   200 J. Nobody publishes how these parts fail at 2,000 V, so that stays a question for the maker.
2. **The main controller can now see three signals it could not see before**, so that two parts which could silently
   block every shock, and the low-voltage safety signal that guards the self-test, are checked at switch-on, daily
   and weekly.
3. **The second half of every shock no longer depends on an amplifier speed its maker does not publish.** Two
   existing resistors change value so that, after the first half, the circuit waits about 40–60 microseconds (instead
   of 11–18) before the second half's top switch may turn on and before both current detectors start watching. The
   shock itself is unchanged. A first design that added twelve parts was simulated and dropped: it made a double
   fault much worse (§V5.3).
4. **Smaller items:** a preload resistor changed (K-9); a comparator maker withdrew its power-up guarantee, and
   the drawn circuit was checked for it (no part change; two firmware waits); the low-voltage switch test now runs
   at about 31 V, which is what the sensors' errors allow; the relay-release rule is settled; the weekly
   over-voltage level test gains a step the firmware had already found necessary; and the figures the firmware was
   typing in by hand are now in the table, with sources.
5. **One new finding, fixed (K-28):** counting the time the supervisor needs to *act* on its own over-voltage limit
   (it can only release its discharge path, about 18 ms), its band reached into the latch's band. The supervisor now
   gets its own, slightly lower limits (2,025 V adult, 1,200 V child, on its reading), which put it 3.7 V and 0.8 V
   below the next protection.

### V5.1 R1301, the series resistor (K-1, review 3 T-4)

**Decision (provisional, D-73; v0.5.1 as drawn):** R_S is **four Ohmite 251AS 16 Ω ±5 % bulk-ceramic resistors in
parallel** (R1301, R1397, R1398, R1399; 4.0 Ω, 3.8–4.2 Ω). Revision 0.5 ordered three 12 Ω; WP-G's simulation of a
normal shock with one element open (finding P5-1) showed that loss to be larger than the design authority had
calculated, and the integrator had four 16 Ω drawn instead (WP-G R5.10). Each element is rated **400 J** for pulses
**shorter than 10 ms** and **2,500 V rated peak**, 190 A "presume energy approaching rated peak energy values",
3.0 g body; the 251AS range is 8–2,300 Ω with the same ratings [SPEC, Ohmite 100 & 200 Series rev 6/21-1, research §1,
WP-G]. The second candidate, one Ohmite AZ39GKE (3.9 Ω, 2,800 J, 2,500 V), is not chosen: its joule rating states no
pulse width (the 2005 sheet tests at 650 V DC) and it weighs 33 g [SPEC].

| Figure (as drawn, four × 16 Ω) | Value | Label |
|---|---|---|
| Hottest element in a full dump (case B), 2,200 V, 105 µF, clean short | **63.5 J** of 400 J, **128 A** of 190 A; 60.1 J / 124 A from the latch top 2,140 V | [SIM sim/rev5-wpg G3] |
| Same with **one element already open** | **85.5 J, 132 A** (80.9 J, 129 A from 2,140 V) | [SIM G3] |
| Highest voltage across the bank | 2,010 V (2,500 V rated) | [SIM G3] |
| Patient in the dump | 6–8 pJ with QLB off; 0.69–0.91 J if QLB also conducts (second fault) | [SIM G3] |
| Normal adult shock, against the old 3.9 Ω part | −0.4 % (25 Ω), −0.1 % (175 Ω); hottest element ≤ 7.4 J per shock (≤ 11.8 J with one open) | [SIM G6] |
| Mass | four bodies 12.0 g [SPEC typ]; 14–16 g with leads and coating; **+12 to +14.5 g** against the removed OY39GKE [EST] | WP-G R5.10 |
| R_S change | 3.9 → 4.0 Ω nominal (+2.6 %); TCR 0 to −0.08 %/°C (was −0.13 %/°C) | [SPEC] |

**One element opening** is a latent single fault (no self-test sees it): R_S becomes **5.33 Ω (5.07–5.60 Ω)** and,
with the firmware's fixed pulse lengths, the shock loses **5.1–5.8 % at 25 Ω and 1.1–1.2 % at 175 Ω** [SIM WP-G G6].
Added to the −7.4 % adult band bottom that is about **−13.2 %**, inside the ±15 % placeholder. **Correction of v0.5:**
v0.5 gave −6.3 % (three elements, 6.0 Ω) and said the slower discharge made the loss "a little smaller". That had the
sign wrong: with a longer time constant the fixed-length pulse ends with more charge left behind, so the loss is
larger; for three elements WP-G simulated −7.1 … −8.1 %, reaching the ±15 % edge, which is why four were drawn. The
in-shock ratio V/I moves by ≈ 5 % at 25 Ω, which the firmware cannot tell from the pads' own variation [BK]
(FW5-11 adds the case to the "does it shock" set).

**What stays unverified (a `Verify` item on all four, and owner question Q-64):** no maker publishes **how these
resistors fail** (open or arc), whether an **opened** element withstands 2.2 kV, a joule rating stated **at
1.8–2.2 kV**, or the peak current allowed below rated energy; the order code `251AS160JDS` is composed from the maker's
scheme and was not seen on a listing; the footprint is still to be made. Review 3 T-4's energy requirement is met with
margin; its "stated failure mode" requirement is **not met on paper**. The fast gate emptier on the top-switch
islands stays a study until Microchip publishes a turn-off rating (unchanged from v0.4).

### V5.2 Readbacks of the permit gates and of LOWV_OK (K-2, review 3 T-2)

**Decision (provisional, D-74):** three new inputs to the main controller, as planned in contract issue 5, with two
corrections found by reading the plan against the sheets (§R16 of the change order):

| Net | From → to | Drawn polarity | Driver / receiver thresholds | Pin |
|---|---|---|---|---|
| `CHILD_OK_RB_N` | 09 U944 1Y (open drain) → 04, R436 **47 kΩ** (v0.5.1; ordered 100 kΩ) to 3V3_MAIN | **low = `CHILD_OK` high (child gate passes)**; high = blocking, or readback dead, or 5V0_SYS off | U944 SN74LVC2G06 (inverting) on 5V0_SYS, input VIH 3.33–3.68 V from an LV1T32 on the same rail; STM32 VIL ≤ 0.3 VDD, VIH ≥ 0.7 VDD | U401 pin 59, PE8 |
| `DRY_OK_RB_N` | 09 U944 2Y → 04, R437 **47 kΩ** | **low = `DRY_OK` high (dry-run gate passes)** | as above | pin 63, PE10 |
| `LOWV_OK` (existing net, new reader) | 07 U703 (push-pull, 3V3_MAIN) → 04 through R438 100 kΩ series | **high = capacitor below 50.4–57.0 V** | same rail; R7 | pin 65, PE12 |

**As drawn (v0.5.1):** R436/R437 are **47 kΩ**, because the SN74LVC2G06 publishes no off-state leakage with its supply on, only Ioff ≤ ±10 µA at VCC = 0; with that bound 100 kΩ left the "blocking" level up to 0.16 V below the STM32's VIH (WP-B CALC-B1, WP-D SIM-D2); 47 kΩ gives +0.42 V and keeps the "passing" level ≤ 0.1 V (≤ 75 µA). For the same reason R984/R986 (the `CHILD_OK`/`DRY_OK` defaults on 09) are 47 kΩ: U943 + U944 input current is up to 2 × 5 µA [SPEC], not the ≤ 1 µA v0.5 assumed. The ten older 100 kΩ open-drain pull-ups on sheet 04 have the same gap (K-31). The plan's non-inverting '2G07 is replaced by the inverting '2G06: with the '2G07 a dead readback would read
"passing" and hide exactly the fault it is there to find; with the '2G06 it reads "blocking" and the switch-on check
sees it. Main controller pins **87 of 114** (PE8/PE10/PE12 were unused and have no bootloader role [BK]). The checks
are in §B14.6; review 3's "at switch-on, `DRY_OK` must read high" could not find U941 stuck low (with the capacitor
empty `LOWV_OK` alone holds `DRY_OK` high), so that check runs in the daily T-10 charge instead.

### V5.3 Phase 2 no longer depends on the INA240: both leg lockouts lengthened (K-3, review 3 T-3; K-29 form)

**Ordered (provisional D-75, integrator decision 9 Dec 2026):** no new part. The two existing leg-lockout resistors on
sheet 12, **R1254 and R1256, go from 10 kΩ thick film to 33.2 kΩ 0.1 % thin film** (Vishay TNPW060333K2BEEA); C1232 and
C1234 stay 1.5 nF C0G, now required at ±2 % (Murata GRM1885C1H152GA01D). `LA_OFF10`/`LB_OFF10` then release
**40.1–62.0 µs [CALC], 39.2–62.3 µs [SIM]** after a low-side enable falls, instead of 11–18 µs. Everything clocked by
them waits that long: the opposite high side's turn-on, the arming of **both** idle paths, P1D and DONE. The phase-2
high side therefore starts only once both idle paths are armed; both must read "no current" within **36 µs** (fast
path 0.7–2.2 µs simulated, slow ≤ 7.0 µs at a quarter of the INA240's typical slew).

**In plain language.** After the first half of the shock, the circuit now waits about 40–60 millionths of a second
(instead of 11–18) before it lets the second half's top switch turn on and before it starts checking for stray
current. That is long enough for the slower current sensor to settle even if it is four times slower than its maker's
typical figure, and the second half of the shock starts at the same moment as before, because the firmware already
waits half a millisecond between the halves.

**Consequences, calculated from the drawn sheet and simulated (DA5 SIM-DA1 cases A1–A4, D4, D5):**

| Item | Rev 0.4 as drawn | Rev 0.5 (K-29 form) |
|---|---|---|
| Lockout: G_LB off → G_HB on | 11.3–18.5 µs [SIM] | **39.3–62.4 µs [SIM]** (−20 °C 39.3, 27 °C 46.7, 70 °C 62.3) |
| Interphase gap G_LB off → G_LA on | 500 µs (firmware) | **500 µs, unchanged**; the hardware's minimum stays **364 µs** (set by `HA_OFF150`; lockout + `HB_ON50` = 139 µs) — new key `interphase_gap_min` |
| Phase-2 high side's lead before G_LA | ≥ 481 µs | ≥ 437 µs (`HB_ON50` needs 41–77 µs; K-5's slow top-switch turn-on, 15 V at 75 µs, still fits) |
| DONE after the phase-2 enable falls | 12.3–15.6 µs | **39.2–62.4 µs** (new key `done_after_phase2_end`); coil off and `SEQ_HOLD` off are timed from DONE (unchanged keys), so ≈ 25–48 µs later from the end of the pulse |
| Phase caps | phase 1 ends ≤ 10.0 ms + lockout before the 10.75 ms cap; phase 2 ≤ 6.7 ms + lockout before 7.31 ms | unchanged margins less ≤ 62 µs: 0.69 / 0.55 ms |
| `K_HOLD`, `START_OK` | use `IDLE_ANY` | unchanged |
| Delivered energy, energy bands | — | **unchanged**: pulse lengths come from the commands, the extra wait sits inside the existing 500 µs gap |
| Idle clear time keeping phase 2 | ≤ 9 µs (both paths; 12 µs passed, 15 µs lost phase 2, B1/B2) | **≤ 36 µs (both)**: both at 38 µs pass at −20 °C (A2) |
| Shorted low side at the phase-1 lead | fault latch 0.18 µs after current | unchanged (A4) |
| Double fault: fast path dead + QLA shorted in the gap (diagonal) | high side into the short 3.1 µs (D1) | **2.9 µs** (D4 27 °C, D5 70 °C); SIM-G1 energies of rev 0.4 apply: 50–65 mJ, 7–9 mJ extra to the patient |
| Double fault: fast path dead + QLB shorted in phase 1, QHB at the phase-2 lead (same side) | caught by the slow path | caught by the slow path as the carrier starts: **69.5 / 102.5 mJ** at 1,950 / 2,200 V, 263 / 340 °C pessimistic, 98 / 110 °C physical, patient < 0.1 mJ [SIM DA5 SIM-DA2 `tarm=0`, 80 A comparator included] |

Single faults (**corrected in v0.5.1 from WP-D's simulation of the drawn sheet, `sim/rev5-wpd`; v0.5's statements were
partly wrong**): R1256 open → `LB_OFF10` never releases after phase 1: no phase 2, the phase-1 cap ends the sequence as a
fault. R1254 open → both phases delivered, but DONE is never set and the phase-2 cap ends it as a fault (reported
after a full shock). R1256 shorted or C1234 open → lockout ≈ 0: the idle paths arm while the detectors still see
phase-1 current → fault latch at the end of phase 1, **phase 2 lost in every shock — not latent** (seen by every bridge
test). R1254 shorted or C1232 open → the same after phase 2: full shock, reported as a fault. C1232/C1234 shorted → the
lockout is **released**, not held, and D1206/D1207 clamp the low-side enable into the short at ≈ 1.4 V (model), an
undefined level for sheet 13's UCC5350 and an overload of the LVC gate (≈ 75 mA against ±50 mA); the phase cap ends the
sequence as a fault, so it is seen (K-34; topology unchanged since rev 0.3). None of these is latent. **Margin:** at
−20 °C phase 2 survives both detectors at 38 µs and is lost at 40 µs (lockout 39.0–39.9 µs, 1 µs step), so the 36 µs
requirement has only ≈ 3–4 µs of margin (K-35). **v0.5.2 (review 4 U-1): with the gates' maximum input leakage the lockout is 34.9–71.4 µs and the requirement is lowered to 33 µs; fix in the next revision (K-38, §V5.12). Also (N-3): the idle paths are blind for that time after each low side opens; a low side failing short at its own turn-off adds ≤ ≈ 0.6 J to the patient before the normal high-side turn-off ends it.** WP-D's lockout band as drawn (1 µs step): 39.0–39.9 / 47.5–47.9 /
61.1–61.6 µs at −20 / 27 / 70 °C; both double faults ended 2.90–2.92 µs after the high side starts, at all corners.

**The withdrawn scoped design (kept as the reason).** The revision's scope first named a separate arming delay for the
slow path only (twelve new parts: U1280–U1282, R6240–R6243, C6204–C6207, D1219; fast path kept at 11–18 µs). It was
simulated in full (DA5 SIM-DA1, cases N, K, P, S, D2, D3; `out/summary.txt`): phase 2 was independent of the INA240
(slow path armed 37.5–61.3 µs, 35 µs clear time passed at −20 °C), but the phase-2 high side still started at 11–18 µs,
before the slow path was armed, so with the fast path dead:

| Double fault, withdrawn design | Result [SIM DA5] |
|---|---|
| Diagonal (QLA shorted in the gap), 25 Ω | high side into the short 33–41 µs; **263–658 mJ** in it (379–597 °C pessimistic / 146–217 °C physical: destroyed at 2,200 V); **1.6–6.1 J extra to the patient** |
| Same, 175 Ω | 19–25 mJ; 1.0–1.3 J extra to the patient |
| Same side (QLB shorted in phase 1) | only the 80 A comparator acts; the model's high side cannot turn 185–198 A off: destroyed, capacitor dumps into R_S |

The lockout form gives the same independence from the INA240 without those costs and without new parts; the
integrator adopted it on 9 December 2026 (K-29, D-75).

### V5.3a The lockout form, simulated

Same bench and corners as §V5.3 (DA5 SIM-DA1 cases A1–A4, D4, D5), sheet 12 as drawn except R1254 and R1256 at
33.2 kΩ:

| Case | Result [SIM] |
|---|---|
| Lockout and arming of both idle paths after each phase | **39.2 µs** (−20 °C), 45–47 µs (27 °C), **59.6–62.3 µs** (70 °C); the phase-2 high side turns on 0.1 µs after it |
| Both detectors at 38 µs clear time, −20 °C | both phases delivered |
| Normal shock, nominal and 70 °C | both phases; `DONE` 25–48 µs later than as drawn (73.239–73.262 ms against 73.214 ms) |
| Shorted low side at the phase-1 lead | fault latch 0.18 µs after current (unchanged) |
| Double fault: fast path dead + QLA short in the gap | high side on into the short for **2.9 µs** (27 °C and 70 °C), as rev 0.4 (3.1 µs), against 33–41 µs with the withdrawn design; SIM-G1's rev 0.4 energies then apply (50–102 mJ) |

The same-side double fault at the phase-2 lead is the G1 netlist with the slow path armed as the carrier starts
(`tarm = 0`, 80 A comparator included): 69.5 / 102.5 mJ, the rev 0.4 result (DA5 SIM-DA2; WP-G re-runs it on the
drawn sheet 13). The whole-sheet model runs ≈ 5 % earlier than the RC formula (as for the drawn `LB_OFF10`), and its −20 °C
corner used the thick-film resistor tolerance (pessimistic for the ordered thin film).

### V5.4 R1327 (K-9)

R1327 1.2 kΩ → **1.0 kΩ**: the −5 V preload becomes 5.0 mA nominal, **4.75 mA** at −4 % rail and +1 % resistor,
above the MGJ2's 10 % minimum load (4.0 mA) without counting the drivers (was 3.96 mA). Dissipation 25 mW nominal,
39 mW if the rail ran away to 1.25 × (0603, 100 mW) [CALC DA5].

### V5.5 TLV9031: the maker withdrew its power-up guarantee (research §6)

TI's data sheet rev H (Nov 2025) deleted the power-on-reset feature, so no TLV9031 output is defined while its
supply rises. Every TLV9031 on the sheets (grep of `specs/`):

| Part | Sheet, rail | What an undefined power-up output could do | Why it does not matter as drawn | Fix |
|---|---|---|---|---|
| U803 `OVP_TRIP` (latch) | 08, 3V3_SUP | power up tripped (safe: both paths forced on, no charge) or clear | if the capacitor is above the trip, the latch trips as soon as `OVP_REF` (9 kΩ × 100 nF) settles; tripped at power-up is cleared by the firmware ≥ 10 ms later (D-72) | none (already in the sheet note and in the table, `ovp_first_reset_delay`) |
| U805 `CHILD_V_OK` | 08, 3V3_SUP | read "OK" (below the child ceiling) with the capacitor above it, in the CHILD position | **v0.5.1 [SIM WP-C SIM-C5]:** the window after 3V3_SUP is up is **≤ 6.0 ms at 1,300 V, ≤ 2.0 ms at 2,140 V and up to 10.4 ms with the capacitor within 2 V of the unit's own ceiling** (`timing.powerup.child_v_ok_powerup_window`): the tap filter R801/C801 recovers from the unpowered OPA388 input clamp before R820/C814 can follow (v0.5 counted only R820/C814: 3.3 / 0.9 ms). A start needs SW2a closed for ≥ 32.6 ms in a row, so this is still harmless; near the ceiling the extra energy is < 1 % | firmware FW5-3: no permit, test permit or `OVP_RST` edge until ≥ 10 ms after 3V3_SUP is up; the cross-check of `CHILD_V_OK` against the supervisor's own reading **≥ 15 ms** after 3V3_SUP is up |
| U1008 adult stop `SA_OK`, U1009 child stop `SC_OK` | 10, 5V0_SYS | read "below the stop" while the capacitor is above it | **v0.5.1 [SIM WP-E SIM-E5]: the LT3751 was never enabled above the stop** (1 / 2.35 / 20 ms ramps, 0–2,000 V). What protects it: with 5V0_SYS off `CHG_VS` sits at the unpowered test ratio (Vcap / 140.5), so the comparators read "at the stop" from the moment they are valid; below 1.65 V the LT3751 is in its VCC lockout (4.66–4.94 V); `CHARGE_EN` needs `HOLD_OK`. v0.5's "≥ 1 ms VTRANS-good delay" is **not** a power-up barrier on a slow ramp (it ends at ≈ 0.8 V of 5V0_SYS; K-33) and VREF_C's start-up is not needed. The stop readbacks read "not stopped" for 0.91 ms (drawn 2.35 ms soft start; 6.73 ms on a 20 ms ramp). **New: with 5V0_SYS off and the capacitor above ≈ 843 V, `CHG_VS` exceeds the TLV9031's 6 V absolute maximum (14.2 V at 2,000 V, ≤ 55 µA) until the paths empty the capacitor (K-32)** | firmware FW5-3: no `CHG_RUN` until ≥ 10 ms after **5V0_SYS is good** (not after `EN_5V0`); the stop readbacks checked against the main's reading before each charge |

Other comparator families on the sheets (TLV7031, TLV3012, LMV761, TLV3501) were not re-checked for the same kind of
data-sheet change in this round (open item K-30).

### V5.6 The low-voltage bridge test (K-24)

The switch and current checks with real current (FW-14, T-8, T-12) cannot run at 40–50 V as v0.4 said: with the main
reading low and the supervisor high by their allowed errors, 45 V on the main's reading can be 52.5 V true, which the
supervisor's 50 V test-permit limit refuses and `LOWV_OK` (lowest trip 50.4 V) may already block. **Decided
(provisional, with D-77): the test runs at 31 V on the main's reading (accepted 18–34 V; **v0.5.2: floor 24 V reading, 16.8–39 V true**, U-5), which is 18–39 V true
[CALC, firmware F-2], with a "current present" threshold of 50 mA.** Into the 200 Ω test load (168–232 Ω [EST]) that
is 76–225 mA (`I_SHOCK` 1.8–5.4 mV, ≈ 9–27 counts) and 16–76 mJ in the capacitor; the 50 mA threshold is 0.22–0.66 of
the test current [CALC DA5]. It works only if `I_SHOCK`'s offset plus noise at these currents stays ≤ 20 mA
(1 mA = 24 µV): a requirement now in the table (`i_shock_offset_noise_low`), not yet shown from the INA240 and ADC
data sheets nor measured. The charger overshoots a low-voltage stop by up to 2 ms × 4,840 V/s + 0.65 V ≈ 10 V **after the decision, plus ≈ 22 V for the reading's 4.5 ms lag: peak ≤ 70.5 V true (v0.5.2, U-4)**
(bound; ≈ 5 V estimated), which is why the firmware bleeds back through its own path. §B14.3, §B14.4 and §B14.5 are
corrected.

### V5.7 The relay-release rule (K-25)

Two figures did not meet: the firmware's rule P-7 releases `RELAY_CMD` when `I_SHOCK` is below 1 A, but the
hardware keeps the coil on after the end only while an idle detector sees current (fast path 2.54–3.87 A), so a
leftover current between those, which needs **two failed switches**, opens the relay under it. And in the firmware's
plant the coil hold ended when the sequence hold dropped the rail (≈ 15 ms after the end), not at the 84–96 ms coil
cap the design text cited.

**Decided (provisional, D-76):**
1. **The hardware threshold is the rule.** Below the fast idle threshold the hardware releases the coil 1 ms after
   the end whatever the firmware does; the firmware cannot hold it. The relay's "abnormal break" requirement
   (`docs/requirements/patient-relay.md` §1, "up to 3 A") is to be raised to **4 A** to cover the threshold's top
   (3.87 A); with the fast path also dead (a third fault) up to ≈ 5.5 A (slow path) is not covered. Recorded for
   WP-H / the relay requirement (no sheet change).
2. **The bound meant is the sequence hold**: after a shock both controllers withdraw consent, `SEQ_HOLD` falls
   13.5–16.2 ms after `DONE` (`seq_hold_off_after_done`), the bridge rail goes and the coil with it. The coil cap
   (83.7–96.4 ms after the first `K_EN`) is only the backstop while a consent stays. Holding the relay shut longer
   would not protect the patient: a current that does not stop keeps flowing through them.
3. **The firmware (FW5-7):** lower `RELAY_CMD` at the earlier of done + 2 ms with `I_SHOCK` < 1 A and done + 16.2 ms;
   never hold a consent to extend the coil; if `I_SHOCK` ≥ 1 A at done + 2 ms, record "current after the end",
   release both discharge holds, no further shock, not ready.

### V5.8 The weekly over-voltage level test and the firmware's choices C-1…C-8 (K-26)

T-6 in §B14.5 now holds `OVP_RST` high from the re-hold through the trip (the firmware's C-3): on a healthy unit the
reset coupling turns that into one short edge long before the trip; with the coupling capacitor shorted the latch
is held clear and the test fails "did not trip". **Timing rule added:** `OVP_TEST` and `CHG_RUN` rise ≥ 20 ms after
`OVP_RST` rose (the coupling's 8–14 ms decay must be over), and `OVP_RST` falls only after `OVP_TEST` has fallen.

| Choice | Decision | Reason |
|---|---|---|
| C-1 who drives and judges the weekly level test | **Confirmed.** The main also reads `CHILD_OK_RB_N` in it (RB-5) | each controller judges only its own readings; S-6/FW-11 independence kept |
| C-2 link messages (`LevelWatch`, `OvpLevel`, `TestPermitInject`; lowered on link loss) | **Confirmed**; add the RB-4 `DRY_RUN` pulse request (FW5-5) | firmware matter; the hardware needs only "everything low on link loss" |
| C-3 `OVP_RST` high through the T-6 trip | **Confirmed**, with the 20 ms rule above | finds a shorted reset coupling, which T-6 as written could not |
| C-4 the main's reading ends the T-6 release | **Confirmed.** After re-holding at ≈ 1,450 V the capacitor settles near 1,400 V; the supervisor's own reading is then ≤ 1,442 V at the worst corner, below its arming limit (window bottom − 30 V = 1,456 V) [CALC] | the main owns its own path's release |
| C-5 bridge-test voltage 31 V, 50 mA | **Confirmed** (§V5.6), now from the table | — |
| C-6 weekly order: self-test at 400 V → T-10 → level test | **Confirmed.** Each path's discharge is still timed daily at 400 V: the decay time to a fraction of the start is the same RC at any voltage, so it checks the same resistance; voltage-dependent stack faults were never seen by timing at either level | — |
| C-7 T-12 timing (8 ms phase 1, 60 ms lead, 10 ms and 3 ms windows) | **Confirmed.** With D-75 both idle paths are armed in the lead (no low side for ms before it), so `BTI_IS` still trips | — |
| C-8 after an abort, a latch left tripped is a real trip until a self-test passes | **Confirmed** | the conservative reading; D-72 covers only the switch-on clearing |

### V5.9 Figures added to the table (K-27, K-21) — `system-figures.toml` issue 4

| Figure | Value | Label / source |
|---|---|---|
| Main actuation latency (reading → charger stopped) | ≤ 2.0 ms; added to the stop-miss and main over-voltage bands: adult stop-miss top 2,054.7 → **2,055.3 V**, child 1,222.5 → **1,223.5 V** | decision (firmware loop 1 ms + gates and last cycle ≤ 1 ms) [CALC bands5.py, 0 mismatches] |
| Supervisor actuation latency | ≤ 18 ms (it can only release its hold: 1 ms + "not held" ≤ 17 ms [SIM rev4-wpf]); with the shared limits the supervisor's top would be 2,067.2 / 1,239.3 V, so it gets its own limits 2,025 / 1,200 V reading: tops **2,062.1 / 1,234.2 V** (K-28) | [CALC + SIM] |
| Injection-node comparator thresholds | OC_SNS 148–172 mV; IDF_IN 5.08–7.74 mV above the pedestal; IDLE_SNS 108–132 mV | [SIM rev4-wpg G4a] |
| Sequence hold off after `DONE` | 13.5 / 14.9 / 16.2 ms | [SIM R4D N1; T-5 window] |
| `I_SHOCK` offset + noise at 0–200 mA | ≤ 20 mA equivalent | requirement, not established |
| Current-present threshold | 50 mA | firmware decision, confirmed |
| Charger rate at low voltage | ≈ 2,100 V/s at 30 V [EST], ≤ 4,840 V/s [CALC bound]; last-cycle overshoot ≤ 0.65 V | — |
| Test-load tolerance | 168–232 Ω (±10 % code, TCR as the OY39) | [EST] |
| ADS1220 rate and lag (K-21) | ≥ 1,000 SPS continuous (firmware requirement); lag ≤ 4.5 ms = 1.5 ms tap + 3 conversion periods, inside the 5 ms requirement | [CALC; ADS1220 data-rate table not re-opened: UNVERIFIED] |
| Bridge-test voltage, R_S bank, leg lockout 39.2–62.3 µs, DONE after phase 2 39.2–62.4 µs, interphase gap minimum 364 µs, idle clear ≤ 36 µs (both paths), supervisor's own limits | as §V5.1, §V5.3, §V5.6, K-28 below | — |

**K-28 (new finding, resolved here, D-77).** With the supervisor's 18 ms of action counted, its over-voltage limit at
the shared 2,030 V / 1,205 V reading acted **after** the latch's lowest trip (by 1.4 V) and the child gate's lowest point
(by 4.3 V). **The supervisor now has its own limits, 2,025 V (adult) and 1,200 V (child) reading** (new keys
`windows.*.overvoltage_limit_reading_supervisor`): true tops 2,062.1 V and 1,234.2 V, **3.7 V and 0.8 V** under the next
protection; 6.2 V and 14.8 V above the highest normal reading. The main keeps 2,030 / 1,205 V (tops 2,060.3 / 1,228.5 V).
`limits.firmware_ov_adult` is now 1,998.0–2,062.1 V, child 1,181.2–1,234.2 V [CALC bands5.py, 0 mismatches]. The child
margin (0.8 V) is thin; it rests on the 477 V/s top charge rate and the 13.5 ms + 18 ms supervisor delays (FW5-12).

### V5.10 Small items (K-20)

- **MSC090SDA330B2 (N-4):** pinout **confirmed** from Microchip DS00004450C (rev C, Jan 2025): pin 1 and the back are
  the cathode, pin 2 the anode; the drawing (1 = K, 2 = A, tab = K) matches. Reverse leakage ≤ 95 µA at 3,300 V
  (the sheet said ≤ 200 µA); new data-sheet address; 6.2 g. Change order WP-G G5-6.
- **GP02-40 (J-10):** the six gate-steering diodes on sheet 11 move to the **Yangjie R4000** (4 kV, ≤ 50 µA at
  100 °C at rated voltage; drawn in its own DO-15 outline at the same 12.7 mm pitch, WP-F W5-1; static sharing unchanged, worst 1,278 V on a 1,700 V device [SIM]), the first replacement found with a published hot leakage (WP-F F5-1;
  its column is headed "VALUE", not "max": `Verify`).
- **TPS22917:** confirmed **Active / Production** (TI); its discharge resistance is 150 Ω typical only (unchanged
  `Verify`).

### V5.11 What stays open after revision 0.5

K-1's failure mode (Q-64); K-30; and, after the redraw, K-31…K-37 (`capture-notes/03-rev5-integration.md`)
(other comparators' power-up statements); `i_shock_offset_noise_low` and `main_reading_noise_allowed` (to be shown,
then measured); the ADS1220 latency table; and everything in `capture-notes/02-rev4-integration.md` not listed in
this section (K-4…K-8, K-10…K-23 unchanged). The firmware items FW5-1…FW5-12 were done in firmware batches 1–3 (v0.5.2).

### V5.12 The fourth review's corrections (v0.5.2, 9 December 2026)

The fourth review (`docs/reviews/2026-12-09-hardware-design-review-4.md`, ready with conditions, 0 blockers, 0 majors,
7 minors U-1…U-7, notes N-1…N-5) found no circuit error that needs a change now; its conditions are figures and
statements. Each is answered here; new open items are K-38…K-48 (`capture-notes/03-rev5-integration.md`).
`system-figures.toml` issue 6; contract issue 8.

| No. | Finding | Resolution |
|---|---|---|
| U-1 | The leg-lockout band left out the SN74LVC1G14 inputs' maximum leakage (±5 µA into 33.2 kΩ): **34.9–71.4 µs** [CALC-R4, SIM-R4], below the 36 µs idle-clear requirement | Table restated: `leg_lockout` 34.9 / 47.7 / 71.4 µs, `done_after_phase2_end` 34.9–71.6 µs, **`idle_clear_requirement` 33 µs** (still ≈ 4.7 × the slowest simulated detector, 7.0 µs). K-35 restated: with maximum leakage the old 36 µs margin was ≈ −1 to −2 µs. **Next revision (K-38):** keep the time constant, cut the resistor: R1254/R1256 **10.5 kΩ 0.1 % thin film**, C1232/C1234 **4.7 nF C0G ±2 %** → 38.0–64.2 µs with ±5 µA [CALC-R4; DA check ≈ 38.8–63.4 µs], which restores a 36 µs requirement with ≈ 2 µs margin; the larger capacitor raises the charging current through D1206/D1207 at each phase start (ns) and K-34's short-circuit case (size its proposed series resistor for it). Firmware follow-up: the plant takes the new band from the table; `aed-sim/tests/rev5_batch2.rs` asserts `leg_lockout` min = 39.0 µs and must be updated |
| U-2 | T-10 does **not** find one shorted charger-string element at the high reading corner (test stop 326.6 V true, reads 336.8 V, inside the window); that fault moves the adult stop to ≈ 1,833 V and the child stop to ≈ 1,070 V, so **every shock is refused** until the weekly full charge finds it (≤ 7 days); seen at a rescue as "fault, give CPR", never a wrong shock | §B14.5 T-10 and the K-16 latent list corrected ("found weekly, not daily, at the high reading corner"); firmware R5-F7 recorded as **K-39**. Daily detection would need T-10 judged on **both** controllers' readings, each against its own widened window (the two chains' errors are independent); left open until K-21's noise figures exist |
| U-3 | The weekly level test (T-6, T-11, RB-5, adult window) needs the switch in ADULT; the CHILD case is unspecified | **Owner question Q-65** (K-40). Recommendation: a unit found in CHILD at its weekly slot defers the weekly test (not a fault), stays ready on its daily tests, and says "set the switch to adult for the weekly check"; after 14 days of deferral it reports "service needed". **Decided by owner 9 Dec 2026 (D-79); firmware done (REV5_NOTES §R5-5).** |
| U-4 | The bridge-test charge peaks above the 31 V target because the reading lags: ≈ 63 V true in the firmware's plant [SIM], ≤ **70.5 V** bound [CALC-R4]; §B14.4's "below 60 V" and §V5.6's 10 V bound were wrong | New key `bridge_test_charge_peak` 70.5 V. **Harmless as drawn**: no test permit is given before the bleed-back to ≤ 28 V reading (≤ 39 V true), and `TEST_MODE` needs `LOWV_OK`, which is low above 50.4–57.0 V; RB-2 judges "charged" only at ≥ 68 V reading. §B14.4 and §V5.6 corrected. Firmware option (K-41, not required): stop the low-voltage charge at 31 V − rate × lag |
| U-5 | The bridge-test floor: table 18 V, firmware 24 V; 24 V is not guaranteed with 3 V of reading noise on one sample (38.5 mA < 50 mA); `internal_resistance` predates the R_S bank | `bridge_test_reading` min **24 V**, `bridge_test_true` 16.8–39 V; new requirement `main_reading_noise_charger_off` ≤ 0.2 V (what the single-sample floor relies on; not established); `internal_resistance` 4.4 / 5.0 / 5.2 Ω (bank + path, 5.7–6.6 Ω with one element open). If the charger-off noise exceeds 0.2 V the firmware must average its judging samples (K-42). The consequence of noise is a false "not ready", never a hidden fault. D-77's wording corrected |
| U-6 | Stale statements after the redraw and firmware batches 1–3 | Corrected in this document, the contract (issue 8: header figures issue, the issue-6 R_S row marked superseded) and `03-rev5-integration.md` (FW5-1…FW5-12 **done** in firmware batches 1–3). **Sheet-note text to correct at the next redraw (not edited here: specs are drawn by the packages):** `specs/09_interlock.toml` group `sw2a_gate` note and the U944 description ("pull-ups R436/R437 100 k" → 47 kΩ); `specs/13_hv_bridge.toml` idle-path note ("after both low sides have been off for 9 us" → 34.9–71.4 µs with leakage); `capture-notes/WP-E.md` failure table ("one string element shorted … found by T-10" → weekly at the high corner); `firmware/REV5_NOTES.md` §R5-1 item 5 (three 12 Ω, 6.3 %: historical) |
| U-7 | The supervisor's own limits left 3.7 / 0.8 V to the next protection with no allowance for its reading noise; with 3 V of noise the child top was 2.2 V inside the child gate's band | New requirement `supervisor_reading_noise_allowed` 3 V, counted in the bands; **supervisor's own limits 2,024 V adult / 1,197 V child reading** (provisional, D-77): tops 2,064.1 V (1.7 V under the latch) and 1,234.2 V (0.8 V under the child gate) with the noise [CALC bands5.py, 0 mismatches]; both stay at or above the at-plan window tops (2,023 / 1,197 V). The child margin stays thin (K-43) |
| N-1 | (a) R436 or R437 open leaves the readback floating; (b) PE8/PE10/PE12 sit next to the TIM1 command pins 60/64/66 | (a) **firmware follow-up (K-44):** enable the STM32's internal pull-up on PE8 and PE10 (≈ 40 kΩ [BK]) in parallel with the 47 kΩ, so an open resistor still reads "blocking"; check the "passing" level with both (≤ 150 µA: VOL row of 100 µA exceeded — WP-B to confirm, or use the internal pull-up only as a detector of the open resistor). (b) the three adjacent-pin shorts are all found (daily bridge test or RB-1); layout note: keep these traces apart from the command traces |
| N-2 | The R_S figures check out; a single **shorted** element shorts the whole bank | Added to §B14.5's hidden list ("one of four R_S elements shorted: R_S → 0, latent; bulk ceramic rarely fails short [BK]") (K-45) |
| N-3 | The idle paths are now blind for 35–71 µs after each low side opens (was 11–18 µs) | Stated in §V5.3: a low side failing short at its own turn-off with the diagonal high side on is now ended by the normal high-side turn-off (≈ 30 µs) or, with a frozen main, at the lockout's end; extra patient energy **≤ ≈ 0.6 J** at 25 Ω, 0.3 J at 175 Ω [CALC-R4] (K-46) |
| N-4 | The firmware infers "5V0_SYS good" from the first "passing" `DRY_OK_RB_N`, which U944 can give from ≈ 1.65 V of supply | Contract issue 8 relaxes FW5-3's wording to what the firmware can see: `CHG_RUN` no earlier than 10 ms after `DRY_OK_RB_N` first reads "passing", harmless as drawn by SIM-E5 (LT3751 VCC lockout, unpowered test ratio). A 5V0_SYS power-good input to the main is proposed for the next revision (K-47) |
| N-5 | `supervisor.rs` types `OVP_FIRST_RESET_AFTER_MS = 10` by hand (= `ovp_first_reset_delay`); `OVP_TEST_AFTER_RESET_MS` 20 ms and `DRY_RUN_PULSE_MAX_MS` 50 ms typed because the table lacked them | Table keys added: `ovp_test_after_reset` (20 ms), `dry_run_pulse_max` (50 ms), `ovp_rst_coupling_decay` (7.9–14 ms); firmware follow-up (K-48): read all three and `ovp_first_reset_delay` from `aed_types::figures` |

**Firmware figure requests R5-5…R5-12:** R5-5 → N-4 above; R5-6 → `dry_run_pulse_max`; R5-7 → `rail_5v0_ramp`
(2.35 ms, calculated from the drawn soft start); R5-8 (`LOWV_OK` response time) → open (K-48: LMV761 propagation and
R438 × pin capacitance are microseconds [BK], but sheet 07's input filter was not re-read); R5-9 → floor 24 V; R5-10 →
`bridge_test_charge_peak`; R5-11 → `ovp_rst_coupling_decay`, `ovp_test_after_reset`; R5-12 → `internal_resistance`
max. Earlier requests still open: R5-2 (`rate_low_voltage` min) and R5-4 (the supervisor's reading-settle time at power-up).

**Firmware findings R5-F12…R5-F16:** F12 → U-4; F13 (charger running after `CHG_RUN` falls, fixed in firmware) →
agreed; F14 → U-5; F15 (relay opens under 1–2.5 A before the firmware's report) → consistent with D-76; F16 (plant now
models the lockout) → re-run with issue 6's band (K-38 follow-up).

## §V3. Revision 0.3: every integration issue and simulation finding, and its resolution

**In plain language.** Drawing the circuit raised 25 issues; simulating it produced about forty findings, several of which overturned earlier hand calculations. This section lists each one and says what happened to it: **fixed** (with where), **fixed but needing a second simulation or a maker's figure**, or **open** (with what would settle it). Where a simulation and an earlier hand analysis disagree, the reasoning is checked and the choice explained, not simply the newer number taken. Change order for capture: `hardware/aed-main/capture-notes/rev3-changes.md`; nets: `hardware/aed-main/contract.md` issue 3.

### V3.1 Integration issues (capture-notes/00-integration.md)

| No. | Issue | Resolution | Status | Where |
|---|---|---|---|---|
| I-1 | Charger not connected to the cell mid-point | New net `VBAT_MID` 01 → 02; one balancer only | Fixed | §B1.1; WP-A A-1 |
| I-2 | One over-voltage limit cannot fit the window | Layers re-placed: firmware 2,070 V reading; comparator 2,107 V latching; primary trip a last resort (RBG 876 Ω) relying on a capacitor surge rating (D-65) | Fixed (sim-checked bands) | §B4.4 |
| I-3 | Four transistors not enough with one shorted; fix "five" | **Five does not help** (CS): 1,700 V devices + gate steering + per-device 10 MΩ / 3.3 nF: ≤ 1,174 V | Fixed; steering-diode leakage to re-simulate (S-8) | §B5.4; WP-F F-1…F-6 |
| I-4 | Shorted reference diode reads "held"; fix "two zeners" | **Two zeners do not fit** (CS): two complete sensors per stack on separate lines, read back separately | Fixed | §B5.4; WP-D D-3…D-5, WP-F F-10 |
| I-5 | Off-board capacitor has no drain of its own | 10 MΩ internal bleed required of the maker (D-65) | Fixed (requirement) | §B5.1; requirements/storage-capacitor.md |
| I-6 | Patient relay does not exist as a catalogue part | Made to order (D-64); requirements sheet; placeholder symbol | Open (maker) | §B7.2; requirements/patient-relay.md |
| I-7 | Faults hidden until the first real shock | Real-permit self-test steps T-1…T-7 (D-62) | Fixed (provisional decision) | §B14.5 |
| I-8 | Shorted low side overheats the high side; turn-off current above rating | Immediate high-side kill, fast 3 A idle path, carrier-loss detector, 80 A trip, local film capacitor | Fixed in simulation (11–13 mJ); re-run with real detector circuit (S-1, S-2); switch ratings unpublished (O-1) | §B6.3, §B6.5, §B6.6 |
| I-9 | Firmware waits equal hardware minimums | 14 / 75 / 7 / 30 ms waits; detector bleeds 64.9 kΩ; BTOK on a comparator; bounce filter | Fixed | §B8.1, §B13.3, §F |
| I-10 | Battery-wiring short leaves the device dark; loads block recovery | Rule: no load below 1 MΩ (D-66); alarm cell not added | Rule fixed; dark device **open (Q-52)**; ADI minimum current open (O-5) | §B1.1 |
| I-11 | Charge time 7.4–8.0 s at corners | Simulated ≤ 5.3 s before transformer losses; transformer requirement ≥ 90 % efficient | Fixed if the transformer meets it (O-6) | §B4.2, §B4.5 |
| I-12 | Speaker ≈ 79 dB against 85 dB; alarm probably too quiet | No change | **Open (Q-55)** | — |
| I-13 | 25 ms cap limits length, not energy (≈ 179 J) | Per-phase caps (D-63): ≤ 171 J at 1,950 V [SIM]; energy limiter not adopted | Fixed as far as caps can; **Q-57 open** | §B13.3, §B13.6 |
| I-14 | Compression sensing noise margin | Own sense resistors: 4.6–6.2 mΩ [SIM]; blank while charging (D-67) | Fixed; **Q-58 open** | §B3.4 |
| I-15 | Relay transfer 30–35 ms; supply 8 A | Pre-charged reservoir via `K_SUPPLY_EN`: 2.5–2.6 A, 15.9 ms [SIM] | Fixed; real relay data needed (O-13) | §B7.2 |
| I-16 | Main chain drift ≤ 0.6 % unpublished | Confirmed 0.59 % [SIM]; thin-film string recommended | **Open (owner question 4, §17)** | §B9.1 |
| I-17 | Hold/release marginal at −20 °C | Pilot MMBFJ270, 470 Ω pump resistor, 4.3 V zeners, 47 kΩ pull-ups, 1.5 kHz clock, stop low | Fixed in simulation (R3); measurement needed (O-2) | §B5.4 |
| I-18 | Supervisor's chip at 96 kHz, not 128 kHz | Adopted (WP-H reasoning checked: 128 kHz aliases into the ECG modulator) | Fixed | §B3.6 |
| I-19 | MAX17320 must not shut down with I²C low | `COMMSH = 0` | Fixed (configuration) | §B11 |
| I-20 | 1.8 V logic on the supervisor's chip | Level shifter on 16 accepted | Fixed (capture) | §B3.6 |
| I-21 | `I_SHOCK` headroom | Real problem was the saturated amplifier: R1355 13.3 kΩ (24.0 mV/A, ≤ 3.20 V) | Fixed [SIM] | §B6.6 |
| I-22 | OVP comparator does not latch | Latching comparator + `OVP_RST` (edge) + `OVP_TEST` | Fixed [SIM for the latch; test injection CALC] | §B4.4 |
| I-23 | Open tap wire reads "below 60 V" | 1 GΩ to `VREF_M` | Fixed [SIM] | §B9.1 |
| I-24 | Four-stage pump; release redesigned | Kept; simulation shows stage count makes little difference | Accepted | §B5.4 |
| I-25 | Load test defeated by a toggling line | Diode + 4.7 MΩ + 100 kΩ; R111 78.7 kΩ | Fixed; R111 value to simulate (S-6) | §B1.3 |

### V3.2 Simulation findings and where the evidence disagreed

| Finding | Earlier statement | Simulated | Adopted, and why |
|---|---|---|---|
| CS Q1: device-2 short | §B5.4: 727 V; WP-F: V/2 | 2,141 V (cold, 2,200 V) | **Simulation.** I traced the mechanism in the drawn topology (clamp current drags the tap); the hand analyses assumed no gate current. |
| CS Q1: five devices | I-3: fixes it | 2,116 V | **Simulation**, same mechanism. Five devices with the fix: one unexplained 1,464 V outlier; not adopted, outlier left as O-4. |
| CS Q1: two zeners | I-4: fixes it | intact threshold 9.5 V > pump | **Simulation**; arithmetic agrees (two 3.9 V zeners + LED + drops). |
| CS Q2: hold level | WP-F −7.4 V (behavioural); v0.2 −7.35 V | −5.5 … −6.1 V | **The lower figure is designed to** (safe direction for availability); measurement decides (O-2). |
| CS Q2: release ≤ 10 ms | v0.2 | up to 21 ms (stopped high > 30 ms) | **Simulation**; firmware stop-low rule and 25 ms allowance. R3 then found the power-up lock-out that a 2.0 V pilot still allows above ≈ 1.6 kHz and fixed it (470 Ω). |
| CS Q3: charge time | v0.2 7.2–7.8 s; WP-E 7.4–8.0 s | 5.29 s worst, no transformer loss | **Neither alone**: the hand figures lumped all losses at 60–65 %; the simulation leaves out the transformer. The transformer requirement now carries the efficiency. |
| CS Q4: OVP bands | v0.2 trip 2,033–2,189, OVP 2,138–2,182 | trip 1,988–2,178 (2,265), OVP 2,127–2,193 | **Simulation**: it includes secondary drops and life/temperature terms the v0.2 table left out (WP-E and WP-C reached the same by hand). |
| BR Q1: shorted low side | WP-G F-1: 25–122 mJ (high side off at once) | 0.35–12 J as drawn (high side on 20–36 µs) | **Simulation**: WP-G modelled a turn-off the logic did not have (WP-D CI-10). Fixed by changes 1–3. |
| BR Q1: PNP start | WP-G §6.2: 0.16–0.3 µs | 2.7 µs (behavioural) | R3's circuit-level model gives ≈ 1 µs. **Both pessimistic-model results were used to decide** (fix adopted); S-1 settles. |
| BR Q2: turn-off spike | v0.2: "[SIM]" | 2.7–2.9 kV; 3.2–3.7 kV with 0.5–1 µH cable | Simulation; local film capacitor + 80 A trip. |
| BR Q3: cap energy | v0.2: 177 J at 175 Ω | 180 J at 125 Ω; 189 J at 2,000 V | Simulation (the worst load is 100–125 Ω); per-phase caps. |
| BR Q4: collapse order | v0.2: "[SIM]"; WP-G doubt 2 | low side first in every case; MGJ2-only gap | Confirmed; `LSD_OK` added. |
| LR §1: detector drop-out | WP-D 7.32 ms | 8.28 ms | **Simulation** (coupling capacitors enlarge the hold node, not in WP-D's hand model); 64.9 kΩ. |
| LR §1.3: BTOK | WP-D 2.07–4.39 ms | 1.88–4.58 ms | Simulation (LVC input leakage); comparator-based timer. |
| LR §1.4: bounce, window race | WP-D: XFER guarantees 10 ms | 4.1–8.4 ms after a bounce | Simulation; filter + reset transistor; window-start delay. |
| LR §3: relay supply | WP-H ≈ 8 A, 30–35 ms; v0.2 2 A | 8.7–9.9 A, transfer up to 31.8 ms + 14 ms wait | Simulation confirms WP-H's estimate and shows the brown-out; pre-charge. |
| LR §4: battery release | WP-A: 33 kΩ, rule 100 kΩ | 45 kΩ at 30 µA; 100 kΩ fails at 15 µA | Rule tightened to 1 MΩ because ADI publishes no minimum. |
| LR §5: I_SHOCK headroom | WP-B: 0 V headroom | shock 0.55 V headroom; saturated amplifier 0.29 V over | Simulation; R1355. |
| LR §6: impedance noise | v0.2 1 mΩ; WP-H 5.6 mΩ | 25–34 mΩ as drawn | Simulation (shared filter capacitor); separate resistors; charger interference → blanking. |

### V3.3 Where v0.3 departs from a simulation recommendation

1. **Over-voltage comparator reference:** 21.5 kΩ (E192) gives 2,107 V, not 2,110 V; band shifted −3 V.
2. **Reset net named `OVP_RST`, not `OVP_RST_N`:** the simulated reset is an active-high edge; the contract's naming rule R1 reserves `_N` for active-low.
3. **Battery rule 1 MΩ, not 100 kΩ:** ADI publishes only a typical test current; 1 MΩ costs nothing (lowest drawn load 8 MΩ).
4. **Per-phase cap values:** 11.37 / 7.73 ms nominal with firmware maxima 10.0 / 6.7 ms, rather than option C's 10.5 / 7.05 ms, whose low ends met the firmware maxima with no margin; worst case 170.9 J (option C: 170.2 J). The 25 ms cap is kept, not shortened to 18 ms.
5. **Hold circuit:** CS recommended only a ≤ 2.0 V pilot and a stop-low rule; R3 showed that is not enough at 1.6–2 kHz and adds a 470 Ω pump resistor, 4.3 V zeners, 47 kΩ pull-ups and a fixed 1.5 kHz clock.
6. **Local film capacitor:** 2 × 0.15 µF 3 kV (75 nF) instead of 2 × 1 µF ≥ 2.2 kV: no 1 µF part above 2 kV could be verified; 75 nF must be re-simulated (S-2).
7. **Fast idle path on its own net** (`IDLE_FAST_N`) rather than OR-ed on sheet 13, so the INA240 path stays independent up to the logic; OPA838 + TLV3501 chosen (the simulation left the part open).
8. **Carrier-loss detector powered from the gate node**, not the rectified node (the latter stalled, R3 §3).
9. **`OVP_TEST` injection added** (beyond CS) to close the latent "reset switch shorted" fault.
10. **Not adopted:** the delivered-energy limiter (owner, Q-57); the RCD clamp (adds ≈ 20–90 V of margin only); R1001 4.7 mΩ (raises peak current towards the transformer and eFuse limits).

### V3.4 What is still open

Listed with what settles each in §16 (O-1 … O-16) and the owner questions in §17 (Q-52, Q-55 … Q-58, owner question 4). Second-round simulations: `capture-notes/rev3-changes.md` S-1 … S-15.

---

## §V4. Revision 0.4: the second review, the owner's decisions of 4 December 2026, and every resolution

**In plain language.** The second independent review (`docs/reviews/2026-11-28-hardware-design-review-2.md`)
found that, as drawn and with the firmware as written, **the device would not have delivered an adult shock**:
the charger had no stopping point of its own (S-1), and the capacitor leaked so fast that keeping it topped up
blinded the compression sensing until every "shock" decision was thrown away (S-2). It also found 15 smaller
problems (S-3…S-17) and agreed with the 26 known ones (J-1…J-26). The owner decided the two big questions on
4 December 2026 (D-68, D-69). Revision 0.4:

1. **The charger now stops itself.** A small circuit on the charger sheet measures the capacitor through its own
   resistor chain and switches the charger off at a fixed point: about 1,973 V for an adult, about 1,151 V for a
   child. The controllers no longer decide when to stop; they check, with wider allowances. A child charge that
   stopped at the adult point is blocked from the pads by a separate hardware check (§V4.2).
2. **The capacitor is charged a little high and allowed to drift down during the countdown.** No top-ups while
   the analysis continues, one top-up when a shock is advised, none during the countdown (D-69). The leak is also
   reduced by about 12 % by changing two resistors that protected nothing.
3. **Every band now fits in order** (§V4.3): the normal charge sits at least 49 V (adult) and 28 V (child) below
   the first protection that could stop it, and every protection sits below the capacitor's rating, except the
   last-resort charger trip, which relies on the capacitor's surge rating as before.
4. **Delivered energy** across 25–175 Ω: within −3.8…+4.8 % (adult) and −6.7…+7.8 % (child) from the whole voltage
   chain including the countdown drift; within −7.3…+9.0 % and −9.7…+12.2 % once the capacitor's own ±5 %
   tolerance is added (calculated, §V4.4). The child figure needs the child stop to sit about 1.5 % low (Q-61).
5. **The self-test now checks levels, not just "it fires"**: the charger's two stopping points (daily), the
   over-voltage latch's level (weekly), the child gate's level (weekly), and the bridge's over-current and
   idle-current detectors by a test signal that can only ever make them trip, never hide them (J-3).
6. **Why it happened twice, and what changes** is in §RC: in short, the simulated device the firmware was tested
   against was kinder than the drawn circuit, and nothing forced the two to share their numbers. From now on one
   table, `hardware/aed-main/system-figures.toml`, holds every as-drawn system figure, and a "does it shock" test
   set must pass using only that table at its worst corners.

What is still open is in §V4.9. Change order: `hardware/aed-main/capture-notes/rev4-changes.md`; nets:
`hardware/aed-main/contract.md` issue 4; figures: `system-figures.toml` issue 1; checking runs: `sim/rev4/`
(**R4**). Tags as before; **[SIM-done R4]** = `hardware/aed-main/sim/rev4/notes.md`, **[CALC R4]** =
`sim/rev4/out/bands.txt`.

### V4.1 Owner decisions applied

| Decision | What it means for the circuit and the firmware | Where |
|---|---|---|
| **D-68** (Q-59: option (c) with (a)) | Sheet 10: the LT3751's FB pin is grounded (pure charge mode in both modes); the former FB string becomes the charger's own voltage sense; two precision comparators against a 2.5 V reference end the CHARGE signal at the adult and child points; the second pole of the mode switch selects which (adult if open, as D-60). The controllers check with windows that cover the stop band, both sensors' errors and the countdown drift; the agreement rule (2 % + 24 V) already covered the 53 V two-sensor worst case and is unchanged | §B4.4 (v0.4), §V4.2, §V4.3, rev4-changes E-1…E-8, FW-2…FW-7 |
| **D-69** (Q-60: option (a)) | Stop once, no top-ups during the rest of the analysis, one final top-up when a shock is advised, no top-up in the countdown; the stop point is set high enough that the voltage at the pulse is on average at the plan | §B5.6 (v0.4), §V4.5, FW-3 |
| D-28 amended by D-68 | sensors still 1 % + 7 V; they no longer set the charge | §B9.1 |
| D-62…D-67 | unchanged (provisional). D-62's "60 V" is the hardware bound; the firmware's 50 V is stricter (S-17, J-16; note in DECISIONS.md) | — |

### V4.2 How the charge now stops, and why a wrongly stopped child charge cannot be delivered

**Circuit (sheet 10, rev4-changes E-1…E-8).** `HV_CAP_P` → 14 × 2.87 MΩ TNPV1210 (the drawn FB string, unchanged)
→ `CHG_VS` → 2 × 102 kΩ in parallel → (237 kΩ test resistor, shorted in normal use by two BSS138 in parallel) →
GND; ratio 788.8; 10 nF on `CHG_VS` (0.5 ms). REF3425 makes `VREF_C` = 2.5 V. The adult comparator compares
`CHG_VS` with `VREF_C` directly (no divider error); the child comparator with 0.5831 × `VREF_C` (4.99 k / 6.98 k,
0.1 %). Each has ≈ 2.6 V of hysteresis. `LT_CHARGE` = (`CHARGE_EN` · VTRANS-good) · adult-below · (child-below if
child selected). The adult comparator stays in the chain in child mode. Both comparator outputs are read back
(`CHG_STOP_A_N`, `CHG_STOP_C_N`), and the selection is read back on `MODE_HW_RB_N` (D-60). A test line `CHG_TEST`
scales the sense by 1/5.614 so that both stops can be checked daily at ≈ 351.5 V and ≈ 205.2 V (v0.4.1, as drawn). The LT3751's own
primary-side trip stays as the last resort; its datasheet allows FB tied to ground ("Tie FB pin to either a
resistor divider or ground", LT3751 rev D, read 4 Dec 2026 from a distributor mirror).

**Every single failure of this circuit, and what follows** [reasoning from the drawn connections]:

| Failure | Effect | Seen by |
|---|---|---|
| A string element open | `CHG_VS` → 0: no stop | FW-5 stop-miss at 2,025 V (adult) / 1,200 V (child) reading (v0.4.1) → dump, fault; firmware limits 2,030 / 1,205 V both controllers (v0.4.1); latching comparator 2,065.8–2,140.0 V; daily ratio test (T-10) |
| A string element shorted (1 of 14) | stops ≈ 7 % low (1,840 V) | at-plan check in both controllers (outside 1,951 ± 72 V) → no shock, fault; T-10 |
| One bottom-leg resistor open | tap doubles → stops at ≈ 987 V | as above |
| Reference or comparator dead / output open | output pulled low → no charging | charger never starts → fault (existing FW-18 logic) |
| Comparator stuck high ("never at stop") | no stop | as "string open" |
| One test FET open | none (the other shorts R1045) | latent, harmless |
| `CHG_TEST` stuck high / both FETs open | every charge stops at ≈ 351.5 V | FW-5 "stops early" at once; never raises a stop |
| Selector or pole B stuck **child** in the adult position | adult patient gets a child-level charge | `MODE_HW_RB_N` ≠ pole A → not ready; switch-on self-test fails (D-50: CPR guidance) |
| Selector or pole B stuck **adult** in the child position | child charge would stop at the adult point | (1) **hardware child delivery gate**: pole A's child contact (`MODE_CHILD_N`, new reader on 09) plus `CHILD_V_OK` (supervisor chain, ≈ 1,251 V) keep SW2a open, so no permit can power the bridge; (2) firmware child limit 1,205 V (v0.4.1) both controllers → dump; (3) both at-plan checks (child window 1,141 ± 56 V); (4) `MODE_HW_RB_N` mismatch → not ready |

**So a child charge stopped at the adult point (1,955–1,994 V) cannot be delivered unless, in addition to the
selection fault, pole A's child contact is also open *and* both controllers' firmware checks fail, or the child
gate comparator also fails high and both firmware checks fail.** The gate uses a different contact (pole A), a
different measurement chain (supervisor's), a different reference (ADR3425) and acts on the permit path in
hardware. In the opposite disagreement (pole A child, pole B open), D-60 still applies: the firmware charges on
its own reading to the child plan (FW-7) and the gate backs it.

### V4.3 Band ordering, adult and child [CALC; v0.4.1 after review 3: figures issue 3; worst-case linear sums, −20…+60 °C ambient, parts to +70 °C, over life]

**History.** v0.4's claimed strict order did not hold: the firmware's scenario DS-9 showed that the stop-miss check at
2,040 V reading could act at a true 2,068 V when the main sensor reads low, at or above the latch's lowest trip as
drawn (2,065.8 V); the readings' lag while the capacitor still rises had been ignored. v0.4.1 moved the limits. The
third review (`docs/reviews/2026-12-05-hardware-design-review-3.md`) then found that (T-7) the stop-miss check acted
on one sample with no noise allowance, (T-8) the child window had been derived from the hardware-stop path only,
(T-9) DS-7's band left out the main's lag and (T-10) the τ low end used the stack leakage at 60 °C, not the 70 °C the
table's own rule names. All four are in `system-figures.toml` **issue 3** and in this table; `sim/rev4/bands.py`
re-reads the table and reports 0 mismatches.

**Decisions (design authority).** Adult stop-miss **2,025 V** and adult firmware over-voltage limit **2,030 V**
(both controllers), child **1,200 / 1,205 V** reading. The main's two fault checks act only on **3 consecutive 1 ms
readings** (T-7); the supervisor's reading (AD7171, 125 Hz sinc3, already averaged) acts on one. The main's reading
lag while charging must be ≤ 5 ms — **a requirement, not established by the drawing**: sheet 07 fixes only the tap
filter (R701/C701 ≈ 1.5 ms); the rest is the ADS1220 data rate and filter latency, which the firmware must choose and
show against the ADS1220 datasheet (open, K-21). Peak noise on the main's reading while the charger switches is
allowed up to **3 V** (requirement, not measured; K-21).

| Row | Adult | Child | Notes |
|---|---|---|---|
| Charger hardware stop (top includes the 0.07–0.33 V tap-lag overshoot) | **1,955.8 – 1,990.9** (nom 1,973.4) | **1,138.5 – 1,165.5** (nom 1,151.9) | WP-E `bands_wpe.py`, SIM-E1 |
| True voltage at the pulse (3.05–4.10 s after the stop, τ **188**–286 s) | 1,911.0 – 1,969.8 | 1,111.3 – 1,153.1 | τ low end with stack leakage at 70 °C (T-10) |
| DS-7 path (pole B open in CHILD; firmware ends the charge at 1,152 V reading, lag included) | — | 1,109.2 – 1,160.6 | T-8, T-9 |
| Highest normal own reading (fresh, 1 V rounding) | 2,018.8 reading | 1,185.2 reading | |
| **At-plan window** (own reading, 5 V rounding/staleness) | **1,951 ± 72 V** (1,879–2,023) | **1,141 ± 56 V** (1,085–1,197), holds both paths | issue 3 (issue 2: 1,953 ± 71, 1,139 ± 51) |
| Agreement window | 64 V (in-spec difference 53.8 V) | 47 V | unchanged rule |
| **Stop-miss check, main** (3 readings): reading → true, with lag | **2,025** → 1,998.0 – 2,054.7 | **1,200** → 1,181.2 – 1,222.5 | |
| **Firmware over-voltage limit, main** (3 readings) | **2,030** → 2,003.0 – 2,059.7 | **1,205** → 1,186.1 – 1,227.6 | |
| **Firmware over-voltage limit, supervisor** (1 reading, 13.5 ms lag) | 2,030 → 2,003.0 – 2,061.7 | 1,205 → 1,186.1 – 1,230.7 | |
| Child delivery gate `CHILD_V_OK` | — | **1,235.0 – 1,267.6** | T-11 window 1,243.4–1,259.1 V reading |
| Latching comparator L2 | **2,065.8 – 2,140.0** (nom 2,104.4) | same | 87 µs input filter |
| LT3751 primary trip L3 (last resort) | 2,116 – 2,316 (2,409 with overdrive) | same | |
| Capacitor rating / surge | 2,200 continuous / 2,420 for 1 s, ≥ 100 events | same | |

**Margins (each strictly positive):**

| Check | Adult | Child |
|---|---|---|
| Highest normal reading → stop-miss reading | **6.2 V** (3.2 V after the allowed 3 V noise) | 14.8 V (11.8 V) |
| Normal top → lowest true point the stop-miss can act | +7.1 V | +15.7 V |
| Stop-miss top (lag, confirmation) → next hardware protection | **+11.1 V** (latch) | **+12.5 V** (child gate) |
| Firmware limit top, main / supervisor → next hardware protection | **+6.1 / +4.1 V** | **+7.4 / +4.3 V** |
| Child window top → stop-miss / limit reading | — | 3 / 8 V |
| Normal top → L2 lowest | +74.9 V | +900 V |
| L2 top → 2,200 V rating | +60.0 V | — |

**Which protection acts first.** Normal charge: none. Charger stop never acts: the main's stop-miss (or, if the
readback is also wrong, its runaway rule — firmware is to implement it as REV4 §5b.4 describes), before the
supervisor's limit and the latch. Main reading low and supervisor high: the supervisor's limit first — also a dump.
Both controllers' software failed: the latch. The tightest margins (supervisor's limit against latch and gate,
4.1 / 4.3 V) are computed as if the supervisor's reading and the latch shared no error; both use the supervisor
string (±0.675 %, about ±14 V, common to both), so the real margin is larger; if lost, the latch or the gate acts
a few volts earlier — still a safe outcome. **The smallest operational margin is the adult stop-miss against a
normal charge (6.2 V reading, 3.2 V after noise)**: if the real noise on the main reading during a charge is larger
than 3 V, false stop-miss faults end rescues (the S-5 pattern); measuring that noise is K-21.

**T-6, T-10, T-11 windows.** T-11: `CHILD_V_OK` falls at 1,243.4–1,259.1 V on the supervisor's own lag-corrected
reading, on the way up of the weekly charge. T-6: `OVP_TRIP` at 1,486.2–1,520.8 V on the same reading, after the
full charge has been checked (§B14.5). T-10: stops at 347.8–358.2 V (adult) and 202.4–211.5 V (child) true, lag
included, BSS138 leakage excluded; the firmware ends a test charge itself above 375 V reading. **Firmware status
(5 Dec 2026): none of T-6, T-10, T-11 is written yet (K-19); the firmware is to implement them with these windows.**

### V4.4 Delivered energy [CALC, `sim/rev4/out/bands.txt`, figures issue 3]

| Patient | Adult: voltage chain only | Child: voltage chain only (child stop centred low, Q-61) |
|---|---|---|
| 25 Ω | −2.2 … +3.9 % | −0.7 … +6.9 % |
| 30 Ω | −1.6 … +4.5 % | −0.2 … +7.4 % |
| 50 Ω | −4.0 … +2.0 % | −5.9 … +1.3 % |
| 100–175 Ω | −4.0 … +2.0 % | −6.6 … +0.5 % |
| **25–175 Ω, worst** | **−4.0 … +4.5 %** | **−6.6 … +7.4 %** |
| **… and capacitance ±5 %** | **−7.4 … +8.7 %** | **−9.6 … +11.8 %** |
| DS-7 (pole B open in CHILD, charge ended by the main's reading at 1,152 V, lag included) | — | −7.0 … +8.8 % (**−10.0 … +13.3 %** with C) |

DS-7's band is a mode-fault band, wider than the normal child band and inside the ±15 % placeholder; it is the
pass criterion for DS-7 (`energy.child_band_firmware_stop`). **The firmware has not yet been run against these
figures:** its "does it shock" results (worst −8.3 % / +11.1 %, REV4_NOTES §2) were obtained with figures **issue 1**,
and the firmware still ends DS-7's charge at the window centre (1,139 V reading); the firmware is to regenerate its
figures, implement FW-7 at `windows.child.firmware_stop_reading` and re-run the set (review 3, T-1). A scratch run by
the design authority with issue 3 figures regenerated (firmware source unchanged) is reported in
`capture-notes/02-rev4-integration.md`. Not included: patient-resistance measurement error, internal resistance
other than 5 Ω.

### V4.5 Standing load, top-ups, blanking and heat (S-2, S-8)

**As drawn in v0.3** [CALC R4 `standing.py`, every resistor of the sixteen pin tables]: **3.077 MΩ on the board,
2.353 MΩ with the capacitor's 10 MΩ; τ = 235 s; 8.29 V/s at 1,950 V, 8.50 V/s at 2,000 V; 1.72 W at 2,008.6 V;
14.5 min to 50 V.** The reviewer's figures are confirmed; v0.3's 3.90 / 2.80 MΩ left out the charger's string,
the film capacitor's balancing pair and the second resistor of each sharing element.

**v0.4.** The film capacitor's balancing resistors go from 2 × 10 MΩ to 2 × 100 MΩ (G-1): balancing needs only
a current well above the film's own leakage, so nothing is lost. Nothing else is reduced: the bleeder is the
backup discharge (SAFETY.md §2), the sharing strings set the stack sharing that CS Q1 depends on, the two sense
strings are needed, the charger's string is now its sense, and the capacitor's own bleed is the "open terminal"
protection (D-65). Result: **3.572 MΩ on the board, 2.632 MΩ with the capacitor; τ 263 s nominal, 188–286 s (figures issue 3; 199 s in issue 2) over
tolerance, temperature and the estimated hot leakage of the held stacks; 7.4 V/s at 1,950 V (6.8–9.8); 1.44 W
nominal, 1.82 W hot.** The board figure becomes a contract maximum (0.300 µS, contract issue 4 §4).

**When top-ups are allowed (D-69, FW-3).** During the analysis: the charger runs from the start (D-29) until its
hardware stop acts, then stays off for the rest of the analysis. When a shock is advised: one top-up to the stop
(≤ 0.45 s; the drift of up to ≈ 10 s of waiting is ≤ 80 V), then the countdown starts; no top-up in the
countdown. **Blanking (D-67) then covers only the initial charge (1.4–5.9 s) plus that one top-up and its 100 ms
tail at the start of the countdown** — not "most of the armed time", as it would have in v0.3. The rule "a 'shock'
answer reached while blind does not count" now affects only answers reached during the initial charge.

**Heat.** Per shock cycle the device is armed for at most ≈ 15 s (the rest of a 12 s analysis, the top-up and a
countdown of up to 4 s): ≤ 1.92 W × 15 s ≈ 29 J (figures issue 3) into the enclosure, about 0.2 W averaged over the ≈ 10 shocks a 1,300 s rescue allows (v0.4.1; the 20 shocks assumed in v0.4 are not possible with 2-minute CPR periods, firmware REV4 §4); small beside the ≈ 190 J dumped on every no-shock cycle. About a quarter of it (0.39 W) is in the
capacitor's own bleed. A charge held by a fault is ended by the existing charged-too-long limit.

**Consequences in plain language.** D-29 (charge during analysis): unchanged; the charge still starts with the
analysis and the shock still follows the decision without a charging wait, except for one top-up of up to about
half a second. D-47 (quarter-second guard): unchanged by v0.4; the loss of its benefit when compressions stop
during the initial charge (REV3_NOTES §3.2) remains. Q-58 (compression readings thrown away while charging): the
blind period goes back to what D-67 described — the initial charge, plus at most about half a second at the start
of the countdown; the question stays open for the owner.

### V4.6 Every review finding S-1 … S-17

| No. | Finding (short) | Resolution | Status | Where |
|---|---|---|---|---|
| S-1 | No charger set point; regulating on the main reading makes the supervisor refuse | Hardware stops (D-68), widened at-plan windows, child limits and child delivery gate; plant charger made real (FW-2) | **Fixed** on paper; SIM-E1 to confirm the stop circuit | §V4.2, §V4.3; E-1…E-8, C-3, D-1, FW-2…FW-7 |
| S-2 | Standing drain + blanking: no adult shock | Stop, no top-ups, one final top-up (D-69); drain −12 % (G-1); figures corrected | **Fixed** on paper; the "does it shock" set (§RC.3) must confirm in the plant | §V4.5; FW-3, FW-8, FW-18 |
| S-3 | Cap self-test accepts ±2 ms | Accept 10.6–12.1 / 7.2–8.2 / 23.5–26.5 ms from the hardware edge with input capture; bands from `system-figures.toml`; 9.5 ms and 12.5 ms injection tests | Fixed (firmware) | B-4, FW-9 |
| S-4 | Low side shorted mid-phase: high side breaks full current, relay opens under current | **Simulated** (R4): QHA breaks the **phase-end** current (6.5–23 A at 0.67–1.18 kV), 1.8–7.4 mJ, ≤ 97 °C from 70 °C on the pessimistic estimate; patient current zero in 10 µs; relay opens cold. Coil now held while ≥ 3 A idle current flows (D-5); relay abnormal-break statement requested. **New, worse case found**: a low side failing short while blocking under a fully-on high side of the same leg destroys that high side (0.57–1.57 J in 10 µs); bounded outcome (truncated shock, device out of service, energy into R_S) | Case A fixed; **case B open (O-23)** | R4; D-5, G-6, G-7; §13 rows 18b, 18c |
| S-5 | Latching comparator: no filter, one trip ends the rescue | Input filter outside the latch loop (≈ 85 µs); one reset per rescue under conditions (Q-62, recommended; FW-10) | Fixed on paper; policy awaits Q-62 | C-1, FW-10 |
| S-6 | Same code in both controllers; no hardware gate on the dry run | `DRY_RUN` makes SW2a need `LOWV_OK` (main-chain hardware comparator) during real-permit self-tests; supervisor's own predicates with different thresholds and a constants cross-check | Fixed on paper; the gate's "never blocks" failure is latent (= v0.3) | D-1, FW-11 |
| S-7 | "Survives" claims overstated; 55 °C start | §13 rows 18, 18a, 19, 24a restated "undetermined on the pessimistic estimate"; R4 runs start at 70 °C; rev3-wpg S-1 to re-run from 70 °C (SIM-G1); committed summaries with date and hash (RC-4) | Partly fixed; Microchip Zθ < 10 µs still needed (O-1) | §13, §RC |
| S-8 | Standing-load figures wrong in many places | Corrected here (§B4.2, §B4.4, §B5.6, §F-12, §17 item 8) and in `system-figures.toml`; other places listed in §V4.10 | Fixed in this document; listed elsewhere | §V4.10 |
| S-9 | Switch and freewheel diode may be end-of-life | GC05MPS33J confirmed obsolete in listings (last-time buy 31 May 2026) → MSC090SDA330B2 (DS00004450A); MSC080SMA330B4N listed as in production (the B4 variant is obsolete) — lifecycle statement to obtain; G2R120MT33J dropped (obsolete); fallbacks named | Diode replaced (re-sim SIM-G2); switch open | G-4, G-5 |
| S-10 | "Hardware completes the pulse" overstated | Summary and §B13.2 reworded: hardware keeps the **rail**; phase lengths still come from the main's timer; a main reset mid-phase truncates (new §13 row 45) | Fixed | §B13.2, §13 |
| S-11 | Firmware claims beyond the plant | FW-19; the plant takes `system-figures.toml` (FW-1, FW-2) | Fixed (firmware to do) | FW-1, FW-2, FW-19 |
| S-12 | Unregulated MGJ2 against a +23 V gate | **v0.4.1 after review 3 (T-6): as drawn the upper band (21.95–23.0 V) still overlaps the converter's worst case (22.05 V) by 0.10 V at a stacked corner (BRIDGE_5V +5 %, line regulation at its maximum, set point at the top of its envelope, BRIDGE_3V3 −1.5 %); at that corner a healthy unit refuses to start a shock (seen at the daily bridge test, not silent). Decision: accepted for revision 0.4; for the next revision, `5V0_SYS` is to be specified ≤ 5.1 V (the +5 % allowance is not a figure of the TPS62130 as set; with ≤ 5.1 V the converter's worst case is ≈ 21.3 V, 0.65 V below the band [CALC: 20 V × 1.04 × (1 + 1.2 × 0.02)]); if that cannot be shown from the TPS62130 datasheet and its feedback resistors, `LSD_TH` is to be taken from a reference instead of `BRIDGE_3V3`.** v0.4 text:  Murata states 10 % minimum load and up to ≈ 1.25 × Vout below 5 % load: `LSD_OK` becomes a 16.9–22.4 V (upper band 21.95–23.0 V as drawn, R1384 8.87 kΩ, v0.4.1; v0.4 ordered 21.9 V, which overlapped the MGJ2's own 22.05 V worst case) window; preload ≥ 10 % confirmed on the sheet | Fixed on paper | G-2 |
| S-13 | DC through the patient after a refused start | `CMD_HA` dropped within 1 ms if no `SEQ_ACT` 0.2 ms after `CMD_LB` | Fixed (firmware) | FW-12 |
| S-14 | Comparator offsets at 25 °C only | +5 µV/K × 45 K adds ≈ 0.2 mV: OC band 74–86 A and fast-idle 2.54–3.87 A (WP-G's own wider band) stand | Fixed (figures) | `system-figures.toml` [thresholds.bridge] |
| S-15 | Depletion-device ratings misquoted | §B5.5: "≥ 2 A" is a pulsed I_D(on) at 50 V; gate ±20 V continuous (±30 V transient) | Fixed | §B5.5 |
| S-16 | SW4 reverse-biased by SW5 | SW4 → TPS22917 (true reverse-current blocking, SLVSDW8B) | Fixed on paper | D-3 |
| S-17 | Test-permit limit 60 V vs 50 V | 50 V | Fixed (firmware) | FW-13 |

### V4.7 Every integration problem J-1 … J-26

| No. | Problem (short) | Resolution | Status |
|---|---|---|---|
| J-1 | Cold/hot runs were at 27 °C | Corrected figures now in §B5.4 (from `sim/rev3-fix`, `rev3-wpf`, `rev3` Corrections); committed summaries with date and hash (RC-4) | Fixed |
| J-2 | Holds not reliable at a true −20 °C | **Adopted `sim/rev3-fix`**: 5 V clock through SN74LVC1T45 translators (datasheet now read: VCC isolation, ±32 mA, VIH 2.0 V), 1 kΩ default, 22 Ω, pilot-pump bleeds, 4.7 V zeners: 2.05 V hold margin cold, release ≤ 16.9 ms, held ≤ 21.8 ms. **Common cause dealt with:** loss of `5V0_SYS` now releases both paths within ≤ 20 ms (v0.4.1 as simulated on the drawn sheets, sim/rev4-wpf; ≈ 11 ms in FIX). That is the default-discharge direction; it cannot cause a shock (`5V0_SYS` also feeds the bridge rail, so no sequence can run without it), and before v0.4 the same loss already made `HOLD_OK` false and stopped the charger. The cost is availability: a `5V0_SYS` dip below ≈ 4.0 V (the simulated hold limit) dumps a charge; §B1.6 already requires ≥ 4.9 V down to a 5.2 V pack. Also a latent case: a shorted sensor zener now stays "held" (the other sensor still needs the real bias); accepted, as it already was at 70 °C | Fixed on paper; SIM-D3 against the drawn sheets |
| J-3 | No self-test of the bridge protection | Three test-injection lines from the supervisor, **gated by `TEST_MODE` on sheet 13**, each through a resistor and two series diodes into the 80 A, 3 A and 5 A comparators (G-3); test steps FW-16 also prove the kill latch (`OUT_A_TAP` falls with `CMD_HA` still high). **Failure analysis:** a line stuck high does nothing outside test mode; a stuck gate output, a shorted resistor or both diodes shorted makes that comparator trip at every sequence → refusal, found at the next self-test; one diode shorted → nothing (the other blocks); both shorted with the gate output low → the comparator input is loaded (≈ −6 % on the OC path): a second fault, and the injection test then also fails at its lower level; resistor or diode open → the test fails (seen). **No single failure of the test path can mask or raise the protection's threshold.** The carrier-loss detectors and `LSD_OK` stuck high remain untested (latent, second-fault) | Fixed on paper; SIM-G4 |
| J-4 | Drain ≈ 7 V/s (really 8.3–8.5) | Merged with S-2 (Blocker, agreed) | Fixed |
| J-5 | OVP leak raises the trip unseen | Level test (v0.4.1: at ≈ 1,503 V inside the weekly full charge, WP-C DEP-C2; v0.4 ordered ≈ 302 V, which could not work): `OVP_TEST` lowers the threshold; judged against the supervisor's own reading (the string ratio cancels): the J-5 leak shows as ≈ +15 V | Fixed on paper; SIM-C2 |
| J-6 | Open film capacitor → 3.59 kV | Capacitor cable loop ≤ 0.2 µH (2.73 kV with the film open, [SIM rev3-wpg S-2]); an open film remains undetectable but no longer over-stresses the switches | Fixed by requirement; layout must meet it |
| J-7 | Held margin 0.28 V | 4.7 V zeners with the 5 V drive: 0.69 V | Fixed |
| J-8 | Shorted-switch survival without margin | 70 °C start (S-7); re-run SIM-G1; decision waits for Microchip Zθ | **Open** (O-1) |
| J-9 | Hot 2N7002 leakage delays `XFER` | R1275 11 kΩ / C1253 1 µF (10× the charging current) and 2N7002K with a stated 125 °C leakage | Fixed on paper; 1 µF C0G part to be identified; SIM-D1 |
| J-10 | GP02-40 not for new designs | Confirmed NRND (Vishay 88635); no replacement with a published hot leakage found; requirement stated | **Open** (supply) |
| J-11 | Open gate TVS → 73 V | Second TVS per device | Fixed |
| J-12 | R112 open leaves the 86 W load on | R112 ∥ R118 (2 × 9.31 MΩ) | Fixed |
| J-13 | LT3751 inductance limit | Datasheet read: LPRI < 38 µs / [IPK(1/VTRANS + N/VOUT)] comes from the 32–44 µs refresh clock; exceeding it lowers power (longer charge), it does not stop the charger. With FB now grounded the regulation mode is not used. At a cold 5.5 V pack 8.25 µH exceeds it at every output voltage [CALC], so the charge-time figure (5.9 s worst) must be re-simulated with the refresh clock | **Open** (charge time; SIM-E2) |
| J-14 | Stale contract text | Corrected in contract issue 4 §0 | Fixed |
| J-15 | OVP test description | Superseded by the level test (J-5); §B14.5 T-6 rewritten | Fixed |
| J-16 | 50 V vs 60 V | 50 V everywhere in firmware; D-62 note | Fixed |
| J-17 | Relay coil rise | `patient-relay.md` v0.2: L/R ≤ 5 ms at 65 °C | Fixed (requirement) |
| J-18 | 515 kΩ outside the graph | TI statement; fallback 340 kΩ (battery peak 4.3 A) | **Open** (TI) |
| J-19 | Noise margin rests on an estimate | Run-time noise check (FW-20) so an over-noisy channel is treated as failed (D-38) | **Open** (measurement); consequence bounded |
| J-20 | Cap bands wider | 10.75–11.92 / 7.31–8.10 ms; energy bound ≤ 179 J at the top of the stop band as drawn [CALC: 181.4 J × (1,990.9 / 2,008.6)² + ≤ 0.5 J for the +0.07 ms] | Fixed |
| J-21 | 10 µs bounce → `XFER` at 8.98 ms | Relay requirement (bounce ≤ 1 ms) and the firmware's 14 ms settle; with D-4 the timer is stiffer; SIM-D1 to confirm | Fixed on paper |
| J-22 | OVP no filter; powers up tripped | Filter (C-1); firmware resets at switch-on (kept) | Fixed |
| J-23 | Battery protector threshold 32.6 A | Coordination by delay kept; new eFuse's timer must keep it | **Open** (ADI figure) |
| J-24 | Net class, comparator ground, coating | `HV_CAP_FM` to pulse class (I-1); ground at the shunt (layout note); coating required on sheet 11's HV zone | Fixed (requirements) |
| J-25 | Switch tests at 0 V; edge vs level | Tests at 40–50 V (FW-14); edge start stated and to be simulated (D-6) | Fixed on paper |
| J-26 | Sheet 12 never simulated whole | SIM-D1 is mandatory before revision 0.4 is called captured | **Open** (to run) |

**Review items re-opened in the second review:** R-5 (who regulates the adult charge) — fixed by D-68; R-9 (hold
at −20 °C) — fixed by J-2; R-13/R-14 (switch tests at 0 V) — fixed by FW-14; R-16 (eFuse rated from −15 °C) —
TPS259850 (−40 °C), E-9.

### V4.8 Where I disagree with the reviewer

1. **S-4's size.** The high side does not break "the full phase current, 30–67 A at 1.0–1.6 kV": a low side that
   has failed short during phase 1 changes nothing until the planned end, so the current to break is the phase-end
   current, 6.5–23 A at 0.67–1.18 kV. Simulated from 70 °C, ≤ 7.4 mJ and ≤ 97 °C on the pessimistic estimate. But
   the review missed the worse version (case B, §V4.6), which is open.
2. **S-1 (c) "the supervisor's present window is right".** Not once the charge is left to drift (D-69): the
   at-plan window must also cover the stop band and 21–40 V of drift, so it becomes ±73 V (adult) whatever stops
   the charger. The energy error is set by the true-voltage band (§V4.4), not by the window.
3. **S-2 fix "move the FB string behind a switch or re-value it to 200 MΩ".** The string is now the charger's own
   sense; it stays at 40 MΩ. **S-2 fix "top up on a fixed schedule"**: not adopted, by owner decision D-69.
4. **S-6 "DRY_RUN on sheet 12 gating `G_L*`".** Gating the real permit (SW2a on sheet 09) is stronger — no rail,
   no relay movement, no bridge command can act — and needs no new board crossing for `LOWV_OK`.
5. **S-9.** The switch looks less endangered than stated (the obsolete listing is the older -B4 part); the
   freewheel diode is worse (obsolete, last-time buy passed).
6. **S-12.** Worse than stated: below 5 % load the MGJ2 may rise to about 25 V, so a window comparator is added,
   not only a check of the envelope.
7. **J-4 as Blocker, J-12/J-20/J-22/J-25/J-26 as Major, R-16 as Major:** agreed.

### V4.9 Still open after v0.4, and what settles each

**v0.4.1:** superseded for the current state by `hardware/aed-main/capture-notes/02-rev4-integration.md` (K-1…K-20, most serious first) and §V4.11; the rows below are kept as written for v0.4.

| # | Open item | What settles it |
|---|---|---|
| O-1 | SiC switch microsecond ratings (J-8, S-7, S-4 case B) | Microchip Zθ < 10 µs, turn-off and short-circuit data; later a low-voltage-scaled pulse measurement by a qualified lab |
| O-17 | Freewheel diode change (MSC090SDA330B2): turn-off and capacitance | SIM-G2 with a model of the new part |
| O-18 | Output switch lifecycle and a second maker | Microchip lifecycle statement; a second maker's 3.3 kV part qualified and modelled |
| O-19 | GP02-40 replacement with a published hot leakage (J-10) | Maker statement (e.g. Diotec on HV3/HV4) or another part |
| O-20 | Charge time with the LT3751 refresh clock (J-13) | SIM-E2; ADI applications engineering |
| O-21 | TPS61089 at 515 kΩ (J-18); TPS259850 production status; 1 µF C0G part for C1253; TPS22917 status | Makers |
| O-22 | Sheet 12 whole-sheet simulation (J-26) | SIM-D1 |
| O-23 | Same-leg shoot-through from a fully-on high side destroys it (S-4 case B) | A sub-0.5 µs gate pull-down in each island driven by the kill signal, simulated (SIM-G3); R_S rated for a full dump (G-6) |
| O-24 | Hot leakage of the held stacks (it sets the τ band's low end, 188 s since figures issue 3, taken at 70 °C) | Measurement at 70 °C (low voltage first) |
| O-25 | Impedance-noise margin (J-19), battery protector minimum (J-23) | Measurement; ADI |
| — | O-2 … O-16 of §16 | unchanged where not named above (O-16's eFuse item is closed by E-9) |

Owner questions now open: Q-20, Q-21, Q-33 (clinician), Q-35, Q-39, Q-47, Q-49, Q-50 … Q-58 as before, and
**Q-61** (child stop and capacitor tolerance), **Q-62** (over-voltage latch reset in a rescue). Both were answered by the owner on 5 Dec 2026 (D-70, D-71, and D-72 for the switch-on clearing).

### V4.10 Where the wrong standing-load figures were (S-8)

Corrected in this document: §B4.2 (2.80 MΩ), §B4.4 (7.1 V/s, "about every 0.4 s"), §B5.6 (3.90 / 2.80 MΩ,
1.44 W, 17 min), §F-12 (2.80 MΩ), §17 item 8 (17 min). **Left as historical records, superseded by this section
and `system-figures.toml`** (not edited because they belong to their authors or are firmware): `capture-notes/
01-rev3-integration.md` J-4 (7 V/s, 2.8 MΩ); `capture-notes/rev3-changes.md` S-12 (3.90 / 2.80 MΩ, 1.44 W, 7.1 V/s)
and FW-13 (21 V over the countdown); `firmware/REV3_NOTES.md` §3.2 and §4 item 1 (2.80 MΩ, ≈ 7 V/s); the firmware
plant's `bleed_ohms` (50 MΩ, FW-2); sheet 11's `bleeder` group note ("about 41 min", to be corrected by WP-F at the
next capture); `capture-notes/WP-F.md` arithmetic. Correct values, as drawn in v0.3: **2.353 MΩ, τ 235 s,
8.29 V/s at 1,950 V, 8.50 V/s at 2,000 V, 1.72 W at 2,008.6 V, 14.5 min to 50 V**; in v0.4: **2.632 MΩ, τ 263 s
(188–286 s, figures issue 3), 7.41 V/s at 1,950 V, 1.44 W (1.92 W hot), 16.2 min to 50 V from 1,990.9 V (11.5 min hot)**.

### V4.11 Status of every item after the revision 0.4 redraw (v0.4.1, 5 December 2026)

**Firmware status (review 3, T-1):** where this table says "firmware", it means done in the firmware as of commit 3fe8dcc, run against figures **issue 1**; the v0.4.1 limits (2,025 / 2,030 / 1,205 V), FW-7 at 1,152 V, the issue-3 windows and T-6/T-10/T-11/T-12 are **not yet in the firmware**: the firmware is to regenerate its figures and implement them. "Drawn and simulated" = on the sheets as merged (ce98078) and checked by the package's simulation of its sheet as
drawn; "drawn" = on the sheets, checked by calculation only; "firmware" = done in the firmware's simulated device
(firmware/REV4_NOTES.md); "open" = see `capture-notes/02-rev4-integration.md` (K-list). Nothing is measured.

| Item | Status | Evidence / what remains |
|---|---|---|
| S-1 charger stop | **drawn and simulated** | SIM-E1 (stop 1,956.1–1,990.8 / 1,138.7–1,165.4 V, one clean stop at every corner), SIM-C3 (child gate), SIM-D2 (SW2a gate), firmware DS-1/2/7/8/9 (shock at every corner) |
| S-2 standing drain + blanking | **drawn and simulated** | G-1 drawn (3.574 MΩ board); firmware DS-1…DS-3 at τ 199–286 s (figures issue 1/2; to be re-run at 188 s): shock at every corner, final top-up 96–246 ms |
| S-3 cap self-test bands | **drawn; firmware** | B-4 (input capture on TIM5), FW-9 |
| S-4 low side shorted mid-shock | case A **simulated** (R4); relay hold **drawn and simulated** (R4D R1–R3); case B **open** (K-1) | WP-G SIM-G3: proposed island pull-down 4–25 mJ, not drawn |
| S-5 latch filter, reset policy | **drawn and simulated** (SIM-C1: 50 mV × 50 µs rejected); policy **firmware**, pending Q-62 | — |
| S-6 diversity, dry-run gate | gate **drawn and simulated** (SIM-D2); FW-11(a) **firmware**; FW-11(b), (c) **open** (firmware); two silent gate faults **open** (K-2) | — |
| S-7 survival claims | **simulated from 70 °C** (SIM-G1: 99–154 °C pessimistic, 74–81 °C physical); **open** (O-1) | Microchip data |
| S-8 figures | **corrected** (this document, contract issue 5, `system-figures.toml` issue 2) | — |
| S-9 end-of-life parts | diode **drawn** (MSC090SDA330B2; datasheet not opened; SIM-G2 with a scaled model: ≥ 499 V margin); switch **open** (K-13) | — |
| S-10, S-14, S-15, S-17 | **corrected** (text, figures, firmware) | — |
| S-11 plant limits stated | **firmware** (REV4_NOTES §3) | — |
| S-12 gate-supply over-voltage | **drawn, overlap reduced, not removed** (window 21.95–23.0 V against the MGJ2's 22.05 V worst case: 0.10 V overlap at the stacked corner, review 3 T-6; decision §V4.6 S-12); −5 V preload **open** (K-9) | — |
| S-13 refused start | **firmware** (FW-12) | — |
| S-16 SW4 reverse current | **drawn** (TPS22917; same pins, CT to VIN) | — |
| J-1 temperature trap | **fixed** | — |
| J-2 hold at −20 °C | **drawn and simulated** (SIM-D3, sim/rev4-wpf: 1.33 V margin at a 4.0 V clock, release ≤ 17.4 ms, ≤ 23.1 ms with one bleed part open) | — |
| J-3 bridge-protection test | **drawn and simulated** (SIM-G4); test steps FW-16 **open** (firmware); proves "trips", not "where" (K-12) | — |
| J-4 | = S-2 | — |
| J-5 latch level | **drawn and simulated** at 1,503 V (DEP-C2); T-6 **open** (firmware) | — |
| J-6 open film | requirement (cable ≤ 0.2 µH): SIM-G2 2.64–2.80 kV with the film open | layout |
| J-7 held margin | **drawn and simulated**: 0.69 V | — |
| J-8 shorted-switch survival | **open** (154 °C pessimistic from 70 °C) | O-1 |
| J-9 XFER leakage | **drawn and simulated** (X1: ≤ 12.58 ms with 10 µA at 70 °C) | 1 µF C0G part to be identified |
| J-10 GP02-40 | **open** (supply) | — |
| J-11 open gate clamp | **drawn**; new: the second clamp doubles a leakage never modelled — **open** requirement ≤ 2 µA at 3.5 V, 70 °C (K-6) | — |
| J-12 load test | **drawn and simulated** (SIM-A1: one resistor open changes the on-time by ≤ 3 µs) | on-time 239.7 ms vs 250 ms (K-10) |
| J-13 LT3751 inductance / refresh | **simulated** (SIM-E2): 6.21 s or 7.43 s — **open** (ADI; K-5) | — |
| J-14, J-15, J-16 | **corrected** (contract issue 5) | — |
| J-17 relay coil rise | requirement | no relay exists |
| J-18 515 kΩ | **open** (TI) | — |
| J-19 noise margin | **open** (measurement); FW-20 **firmware** | — |
| J-20 cap bands | figures; whole-sheet-12 nominal 11.43 / 7.76 / 25.13 ms (R4D C1–C3) | — |
| J-21 bounce | **drawn and simulated** (stretcher: ≥ 11.2 ms after any passed bounce) | — |
| J-22 latch noise, power-up | **drawn and simulated** (SIM-C1); first reset ≥ 10 ms after `3V3_SUP` | firmware done |
| J-23 battery protector | WP-E: ≥ 30 A broken within 0.64 ms (SIM-E3), coordination met; ADI minimum **open** | — |
| J-24 net class, coating, comparator ground | requirements on the sheets | layout |
| J-25 edge start; tests at 40–50 V | edge start **simulated** (R4D E1–E4); FW-14 **open** (firmware) | — |
| J-26 sheet 12 as a whole | **simulated** (SIM-D1): delivers both phases; found the rev 0.3 slow-idle fault (fixed on 13, D-G7) | **run at 27 °C only, with ideal gates, an idealised bridge current and a pure-delay relay (review 3, N-2): its logic conclusions stand; its timing margins (e.g. the 11.1 µs re-arm low end) are not shown at −20/70 °C — the calculated lockout band is 9–20 µs** |

### V4.12 Departures of the revision 0.4 redraw, accepted by the design authority

Each package departed from the change order where the order was wrong or incomplete. All are accepted; the
documents now describe the drawn circuit.

| Package | Departure | Why it was right |
|---|---|---|
| WP-B DEP-B1 | `BR_FAULT_N` on two main-controller pins (PE15 TIM1 break, PA1 TIM5 capture) | one pin cannot be both the timer break that forces the bridge commands off and a capture input; budget 84 of 114 |
| WP-C DEP-C1 | R824 10 MΩ `CVK_SNS`–3V3_SUP | an open R820 would otherwise leave the child gate's input floating ("OK" possible) |
| WP-C DEP-C2 | R818 22.6 kΩ: level test at ≈ 1,503 V inside the weekly full charge (not ≈ 300 V) | at 300 V healthy units spanned 290–314 V and partial faults that lift the real trip above 2,200 V passed |
| WP-C DEP-C3 | no default resistor on `OVP_TS1`, `OVP_TS2` | it would bypass one of the two series test FETs (contract R14) |
| WP-D DEP-R4-1 | `K_HOLD` = `RUN_D1M` OR `IDLE_ANY` (one gate) | the ordered wiring would have dropped the relay at the start of every pulse (polarity, contract R13) |
| WP-D DEP-R4-2 | R6237 68 Ω and a 'seen at rest' stretcher on the XFER timer | with 1 µF the ordered timer let a 10–20 µs bounce finish 5–9 ms after it (J-21 worse) |
| WP-D DEP-R4-3 | SN74LV1T32 / SN74LV1T04 on 5V0_SYS, U943 on 3V3_SUP | an LVC gate at 5 V cannot read 3.3 V inputs (contract R12) |
| WP-D DEP-R4-4 | R983 to 3V3_MAIN | no back-powering of U939's rail |
| WP-D DEP-R4-5 | TPS22917 pins as the TPS22918; CT to VIN | the datasheet |
| WP-D DEP-R4-6 | R990 / R991 15 Ω at the translator outputs | edge current ≤ 32–43 mA against the ±50 mA rating; hold margin kept |
| WP-E D1 | U1013 SN74LV1T04 | same threshold error as DEP-R4-3 (the daily test line could have read "no test") |
| WP-E D2 | TPS259850 PG holds the VTRANS-good delay | the charger could start during the eFuse's soft start (start-up hiccup) |
| WP-E D3 | C1027 deleted; R1053, R1058–R1061, C1037–C1040 used | the new eFuse's own components |
| WP-E D4 | R1061 100 Ω / C1040 1 nF on CHARGE | the LT3751's 10 ns minimum CHARGE ramp |
| WP-E D5 | test stops 351.5 / 205.2 V (÷ 5.614) | the change order used the bottom-leg ratio, not the divider ratio |
| WP-F W-4, W-5 | R1131/R1132 and the P2/P3 pilot bleeds as parallel parts | one open part delayed release to 30 ms / 64 ms (contract R16) |
| WP-F D-R4-1…3 | sensor band 5.13–6.35 V; hold −7.69…−10.20 V; SIM-F1 on the rev-0.3 as-drawn netlist | as simulated |
| WP-G D-G1 | R1384 8.87 kΩ (`LSD_OK` upper 21.95–23.0 V) | 9.09 kΩ overlapped the converter's own 22.05 V worst case by 0.6 V; 8.87 kΩ **reduces** the overlap to 0.10 V at the stacked corner, it does not remove it (review 3, T-6) |
| WP-G D-G2, D-G3 | R1387 390 Ω, R1388 6.81 kΩ | the ordered values injected too little to trip the comparators when cold |
| WP-G D-G4…D-G6 | decoupling C6303/C6304; no default on `TI_x_M`; TO-247 MAX footprint | rule R14; the real package |
| WP-G D-G7 | slow idle comparator on its own divider from INA_OUT (R1357 13.3 k, R1396 20.0 k, C1338 22 pF) | as drawn in rev 0.3 every shock would have lost phase 2 (`I_SHOCK`'s 4.7 nF filter on sheet 04 held the detector 11–130 µs) |
| WP-H H-4 | sheet 16 drive taps kept (20 kΩ DPCR + 10 kΩ) | the change order's wording mixed sheets 15 and 16 |


---

## §RC. Root cause: why two design-and-check cycles produced a design that would not shock

**In plain language.** Each part of the circuit was designed and checked carefully, and the firmware passed 578
tests. But the firmware was tested against a computer model of the device that had been written early and never
made to agree with the circuit as it was later drawn. In that model the charger stopped exactly where it was told
to, and the capacitor hardly leaked. The real circuit (as drawn) had neither property. Each team checked its own
side against its own idea of the other side, so the gap between them was never looked at. The tests were
numerous but all asked "does the firmware work with *this model*?", never "does this model match the drawing?".

### RC.1 Causes

| # | Cause | How it showed |
|---|---|---|
| RC-1 | **No single source for system figures.** The leak, the charger behaviour and the timing bands lived in at least five places (the design text, two change orders, the firmware `config.rs`, the plant), each typed by hand | the plant kept 50 MΩ while the drawing went to 2.35 MΩ; the design said 2.80 MΩ and missed three strings; the plant charger had an exact set point that the drawing never had |
| RC-2 | **Tests at nominal, not at the drawn corners.** The four simulator corners varied timing parts but not the charger's stop accuracy or the leak | S-1 appeared only when the reviewer put the two sensors at opposite edges |
| RC-3 | **Contradictions between documents were not checked.** `hal.rs` said the firmware stops the charge on its reading; `rescue.rs` said the charger has its own set point; §B4.4 said the former; the circuit had neither | S-1 |
| RC-4 | **Simulation results not committed and not re-run.** `out/` folders were not kept; figures were copied into the design by hand, including the 27 °C "cold" results | J-1, S-7 |
| RC-5 | **Changes that add a load across the capacitor were nobody's job to add up.** Each sheet added a "small" resistor | S-2, S-8 |

### RC.2 Process changes (adopted in revision 0.4)

1. **`hardware/aed-main/system-figures.toml` is the single table of as-drawn system figures** (issue 1 written
   with this revision; its header states the rules). Every figure has `min/nom/max`, a unit, a source and a status.
   The documents quote it; the firmware's constants and its simulated device are **generated** from it (FW-1: a
   host-only, dependency-free generator writes `aed-types/src/figures.rs`; a test fails if the committed file and
   the table disagree). Changing a value on a sheet that appears in the table means changing the table in the same
   change (contract issue 4 §10).
2. **The standing load is a contract quantity** with a maximum (0.300 µS on the board) and a script
   (`sim/rev4/standing.py`) that reads it straight from the pin tables.
3. **Every simulation folder commits a dated, hashed `out/summary.txt`**, and every figure quoted in a design
   document names its folder; netlists print a temperature proof and check for operating-point fallbacks.
4. **A cross-document check before any revision is called complete:** the integrator lists every statement the
   design, the contract and the firmware's HAL make about who does what (who stops the charge, who holds the
   rail, who resets a latch) and confirms they agree. For revision 0.4 this is §V4.2 and contract §7.
5. **"Does it shock" is a release criterion** (RC.3), run against the figures at their worst corners, not only at
   nominal.

### RC.3 The "does it shock" scenario set (to be implemented as FW-18; plant figures only from the table)

Each scenario runs at **every figure's low corner together, every figure's high corner together, and two mixed
corners**: (i) charger stop high + main sensor reading low + supervisor reading high + τ short + countdown 4 s;
(ii) charger stop low + main high + supervisor low + τ long + countdown 3 s. Each must pass:

| # | Scenario | Pass |
|---|---|---|
| DS-1 | Adult VF, 25 / 80 / 175 Ω, compressions stop at analysis start | first shock delivered; delivered energy within §V4.4's adult band; no `VoltageNotAtPlan`, no `AnalysisInconclusive` |
| DS-2 | Child VF, 25 / 60 / 175 Ω | as DS-1, child band |
| DS-3 | Adult VF with compressions continuing 0–4 s into the analysis | shock at the next decision after hands-off; blind time ≤ initial charge + 0.55 s |
| DS-4 | (v0.4.1, restated) Decision as late as the 12 s analysis limit allows after the stop (≈ 6–8 s after the stop; ≈ 10 s is not reachable, firmware REV4 §4) | final top-up ≤ 0.45 s (or none, if within the hysteresis); shock delivered |
| DS-5 | Countdown stretched to 4 s by the chest check | shock delivered; at-plan holds to the end |
| DS-6 | (v0.4.1, restated) As many shocks as the 2-minute CPR period allows in 1,300 s (≈ 10) at 45 °C ambient | every shock delivered; no hot limit reached |
| DS-7 | Mode disagreement, pole B open, child position | child shock delivered from the firmware-stopped charge (1,152 V reading, v0.4.1); energy within `energy.child_band_firmware_stop` (−9.8…+12.8 %); never above the child gate |
| DS-8 | Pole B shorted, adult position | not ready at switch-on; no shock above 1,251 V |
| DS-9 | One charger string element open | no shock above 2,025 V reading (main stop-miss); a supervisor over-voltage fault or a latched trip are also acceptable outcomes (safe dumps), never a shock; fault reported |
| DS-10 | One spurious OVP trip in the countdown | per Q-62's answer: either one reset then a shock, or CPR guidance; never a shock with a reading above the stop-miss limit |
| DS-11 | Asystole / sinus rhythm with the same corners | no shock (regression) |

A failing scenario blocks the revision, whichever side (circuit or firmware) must change.

### RC.4 What the revision 0.4 round showed (5 December 2026)

**In plain language.** The process changes of RC.2 caught real problems — but the problems were in **my own
change order**. The design authority wrote revision 0.4's change order from the design text and from its own
arithmetic, not from the drawn sheets. Four of its instructions would each have prevented or corrupted shocks if the
packages had drawn them as written; they were caught **only because each package simulated its own sheet as drawn,
and sheet 12 was simulated as a whole for the first time**. A fifth fault, present since revision 0.3, was found the
same way. None of these would have been found by reading, by the rule check, or by the firmware's tests.

| # | Error | Effect if drawn as ordered | Found by |
|---|---|---|---|
| 1 | **D-5 polarity.** "Coil off after done + 1 ms AND NOT idle current" wired to a signal that is active-high "not yet ended" | the relay coil cut at the start of **every** pulse: 3 of 10 ms delivered, the rest into an open relay — no proper shock | WP-D whole-sheet simulation (R4D R3) |
| 2 | **E-8 (and D-1) logic thresholds.** 3.3 V signals into LVC gates supplied at 5 V (VIH ≈ 3.5 V) | the daily charger test could read as "no test" (a full adult charge where the firmware expects 351 V) or leave the gate half on; the SW2a gate could read the child and dry-run inputs wrongly | WP-E and WP-D independently, from the datasheets while drawing |
| 3 | **F-1 single-part release.** One 1 MΩ bleed and one 1 kΩ default as single parts | one open resistor delays the release of a discharge path to 64 ms (a frozen controller) or 30 ms (a lost supply), against 25 ms | WP-F single-fault simulation |
| 4 | **C-2 test level.** Over-voltage level test at ≈ 300 V with a ± 9 V window | healthy units outside the window; partial faults that push the real trip above 2,200 V pass the weekly test — the test would have certified a broken protection | WP-C calculation and simulation |
| 5 | **Rev 0.3's slow idle detector** read `I_SHOCK`, which carries a 4.7 nF filter **on sheet 04** | sheet 12 saw "current with no low side on" for 11–130 µs after phase 1 and ended **every** shock as a fault after phase 1: no second phase, in every shock, since revision 0.3 | WP-D's whole-sheet-12 simulation set the requirement (≤ 9 µs); WP-G simulated sheet 13 against sheet 04's real filter (SIM-G5) |

Smaller order errors of the same kind: the test ratio 5.647 instead of 5.614; injection resistors too large to trip
the comparators when cold; an `LSD_OK` limit inside the converter's own range; the child gate's band; "≈ 11 ms"
release instead of ≤ 20 ms; and, in v0.4 §V4.3 itself, **a claimed strict band order that did not hold** because the
readings' lag and the drawn latch band were not in the arithmetic (found by the firmware's DS-9).

**Why.** RC-1…RC-5 were about the *firmware's* model being kinder than the circuit. This round shows the same
fault one level up: **the design authority's model of the circuit (the design text and its arithmetic) was kinder
than the drawn circuit**, and nothing checked the change order against the sheets before it was issued. Error 5 is
the sharpest case: each sheet was correct on its own; the fault lay in a filter on a third sheet that the signal
happened to pass.

**Process changes (adopted in v0.4.1):**

6. **A change order names, for every net it wires to, the net's drawn polarity and the receiving part's input
   thresholds**, read from the pin tables and datasheets (contract R12, R13).
7. **Every package simulates its sheet as drawn, including every load and filter that other sheets put on its
   inter-sheet nets**, and the integrator runs a boundary list: for each net that carries timing or a threshold, the
   driver, every reader and every filter on it, on whatever sheet.
8. **Single-part-open checks for every timing that a safety rule bounds** (release, caps, detectors) (contract R16).
9. **Band-ordering arithmetic includes the reading lag and is re-run from the drawn bands** by a script that reads
   `system-figures.toml` and fails on a mismatch (`sim/rev4/bands.py`, 0 mismatches at issue 2).
10. **The design authority's change order is reviewed against the sheets by a package before it is issued**, not
    only after: each package gets the order in draft and reports "cannot be drawn as written" items first.

### RC.5 What the third review showed (5 December 2026)

The third review found no new error in the drawn circuit, but two consistency defects of exactly the RC-1 kind,
one level later: **the design document moved its limits and said the firmware had followed, and it had not**
(T-1: the firmware's figures were one issue behind, its own guard test failed, and "601 tests pass" had been run
against the old figures); and **the contract and several sheet notes still carried superseded figures**, including
a self-test level (≈ 302 V) that the drawing had abandoned (T-5). Both are the design authority's: the v0.4.1 pass
corrected the documents it was reading and did not grep everything else. **Process changes:** (11) a superseded
figure is searched for in every document and every sheet note before a revision is called complete (the search
script used for review 3 is in the design authority's scratch area; to be added to `tools/` with the next revision);
(12) the documents never state firmware behaviour as done until the firmware commit that does it is named; (13) the
firmware's `aed-figgen --check` runs whenever the figures table changes (K-23).
