# Appendix A · Math Review

Use these notes as a reference while working the main chapters.

## A.1 Angles and exponential scales

Use radians in derivatives and transfer functions; 20 log10 of an amplitude ratio equals 10 log10 of the power ratio only at equal impedance. An exponential loses a fixed percentage, not a fixed number of volts, each time constant.

## A.2 Complex form and phasors

Represent phase and magnitude together to turn linear sinusoidal steady-state equations into algebra. Convert to rectangular form before summing branch currents, and to polar form before interpreting gain and phase.

## A.3 Calculus for changing signals

A derivative measures local slope; an integral measures accumulated quantity. Differentiate a simulated step only after choosing a finite rise time if you intend to interpret its peak physically.

### A.3.1 Useful elementary slopes

The derivative of a sine is a cosine multiplied by angular frequency. Thus the ideal capacitor current for a fixed voltage amplitude grows proportionally to frequency, until parasitics matter.

### A.3.2 Product, quotient, and chain rules

Always use the chain rule on a normalized variable: differentiating f(t/τ) introduces 1/τ. Compare units against the original circuit equation to catch the missing factor.

### A.3.3 Derivatives as checks

If v(t)=1−exp(−t/τ), its initial slope is 1/τ and its final slope tends to zero. These two limits can falsify a transcription even when the middle of a plot looks plausible.
