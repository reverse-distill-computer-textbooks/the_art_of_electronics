# Appendix E · LC Butterworth Filters

Use these notes as a reference while working the main chapters.

## E.1 Flat passband low-pass prototype

Butterworth magnitude for an ideal normalized order n is 1/sqrt(1+Ω^(2n)). Use it when passband flatness matters more than maximum transition steepness; phase and transient behavior are separate criteria.

## E.2 Frequency inversion for high-pass

Transform a low-pass prototype by inverting normalized frequency, so DC maps to infinite low-pass frequency. Verify units after converting the normalized components; do not invert the numerical parts list blindly.

## E.3 Check an implementation model

At Ω=1 each ideal order has magnitude 1/sqrt(2). A different simulated corner often exposes a termination or scale error; check source and load before blaming rounding or tolerance.
