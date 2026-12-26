use std::f64::consts::FRAC_PI_2;

use crate::euler::{State, converge, euler_until};
use crate::utils::print_heading;

const G: f64 = 9.8; // gravitational acceleration (m/s^2)
const L: f64 = 1.0; // length of pendulum (m)

/// Time (s) for a pendulum released from horizontal to reach vertical, and the step used.
fn time_to_vertical(rel_tol: f64) -> Option<(f64, f64)> {
    let accel = |&[theta]: &[f64; 1], _: &[f64; 1], _t: f64| [-G * theta.sin() / L];
    let start = State {
        t: 0.0,
        x: [FRAC_PI_2],
        v: [0.0],
    };

    converge(0.1, rel_tol, |eps| {
        euler_until(accel, start, |s| s.x[0], 1_000.0, eps)
    })
}

pub fn ex1_17() {
    print_heading("Exercise 1.17");

    match time_to_vertical(1e-3) {
        Some((t, eps)) => {
            println!(
                "Time taken for pendulum to reach vertical at 0 radians: {t:.6} s, epsilon = {eps} s"
            )
        }
        None => println!("Vertical not reached"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_elliptic_integral() {
        // t = sqrt(L / G) * K(k = 1 / sqrt(2))
        let exact = (L / G).sqrt() * 1.854_074_677_301_372;
        let (t, _) = time_to_vertical(1e-5).unwrap();
        assert!((t - exact).abs() < 2e-5 * exact, "{t} vs {exact}");
    }
}
