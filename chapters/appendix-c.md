# Appendix C · Resistor Types

Use these notes as a reference while working the main chapters.

## C.1 Construction and historical context

Different materials trade size and cost for stability, noise, and parasitics; identical nominal resistance rarely guarantees identical behavior. Keep period-specific availability claims separate from physics.

## C.2 Preferred nominal values

Preferred series place nominal values approximately geometrically within a decade. Choose adjacent actual values and compute the resulting divider ratio rather than assuming the nearest individual values give the nearest ratio.

## C.3 Interpret a marking

A printed code encodes nominal ohms, not necessarily power rating or drift. If a value matters, check the exact series documentation and measure a loose resistor; neighboring circuit paths distort in-circuit resistance measurements.

## C.4 Technologies and tradeoffs

Compare film for common precision uses, wirewound for stable dissipation when inductance is tolerable, and specified thin-film pairs for ratio tracking. Pick using tolerances under anticipated temperature and voltage, not the material name alone.

## C.5 Keep units and specifications straight

Tolerance bounds initial error; temperature coefficient predicts drift under stated conditions. At 50 ppm/K over 30 K the magnitude of typical linearized drift is 0.15%, independently of initial tolerance.
