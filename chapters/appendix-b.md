# Appendix B · How to Draw Schematic Diagrams

Use these notes as a reference while working the main chapters.

## B.1 Draw the signal path

Arrange signal flow left to right, power up, and returns down so a reviewer can follow the function without following every wire. Schematic geometry is not a promise about board geography.

## B.2 Connections without ambiguity

Label nets and reference designators consistently. Prefer explicit junction dots where nodes share a conductor, and avoid crossings that make connectivity ambiguous in a monochrome printout.

## B.3 Reduce visual backtracking

Group feedback near its amplifier and put connector pin roles at the boundary. Add the direction or units beside measurements so a later plot is interpretable without digging through a pinout.

## B.4 Review a small circuit

In a divider drawing, label VIN, VOUT and GND and show the load from VOUT to GND. Review whether a wire visually passing over the load is connected by checking its net name, not its screen position.
