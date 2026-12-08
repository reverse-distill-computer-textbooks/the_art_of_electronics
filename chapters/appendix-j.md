# Appendix J · SPICE Primer

Use these notes as a reference while working the main chapters.

## J.1 Select a simulator and model

Use a SPICE implementation with a documented device model and clearly declared units. Specific button names vary between simulator versions; equations and port references do not.

## J.2 Schematic to netlist

The netlist is the simulation contract. Inspect its ground node, load, and excitation values so a missing junction in a drawing does not produce plausible-looking nonsense.

## J.3 Choose the analysis mode

Operating-point, AC, and transient analyses answer different questions. Select the mode based on whether the unknown is bias, linearized gain, or time-varying response.

### J.3.1 Check the schematic before running

Label relevant nodes and check that each floating node has a realistic DC reference where needed. A convergence aid may change the modeled circuit; record it rather than hiding it.

### J.3.2 Frequency response of a small perturbation

AC analysis linearizes devices about the operating point. It tests small-signal gain and phase, not clipping or slew limits at the amplitude of a real waveform.

### J.3.3 Time-domain response

Use a transient excitation and a maximum step consistent with the shortest effect of interest. Test whether a change in maximum step moves an apparent ringing mode before assigning it to the circuit.

## J.4 Compare with a known limit

Check units, model version, temperature and tolerances; then compare with an analytic DC or asymptotic case. A smooth plot only demonstrates that values were produced.

## J.5 Link distortion to the test conditions

In a low-voltage behavioral amplifier model, vary amplitude at fixed frequency and monitor newly appearing harmonics. Window choice, simulation settling and measurement duration can contaminate the comparison.

## J.6 Qualify added part models

Check pin order, supported temperature and bias range, and whether the vendor model promises noise accuracy. Verify one published behavior before trusting a third-party model in a larger design.
