#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# SIM-D3 (WP-D half): ../rev3-fix/hold_fix.cir (sheet 11 stack A hold pump, release and both sensors, with the
# rev 0.4 values ordered in WP-F F-1: R1131 1 k, R1133 22 ohm, 1 M pilot bleeds, MMSZ4688) driven by the clock
# source that sheet 09 now draws: U908 SN74LVC1G17 -> U937 SN74LVC1T45, B side on 5V0_SYS.
# Translator output from TI SCES515N (Jun 2024) §5.5: VOH >= 3.8 V at IOH -32 mA with VCCB 4.5 V, i.e. <= 22 ohm
# effective; VOL <= 0.55 V at 32 mA (17 ohm). 5V0_SYS >= 4.9 V (HARDWARE_DESIGN v0.4 §B1.6).
#   weak corner:   4.90 V behind 22 ohm (datasheet bound at 4.5 V applied at the 4.9 V rail minimum) + R990 15 ohm
#   strong corner: 5.25 V behind 10 ohm [EST: typical LVC output at 5 V; +5 % rail] + R990 15 ohm - slowest release
# The rev3-fix study used 4.75 V / 40 ohm and 5.25 V / 22 ohm; both of its corners are weaker than these at the
# weak end and its strong corner is less strong, so the strong end is re-run here.
# Sheet 11 itself is WP-F's (redrawn in parallel); this run uses the F-1 values as ordered, not a drawn sheet 11.
set -u
cd "$(dirname "$0")"
mkdir -p out/d3cases out
here=$PWD
# ngspice 42 trap (found by WP-F): '==' inside B-source brace expressions did not always evaluate as written, so some
# cases of the rev3-fix template may not have run the mode their name says. The template is used here with every
# 'mode==N' / 'zN==K' replaced by 'abs(x-N)<0.5' (sed below, written to out/hold_fix_r4.cir).
sed -E 's/\b(mode|z1|z2)==([0-9])/(abs(\1-\2)<0.5)/g' ../rev3-fix/hold_fix.cir > out/hold_fix_r4.cir
grep -q '==' out/hold_fix_r4.cir && { echo "== left in template" >&2; exit 1; }
tpl=out/hold_fix_r4.cir
jobs=${JOBS:-4}
REC="rpd=1k rpb=1meg r1133=22"
AGED="kcap=0.7 ctrp=2.5 isl=1.57e-14 bz=4.94 tbv=1.79e-4"
NEW="ctrp=100 isl=1.41e-13 bz=4.47 tbv=1.79e-4"
NOM="ctrp=5 isl=4.7e-14 bz=4.7 tbv=1.79e-4"
HOT="tc=70 vc=-2.22 idk=20u idkovp=20u"
{
  # R990/R991 15 ohm drawn at the translator outputs on sheet 09: source = translator (22 ohm datasheet bound / 10 ohm
  # typical [EST]) + 15 ohm, then R1133 22 ohm on sheet 11 (r1133 in the template)
  for f in 1.35k 1.65k; do echo "D3_cold_aged_${f}_pilot2.0_m0|vh=4.9 rclk=37 fclk=$f vp=2.0 mode=0 $AGED $REC"; done
  for m in 1 2 3 4; do echo "D3_cold_aged_1.35k_pilot0.5_m$m|vh=4.9 rclk=37 fclk=1.35k vp=0.5 mode=$m $AGED $REC"; done
  for m in 1 2 3 4; do echo "D3_hot_fresh_1.35k_pilot0.5_m$m|vh=5.25 rclk=25 kcap=1.0 fclk=1.35k vp=0.5 mode=$m $HOT $NEW $REC"; done
  for m in 2 3; do echo "D3_cold_fresh_1.35k_pilot0.5_m$m|vh=5.25 rclk=25 kcap=1.0 fclk=1.35k vp=0.5 mode=$m $NEW $REC"; done
  echo "D3_hot_aged_1.65k_pilot2.0_m0|vh=4.9 rclk=37 fclk=1.65k vp=2.0 mode=0 $HOT $AGED $REC"
  for v in 4.0 4.25; do echo "D3_cliff_${v}V_1.35k_pilot2.0_m0|vh=$v rclk=37 fclk=1.35k vp=2.0 mode=0 $AGED $REC"; done
  # without R990 (rclk 10 ohm, strongest): edge current as WP-F reported, and the corrected mode-2/3 releases
  for m in 2 3; do echo "D3noR990_hot_fresh_1.35k_pilot0.5_m$m|vh=5.25 rclk=10 kcap=1.0 fclk=1.35k vp=0.5 mode=$m $HOT $NEW $REC"; done
} > out/d3.list
run_one() {
  local label=$1 params=$2 f="out/d3cases/$1.cir" t
  t=$(echo "$params" | grep -o "tc=[-0-9.]*" | cut -d= -f2); [ -n "$t" ] || t=-20
  sed -e "s|^CASE_PARAMS\$|.param $params|" -e "s|CASE_LABEL|$label|g" -e "s|CASE_TEMP|$t|" \
      -e "s|^\.include \.\./charger-storage/|.include $here/../charger-storage/|" "$tpl" > "$f"
  ngspice -b "$f" > "$f.log" 2>&1 || echo "ngspice exit code $? for $label" >> "$f.log"
}
n=0
while IFS='|' read -r label params; do
  run_one "$label" "$params" &
  n=$((n+1)); if [ $((n % jobs)) -eq 0 ]; then wait; fi
done < out/d3.list
wait
{ echo "# SIM-D3 (WP-D half) [SIM], ngspice 42, run $(date -u +%F), template ../rev3-fix/hold_fix.cir sha256 $(sha256sum $tpl | cut -c1-12)"
  while IFS='|' read -r label params; do
    line=$(grep -h '^FIX ' "out/d3cases/$label.cir.log" 2>/dev/null | head -1)
    if [ -z "$line" ]; then echo "FAILED $label"; else echo "$line  [params: $params]"; fi
    grep -qi "transient op\|gmin stepping failed\|source stepping failed" "out/d3cases/$label.cir.log" && echo "  WARNING: operating-point fallback in $label" || true
  done < out/d3.list; } > out/sim_d3.txt
cat out/sim_d3.txt
