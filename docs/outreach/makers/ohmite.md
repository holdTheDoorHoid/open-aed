# Letter: Ohmite (questions 1 and 6 of Q-64)

**To:** Ohmite technical support
**Subject:** 251AS bulk-ceramic resistor: failure mode and peak current in a 2 kV pulse application

---

Dear Sir or Madam,

I lead a small, non-commercial open source project designing a defibrillator on paper. It has not been built, it is not a medical device, and the design is published at https://github.com/holdTheDoorHoid/open-aed.

The design uses four of your 251AS bulk-ceramic resistors (16 Ω each) in parallel as a protective dump resistor. In one fault condition, a 2,000 V capacitor bank discharges into the four in parallel, in a single pulse lasting a few milliseconds. Our simulation puts the worst case at about 64 J per resistor with all four working, and about 86 J and 132 A per resistor if one has already failed open, against the published 400 J and 190 A ratings (pulses under 10 ms). Three questions are not answered in the published information:

1. **Failure mode.** When a 251AS fails after a pulse of about 200 J at about 2 kV, does it normally fail open, or can it arc or fail short?
2. **An opened part.** Once a 251AS has failed open, does it reliably withstand about 2,200 V across it without arcing over?
3. **Peak current at lower energy.** The catalogue says the allowable current "can be higher for lower energy values" than the 190 A that goes with rated energy. What peak current is allowed at about one third of rated energy (about 130 J)?

Two smaller points: is the 16 Ω value orderable as standard, and what is its exact order code? And are the 400 J and 2,500 V ratings both valid at 1.8–2.2 kV at once?

"Not characterised" is a useful answer too. Thank you for your time.

Yours faithfully,

[Your name]
[Email]
