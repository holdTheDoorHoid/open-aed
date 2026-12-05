* NOT FOR CONSTRUCTION — unreviewed design. Simulated results; models as stated; nothing has been built or measured.
* SPDX-License-Identifier: CERN-OHL-S-2.0
*
* ovp_common.inc — sheet 08 over-voltage comparator AS DRAWN in specs/08_sense_sup.toml (revision 0.4, WP-C C-1, C-2
* with departure DEP-C2), shared by ovp_latch4.cir, ovp_pulse4.cir and ovp_level4.cir. Nodes:
*   v33 = 3V3_SUP, vrefs = VREF_S, oref = OVP_REF, ts1/ts2 = OVP_TS1/OVP_TS2, vin = VCAPS_IN, vbuf = VCAPS_BUF,
*   fin = OVP_FIN, sense = OVP_SENSE, otrip = OVP_TRIP, rst = OVP_RST, rg = OVP_RG, rsd = OVP_RSD, tst = OVP_TEST
* The caller supplies: V3 (v33), VTAP (tapsrc), VRST (rst), VTST (tst), and node fo2 -> vbuf link (VPUL or a wire).
* Models: comparator U803 behavioural (TLV9031 SNOSDA3H: push-pull, no internal hysteresis, offset parameter vos,
* output 50 ohm + 20 pF); follower U804 ideal with rail clamp (OPA388); BSS138 level-1 fit from
* ../charger-storage/models/datasheet_models.lib (RDS(on) ~1.7 ohm at 3.3 V gate; parameter rfet adds series
* resistance per FET to reach the 14 ohm hot estimate). Faults are parameters (1e15 / 1e12 = absent or open).
.include ../charger-storage/models/datasheet_models.lib
.param vos=0 r805=90.9k r806=100k r807=21.5k r808=15.6k r817=9.09k c813=10n rc813s=1e15 r818=22.6k
.param rq2o=1m rq2s=1e15 rq3o=1m rq3s=1e15 rfet=0 rleak=1e15 ileak=0 rfin=1e15

* VREF_S: ADR3425 2.5 V, follows the rail up (enable tied to VIN)
BREF vrefs 0 V={min(2.5, max(0, v(v33)-0.2))}
* threshold divider R807 / R808, C810 100 nF; Q802/Q803 off-state leakage as a current OVP_REF -> GND (ileak)
R807 vrefs oref {r807}
R808 oref 0 {r808}
C810 oref 0 100n
IPAIR oref 0 {ileak}
* level-test network (C-2): R818 OVP_REF-OVP_TS1, Q802 OVP_TS1-OVP_TS2, Q803 OVP_TS2-GND, both gates OVP_TEST
R818 oref ts1 {r818}
RQ2O ts1 q2d {rq2o + rfet}
MQ802 q2d tst ts2 ts2 BSS138
RQ2S ts1 ts2 {rq2s}
RQ3O ts2 q3d {rq3o + rfet}
MQ803 q3d tst 0 0 BSS138
RQ3S ts2 0 {rq3s}
R813 tst 0 100k
* tap: supervisor string tap source on 11 (10 k + 39.8 k) + R801 100 k + C801 10 nF
RSRC tapsrc vin 149.8k
C801 vin 0 10n
* U804 follower (ideal, clamped to its rails), 10 ohm output, R802 1 M pull-up on VCAPS_BUF
BFOL fo 0 V={min(v(v33), max(0, v(vin)))}
RFO fo fo2 10
R802 vbuf v33 1meg
* C-1 input filter OUTSIDE the latch loop: R817 VCAPS_BUF-OVP_FIN, C813 OVP_FIN-GND, R805 OVP_FIN-OVP_SENSE
R817 vbuf fin {r817}
C813 fin 0 {c813}
RC813S fin 0 {rc813s}
RFIN fin 0 {rfin}
R805 fin sense {r805}
* latch feedback R806 OVP_TRIP-OVP_SENSE (unfiltered); partial leak on OVP_SENSE (J-5) rleak
R806 otrip sense {r806}
RLEAK sense 0 {rleak}
BCMP ocmp 0 V={ v(v33) > 1.6 ? (v(sense) > v(oref) + vos ? v(v33)-0.075 : 0) : 0 }
RCO ocmp otrip 50
CCO otrip 0 20p
* OVP_TRIP load: 100 k pull-down on 11 (Q1111 gate) and the supervisor input (R7)
ROL otrip 0 100k
* reset (rev 0.3, unchanged): R811 100 k default, C812 100 nF, R809 100 k, Q801 BSS138, R810 1 k
R811 rst 0 100k
C812 rst rg 100n
R809 rg 0 100k
MQ801 rsd rg 0 0 BSS138
R810 rsd sense 1k
* temperature proof
BTP tproof 0 V=temper
