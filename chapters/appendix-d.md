# Appendix D · Thévenin’s Theorem

Use these notes as a reference while working the main chapters.

## D.1 Derive the two-terminal model

A linear one-port has affine terminal voltage versus externally drawn current; identify its intercept with open circuit and slope with equivalent resistance. With dependent sources, leave them active and use a test signal for the slope.

### D.1.1 Dividers as test cases

A 1 V source with 1 kΩ series and 1 kΩ shunt gives 0.5 V open-circuit and 500 Ω resistance. A further 1 kΩ load yields 1/3 V, not 0.5 V.

## D.2 Equivalent current-source form

A finite nonzero equivalent resistance permits I_N=V_TH/R_TH in parallel with that same resistance. Pick Norton for parallel load calculations and Thévenin for cascaded loading.

## D.3 Apply it at the right terminal

A buffered divider and an unbuffered divider can share an open-circuit voltage and differ strongly under load. Move the measurement port and derive both parameters again rather than carrying an old equivalent circuit along.

## D.4 Conductance-weighted node voltage

With voltage sources each behind an individual resistor to one common node, the unloaded node is the conductance-weighted mean. Add the load as another branch to the appropriate reference voltage; conductance, not resistance, is the weight.
