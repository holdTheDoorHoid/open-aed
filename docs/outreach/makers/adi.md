# Letter: Analog Devices (question 3 of Q-64)

**To:** ADI EngineerZone (Power Management forum), or ADI technical support
**Subject:** LT3751: does the refresh clock act in charge mode (no regulation loop)?

---

Hello,

I lead a small, non-commercial open source project designing a defibrillator on paper. It has not been built, it is not a medical device, and the design is published at https://github.com/holdTheDoorHoid/open-aed.

The design uses an LT3751 in **charge mode** (not the voltage-regulation mode) to charge a capacitor bank to about 2,000 V through a flyback transformer. The data sheet (revision D) says that once the part enters regulation, switching is deactivated while the internal one-shot clock is high, and a search summary mentions a counter of about 500 µs after which the part re-enters start-up.

**Does this refresh clock, or any such pause, also act during an ordinary charge in charge mode?** Our charge-time estimate is about 6.2 s if not and about 7.4 s if it does, so the answer changes a requirement we can meet.

Thank you.

[Your name]
