//! A one-pole model of a sample capacitor, not an ADC hardware model.
fn retention(acquisition_us: f64, tau_us: f64) -> Result<f64, &'static str> {
    if !acquisition_us.is_finite() || !tau_us.is_finite()
        || acquisition_us < 0.0 || tau_us <= 0.0
    {
        return Err("finite acquisition >= 0 and finite time constant > 0 required");
    }
    Ok((-acquisition_us / tau_us).exp())
}

fn sample(previous: f64, source: f64, acquisition_us: f64, tau_us: f64)
    -> Result<f64, &'static str>
{
    let a = retention(acquisition_us, tau_us)?;
    let ratio = acquisition_us / tau_us;
    Ok(if a < 0.5 {
        source + a * (previous - source)
    } else {
        previous - (-ratio).exp_m1() * (source - previous)
    })
}

fn verify() -> (u32, u32, u32) {
    let (mut traces, mut points, mut wrong_reset) = (0, 0, 0);
    for (p, q) in [(0_i64, 1_i64), (1, 4), (1, 2), (3, 4), (7, 8), (1, 1)] {
        for u0 in 0..3 {
            for encoded in 0_i64..729 {
                let xs: [i64; 6] = std::array::from_fn(|j| encoded / 3_i64.pow(j as u32) % 3);
                let (mut s, mut d, mut y) = (u0, 1, u0 as f64 / 2.0);
                let mut reset_differs = false;
                for (index, x) in xs.iter().copied().enumerate() {
                    (s, d) = (p * s + (q - p) * x * d, q * d);
                    let n = index as u32 + 1;
                    let sum: i64 = xs[..=index].iter().enumerate().map(|(j, &v)| {
                        p.pow(n - 1 - j as u32) * q.pow(j as u32) * v
                    }).sum();
                    assert_eq!(s, p.pow(n) * u0 + (q - p) * sum);
                    assert_eq!(d, q.pow(n));
                    let target = x as f64 / 2.0;
                    y = if p == 0 { target } else {
                        sample(y, target, (q as f64 / p as f64).ln(), 1.0).unwrap()
                    };
                    assert!((y - s as f64 / (2 * d) as f64).abs() <= 4e-16);
                    assert_eq!((s - x * d).abs() * 4096 <= d, (y - target).abs() <= 1.0 / 8192.0);
                    reset_differs |= s != x * d;
                    points += 1;
                }
                wrong_reset += u32::from(reset_differs);
                traces += 1;
            }
        }
    }
    (traces, points, wrong_reset)
}

fn main() {
    assert_eq!(verify(), (13122, 78732, 10920));
    let mut state = 0.0;
    for (source, expected) in [(1.0, 0.75), (0.0, 0.1875), (1.0, 0.796875), (0.0, 0.19921875)] {
        state = sample(state, source, 4.0_f64.ln(), 1.0).unwrap();
        assert!((state - expected).abs() < 1e-15);
    }
    for (acquisition, tau) in [(-1.0, 0.25), (1.0, 0.0), (f64::NAN, 1.0)] {
        assert!(retention(acquisition, tau).is_err());
    }
    println!("13,122 traces; 78,732 exact samples; instant-reset counterexamples: 10,920");
    for t in [2.0, 2.5] {
        println!("{t:.1} us: {:.3} LSB worst-case residue", 4096.0 * retention(t, 0.25).unwrap());
    }
    println!("half-LSB settling: {:.3} us", 0.25 * 8192.0_f64.ln());
}
