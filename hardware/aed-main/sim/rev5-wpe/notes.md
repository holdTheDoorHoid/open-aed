# sim/rev5-wpe — SIM-E5: the charger's own stop while 5V0_SYS comes up (sheet 10 as drawn)

**NOT FOR CONSTRUCTION — unreviewed design.** Simulated results [SIM] with hand-built models (ngspice 42); nothing
has been built or measured. Nothing here is safe or ready for use on a person or animal.

**Question (change order `capture-notes/rev5-changes.md` E5-1).** TI deleted the TLV9031's power-on-reset feature
(SNOSDA3H rev H). The adult and child stop comparators U1008/U1009 run on 5V0_SYS. While 5V0_SYS rises with the
capacitor already charged: can CHARGE rise, does a charge stop at once above the stop, and how long can
`CHG_STOP_A_N` / `CHG_STOP_C_N` read "not stopped" while the capacitor is above the stop?

**Model** (`stop_powerup.cir`, from `../rev4-wpe/stop_e1.cir`): the 14 × 2.87 MΩ string, 2 × 102 k bottom leg,
R1045 237 k with the two test FETs, C1028 10 nF, REF3425 (no start-up delay: pessimistic), both comparators with
their hysteresis resistors, the selector and AND, R1061/C1040, the VTRANS-good delay R1009/C1013/D1006 and U1004 (Schmitt
VT+ = 0.478 × 5V0_SYS), the readbacks (open drain, pulled up to 3V3_MAIN which is up from t = 0), and the LT3751 as
a cycle source allowed only while CHARGE > 0.9 V and VCC = 5V0_SYS > 4.66 V (UVLO2 minimum). Worst-case inputs as
ordered: CHG_RUN, CHG_SESSION and CHARGE_EN high from t = 0; VTRANS already good (PG gating ignored). Comparators forced
HIGH ("below the stop") below 1.65 V of supply and for 30 µs (also 300 µs) after.

**What the drawn sheet does at power-up that the change order did not mention.** With 5V0_SYS off, `CHG_TG` has no
supply (U1013 unpowered, R1047 pulls up to the dead rail), so the test FETs are OFF and R1045 is in the bottom leg:
`CHG_VS` sits at Vcap / 140.51 instead of Vcap / 788.84. So at power-up `CHG_VS` falls from a high value and the
comparators read "at the stop" from the moment they are valid. Two starting values were run: `init=1` = that drawn
value (7.1 V at 1,000 V, 14.2 V at 2,000 V); `init=0` = 0 V (pessimistic: what a clamp on `CHG_VS` would give).
The drawn value exceeds the TLV9031's 6 V absolute input maximum (problem E5-P1 in the capture notes); the model does
not represent behaviour above 6 V.

**Results** (`out/summary.txt`; 38 runs; no operating-point fallback; temperature 25 °C printed back):

| | 1 ms ramp | 2.35 ms (drawn soft start) | 20 ms ramp |
|---|---|---|---|
| CHG_G1 first high (from t = 0; ramp starts at 0.1 ms) | 2.05 ms | 2.81 ms | 3.35 ms (5V0_SYS only ≈ 0.8 V) |
| LT3751 enabled with the capacitor above the selected stop, as drawn | 0 | 0 | 0 |
| same, `CHG_VS` from 0 V (not as drawn) | 0.07 ms at 2,000 V adult (≤ 3 cycles, < 0.02 V); 0 otherwise | 0 | 0 |
| readbacks "not stopped" while above the stop, as drawn | 0.46 ms | 0.91 ms | 6.73 ms |
| same, `CHG_VS` from 0 V | ≤ 2.12 ms | ≤ 1.28 ms | 6.73 ms |
| empty or 1,000 V capacitor (below both stops) | charges normally | charges normally | charges normally |

**Findings.**
1. The change order's "CHG_G1 needs VTRANS good and the ≥ 1 ms delay" is true only once 5V0_SYS is up: U1004's delay
   RC and its Schmitt threshold both run from 5V0_SYS, so with a slow ramp CHG_G1 rises when 5V0_SYS is ≈ 0.8 V
   (below the logic's specified range). What then keeps the charger off is the LT3751's own VCC lockout (UVLO2).
2. As drawn, the charger was never enabled above the stop in any case. The protection comes from the unpowered ratio
   (point above) and UVLO2, not from VREF_C being slow (VREF_C was modelled with no delay).
3. The readbacks read "not stopped" until 5V0_SYS passes 1.65 V plus the power-on time; the main must not use them
   until 5V0_SYS is up (FW5-3's ≥ 10 ms after `EN_5V0` is met with the drawn 2.35 ms soft start).
