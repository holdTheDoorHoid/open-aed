**NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.**

# SIM-A1: battery load timer with R112 ∥ R118 (revision 0.4, change order A-1, finding J-12)

Written with AI assistance, 5 December 2026. ngspice 42. Run: `bash run.sh` (JOBS cores; 99 cases). Results:
`out/summary.txt` (dated, hashed; committed). Per-case netlists and logs under `out/cases/` are not committed.

## What is simulated

Sheet 01 of `specs/01_power_battery.toml` as drawn in revision 0.4: BAT_LOAD_EN → C108 2.2 µF → LT_NODE; D101 BAS116 +
R111 78.7 k to ground; R117 4.7 M; **R112 9.31 M ∥ R118 9.31 M** into LT_IN; TLV7031 behavioural model with the input
clamp to V− (diode LT_IN→GND); R113/R114/R116/R115; Q103 and 2 × 0.40 Ω. Models are those of `../logic-relay/models/behavioural.lib`
(hand-built from datasheet figures; no maker model). Comparator output resistance, own hysteresis (5 mV) and the pin driver
(25 Ω) are [EST].

Three configurations: both fitted; R112 open (R118 alone); R118 open (R112 alone).

* Stuck high (one rising edge held): on-time at −20, 27 and 70 °C, each at three tolerance corners.
  Fast = C108 ×0.765, R111 −1 %, comparator offset +8 mV, R113 −1 % / R114 +1 %; slow = C108 ×1.265, R111 +1 %, offset −8 mV,
  R113 +1 % / R114 −1 %.
* Toggled line (the case R112 exists for): average power in the two load resistors at 0.2, 0.5, 1, 2, 10, 100 Hz and
  10 / 25 / 50 % duty, 27 and 70 °C, nominal values, both fitted and R112 open (R118 open is electrically the same
  circuit and was run only for the stuck-high case).

## Traps checked

* `option temp` is set after `reset`. Proof: every result line prints the forward voltage of an isolated BAS116 at 1 mA:
  0.979 V at −20 °C, 0.941 V at 27 °C, 0.905 V at 70 °C.
* No result is read during start-up: the first edge is at 10 ms; the stuck-high result is the crossing of the load
  current through 5 A (both edges, after the edge); toggled-line averages start 3–6 s into the run (≥ 0.6 of a
  period at 0.2 Hz is included; windows are 18 s at ≤ 2 Hz, 5 s above).
* Every run was checked for "transient op", "gmin/source stepping failed", "singular matrix", "timestep too small": none
  (the script would print a WARNING; there are none). Every case produced a RESULT line and reached its end time.
* Swept parameters are printed back in each result line (temperature, corner factors, R112/R118 values, f, duty).
* `TBV1` is not used; no `alterparam`/`foreach` (one netlist per case).

## Results [SIM]

| | −20 °C | 27 °C | 70 °C |
|---|---|---|---|
| fast / nominal / slow corner, both fitted (ms) | 135.2 / 183.0 / 239.7 | 129.1 / 174.7 / 228.6 | 124.0 / 167.6 / 219.2 |

* **One part open changes the on-time by at most 3 µs** at every temperature and corner (R112 open and R118 open give
  identical values: the cases are the same circuit). The comparator input stays defined and the timer ends the load.
* Overall band over all corners and −20…70 °C: **124.0–239.7 ms**. The change order expected "124–220 ms"; that was the
  issue-2 band and did not include the temperature effect of D101 (the decay ends near D101's forward voltage, which is
  higher in the cold) or the comparator offset and divider tolerances together. The upper edge is **10 ms under the contract's
  250 ms** (all tolerances stacked at −20 °C). Pulse energy at 240 ms: 43 W × 0.24 s = 10.3 J per resistor [CALC],
  beyond the Bourns graph (existing doubt, WP-A rev 0.3).
* Toggled line: **at most 0.64 W** average (0.2 Hz, 10 % duty, both fitted; 0.36 W with R112 open); ≤ 0.30 W at 25 % duty;
  **no more than 1e-12 W from 0.5 Hz upward** at 10–50 % duty, at 27 and 70 °C. Compare issue 3 (4.7 M alone): ≤ 0.77 W [SIM rev 0.3],
  and 100 k: 10–14.5 W. The change to 4.655 M ∥ made no measurable difference to the protection.

## Not covered

Both R112 and R118 open together (double fault): LT_IN floats as in issue 2. Comparator input bias (2 pA typ., 0.13 nA at
85 °C) × 9.31 M = 1.2 mV [CALC], not simulated. A real TLV7031 clamp (series resistance, leakage) differs from the ideal diode.
