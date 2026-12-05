#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# WP-G revision 0.4 check of sheet 13_hv_bridge AS DRAWN (SIM-G1 .. SIM-G4 of capture-notes/rev4-changes.md; see
# notes.md). Same scheme as ../rev3-wpg/run.sh: one netlist copy per case under out/cases/ with .param values
# changed (no alterparam/foreach), run in parallel (JOBS, default 6), a case that stops early is retried with other
# solver settings, one RESULT line per case. Special case keys: dfw=<lo|nom|hi|gc05> selects the freewheel-diode model
# library; tc=<C> is also printed back by every netlist (junction start, or the simulator temperature for G4).
# ONLY=<regex> runs a subset; COLLECT_ONLY=1 only re-collects. Writes out/summary.txt (dated, netlist hashes).
# Then run run_g5.sh (SIM-G5) and COLLECT_ONLY=1 bash run.sh once more to fold its results into summary.txt.
# Simulation only: nothing here describes building or powering anything.
set -euo pipefail
cd "$(dirname "$0")"
OUT=out; CASES=$OUT/cases; JOBS=${JOBS:-6}
mkdir -p "$CASES"
: > "$OUT/joblist"

mk() { # mk <netlist> <label> "<param=value ...>"
  local src=$1 label=$2 params=$3
  local f="$CASES/${src%.cir}__${label}.cir"
  echo "$f" >> "$OUT/joblist"
  [ -n "${COLLECT_ONLY:-}" ] && return 0
  rm -f "$f"; cp "$src" "$f"
  local kv k v
  for kv in $params; do
    k=${kv%%=*}; v=${kv#*=}
    if [ "$k" = dfw ]; then sed -i -E "s|^\.include dfw_[a-z0-9]+\.lib|.include dfw_$v.lib|" "$f"; continue; fi
    grep -Eq "^\.param.* $k=" "$f" || { echo "run.sh: no .param $k in $src" >&2; exit 1; }
    sed -i -E "/^\.param/ s/ $k=[^ ]+/ $k=$v/" "$f"
    [ "$k" = ith ] && sed -i -E "s/^let ith_v = .*/let ith_v = $v/" "$f"
    [ "$k" = tc ] && sed -i -E "s/^set tcase = .*/set tcase = $v/" "$f"
  done
  sed -i "s|CASE_LABEL|$label $params|; s|^\.include \(.*\.\(inc\|lib\)\)$|.include $PWD/\1|; s|WAVEFILE|$PWD/$f.wave|" "$f"
}

########## SIM-G1: shorted low side from a 70 C junction start (rev3-wpg S-1 cases) ##########
Q=g1_shorted_lowside.cir; SH=0.05
for v0 in 1950 2200; do
  for ith in 2.54 3.0 3.5 3.87; do
    for r in 25 175; do mk $Q "D_V${v0}_R${r}_ith${ith}" "v0=$v0 rp=$r sla=1e9 slb=$SH ith=$ith tc=70"; done
    mk $Q "S_V${v0}_ith${ith}" "v0=$v0 rp=25 sla=$SH slb=1e9 ith=$ith tc=70"
  done
  mk $Q "D_V${v0}_R25_fastpathDEAD" "v0=$v0 rp=25 sla=1e9 slb=$SH fast=0 tc=70"
  mk $Q "S_V${v0}_fastpathDEAD" "v0=$v0 rp=25 sla=$SH slb=1e9 fast=0 tc=70"
  mk $Q "D_V${v0}_R25_detectorDEAD_ith3.87" "v0=$v0 rp=25 sla=1e9 slb=$SH ith=3.87 det=0 tc=70"
  mk $Q "S_V${v0}_detectorDEAD_ith3.87" "v0=$v0 rp=25 sla=$SH slb=1e9 ith=3.87 det=0 tc=70"
  mk $Q "D_V${v0}_R25_bothDEAD" "v0=$v0 rp=25 sla=1e9 slb=$SH fast=0 det=0 tc=70"
  mk $Q "S_V${v0}_bothDEAD" "v0=$v0 rp=25 sla=$SH slb=1e9 fast=0 det=0 tc=70"
done
mk $Q "S_V2200_ith3.87_lsh0" "v0=2200 rp=25 sla=$SH slb=1e9 ith=3.87 lsh=1p tc=70"
mk $Q "S_V2200_ith3.87_vth2.5" "v0=2200 rp=25 sla=$SH slb=1e9 ith=3.87 vth=2.5 tc=70"
mk $Q "S_V2200_ith3.87_tlog100n" "v0=2200 rp=25 sla=$SH slb=1e9 ith=3.87 tlog=100n tc=70"
mk $Q "S_V2200_ith3.87_lsh0_vth2.5_tlog100n" "v0=2200 rp=25 sla=$SH slb=1e9 ith=3.87 lsh=1p vth=2.5 tlog=100n tc=70"
for d in lo hi gc05; do mk $Q "S_V2200_ith3.87_dfw$d" "v0=2200 rp=25 sla=$SH slb=1e9 ith=3.87 tc=70 dfw=$d"; done
mk $Q "S_V2200_ith3.87_tc55" "v0=2200 rp=25 sla=$SH slb=1e9 ith=3.87 tc=55"

########## SIM-G2: turn-off at the OC trip with the MSC090SDA330B2 freewheel diodes ##########
Q=g2_oc_turnoff.cir
for d in lo nom hi; do for lc in 200n 500n 1u; do
  mk $Q "trip86_lcap${lc}_dfw$d" "octhr=86 lcap=$lc lfl=60n lpat=0 dfw=$d"
done; mk $Q "trip86_lcap200n_filmOPEN_dfw$d" "octhr=86 lcap=200n lfl=60n lpat=0 cfail=2 dfw=$d"; done
for lc in 500n 1u; do mk $Q "trip86_lcap${lc}_filmOPEN_dfwnom" "octhr=86 lcap=$lc lfl=60n lpat=0 cfail=2 dfw=nom"; done
for lf in 60n 150n; do
  mk $Q "trip86_lcap1u_lfwx${lf}_dfwhi" "octhr=86 lcap=1u lfl=60n lpat=0 lfwx=$lf dfw=hi"
  mk $Q "trip86_lcap200n_filmOPEN_lfwx${lf}_dfwhi" "octhr=86 lcap=200n lfl=60n lpat=0 cfail=2 lfwx=$lf dfw=hi"
done
mk $Q "trip74_lcap1u_dfwnom" "octhr=74 lcap=1u lfl=60n lpat=0 dfw=nom"
mk $Q "trip86_lcap1u_padshort_dfwnom" "octhr=86 lcap=1u lfl=60n lpat=1.5u dfw=nom"
mk $Q "trip86_lcap1u_lst200n_dfwhi" "octhr=86 lcap=1u lfl=60n lpat=0 lst=200n dfw=hi"
mk $Q "trip86_lcap200n_filmOPEN_lst200n_dfwhi" "octhr=86 lcap=200n lfl=60n lpat=0 cfail=2 lst=200n dfw=hi"
mk $Q "trip86_lcap1u_C1347shorted_dfwnom" "octhr=86 lcap=1u lfl=60n lpat=0 cfail=1 dfw=nom"
for lc in 200n 1u; do mk $Q "trip86_lcap${lc}_dfwgc05_reference" "octhr=86 lcap=$lc lfl=60n lpat=0 dfw=gc05"; done
mk $Q "trip86_lcap200n_filmOPEN_dfwgc05_reference" "octhr=86 lcap=200n lfl=60n lpat=0 cfail=2 dfw=gc05"

########## SIM-G3: same-leg shoot-through from fully on (case B) with and without the proposed fast pull-down ##########
if [ -f g3_caseB_pulldown.cir ]; then
Q=g3_caseB_pulldown.cir
for v0 in 1972 1600 1200; do for pd in 0 1; do
  mk $Q "B_V${v0}_R50_pd${pd}" "v0=$v0 rp=50 pd=$pd"
done; done
mk $Q "B_V1972_R175_pd1" "v0=1972 rp=175 pd=1"
mk $Q "B_V1972_R50_pd1_tlog100n_tdoc100n" "v0=1972 rp=50 pd=1 tlog=100n tdoc=100n"
mk $Q "B_V1972_R50_pd1_vth2.5" "v0=1972 rp=50 pd=1 vth=2.5"
mk $Q "B_V1972_R50_pd1_slowPD" "v0=1972 rp=50 pd=1 rpd=4.7"
mk $Q "B_V1972_R50_pd1_tc55" "v0=1972 rp=50 pd=1 tc=55"
mk $Q "B_V1972_R50_pd1_fastdet22p" "v0=1972 rp=50 pd=1 c1350=22p"
mk $Q "B_V1200_R50_pd1_fastdet22p" "v0=1200 rp=50 pd=1 c1350=22p"
mk $Q "B_V1972_R50_pd1_lfwx150n_dfwhi" "v0=1972 rp=50 pd=1 lfwx=150n dfw=hi"
fi
if [ -f g3_normal_pulldown.cir ]; then
Q=g3_normal_pulldown.cir
for v0 in 1972 1200; do for r in 25 175; do mk $Q "normal_V${v0}_R${r}_pd1" "v0=$v0 rp=$r pd=1"; done; done
mk $Q "normal_V1972_R25_pd1_lowcarrier" "v0=1972 rp=25 pd=1 vamp=16.5"
mk $Q "normal_V1972_R25_pd1_dead0.30u" "v0=1972 rp=25 pd=1 tdead=0.30u"
mk $Q "normal_V1972_R25_pd1_dead0.30u_lowcarrier_vth1.0" "v0=1972 rp=25 pd=1 tdead=0.30u vamp=16.5 vthpd=1.0"
mk $Q "normal_V1972_R25_pd1_fastdet22p_dead0.30u_lowcarrier_vth1.0" "v0=1972 rp=25 pd=1 c1350=22p tdead=0.30u vamp=16.5 vthpd=1.0"
mk $Q "normal_V1972_R25_pd0_reference" "v0=1972 rp=25 pd=0"
fi
if [ -f g3_dump.cir ]; then
Q=g3_dump.cir
for v0 in 1972 1200; do for rq in 0.05 1; do for lb in 0 1; do
  mk $Q "dump_V${v0}_Rshort${rq}_QLB${lb}" "v0=$v0 rq=$rq qlb=$lb"
done; done; done
fi

########## SIM-G4: J-3 injection levels at the corners, and no false trip with the networks fitted ##########
if [ -f g4_injection.cir ]; then
Q=g4_injection.cir
for tc in -20 25 70; do for d in lo hi; do for k in lo hi; do
  mk $Q "inj_T${tc}_diodeVF${d}_rail${k}" "tc=$tc dmod=$( [ $d = lo ] && echo 1 || echo 2 ) rail=$( [ $k = lo ] && echo 0.985 || echo 1.015 ) rtol=$( [ $k = lo ] && echo 1.01 || echo 0.99 ) rout=$( [ $k = lo ] && echo 40 || echo 10 )"
done; done; done
# single and double faults of the new parts (read: the NOT INJECTING columns = effect on the real signal path in a
# rescue; the INJECTING columns = what the test would then see)
for fl in 1 2 3 4; do for tc in -20 70; do
  mk $Q "fault${fl}_T${tc}" "tc=$tc dmod=$( [ $tc = 70 ] && echo 1 || echo 2 ) fault=$fl"
done; done
fi
if [ -f g4_false_trip.cir ]; then
Q=g4_false_trip.cir
for v0 in 1950 2200; do for r in 25 175; do mk $Q "V${v0}_R${r}_lsh1n_net" "v0=$v0 rp=$r ith=2.54 lsh=1n"; done; done
mk $Q "V1950_R25_charger_net" "v0=1950 rp=25 ith=2.54 chg=1"
mk $Q "V2200_R25_lsh1n_net_noleak" "v0=2200 rp=25 ith=2.54 lsh=1n ilk=0"
fi

########## run ##########
if [ -n "${ONLY:-}" ]; then grep -E "$ONLY" "$OUT/joblist" > "$OUT/joblist.tmp" || true; mv "$OUT/joblist.tmp" "$OUT/joblist"; fi
if [ -z "${COLLECT_ONLY:-}" ]; then
while read -r f; do rm -f "${f%.cir}".alt*.cir "${f%.cir}".alt*.cir.log "$f.log"; done < "$OUT/joblist"
cat > "$OUT/runcase.sh" <<'RC'
#!/usr/bin/env bash
f=$1
complete() { grep -h '^RESULT' "$1" 2>/dev/null | head -1 | awk '{n=split($0,a,"t_end="); if (n<2) exit 1; split(a[n],b," of "); exit !((b[1]+0) >= 0.999*(b[2]+0))}'; }
ngspice -b "$f" > "$f.log" 2>&1 || true
complete "$f.log" && exit 0
i=0
for opt in "method=gear reltol=2e-3 trtol=1 rshunt=1e10 gmin=1e-10" "method=gear" "method=trap reltol=2e-3" "method=gear maxord=2 trtol=1 rshunt=1e10" "method=trap reltol=1e-3 rshunt=1e10 gmin=1e-10"; do
  i=$((i+1)); g="${f%.cir}.alt$i.cir"
  sed "s/^\.options .*/.options $opt abstol=1e-6 vntol=1e-4 itl4=200/; s/^echo \"RESULT \(.*\)\"$/echo \"RESULT \1 [solver: $opt]\"/" "$f" > "$g"
  ngspice -b "$g" > "$g.log" 2>&1 || true
  if complete "$g.log"; then cp "$g.log" "$f.log"; exit 0; fi
done
exit 0
RC
chmod +x "$OUT/runcase.sh"
echo "run.sh: $(wc -l < "$OUT/joblist") cases, $JOBS at a time"
xargs -P "$JOBS" -n 1 "$OUT/runcase.sh" < "$OUT/joblist"
fi
########## SIM-G4b: replay the shunt waveforms of g4_false_trip into the fast path WITH its injection network ##########
: > "$OUT/replaylist"
{ grep "/g4_false_trip__" "$OUT/joblist" || true; } | while read -r f; do
  [ -s "$f.wave" ] || continue
  g="${f%.cir}.replay.cir"; w="${f%.cir}.pwl"
  if [ -z "${COLLECT_ONLY:-}" ]; then
    awk 'BEGIN{print "Vk kp 0 PWL("; last=-1} NF>=2 && $1+0>last {printf "+ %s %s\n", $1, $2; last=$1+0} END{print "+ )"}' "$f.wave" > "$w"
    lab=$(grep -oE '^echo "RESULT [^|]*' "$f" | sed 's/^echo "RESULT //; s/ *$//')
    sed -e "s|^\.include wpg4_common.inc|.include $PWD/wpg4_common.inc|; s|^\.include dfw_nom.lib|.include $PWD/dfw_nom.lib|; s|WAVEINC|$PWD/$w|; s|CASE_LABEL|$lab|" \
        -e "s/TSTOP_S/1.0e-3/; s/TSTOP/1.0m/" g4b_replay.cir > "$g"
  fi
  echo "$g" >> "$OUT/replaylist"
done
if [ -z "${COLLECT_ONLY:-}" ] && [ -s "$OUT/replaylist" ]; then
  xargs -P "$JOBS" -I{} sh -c 'ngspice -b "{}" > "{}.log" 2>&1 || true' < "$OUT/replaylist"
fi
########## collect ##########
{
  echo "# WP-G revision 0.4 check [SIM], ngspice $(ngspice -v 2>/dev/null | grep -o 'ngspice-[0-9]*' | head -1), run $(date -u +%F)"
  echo "# NOT FOR CONSTRUCTION — unreviewed design. Simulated with hand-built models; nothing built or measured."
  for n in wpg4_common.inc island_pd.inc dfw_*.lib g*.cir ../rev3-wpg/wpg_common.inc; do [ -f "$n" ] && echo "# sha256 $(sha256sum "$n" | cut -c1-12) $n"; done
  for q in g1_shorted_lowside g2_oc_turnoff g3_caseB_pulldown g3_normal_pulldown g3_dump g4_injection g4_false_trip; do
    grep -q "/${q}__" "$OUT/joblist" || continue
    echo "## $q"
    { grep "/${q}__" "$OUT/joblist" || true; } | while read -r f; do
      line=$(grep -h '^RESULT' "$f.log" 2>/dev/null | head -1 || true)
      if [ -z "$line" ]; then echo "FAILED $(basename "$f" .cir) (no result)"
      else echo "$line" | awk '{ s=$0; n=split(s,a,"t_end="); split(a[n],b," of "); if ((b[1]+0) < 0.999*(b[2]+0)) print "INCOMPLETE " s; else print s }'; fi
      grep -qi "transient op\|gmin stepping failed\|source stepping failed" "$f.log" 2>/dev/null && echo "  WARNING: operating-point fallback in $(basename "$f")" || true
    done
  done
  if [ -s "$OUT/replaylist" ]; then echo "## g4b_replay (fast path alone with its injection network, driven by the g4_false_trip shunt waveforms)"
    while read -r g; do grep -h '^RESULT' "$g.log" 2>/dev/null | head -1 || echo "FAILED $(basename "$g")"; done < "$OUT/replaylist"; fi
  # SIM-G5 (run_g5.sh, run after this script because it replays the g4_false_trip waveforms)
  if [ -f g5_idle_clear.cir ]; then echo "# sha256 $(sha256sum g5_idle_clear.cir | cut -c1-12) g5_idle_clear.cir, $(sha256sum run_g5.sh | cut -c1-12) run_g5.sh"; fi
  [ -f "$OUT/summary_g5.txt" ] && cat "$OUT/summary_g5.txt"
} > "$OUT/summary.txt"
echo "wrote $OUT/summary.txt"
