# sim/rev5-wpc — SIM-C5: `CHILD_V_OK` at power-up (sheet 08 as drawn)

**NOT FOR CONSTRUCTION — unreviewed design.** Simulated results [SIM] with hand-built models (ngspice 42); nothing
has been built or measured. Nothing here is safe or ready for use on a person or animal.

**Question (change order `capture-notes/rev5-changes.md` C5-2).** TI deleted the TLV9031's power-on-reset feature
(SNOSDA3H rev H, Nov 2025). With the storage capacitor charged above the child ceiling and 3V3_SUP rising, for how long
can U805's output `CHILD_V_OK` read "OK" (below the ceiling) when it is not?

**Model** (`cvk_powerup.cir`, from `../rev4-wpc/cvk_gate.cir`): the `cvk` group as drawn (R820 10 k, C814 100 nF,
R824 10 M, R821/R822 10 k, R823 4.99 M, R981 100 k load); U805 output forced to the rail while 3V3_SUP < 1.65 V and
for 30 µs (also 300 µs) after; VREF_S up at once (pessimistic); C814 empty at the start; the supervisor tap reaches
U804 through R801 100 k / C801 10 nF, and while 3V3_SUP is off the unpowered OPA388's input ESD diode holds C801 at
about one diode drop (the R801 note on the sheet already counts on this clamp). `clamp=0` removes it (the change
order's assumption). 3V3_SUP ramps 0 → 3.3 V in 0.1 ms or 5 ms. Read threshold 0.8 V (also 1.6 V). 25 °C; nominal
parts and a "HIGH" corner (every tolerance raising the ceiling, 1,262.7 V [CALC]).

**Results** (`out/summary.txt`; time after 3V3_SUP is up, 3.135 V; fast ramp is the worst):

| Capacitor | nominal | HIGH corner |
|---|---|---|
| 2 V above that unit's own ceiling | 10.4 ms | 10.4 ms |
| 5 V above | 9.0 ms | 9.0 ms |
| 10 V above | 8.0 ms | 8.0 ms |
| 1,270 V | 7.0 ms | 8.5 ms |
| 1,300 V | 5.6 ms | 6.0 ms |
| 1,600 V | 2.9 ms | 3.0 ms |
| 2,000 V | 2.1 ms | 2.1 ms |
| 2,140 V | 1.9 ms | 2.0 ms |
| 1,300 / 2,140 V without the input clamp | 3.2 / 0.8 ms (= DA5's 3.3 / 0.9 ms) | — |
| 1,200 V (below the ceiling, control) | reads OK throughout (correct) | — |

The power-on time (30 or 300 µs) and the read threshold (0.8 or 1.6 V) do not change the result: the window is set
by the inputs settling, not by the comparator. The window grows without limit as the capacitor approaches the ceiling
(an exponential approach), but there the over-ceiling energy is negligible.

**Why longer than the change order's 3.3 ms:** the change order counted only R820/C814 (1 ms). The tap filter
R801/C801 (1.5 ms) starts from the clamped ≈ 0.56 V and must recover first.

**Traps checked:** no operating-point fallback in any run; temperature printed back (25 °C); measurements use the
last falling crossing (`fall=last`), so the forced-high start is not mistaken for the answer.
