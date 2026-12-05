#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-F revision 0.4 check runs of sheet 11_hv_storage AS DRAWN (ngspice 42, batch mode). See notes.md.
#   held_margin_wpf.cir   "held" sensor thresholds (MMSZ4688) at -20 / 27 / 70 C, lowest and highest corners
#   hold_wpf.cir          template; the case lists below are run by run_cases.sh:
#     out/hold.txt        SIM-D3 (WP-F half): hold at every corner, time to "held" from cold, 1 ms gap
#     out/release.txt     SIM-D3: release for clock stopped low / high, 5V0_SYS lost, controller rail lost
#     out/other.txt       OVP force, 5V0_SYS sag, F-2 clamp comparison, R1133 option
#     out/faults.txt      single faults of the new and changed parts (F-1, F-2)
#   stack_static_f1.cir   SIM-F1 (template; f1_cases.py writes and runs the cases): static sharing with steering-diode leakage 0-50 uA, rev 0.4 hold and clamps
#   ../rev4/standing.py   standing load across HV_CAP_P (copied to out/standing.txt)
#   run_r990.sh           AFTER R990: the same checks with WP-D's 15 ohm R990/R991 at the translator output
#                         (out/r990.txt); every other file here is BEFORE R990 (r990 = 0)
# Every result line prints its temperature and a BAT54 probe that proves it reached the models; aborted runs are
# re-run once with Gear integration and are otherwise printed as void, never as a result. Writes out/summary.txt
# (dated, with the git commit and a hash of the netlists).
set -u
cd "$(dirname "$0")"
mkdir -p out
command -v ngspice >/dev/null || { echo "ngspice not found" >&2; exit 1; }
jobs=${1:-4}

AGED="kcap=0.7 ctrp=2.5 isl=1.57e-14 bz=4.94 tbv=1.79e-4"     # pump capacitors 70 %, CTR 250 %, max MMSZ4688, high LED VF
NEW="kcap=1.0 ctrp=100 isl=1.41e-13 bz=4.47 tbv=1.79e-4"      # fresh capacitors, CTR 10,000 %, min MMSZ4688, low LED VF
NOM="kcap=1.0 ctrp=5 isl=4.7e-14 bz=4.7 tbv=1.79e-4"
COLD="tc=-20 vc=-1.78 idk=0.2u idkovp=0.2u itv=0.1u"
ROOM="tc=27 vc=-2.0 idk=0.2u idkovp=0.2u itv=1u"
HOT="tc=70 vc=-2.22 idk=20u idkovp=20u itv=20u"
# translator B port (SCES515N limits; strong = 6 ohm [EST typical])
W40="vcc=4.0 rh=25 rl=22.9"; W475="vcc=4.75 rh=21.9 rl=17.2"; W55="vcc=5.5 rh=21.9 rl=17.2"; S55="vcc=5.5 rh=6 rl=6"
tname() { case "$1" in "$COLD") echo cold ;; "$ROOM") echo room27 ;; *) echo hot ;; esac; }

{
  for T in "$COLD" "$ROOM" "$HOT"; do t=$(tname "$T")
    for v in 40 475 55; do eval "W=\$W$v"
      for f in 1.35k 1.65k; do echo "H_${t}_aged_${v}_${f}_pilot2.0|$T $W fclk=$f vp=2.0 mode=0 $AGED"; done; done
    echo "H_${t}_fresh_S55_1.35k_pilot0.5|$T $S55 fclk=1.35k vp=0.5 mode=0 $NEW"
  done
  echo "H_room27_nom_5.0V_1.5k_pilot1.2|$ROOM vcc=5.0 rh=12 rl=10 fclk=1.5k vp=1.2 mode=0 $NOM"
  for v in 3.5 3.75; do echo "H_cliff_cold_aged_${v}V_1.65k_pilot2.0|$COLD vcc=$v rh=25 rl=22.9 fclk=1.65k vp=2.0 mode=0 $AGED"; done
  echo "H_cold_aged_40_2.0k_pilot2.0|$COLD $W40 fclk=2k vp=2.0 mode=0 $AGED"
  echo "H_cold_aged_40_duty40_pilot2.0|$COLD $W40 fclk=1.35k duty=0.4 vp=2.0 mode=0 $AGED"
} > out/hold.list

{
  for T in "$COLD" "$ROOM" "$HOT"; do t=$(tname "$T")
    for p in aged fresh; do
      if [ $p = aged ]; then X="$W40 $AGED"; else X="$S55 $NEW"; fi
      echo "R_${t}_${p}_m1_stopLOW|$T $X fclk=1.35k vp=0.5 mode=1"
      echo "R_${t}_${p}_m2_stopHIGH|$T $X fclk=1.35k vp=0.5 mode=2"
      echo "R_${t}_${p}_m3_5V0lost_1ms|$T $X fclk=1.35k vp=0.5 mode=3 tf=1m"
      echo "R_${t}_${p}_m3_5V0lost_20ms|$T $X fclk=1.35k vp=0.5 mode=3 tf=20m"
      echo "R_${t}_${p}_m4_ctrlrail_lost_high|$T $X fclk=1.35k vp=0.5 mode=4 hh=1"
      echo "R_${t}_${p}_m4_ctrlrail_lost_low|$T $X fclk=1.35k vp=0.5 mode=4 hh=0"
    done
    echo "R_${t}_fresh_m2_stopHIGH_pilot2.0_1.65k|$T $S55 $NEW fclk=1.65k vp=2.0 mode=2"
  done
} > out/release.list

{
  echo "O_hot_OVPforce_freshpump_agedopto|$HOT $S55 kcap=1.0 ctrp=2.5 isl=1.57e-14 bz=4.47 tbv=1.79e-4 fclk=1.65k vp=2.0 mode=5"
  echo "O_cold_OVPforce_freshpump_agedopto|$COLD $S55 kcap=1.0 ctrp=2.5 isl=1.57e-14 bz=4.47 tbv=1.79e-4 fclk=1.65k vp=2.0 mode=5"
  for s in 4.0 3.5 3.0 2.5; do
    echo "O_cold_aged_sag_to_${s}V|$COLD $W475 fclk=1.35k vp=2.0 mode=6 vsag=$s $AGED"
    echo "O_hot_aged_sag_to_${s}V|$HOT $W475 fclk=1.35k vp=2.0 mode=6 vsag=$s $AGED"
  done
  # F-2: rev-0.3 single clamp (ntvs=1) against the drawn pair, and the pair at 4x the leakage / capacitance bounds
  for n in 1 2; do
    echo "C_ntvs${n}_hot_fresh_m2|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=2 ntvs=$n"
    echo "C_ntvs${n}_cold_aged_m3_1ms|$COLD $W40 $AGED fclk=1.35k vp=0.5 mode=3 tf=1m ntvs=$n"
    echo "C_ntvs${n}_cold_aged_40_hold|$COLD $W40 $AGED fclk=1.65k vp=2.0 mode=0 ntvs=$n"
  done
  echo "C_ntvs2_x4bound_hot_fresh_m2|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=2 ctv=2n itv=80u"
  echo "C_ntvs2_x4bound_hot_aged_40_hold|$HOT $W40 $AGED fclk=1.65k vp=2.0 mode=0 ctv=2n itv=80u"
  # R1133 at 33 ohm (option): edge current and amplitude margin
  echo "Q_R1133_33_hot_fresh_S55_hold|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=0 r1133=33"
  echo "Q_R1133_33_cold_fresh_S55_hold|$COLD $S55 $NEW fclk=1.35k vp=0.5 mode=0 r1133=33"
  echo "Q_R1133_33_cold_aged_40_1.65k|$COLD $W40 $AGED fclk=1.65k vp=2.0 mode=0 r1133=33"
  echo "Q_R1133_33_cold_aged_3.75_1.65k|$COLD vcc=3.75 rh=25 rl=22.9 $AGED fclk=1.65k vp=2.0 mode=0 r1133=33"
  echo "Q_R1133_33_hot_fresh_m2|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=2 r1133=33"
  echo "Q_R1133_33_cold_aged_m3_1ms|$COLD $W40 $AGED fclk=1.35k vp=0.5 mode=3 tf=1m r1133=33"
} > out/other.list

{
  # R1131 || R6133 (2 x 2.0 k, W-4): one open (2 k) or shorted; with the single 1 k of the change order open (both)
  for m in "1" "3 tf=1m" "4 hh=1" "4 hh=0"; do ml=$(echo "$m" | tr ' =' '__')
    echo "F_R1131open_cold_aged_m${ml}|$COLD $W40 $AGED fclk=1.35k vp=0.5 mode=$m rpda=1e12"
    echo "F_R1131open_hot_fresh_m${ml}|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=$m rpda=1e12"
    echo "F_asorder_single1k_open_hot_fresh_m${ml}|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=$m rpda=1e12 rpdb=1e12"
  done
  echo "F_R1131short_cold_aged|$COLD $W40 $AGED fclk=1.35k vp=2.0 mode=0 rpda=0.01"
  echo "F_R1133short_hot_fresh_S55_hold|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=0 r1133=0.01"
  echo "F_R1133short_hot_fresh_m2|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=2 r1133=0.01"
  echo "F_R1133open_cold_aged|$COLD $W40 $AGED fclk=1.35k vp=2.0 mode=0 r1133=1e12"
  # pilot-pump bleeds: R6123 (P1) single 1 M; R6124 one of two 2.0 M (W-5); R6125 one of three 3.0 M (W-5); and the
  # change order's single 1 M on P2 or P3 open (the whole group open) for comparison
  for k in rpb1 rpb2a rpb3a asorder asorder2; do
    case $k in rpb1) n=R6123; o="rpb1=1e12"; s="rpb1=0.1" ;; rpb2a) n=R6124; o="rpb2a=1e12"; s="rpb2a=0.1" ;;
      rpb3a) n=R6125; o="rpb3a=1e12"; s="rpb3a=0.1" ;; asorder) n=asorder_P3_single1M; o="rpb3a=1e12 rpb3b=1e12 rpb3c=1e12"; s="" ;;
      asorder2) n=asorder_P2_single1M; o="rpb2a=1e12 rpb2b=1e12"; s="" ;; esac
    for c in "hot_fresh|$HOT $S55 $NEW fclk=1.35k vp=0.5" "room27_fresh|$ROOM $S55 $NEW fclk=1.35k vp=0.5" "cold_aged|$COLD $W40 $AGED fclk=1.35k vp=0.5" "hot_fresh_pilot2.0|$HOT $S55 $NEW fclk=1.65k vp=2.0"; do
      cl=${c%%|*}; cp=${c#*|}
      for m in "1" "2" "3 tf=1m" "4 hh=1"; do ml=$(echo "$m" | tr ' =' '__')
        echo "F_${n}open_${cl}_m${ml}|$cp mode=$m $o"; done
    done
    [ -n "$s" ] && echo "F_${n}short_cold_aged_hold|$COLD $W475 $AGED fclk=1.35k vp=2.0 mode=0 $s"
    [ -n "$s" ] && echo "F_${n}short_hot_fresh_m2|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=2 $s"
  done
  echo "F_zener2_SHORT_cold_aged_40|$COLD $W40 $AGED fclk=1.5k vp=2.0 mode=0 z2=1"
  echo "F_zener2_SHORT_cold_aged_55|$COLD $W55 $AGED fclk=1.5k vp=2.0 mode=0 z2=1"
  echo "F_zener2_SHORT_hot_new_S55|$HOT $S55 $NEW fclk=1.5k vp=0.5 mode=0 z2=1"
  echo "F_zener2_SHORT_hot_new_S55_m1|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=1 z2=1"
  echo "F_zener2_OPEN_cold_aged_55|$COLD $W55 $AGED fclk=1.5k vp=2.0 mode=0 z2=2"
  echo "F_D1135open_cold_aged_m3|$COLD $W40 $AGED fclk=1.35k vp=0.5 mode=3 tf=1m ntvs=1"
} > out/faults.list

ngspice -b held_margin_wpf.cir > out/held_margin_wpf.log 2>&1
grep '^HM' out/held_margin_wpf.log > out/held_margin.txt
for n in hold release other faults; do
  echo "== $n"
  bash run_cases.sh out/$n.list out/$n.txt "$jobs"
  echo "   $(grep -c '^WPF' out/$n.txt) results, $(grep -c -E 'ABORTED|FAILED|NOT APPLIED' out/$n.txt) void"
done
python3 -I f1_cases.py "$jobs" > out/stack_static_f1.txt
python3 -I ../rev4/standing.py > out/standing.txt
bash run_r990.sh "$jobs"
python3 -I summarise.py > out/summary.txt
echo "done: out/summary.txt"
