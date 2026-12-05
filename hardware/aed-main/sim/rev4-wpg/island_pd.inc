* NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
* SPDX-License-Identifier: CERN-OHL-S-2.0
*
* island_pd.inc — SIM-G3: the high-side island of ../rev3-wpg/wpg_common.inc 'hsisland' (as drawn on sheet 13,
* with the rev-0.3 carrier-loss detector) PLUS a PROPOSED fast gate pull-down (not drawn on the sheet; WP-G notes
* "Revision 0.4" §G3). Proposed parts, all on the floating island, no new inter-sheet net:
*   Dres  BAT54        HSx_G -> HSx_RES (reservoir: keeps the buffer supplied while the gate is being emptied)
*   Cres  10 nF X7R    HSx_RES - HSx_KS (adds ~10 % to the gate load at turn-on)
*   Qb1   MMBT3904     emitter follower: base HSx_CLG, collector HSx_RES, emitter HSx_PDG
*   Qb2   MMBT3906     complementary follower: base HSx_CLG, collector HSx_KS, emitter HSx_PDG
*   Rpdg  10 Ohm       HSx_PDG -> pull-down FET gate (damping)
*   Rpdk  10 kOhm      pull-down FET gate - HSx_KS (holds it off with the island unpowered)
*   Qpd   30 V N-MOSFET, SOT-23, Rds(on) <= 60 mOhm at 10 V, pulse drain current >= 15 A [part to be identified;
*         modelled as a generic level-1 FET: Vth vthpd (default 1.6 V), Ciss ~ 600 pF, Crss ~ 60 pF] [EST]
*   Rpd   2.2 Ohm (pulse-rated, e.g. 1206 anti-surge)  HSx_G -> Qpd drain: limits the peak to ~8 A and sets the
*         discharge time constant (2.2 Ohm + 3.7 Ohm internal gate resistance of the SiC switch) x 97.5 nF
* The trigger is the existing detector node HSx_CLG (high = carrier lost), which the existing Q1313 also uses.
* pd = 0 removes the proposal (as drawn). c1350 = detector hold capacitor (47 pF as drawn).
* tdead = carrier dead time (0.19 us nominal; the 555 low time with tolerance up to ~0.3 us [EST]).
.subckt hsisland_pd on b5v gate ks rect pnpi clg pdg params: det=1 vth=1.8 vamp=18.5 cg=47n pd=1 rpd=2.2
+ tdead=0.19u c1350=47p vthpd=1.6
Vsq sq ks PULSE(0 1 {tdead} 20n 20n {1.25u-tdead-40n} 2.5u)
Vsq2 sq2 ks PULSE(0 1 {1.25u+tdead} 20n 20n {1.25u-tdead-40n} 2.5u)
Bemf ea eb V = {vamp}*V(b5v)/5*min(max(V(on),0),1)*(V(sq,ks)-V(sq2,ks))
R1s ea s1 10
R2s eb s2 10
Rflt eb ks 100meg
Ciw1 s1 0 5p
Ciw2 s2 0 5p
D1313 ks s1 D4148
D1314 s1 rect D4148
D1315 ks s2 D4148
D1316 s2 rect D4148
C1315 rect ks 1n
R1328 rect ks 2.2k
XD1317 ks rect ZENER params: bvz=20
D1318 rect gr D4148
R1329 gr gate 100
C1316 gate ks {cg}
C1341 gate ks {cg}
R1332 gate ks 10k
XD1319 ks gate ZENER params: bvz=22
R1330 b rect 470
Q1306 qc b ee PNPG
Vpc qc ks 0
R1331 gate ee 22
Hpc pnpi ks Vpc 1
D1333a s1 clr D4148
D1333b s2 clr D4148
R1373 clr clf 4.7k
C1350 clf ks {c1350}
R1374 clf ks 4.7k
R1375 clf clb 10k
Q1312 clg clb ks NPNG
D1334 clb clg BAT54
R1376 gate clg 10k
XD1335 ks clg ZENER params: bvz=15
R1377 rect cld {det ? 100 : 1e12}
M1313 cld clg ks ks N7002
.model N7002 nmos(level=1 vto={vth} kp=0.08 rd=1 rs=1 cgso=20p cgdo=4p lambda=0.02)
* ---- proposed fast pull-down (pd = 1) ----
Dres gate res BAT54
Cres res ks 10n
Rresb res ks 1meg
Qb1 res clg pdo NPNG
Qb2 ks clg pdo PNPG
Rpdg pdo pdg {pd ? 10 : 1e9}
Rpdk pdg ks 10k
Rpd gate pdd {rpd}
Mpd pdd pdg ks ks NPD
.model NPD nmos(level=1 vto={vthpd} kp=30 rd=0.02 rs=0.02 cgso=500p cgdo=60p lambda=0.01)
.ends hsisland_pd
