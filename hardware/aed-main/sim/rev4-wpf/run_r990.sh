#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# Follow-up after WP-D added R990 / R991 15 ohm in series at the translator outputs on sheet 09 (answer to WP-F rev-0.4
# problem 3). Same template (hold_wpf.cir) with r990=15; the run.sh results (r990=0) are the "before R990" set.
#   out/r990.txt   hold at -20/27/70 C, aged, clock 4.0-5.5 V; lock-out edge; time to held; release; peak current
# Translator corners: weak = SCES515N limits (25/22.9 ohm at 4.0 V, 21.9/17.2 ohm at >= 4.5 V), typical = 10 ohm
# (WP-D's estimate), strong = 6 ohm [EST]. Series path = translator + R990 15 ohm + R1133 22 ohm (r1133 option R_*).
set -u
cd "$(dirname "$0")"
mkdir -p out
jobs=${1:-4}
AGED="kcap=0.7 ctrp=2.5 isl=1.57e-14 bz=4.94 tbv=1.79e-4"
NEW="kcap=1.0 ctrp=100 isl=1.41e-13 bz=4.47 tbv=1.79e-4"
NOM="kcap=1.0 ctrp=5 isl=4.7e-14 bz=4.7 tbv=1.79e-4"
COLD="tc=-20 vc=-1.78 idk=0.2u idkovp=0.2u itv=0.1u"
ROOM="tc=27 vc=-2.0 idk=0.2u idkovp=0.2u itv=1u"
HOT="tc=70 vc=-2.22 idk=20u idkovp=20u itv=20u"
S55="vcc=5.5 rh=6 rl=6"
weak() { case $1 in 3.*) echo "vcc=$1 rh=25 rl=22.9" ;; 4.0|4.25) echo "vcc=$1 rh=25 rl=22.9" ;; *) echo "vcc=$1 rh=21.9 rl=17.2" ;; esac; }
tname() { case "$1" in "$COLD") echo cold ;; "$ROOM") echo room27 ;; *) echo hot ;; esac; }
K="r990=15"
{
  for T in "$COLD" "$ROOM" "$HOT"; do t=$(tname "$T")
    for v in 4.0 4.75 4.9 5.5; do for f in 1.35k 1.65k; do
      echo "K_H_${t}_aged_${v}V_${f}_pilot2.0|$T $(weak $v) fclk=$f vp=2.0 mode=0 $AGED $K"; done; done
    echo "K_H_${t}_fresh_S55_1.35k_pilot0.5|$T $S55 fclk=1.35k vp=0.5 mode=0 $NEW $K"
  done
  echo "K_H_room27_nom_5.0V_typ10ohm_1.5k_pilot1.2|$ROOM vcc=5.0 rh=10 rl=10 fclk=1.5k vp=1.2 mode=0 $NOM $K"
  for v in 3.5 3.75 4.0 4.25 4.5; do for f in 1.35k 1.65k; do
    echo "K_L_cold_aged_${v}V_${f}_pilot2.0|$COLD $(weak $v) fclk=$f vp=2.0 mode=0 $AGED $K"; done; done
  for v in 3.75 4.0; do echo "K_L_hot_aged_${v}V_1.65k_pilot2.0|$HOT $(weak $v) fclk=1.65k vp=2.0 mode=0 $AGED $K"; done
  echo "K_H_cold_aged_4.0V_2.0k_pilot2.0|$COLD $(weak 4.0) fclk=2k vp=2.0 mode=0 $AGED $K"
  echo "K_H_cold_aged_4.0V_duty40_pilot2.0|$COLD $(weak 4.0) fclk=1.35k duty=0.4 vp=2.0 mode=0 $AGED $K"
  for T in "$COLD" "$ROOM" "$HOT"; do t=$(tname "$T")
    for p in aged fresh; do
      if [ $p = aged ]; then X="$(weak 4.0) $AGED"; else X="$S55 $NEW"; fi
      echo "K_R_${t}_${p}_m1_stopLOW|$T $X fclk=1.35k vp=0.5 mode=1 $K"
      echo "K_R_${t}_${p}_m2_stopHIGH|$T $X fclk=1.35k vp=0.5 mode=2 $K"
      echo "K_R_${t}_${p}_m3_5V0lost_1ms|$T $X fclk=1.35k vp=0.5 mode=3 tf=1m $K"
      echo "K_R_${t}_${p}_m3_5V0lost_20ms|$T $X fclk=1.35k vp=0.5 mode=3 tf=20m $K"
      echo "K_R_${t}_${p}_m4_ctrlrail_lost_high|$T $X fclk=1.35k vp=0.5 mode=4 hh=1 $K"
      echo "K_R_${t}_${p}_m4_ctrlrail_lost_low|$T $X fclk=1.35k vp=0.5 mode=4 hh=0 $K"
    done
  done
  # worst single faults of W-4 / W-5 with R990 in the path (strongest pump)
  echo "K_F_R6125open_hot_fresh_m2|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=2 rpb3a=1e12 $K"
  echo "K_F_R6124open_hot_fresh_m2|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=2 rpb2a=1e12 $K"
  echo "K_F_R1131open_hot_fresh_m3|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=3 tf=1m rpda=1e12 $K"
  echo "K_F_R1131open_hot_fresh_m4h|$HOT $S55 $NEW fclk=1.35k vp=0.5 mode=4 hh=1 rpda=1e12 $K"
  echo "K_O_hot_OVPforce_freshpump_agedopto|$HOT $S55 kcap=1.0 ctrp=2.5 isl=1.57e-14 bz=4.47 tbv=1.79e-4 fclk=1.65k vp=2.0 mode=5 $K"
} > out/r990.list
bash run_cases.sh out/r990.list out/r990.txt "$jobs"
echo "r990: $(grep -c '^WPF' out/r990.txt) results, $(grep -c -E 'ABORTED|FAILED|NOT APPLIED' out/r990.txt) void"
