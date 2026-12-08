# Appendix H · Transmission Lines and Impedance Matching

Use these notes as a reference while working the main chapters.

## H.1 Recognize distributed behavior

Use a line model when a transition can travel an appreciable fraction of the interconnect length before it finishes. The edge, not only the repetition rate, determines which frequency content sees discontinuities.

### H.1.1 Characteristic impedance

For an ideal lossless line the traveling ratio V/I is sqrt(L′/C′), where the primes denote per-unit-length quantities. It is not the resistance you would measure across an open length with a DC meter.

### H.1.2 Step reflections and termination

A load equal to line impedance sends no reflected voltage step. At an open, Γ=+1; at a short, Γ=−1. These are ideal limits for simulated tiny signals, not instructions to short hardware.

### H.1.3 Sinusoidal waves along a line

Reflected and incident sinusoids superpose, so voltage amplitude can vary with position. Use complex impedances when a single-frequency reading sees both amplitude and phase shifts.

### H.1.4 Loss, dispersion, and attenuation

Resistance, dielectric loss, and dispersion can round the far-end step even when the load is matched. Compare measurements at two lengths to distinguish distributed effects from a single connector mismatch.

## H.2 Match with costs in view

Choose whether you need minimal reflection, minimal loss, or maximum narrowband transfer. A network optimized for one criterion is not automatically best for the others.

### H.2.1 Broadband resistive matching

Resistors can provide a relatively frequency-independent match over a range limited by parasitics. The lost delivered voltage or signal power is the price; include it in the receiver budget.

### H.2.2 Attenuate while keeping the impedance

A T or π pad can set loss while maintaining the nominal port impedance. Treat its dB rating as less informative if either port is terminated outside its design impedance.

### H.2.3 Transform impedance with turns ratio

The ideal transformer transforms resistance by the square of turns ratio. Real winding parasitics and finite magnetizing inductance mean neither DC nor arbitrarily high frequencies are covered.

### H.2.4 Reactive matching near one frequency

Reactive elements can cancel imaginary terms and transform a real load without ideal resistor loss. Measure sensitivity to frequency and part values; higher Q can give a narrower usable region.

## H.3 Sections of a delay ladder

A passive LC ladder approximates distributed propagation only over part of its passband. As input edges get faster, compare dispersion and ringing against a continuous-line model rather than assuming more sections are always interchangeable.

## H.4 Two views of repeated sections

Matching the last cell to the impedance presented by the full repeated network makes it look continued. The same idea yields a self-consistency equation when there is no explicit last cell.

### H.4.1 Terminated finite line

Start with the termination and compute input impedance one section at a time. If the same impedance returns after adding each section, it is a fixed point of the recursion.

### H.4.2 Semi-infinite line argument

Removing the first cell from an infinite ladder leaves the same ladder. Of the algebraic roots choose the passive one matched to the physical frequency and propagation conditions.

### H.4.3 When a ladder stops being a line

Component granularity introduces a finite passband. A simplified per-section delay is valid for sufficiently slow variation; compare a several-frequency check before relying on a single low-frequency delay.
