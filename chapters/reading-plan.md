# Reading Plan

This companion maps the third edition’s technical sections rather than reproducing its front matter, tables or index. For the authors’ three edition prefaces and the complete printed index, use the book. Use the [authors’ errata](https://artofelectronics.net/errata/) for corrections tied to your printing.

**Start with loading.** In chapters 1 through 3, test how your measurement changes the thing measured. In chapters 4 through 8, separate the small-signal calculation from output limits, settling and noise. In chapters 9 through 15, carry those budgets across power, logic thresholds and firmware timing. A logic schematic is still real analog hardware at its pins.

**One thread through the book.** A multiplexer alternates two sensor-model voltages. The capacitor carries history from one sample into the next, so selection time is not measurement time. In chapter 13, model the error before choosing an acquisition interval. In chapter 15, schedule conversion without assuming that software latency or an interrupt disappears.

![Alternating channel targets and the retained capacitor voltage](../images/adc-settling.svg)

```python
import math
retained_fraction = math.exp(-2.0 / 0.25)
print(4096 * retained_fraction)
```

Use the paired [Python](../examples/adc_settling.py) and [Rust](../examples/adc_settling.rs) labs for reproducible checks rather than treating this one number as a hardware specification.
