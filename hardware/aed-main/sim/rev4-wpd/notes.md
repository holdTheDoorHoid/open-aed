**NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.**

# WP-D revision 0.4: sheet 12 simulated as a whole, the SW2a gate, the hold drive

5 December 2026, ngspice 42 and Python (standard library), written with AI assistance by the WP-D capture engineer
for change order `capture-notes/rev4-changes.md` (SIM-D1, SIM-D2, SIM-D3 WP-D half). Every number is **simulated
with hand-built behavioural models** written from datasheet figures (no maker's model). Nothing here has been built
or measured, nothing here is safe or ready for use on a person or animal, and nothing here is an instruction to build
or power anything. The results and what they mean are in `capture-notes/WP-D.md` §12.

Run: `bash run.sh` (JOBS=n parallel ngspice runs, default 4; 20–60 minutes depending on load). Results:
`out/summary.txt` (committed; dated header with the hashes of both pin tables and of the simulation sources).

## Files

| File | What |
|---|---|
| `gen12.py` | turns `specs/12_bridge_logic.toml` into a SPICE netlist part by part, wired by the pin table (nothing hand-wired). Options for tolerance corners, stuck-at forcing of a net, and the change order's literal D-5 wiring (to show it fails) |
| `models.lib` | behavioural LVC gates and Schmitt gates, TLV7031, TPS3840, TLV75533; D flip-flops as XSPICE `d_dff` behind adc/dac bridges |
| `sim12.py` | the bench (what sheets 04, 05, 09, 13, 14 do to sheet 12) and the run / waveform helpers |
| `cases12.py` | SIM-D1: the cases and how each is judged (`out/sim_d1.txt`) |
| `xfer_d4.sh` | the XFER timer alone, D-4 as ordered vs as drawn, bounce and leakage sweeps (from `../rev3-wpd/xfer_bounce.cir`) |
| `gate09.py` | SIM-D2: the SW2a enable of sheet 09 read from `specs/09_interlock.toml`, every single fault, voltage levels at three supply corners (`out/sim_d2.txt`) |
| `d3.sh` | SIM-D3: `../rev3-fix/hold_fix.cir` driven by the translator and the 15 Ω resistor drawn on sheet 09 (`out/sim_d3.txt`) |
| `peek.py` | helper: judges finished SIM-D1 cases while the rest are still running |

## Simulator traps and how they were handled

- Temperature is set after `reset` (`option temp=` in the control block) and every SIM-D1 / SIM-D3 result line prints
  a diode probe (BAS116 at 100 µA: 0.826 V at 27 °C, 0.774 V at 70 °C; BAT54 at 1 mA in SIM-D3) as proof.
- SIM-D1 starts from zero (`tran ... uic`): there is no operating point, so none can fall back. Every run is checked
  to have reached its end time (`INCOMPLETE` otherwise) and every log is searched for operating-point fallbacks.
- `==` inside B-source expressions (ngspice 42; found by WP-F in `../rev3-fix/hold_fix.cir`): none in these files;
  `d3.sh` uses a copy of the rev3-fix template with every `x==N` replaced by `abs(x-N)<0.5`, and stops if any `==`
  is left.
- A purely analog flip-flop model let the self-holding start latch (Q̄ wired to its own PRE̅) jump to its other stable
  state in one large time step (found by case E2). The flip-flops are now XSPICE event-driven models; all cases were
  re-run with them.
- `TBV1` is not used anywhere.

## Limits of the models

- Gates are ideal apart from their thresholds, a ≈ 4 ns delay and a 25 Ω output; input leakage is not modelled
  except where it was swept before (`../rev3-wpd`). Timer bands across all tolerances are in `../logic-relay` and
  `../rev3-wpd`; SIM-D1 runs the drawn values with the corners named in each case.
- Sheet 13's current detectors and the bridge are idealised (30 A while a high side and the opposite low side are on;
  slow detector = a pure delay, swept). The INA240's real recovery from overload is unknown.
- The relay is a pure delay (operate 15.9 / 18.4 ms, release 3 ms [EST]); a relay that is re-energised within its own
  operate time is not modelled correctly (affects only case R3's phase-2 figure, which is marked as such).
- SIM-D2 is a Python evaluation with voltage levels and datasheet thresholds, not a circuit simulation; back-powering
  with a rail off is argued from datasheet statements (Ioff, clamp structure), not simulated.
- SIM-D3 uses the sheet-11 values ordered in WP-F F-1, not a drawn sheet 11 (redrawn in parallel by WP-F).
