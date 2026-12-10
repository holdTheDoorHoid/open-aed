# Letter: Texas Instruments (questions 2 and 5 of Q-64)

**To:** TI E2E support forum (Amplifiers and Comparators), or a TI support ticket. Two separate posts are best, one per part.
**Subject 1:** INA240A1: worst-case recovery time from input overload
**Subject 2:** TLV9031: input current and voltage limits while unpowered

---

Hello,

I lead a small, non-commercial open source project designing a defibrillator on paper. It has not been built, it is not a medical device, and the design is published at https://github.com/holdTheDoorHoid/open-aed.

**INA240A1DR (data sheet SBOS662C).** The amplifier measures current in a shunt during a high-voltage pulse. During the first part of the pulse the input is overdriven well past full scale; then the current falls to zero and the output must be correct again within tens of microseconds. The data sheet gives only typical figures (400 kHz bandwidth, 2 V/µs, 9.6 µs settling to 0.5 %). Could you give a **worst-case (maximum) recovery time from an input overload** of a few times full scale, or say whether one is characterised? A minimum slew rate or bandwidth across temperature would help too.

**TLV9031 (data sheet SNOSDA3H).** In one condition the comparator's supply (5 V) is off while one input is driven, through a high resistance, to as much as about 14 V, with the source limited to about 55 µA, for up to about 1.6 seconds. The absolute-maximum table gives 6 V on the inputs. With the supply at 0 V, **is that input current safe, and if not, what current or voltage is?** We also noticed that revision H removed the power-on-reset feature; we have designed around that.

If TI cannot confirm the first point for the TLV9031, we plan to add a low-leakage clamp diode from the input to the 5 V rail, and would welcome any comment on that.

Thank you.

[Your name]
