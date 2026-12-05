#!/usr/bin/env bash
# NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
# SPDX-License-Identifier: CERN-OHL-S-2.0
#
# XFER timer alone, bounce and leakage, for change D-4 (part of SIM-D1). Derived by text substitution from
# ../rev3-wpd/xfer_bounce.cir (the revision 0.3 XFER circuit and its bounce / leakage sweeps):
#   ordered: R1275 11.0 k, C1253 1.00 uF, Q1201 2N7002K (VGS(th) 1.0-2.3 V, KP 0.18 A/V^2 from RDS(on) <= 2.5 ohm
#            at 4.5 V, onsemi 2N7002K/D Rev. 21), D1212 through R6237 68 ohm - exactly D-4 as ordered
#   drawn:   the same plus the 'seen at rest' stretcher now drawn on sheet 12 (D1218, C6202 10 nF, R6238 10 k,
#            U1279 SN74LVC1G17 driving Q1201's gate)
# The whole-sheet runs (cases12.py X1, X2) repeat this inside sheet 12 as drawn, at the tolerance corners.
set -u
cd "$(dirname "$0")"
mkdir -p out/xfer
LR=$(cd ../logic-relay && pwd)
sed -e "s|^.include ../logic-relay/|.include $LR/|" \
    -e 's|^R1275 xsrc xrc 110k|R1275 xsrc xrc 11k|' \
    -e 's|^D1212 xrc xsrc bas116|D1212 xrc xdn bas116\nR6237 xdn xsrc 68|' \
    -e 's|^C1253 xrc 0 100n|C1253 xrc 0 1u|' -e 's|kp=0.08|kp=0.18|' -e 's|foreach v 1.0 2.5|foreach v 1.0 2.3|' \
    -e 's|alterparam vto=2.5|alterparam vto=2.3|' \
    ../rev3-wpd/xfer_bounce.cir > out/xfer/ordered.cir
sed -e 's|^M1201 xdis katr 0 0 n7002 w=1 l=1|D1218 katr xs bas116\nC6202 xs 0 10n\nR6238 xs 0 10k\nXst xs xrst r33 0 schmitt params: ftp=0.56 ftm=0.38 inv=0\nM1201 xdis xrst 0 0 n7002 w=1 l=1|' \
    out/xfer/ordered.cir > out/xfer/drawn.cir
{ echo "# XFER alone (D-4) [SIM], ngspice 42, run $(date -u +%F); base ../rev3-wpd/xfer_bounce.cir sha256 $(sha256sum ../rev3-wpd/xfer_bounce.cir | cut -c1-12)"
  echo "# bounce: contact leaves rest at 1 ms, re-touches at 9 ms for 'bounce_width'; rule: XFER >= 10 ms after the last release"
  for v in ordered drawn; do
    ngspice -b out/xfer/$v.cir > out/xfer/$v.log 2>&1
    grep '^RESULT' out/xfer/$v.log | sed "s/^RESULT/RESULT $v:/"
  done; } > out/xfer_d4.txt
cat out/xfer_d4.txt
