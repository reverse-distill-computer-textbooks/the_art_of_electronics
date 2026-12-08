"""Simulate a sample capacitor shared by multiplexed synthetic inputs."""
from itertools import product
from math import exp, expm1, isclose, isfinite, log, ldexp


def retention(acquisition_us: float, tau_us: float) -> float:
    """Return the fraction of the previous capacitor voltage retained."""
    if not (isfinite(acquisition_us) and isfinite(tau_us)
            and acquisition_us >= 0 and tau_us > 0):
        raise ValueError("finite acquisition >= 0 and finite time constant > 0 required")
    return exp(-acquisition_us / tau_us)


def sample(previous: float, source: float, acquisition_us: float, tau_us: float) -> float:
    """One RC sample; expm1 preserves small charge increments."""
    a = retention(acquisition_us, tau_us)
    ratio = acquisition_us / tau_us
    if a < 0.5:
        return source + a * (previous - source)
    return previous - expm1(-ratio) * (source - previous)


def verify() -> tuple[int, int, int]:
    traces = points = wrong_reset = 0
    for p, q in [(0, 1), (1, 4), (1, 2), (3, 4), (7, 8), (1, 1)]:
        for u0 in range(3):
            for xs in product(range(3), repeat=6):
                s, d, y = u0, 1, u0 / 2
                reset_differs = False
                for n, x in enumerate(xs, 1):
                    s, d = p * s + (q - p) * x * d, q * d
                    closed = p**n * u0 + (q - p) * sum(
                        p**(n - 1 - j) * q**j * v for j, v in enumerate(xs[:n])
                    )
                    assert s == closed and d == q**n
                    y = x / 2 if p == 0 else sample(y, x / 2, log(q / p), 1)
                    assert isclose(y, s / (2 * d), abs_tol=4e-16, rel_tol=0)
                    assert (abs(s - x * d) * 4096 <= d) == (abs(y - x / 2) <= ldexp(1.0, -13))
                    reset_differs |= s != x * d
                    points += 1
                wrong_reset += reset_differs
                traces += 1
    return traces, points, wrong_reset


if __name__ == "__main__":
    assert verify() == (13122, 78732, 10920)
    state = 0.0
    for source, expected in zip([1, 0, 1, 0], [.75, .1875, .796875, .19921875]):
        state = sample(state, source, log(4), 1.0)
        assert isclose(state, expected, abs_tol=1e-15)
    for bad in [(-1, .25), (1, 0), (float("nan"), 1)]:
        try:
            retention(*bad)
        except ValueError:
            continue
        raise AssertionError(f"accepted invalid parameters: {bad}")
    print("13,122 traces; 78,732 exact samples; instant-reset counterexamples: 10,920")
    for t in [2.0, 2.5]:
        print(f"{t:.1f} us: {4096 * retention(t, .25):.3f} LSB worst-case residue")
    print(f"half-LSB settling: {.25 * log(8192):.3f} us")
