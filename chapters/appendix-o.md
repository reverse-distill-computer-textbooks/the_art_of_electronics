# Appendix O · The Oscilloscope

Use these notes as a reference while working the main chapters.

## O.1 Analog scope mental model

An analog scope tracks input displacement while a sweep advances time. Its vertical path, horizontal time base and trigger affect separate properties of the display.

### O.1.1 Vertical path

Set volts per division and attenuation factor before reading amplitude. AC coupling hides DC offset and also suppresses slow changes; use it only when those are not the quantity of interest.

### O.1.2 Horizontal time base

Time per division sets the visible interval. Verify the unit prefix and the number of periods shown before using screen spacing to calculate frequency.

### O.1.3 Trigger conditions

A trigger selects a repeatable time origin such as a threshold with a specified slope. An unstable trace can reflect a poor trigger choice without requiring a bad signal source.

### O.1.4 Start with a known signal

Use an already isolated low-voltage reference waveform to check amplitude, time scale and triggering before measuring an unknown circuit. If it fails here, debug measurement setup first.

### O.1.5 Probe loading

The probe is a branch in the circuit with finite resistance and capacitance. At fast edges it can change the very waveform being observed; compare a simulated trace with and without the specified probe model.

### O.1.6 Ground reference and safety

A scope return is often tied to protective earth. Treat exposed mains and unknown grounds as hazardous; do not defeat grounding. This companion uses only simulation or isolated known low-energy sources.

### O.1.7 Additional display operations

Channel subtraction can expose a differential signal in an ideal calculation, but finite channel matching limits common-mode rejection. It does not furnish electrical isolation.

## O.2 Digital sampling scope

A digital scope stores samples and renders a representation of them. Acquisition rate, memory depth, analog bandwidth and screen interpolation can each limit what you can infer.

### O.2.1 Captured samples expand the options

Stored captures permit pretrigger views and repeated analysis without repeating the event. Display decimation can hide short extremes; examine acquisition settings and record data when timing matters.

### O.2.2 Aliasing and false confidence

A stable digital display can alias a higher-frequency input into a lower one. Change time base or sampling rate and compare; if a reported frequency changes unexpectedly, do not treat it as established.
