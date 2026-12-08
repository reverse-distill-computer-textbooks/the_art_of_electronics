"""Simulated voltmeter loading and the RC step at a divider midpoint."""
from itertools import product
from math import exp, isclose


def midpoint(source_v, upper_kohm, lower_kohm, meter_kohm):
    if min(upper_kohm, lower_kohm, meter_kohm) <= 0:
        raise ValueError("resistances must be positive")
    shunt = 1 / (1 / lower_kohm + 1 / meter_kohm)
    v_final = source_v * shunt / (upper_kohm + shunt)
    r_thevenin = upper_kohm * shunt / (upper_kohm + shunt)
    return v_final, r_thevenin


def main():
    cases = 0
    for source, upper, lower, meter in product(range(-3, 4), [1, 5, 10, 20], [1, 5, 10, 20], [1, 5, 15]):
        v, r = midpoint(source, upper, lower, meter)
        # Independent checks: KCL at midpoint and at a 1 V test port.
        assert abs((source - v) / upper - v / lower - v / meter) < 1e-12
        assert isclose(1 / r, 1 / upper + 1 / lower + 1 / meter, abs_tol=1e-12)
        cases += 1
    assert cases == 336
    v, r = midpoint(3, 10, 10, 15)
    tau_ms = r * 0.1  # kΩ × µF gives ms
    print(f"{cases} node/load cases; Vfinal={v:.3f} V, tau={tau_ms:.3f} ms, V(tau)={v * (1-exp(-1)):.3f} V")


if __name__ == "__main__":
    main()
