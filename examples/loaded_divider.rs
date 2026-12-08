//! Simulated voltmeter loading and the RC step at a divider midpoint.
fn midpoint(source: f64, upper: f64, lower: f64, meter: f64) -> Option<(f64, f64)> {
    if upper.min(lower).min(meter) <= 0.0 {
        return None;
    }
    let shunt = (lower.recip() + meter.recip()).recip();
    Some((source * shunt / (upper + shunt), upper * shunt / (upper + shunt)))
}

fn main() {
    let mut cases = 0;
    for source in -3..=3 {
        for upper in [1.0, 5.0, 10.0, 20.0] {
            for lower in [1.0, 5.0, 10.0, 20.0] {
                for meter in [1.0, 5.0, 15.0] {
                    let (v, r) = midpoint(f64::from(source), upper, lower, meter).unwrap();
                    assert!(((f64::from(source) - v) / upper - v / lower - v / meter).abs() < 1e-12);
                    assert!((1.0 / r - (1.0 / upper + 1.0 / lower + 1.0 / meter)).abs() < 1e-12);
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 336);
    let (v, r) = midpoint(3.0, 10.0, 10.0, 15.0).unwrap();
    println!("{cases} node/load cases; Vfinal={v:.3} V, tau={:.3} ms, V(tau)={:.3} V",
        r * 0.1, v * (1.0 - (-1.0_f64).exp()));
}
