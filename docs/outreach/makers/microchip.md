# Letter: Microchip (question 4 of Q-64)

**To:** Microchip technical support (silicon carbide power products)
**Subject:** MSC080SMA330B4N: short-circuit, turn-off and short-pulse thermal ratings

---

Dear Sir or Madam,

I lead a small, non-commercial open source project designing a defibrillator on paper. It has not been built, it is not a medical device, and the design is published at https://github.com/holdTheDoorHoid/open-aed.

The design uses the MSC080SMA330B4N (3,300 V, 80 mΩ, data sheet DS00005914A, revision A, April 2025) as a switch in an H-bridge that delivers a pulse of up to about 2,000 V and tens of amps for about 10 ms. In some fault conditions the switch must turn off, or survive, a current of over 100 A for a few microseconds. The data sheet does not give:

1. a **short-circuit withstand time** (and the conditions for it);
2. a **reverse-bias or turn-off safe operating area**: the current it can switch off at about 2,000 V;
3. **transient thermal impedance below about 10 µs**, or a single-pulse safe operating area for pulses of 1–10 µs.

Could you give these, or say whether they are characterised? It would also help to know whether the part is in active production and recommended for new designs.

Thank you for your time.

Yours faithfully,

[Your name]
[Email]
