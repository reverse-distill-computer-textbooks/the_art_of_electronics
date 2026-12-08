# The Art of Electronics: study companion

Original study notes keyed to Paul Horowitz and Winfield Hill, *The Art of Electronics*, third edition (Cambridge University Press, 2015, ISBN 9780521809269). Work through the chapters and appendices in reading order; headings are study labels, not quotations. Use the book for full circuit drawings, exercises, component tables and context. No original book problems, solutions, illustrations or tables are reproduced.

## Read the guide

Clone this repository, run `python3 -m http.server 8000` from its root, and open <http://localhost:8000>. The static reader includes a chapter index, clickable section links, full-text search and syntax highlighting. The Markdown is also readable directly under [chapters/](chapters/).

## Run the ADC settling lab

```sh
python3 examples/adc_settling.py
rustc --edition=2021 examples/adc_settling.rs -o /tmp/adc-settling
/tmp/adc-settling
```

Both versions model a shared sampling capacitor with a fixed time constant. They compare 78,732 sample points in 13,122 traces against an independent exact expression and show why a previous channel can influence the next reading. The half-LSB criterion budgets settling error only; it does not establish converter accuracy or code agreement. The lab is simulated and uses no physical equipment.

## Run the loaded-divider lab

```sh
python3 examples/loaded_divider.py
rustc --edition=2021 examples/loaded_divider.rs -o /tmp/loaded-divider
/tmp/loaded-divider
```

Both implementations confirm the voltage and equivalent resistance against Kirchhoff’s current law over 336 node and load cases.

## Edition and scope

- [Cambridge University Press contents sample](https://artofelectronics.net/wp-content/uploads/2014/04/AoE_3_table-of-contents.pdf) and [authors’ errata](https://artofelectronics.net/errata/).
- Examples are original and limited to idealized models or isolated, low-energy concepts. This guide is not a procedure for mains measurements, high-energy equipment or safety qualification.
- The [MIT license](LICENSE) covers this repository’s original text, diagrams and code, not the referenced book.
