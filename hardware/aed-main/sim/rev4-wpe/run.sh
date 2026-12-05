#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-E revision 0.4 checking runs for sheet 10_hv_charger (rev4-changes SIM-E1, SIM-E2, SIM-E3). ngspice 42 batch
# mode; one netlist copy per case under out/cases/, JOBS in parallel (default 6). About 15-25 minutes.
#   bands_wpe.py         [CALC] the stop bands from the parts as drawn, test stops, noise limit, fault stops
#   stop_e1.cir          SIM-E1: stop comparators + string + tap filter + CHARGE: band corners, overshoot, re-arm and
#                        restart after the stop, firmware lowering CHG_RUN, switching noise on the tap, CHG_TEST
#   charge_time_e2.cir   SIM-E2: charge time with the LT3751 one-shot clock (two readings of the datasheet)
#   efuse_e3.cir         SIM-E3: TPS259850 start-up, no false trip while charging, overload/short trip, input spike
# A case whose run stopped early prints "RUN ABORTED ... void"; an operating-point fallback is flagged.
set -u
cd "$(dirname "$0")"
mkdir -p out/cases
command -v ngspice >/dev/null || { echo "ngspice not found" >&2; exit 1; }
JOBS=${JOBS:-6}
python3 -I bands_wpe.py > out/bands_wpe.txt

# ---------------- SIM-E1 case list: label|temperature C|params|end time s
rr() { python3 -c "print('%.4gmeg' % (1/(1/($1) - 1/40.23e6)/1e6))"; }          # standing load less the string
pw() { python3 -c "print('%.4g' % ($1*$2*$3 + $3*$3/($4)))"; }                   # rate C V + V^2/Rtotal
RNOM=2.632e6; RFAST=2.095e6; RSLOW=2.724e6
LOA="dstr=-0.002 dbot=0.002 tcs=25e-6 tcb=-25e-6 eref=-0.00163 v5=4.9 rfet=9"
HIA="dstr=0.002 dbot=-0.002 tcs=25e-6 tcb=-25e-6 eref=0.00163 v5=5.1 rfet=1m"
LOC="dcd1=0.0015 dcd2=-0.0015 tcd1=-25e-6 tcd2=25e-6 vosc=-2m"
HIC="dcd1=-0.0015 dcd2=0.0015 tcd1=-25e-6 tcd2=25e-6 vosc=2m"
E1=(
"E1_adult_nominal|25|mode=0 v0=1966 dd=0.15 cap=100u pw=$(pw 262 100e-6 1973 $RNOM) rrest=$(rr $RNOM)|0.08"
"E1_adult_low_corner|-20|mode=0 v0=1948 dd=0.15 cap=105u pw=$(pw 173 105e-6 1956 $RSLOW) rrest=$(rr $RSLOW) $LOA vosa=-2m|0.10"
"E1_adult_high_corner|70|mode=0 v0=1983 dd=0.15 cap=95u pw=$(pw 304 95e-6 1991 $RFAST) rrest=$(rr $RFAST) $HIA vosa=2m|0.07"
"E1_child_nominal|25|mode=1 v0=1144 dd=0.23 cap=100u pw=$(pw 418 100e-6 1152 $RNOM) rrest=$(rr $RNOM)|0.06"
"E1_child_low_corner|-20|mode=1 v0=1131 dd=0.23 cap=105u pw=$(pw 292 105e-6 1138 $RSLOW) rrest=$(rr $RSLOW) $LOA $LOC|0.07"
"E1_child_high_corner|70|mode=1 v0=1158 dd=0.23 cap=95u pw=$(pw 477 95e-6 1166 $RFAST) rrest=$(rr $RFAST) $HIA $HIC|0.06"
"E1_adult_after_stop_fast_droop_CHG_RUN_kept|25|mode=0 v0=1968 dd=0.15 cap=95u pw=$(pw 262 95e-6 1973 $RFAST) rrest=$(rr $RFAST)|0.45"
"E1_adult_after_stop_slow_droop_CHG_RUN_kept|25|mode=0 v0=1968 dd=0.15 cap=105u pw=$(pw 262 105e-6 1973 $RSLOW) rrest=$(rr $RSLOW)|0.60"
"E1_adult_after_stop_firmware_lowers_CHG_RUN_10ms|25|mode=0 v0=1968 dd=0.15 cap=95u pw=$(pw 262 95e-6 1973 $RFAST) rrest=$(rr $RFAST) tfw=10m|0.45"
"E1_child_after_stop_CHG_RUN_kept|25|mode=1 v0=1147 dd=0.23 cap=95u pw=$(pw 418 95e-6 1152 $RFAST) rrest=$(rr $RFAST)|0.75"
"E1_test_adult_position_nominal|25|mode=0 test=1 v0=190 dd=0.45 cap=100u pw=31 rrest=$(rr $RNOM)|0.22"
"E1_test_adult_position_FET_leak_0.2uA|25|mode=0 test=1 ileak=0.2u v0=190 dd=0.45 cap=100u pw=31 rrest=$(rr $RNOM)|0.22"
"E1_test_child_position_nominal|25|mode=1 test=1 v0=150 dd=0.45 cap=100u pw=23 rrest=$(rr $RNOM)|0.10"
)
for cs in 2f 5f 10f 14f 20f 50f; do
  E1+=("E1_noise_adult_cs${cs}_38kHz|25|mode=0 v0=1966 dd=0.15 cap=100u pw=$(pw 262 100e-6 1973 $RNOM) rrest=$(rr $RNOM) cs=$cs|0.10")
done
for f in 30k 43k; do
  E1+=("E1_noise_adult_cs10f_${f}Hz|25|mode=0 v0=1966 dd=0.15 cap=100u f=$f pw=$(pw 262 100e-6 1973 $RNOM) rrest=$(rr $RNOM) cs=10f|0.10")
done
for cs in 5f 20f; do
  E1+=("E1_noise_child_cs${cs}_38kHz|25|mode=1 v0=1144 dd=0.23 cap=100u pw=$(pw 418 100e-6 1152 $RNOM) rrest=$(rr $RNOM) cs=$cs|0.08")
done

# ---------------- SIM-E3 case list: label|params|end time s
E3=(
"E3_nominal_7.2V|vpack=7.2|0.04"
"E3_trip_prone_5.5V_IOCPmin_ITIMERmin_fastramp_ILIMmin_PG|vpack=5.5 iocp=12.2 iit=2.98u dvit=1.24 sr=1.93k ilsu=4.4 lpri=7.125u ipk=22.9|0.04"
"E3_trip_prone_5.5V_without_PG_gating|vpack=5.5 iocp=12.2 iit=2.98u dvit=1.24 sr=1.93k ilsu=4.4 lpri=7.125u ipk=22.9 pgate=0|0.04"
"E3_slow_ramp_8.4V_ILIMmin_without_PG_gating|vpack=8.4 sr=0.76k ilsu=4.4 iocp=12.2 iit=2.98u dvit=1.24 vtgr=4.99 ipk=22.9 lpri=7.125u pgate=0|0.05"
"E3_slow_ramp_8.4V_ILIMmin_PG|vpack=8.4 sr=0.76k ilsu=4.4 iocp=12.2 iit=2.98u dvit=1.24 vtgr=4.99 ipk=22.9 lpri=7.125u|0.05"
"E3_overload_14.5A_IOCPmax_ITIMERmax|vpack=8.4 iocp=14.0 iit=1.29u dvit=1.76 kft=2.14 tchg=1 tf=25m rfault=0.575|0.04"
"E3_overload_20A_IOCPmax_ITIMERmax|vpack=8.4 iocp=14.0 iit=1.29u dvit=1.76 kft=2.14 tchg=1 tf=25m rfault=0.415|0.04"
"E3_overload_30A_IOCPmax_ITIMERmax_FTmax|vpack=8.4 iocp=14.0 iit=1.29u dvit=1.76 kft=2.14 tchg=1 tf=25m rfault=0.272|0.04"
"E3_short_while_charging_SMBJ12A_as_drawn|vpack=8.4 iocp=14.0 kft=2.14 tf=25m rfault=10m|0.04"
"E3_short_while_charging_SMBJ10A_alternative|vpack=8.4 iocp=14.0 kft=2.14 tf=25m rfault=10m tvsbv=11.7 tvsrs=0.15|0.04"
)

: > out/list
for c in "${E1[@]}"; do IFS='|' read -r l t p e <<< "$c"
  g="out/cases/$l.cir"; f="$g.new"; cp stop_e1.cir "$f"
  for kv in $p; do k=${kv%%=*}; v=${kv#*=}
    grep -Eq "^\.param.* $k=" "$f" || { echo "no .param $k in stop_e1.cir" >&2; exit 1; }
    sed -i -E "/^\.param/ s/ $k=[^ ]+/ $k=$v/" "$f"; done
  sed -i -E "/^\.param/ s/ tend=[^ ]+/ tend=$e/" "$f"
  sed -i "s|CASE_LABEL|$l [$p]|; s|CASE_TEMP|$t|; s|ENDTIME|$e|g" "$f"
  cmp -s "$f" "$g" && rm -f "$f" || mv "$f" "$g"
  echo "$g" >> out/list
done
for c in "${E3[@]}"; do IFS='|' read -r l p e <<< "$c"
  g="out/cases/$l.cir"; f="$g.new"; cp efuse_e3.cir "$f"
  for kv in $p; do k=${kv%%=*}; v=${kv#*=}
    grep -Eq "^\.param.* $k=" "$f" || { echo "no .param $k in efuse_e3.cir" >&2; exit 1; }
    sed -i -E "/^\.param/ s/ $k=[^ ]+/ $k=$v/" "$f"; done
  sed -i -E "/^\.param/ s/ tend=[^ ]+/ tend=$e/" "$f"
  el=$(python3 -c "print($e*0.9975)"); eh=$(python3 -c "print($e*0.5)")
  sed -i "s|CASE_LABEL|$l [$p]|; s|ENDTIME_LESS|$el|g; s|ENDTIME_HALF|$eh|g; s|ENDTIME|$e|g" "$f"
  cmp -s "$f" "$g" && rm -f "$f" || mv "$f" "$g"
  echo "$g" >> out/list
done
sed "s|\.\./charger-storage|$PWD/../charger-storage|" charge_time_e2.cir > out/cases/charge_time_e2.cir.new
cmp -s out/cases/charge_time_e2.cir.new out/cases/charge_time_e2.cir && rm -f out/cases/charge_time_e2.cir.new || mv out/cases/charge_time_e2.cir.new out/cases/charge_time_e2.cir
echo out/cases/charge_time_e2.cir >> out/list
# a case whose log already holds a valid result for the same netlist is not re-run (RESUME=1; default re-runs all).
# A run the simulator stopped early is retried once with the trapezoidal integrator (marked "[retried with trap]").
xargs -P "$JOBS" -I{} sh -c 'if [ "${RESUME:-0}" = 1 ] && [ -f "$1.log" ] && grep -q "^RESULT" "$1.log" && ! grep -q "RUN ABORTED" "$1.log" && [ "$1.log" -nt "$1" ]; then exit 0; fi
  ngspice -b "$1" > "$1.log" 2>&1 || true
  if grep -q "RUN ABORTED" "$1.log"; then
    sed "s/^\.options method=gear/.options method=trap/" "$1" > "$1.trap.cir"; ngspice -b "$1.trap.cir" > "$1.log" 2>&1 || true
    sed -i "s/^RESULT /RESULT [retried with trap] /" "$1.log"; fi' _ {} < out/list

{ echo "# WP-E rev 0.4 checking runs [SIM], ngspice 42, run $(date -u +%F)"
  for n in stop_e1.cir charge_time_e2.cir efuse_e3.cir bands_wpe.py; do echo "#   $n sha256 $(sha256sum $n | cut -c1-12)"; done
  echo "# NOT FOR CONSTRUCTION — unreviewed design. Hand-built models; see notes.md for what each model leaves out."
  echo; echo "== bands_wpe.py [CALC] (full text: out/bands_wpe.txt)"; grep -E "STOP BAND|test stop nominal|chatter limit|ratio k" out/bands_wpe.txt
  echo; echo "== SIM-E1 stop circuit"
  for c in "${E1[@]}"; do l=${c%%|*}; g="out/cases/$l.cir.log"
    grep -h '^RESULT' "$g" || echo "FAILED $l"
    grep -qi "gmin stepping failed\|source stepping failed\|transient op" "$g" && echo "  WARNING: operating-point fallback in $l" || true; done
  echo; echo "== SIM-E2 charge time (A = refresh clock inactive in charge mode; B32/38/44 = blanking assumed active)"
  grep -hE '^(CORNER|RESULT|RATE)' out/cases/charge_time_e2.cir.log
  echo; echo "== SIM-E3 eFuse"
  for c in "${E3[@]}"; do l=${c%%|*}; g="out/cases/$l.cir.log"
    grep -h '^RESULT' "$g" || echo "FAILED $l"
    grep -qi "gmin stepping failed\|source stepping failed\|transient op" "$g" && echo "  WARNING: operating-point fallback in $l" || true; done
} > out/summary.txt
cat out/summary.txt
