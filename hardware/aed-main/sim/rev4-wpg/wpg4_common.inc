* NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
* SPDX-License-Identifier: CERN-OHL-S-2.0
*
* wpg4_common.inc — revision 0.4 (contract issue 4) additions for the WP-G check of sheet 13_hv_bridge AS DRAWN
* in hardware/aed-main/specs/13_hv_bridge.toml (rev 0.4). Re-uses ../rev3-wpg/wpg_common.inc (switch model, island,
* fast path) unchanged and adds:
*
*  hbridge4  = ../rev3-wpg 'hbridge3' with the two rev-0.4 changes on this sheet:
*            - D1301/D1302 = Microchip MSC090SDA330B2 (G-4), model 'dfwm' chosen by the caller (see below);
*            - R1370/R1371 100 MOhm (G-1).
*  MSC090SDA330B2 models. The maker's datasheet DS00004450A and the product page refused automated access
*  (HTTP 403, 4 Dec 2026, three attempts through different routes). Figures available to this work are only those
*  the change order quotes from it (3,300 V, IFSM 615 A at 8.3 ms, IFRM 258 A, IR <= 200 uA at 3,300 V / 25 C,
*  TJ 175 C, TO-247 MAX). The junction capacitance, forward curve and capacitive charge are therefore NOT from the
*  maker: they are the project's GC05MPS33J model (../bridge/models, from GeneSiC Rev 22/Apr) SCALED BY DIE AREA,
*  taken proportional to the current class (MSC "090" = 90 A class against GC05's 5 A) with a band:
*     k = 10 (dfw_lo), 18 (dfw_nom), 25 (dfw_hi)   [EST]
*  i.e. CJO = k x 437 pF, RS = 0.24 / k Ohm, IS = k x 1.5 pA; Schottky (merged PiN) with no stored charge (TT 0):
*  the "recovery charge" of a SiC Schottky is its capacitive charge, here Qc(0..1,000 V) = k x 32 nC [CALC from the
*  model]. Forward drop at 90 A: 0.97 + 90 x 0.24 / k -> 2.2 V (k 18). Temperature dependence of RS not modelled.
.include ../rev3-wpg/wpg_common.inc

* The diode model 'dfwm' is defined by the netlist through ONE of dfw_lo.lib / dfw_nom.lib / dfw_hi.lib (k = 10 /
* 18 / 25) or dfw_gc05.lib (the rev-0.3 part, for side-by-side runs); run.sh selects it per case.

* BAS116 (onsemi BAS116LT1/D Rev 14: VF <= 0.90 V at 1 mA, 25 C; CD <= 2 pF; IR <= 5 nA at 75 V / 25 C, 80 nA at
* 150 C). High-VF fit (0.90 V at 1 mA, 25 C) [EST: curve shape and n not published as numbers]; leakage added
* separately by the callers.
.model bas116w d (is=1.1e-11 n=1.9 rs=5 cjo=1.5p)

*---------------------------------------------------------------------------------------------------
* fastpath4 = ../rev3-wpg 'fastpath' (as drawn) WITH the rev-0.4 J-3 injection network on IDF_IN:
* port ti = TI_IF (U1322 output, behind 40 Ohm), R1388 (r1388), D1341 + D1342 BAS116 in series (anodes towards ti),
* reverse leakage ilk from IDF_IN towards ti (masking direction).
.subckt fastpath4 kp kn v33 gnd flt aout ref ti params: vos=0 vosc=0 hyst=6m tcmp=10n vol=0.15 ib=1.5u
+ r1368=6.73k cin=100p r1388=6.81k ilk=5n
* (copy of 'fastpath' with the three network lines added; everything else identical)
R1388 ti in1 {r1388}
D1341 in1 in2 bas116w
D1342 in2 idf_in bas116w
Ilk idf_in ti {ilk}
R1365 kp idf_in 100
C1345 idf_in kn {cin}
R1364 v33 idf_in 10k
D1332 gnd idf_in BAT54
Ibp idf_in gnd {ib}
Ibn idf_fb gnd {ib}
Vvos inp idf_in {vos}
Gint gnd x cur = 'min(max(1.885m*(V(inp)-V(idf_fb)),-0.25m),0.25m)'
Cx x gnd 1p
Rx x gnd 1e9
Dxh x xh dideal
Vxh xh gnd 3.1
Dxl xl x dideal
Vxl xl gnd {vol}
.model dideal d(is=1e-14 n=0.05)
Bout aout gnd V = V(x,gnd)
R1366 aout idf_fb 1.00k
R1367 idf_fb kn 100
R1368 v33 ref {r1368}
R1369 ref kn 1.00k
C1346 ref kn 100n
Bc c0 gnd V = 0.5*(1+tanh(1000*(V(aout)-V(ref)-{vosc}-{hyst}/2)))
Rcq c0 cq 1k
Ccq cq gnd 1p
Ecb cqb gnd cq gnd 1
Rd1 cqb d1 1k
Cd1 d1 gnd {tcmp/1.68/1k}
Ed1 d1b gnd d1 gnd 1
Rd2 d1b d2 1k
Cd2 d2 gnd {tcmp/1.68/1k}
Bfo flt gnd V = 0.5*(1+tanh(20*(V(d2,gnd)-0.5)))
.ends fastpath4

*---------------------------------------------------------------------------------------------------
.subckt hbridge4 capi rtn oa ob gha ghb gla glb lss kn tjha tjla tjhb tjlb bus isn capp fm
+ params: rs=3.9 ls=30u lst=50n lcap=200n csn=3n rsn=10 sla=1e9 slb=1e9 tc=55 th=0 vt25=4.06
+ lsh=0.3n cf1=0.15u cf2=0.15u lfl=10n cfail=0 lsn=1p lfwx=20n
Rcesr capi c1 0.13
Lcab c1 capp {lcap}
Rrs capp n1 {rs}
Lls n1 n2 {ls}
Rlsw n2 bus 0.08
Vfw bus fw0 0
D1302 fw0 fwm dfwm
D1301 fwm fwk dfwm
* lead/loop inductance of the freewheel path; lfwx 20 nH for the old TO-263, swept for the larger TO-247 MAX
Lfw fwk capp {lfwx}
Csn bus sn0 {csn}
Lsn sn0 sn1 {lsn}
Rsn sn1 rtn {rsn}
Vcf capp f0 0
Lf1 f0 f1 {32n+lfl}
Rf1 f1 f2 {cfail==2 ? 1e9 : 8m}
Cf1 f2 fm {cf1}
Rshort1 f2 fm {cfail==1 ? 1m : 1e12}
R1370 capp fm 100meg
Lf2 fm f3 {32n+lfl}
Rf2 f3 f4 {cfail==2 ? 1e9 : 8m}
Cf2 f4 rtn {cf2}
R1371 fm rtn 100meg
Lbus bus drn {lst/2}
Vmha drn dha 0
Vmhb drn dhb 0
XQHA dha gha oai tjha msc080b params: tc={tc} th={th} vt25={vt25}
XQHB dhb ghb obi tjhb msc080b params: tc={tc} th={th} vt25={vt25}
Vmla oai dla 0
Vmlb obi dlb 0
XQLA dla gla lss tjla msc080b params: tc={tc} th={th} vt25={vt25}
XQLB dlb glb lss tjlb msc080b params: tc={tc} th={th} vt25={vt25}
Rsla dla lss {sla}
Rslb dlb lss {slb}
Loa oai oa 10n
Lob obi ob 10n
Coa oa rtn 50p
Cob ob rtn 50p
Rsh lss shm 2m
Lsh shm kn {lsh}
Rlsh shm kn 1
Dsh lss kn ds3d
Vsh kn rl 0
Lret rl rtn {lst/2}
Hsh isn rtn Vsh 1
.model ds3d d (is=1e-9 n=1.8 rs=0.02 cjo=50p)
Rdiva oa rtn 997k
Rdivb ob rtn 997k
.ends hbridge4
