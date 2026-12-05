**NOT FOR CONSTRUCTION — unreviewed design. Simulated and calculated results; models as stated; nothing has been built or measured.**

# WP-E revision 0.4 checking runs (sheet 10_hv_charger)

4–5 December 2026, ngspice 42 and Python 3 (standard library only), written with AI assistance. Hand-built
models; no maker model (ADI's LT3751 model is encrypted for LTspice only; TI publishes no ngspice TPS25985 model
that was used). Nothing here is safe or ready for use on a person or animal, and nothing here is an instruction to
build, power or test anything. Discussion and conclusions: `../../capture-notes/WP-E.md`, section "Revision 0.4".

Run: `bash run.sh` (15–25 minutes; `JOBS=n` parallel cases; `RESUME=1` re-uses logs of unchanged cases). Results:
`out/summary.txt` (dated, file hashes) and `out/bands_wpe.txt`; both are committed (RC-4). Per-case netlists and
logs in `out/cases/` are not.

| File | Change order item | What it settles |
|---|---|---|
| `bands_wpe.py` | E-4, item 2 of the brief | [CALC] adult and child stop bands from the drawn parts (tolerance, TCR over −20…+60 °C ambient / +70 °C parts, reference, comparator offset and bias, hysteresis, tap lag, one switching cycle), test stops, the stray-capacitance limit for chatter, the stop voltage after each single fault |
| `stop_e1.cir` | SIM-E1 | the drawn stop circuit in a transient: band corners, overshoot, the readbacks, re-arm and restart after the stop with and without the firmware lowering `CHG_RUN`, switching noise coupled onto the tap at 30–43 kHz, the `CHG_TEST` ratio (with FET leakage) |
| `charge_time_e2.cir` | SIM-E2 | charge time to the stops with the LT3751 one-shot ("refresh") clock, two readings of the datasheet |
| `efuse_e3.cir` | SIM-E3 | TPS259850 start-up, no false trip while charging, breaker and fast trip times, input spike against the 20 V rating |

## What each model leaves out

- **SIM-E1.** The LT3751 and the flyback are represented from the capacitor's side only: a train of cycles at
  30–43 kHz, each delivering (power)/(frequency), started only if CHARGE was high at the cycle start and always
  completed (an XSPICE flip-flop). The comparators are ideal with offset and a 100 ns delay; the logic gates ideal.
  The reference error is one lumped number. Noise is injected as the secondary winding's swing through a stray
  capacitance straight onto `CHG_VS` (the worst place); coupling into the string's upper nodes is not modelled.
  Self-heating and voltage coefficient of the string (≈ 0.004 %, in `bands_wpe.py`) are not in the transient.
- **SIM-E2.** As `../rev3-wpe/charger_rev3.cir`: transformer loss as a 90 % factor (the T1001 requirement), not a
  transformer model; core loss, winding AC resistance, minimum on/off times and VTRANS ripple not modelled. The
  clock's effect in reading B is an event model of the datasheet's words, not of the chip.
- **SIM-E3.** The eFuse is behavioural (ramp, start-up limit, breaker timer, fast trip, latch) from SLVSGG3A
  figures. Battery, wiring and capacitor parasitics are estimates. The TVS figures are from memory (datasheet not
  opened). The LT3751 is a current sink with the primary current's shape.

## Traps checked

- Temperature is set after `reset` (`option temp=`) and every SIM-E1 result prints the temperature read back from
  a probe resistor with a 1e-3/K coefficient (`T=` field). SIM-E2 and SIM-E3 have no temperature-dependent element
  (their corners are parameters).
- No result is read during start-up: SIM-E1 starts each run 7–20 V below the stop with the tap filter, reference
  and logic initialised to their steady values; the first ms are not used for any reading. SIM-E3 reads trip and
  current figures only in the second half of the run or after the fault time.
- No `TBV1`; no diode breakdown temperature coefficient is relied on.
- Every swept parameter is printed back in the result label (`[...]`).
- `run.sh` greps each log for operating-point fallbacks and prints a WARNING under the result; a run that ends
  early prints `RUN ABORTED ... void`.
- ngspice control-language comparisons use `gt`/`lt`: `>` and `<` are taken as file redirections there (found
  while writing these netlists: the first version wrote files called `0.9` instead of counting edges).
