use std::f64::consts::PI;

use crate::euler::{State, converge, euler_until};
use crate::utils::print_heading;

const G: f64 = 9.8; // gravitational acceleration (m/s^2)

/// Time (s) for the swinging mass to reach radius `r_target` (m), and the step used.
fn time_to_radius(r_target: f64, rel_tol: f64) -> Option<(f64, f64)> {
    let accel = |&[r, theta]: &[f64; 2], &[dr, dtheta]: &[f64; 2], _t: f64| {
        [
            (r * dtheta * dtheta - G * (1.0 - theta.cos())) / 2.0,
            (-2.0 * dr * dtheta - G * theta.sin()) / r,
        ]
    };
    let start = State {
        t: 0.0,
        x: [1.0, PI / 18.0],
        v: [0.0, 0.0],
    };

    converge(0.1, rel_tol, |eps| {
        euler_until(accel, start, |s| r_target - s.x[0], 1_000.0, eps)
    })
}

pub fn p1_7() {
    print_heading("Problem 1.7");

    let r_target = 2.0;
    match time_to_radius(r_target, 1e-4) {
        Some((t, eps)) => {
            println!("Time taken to reach a length of {r_target} m: {t:.6} s, epsilon = {eps} s")
        }
        None => println!("Length of {r_target} m not reached"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_size_independent() {
        let (coarse, _) = time_to_radius(2.0, 1e-4).unwrap();
        let (fine, _) = time_to_radius(2.0, 1e-6).unwrap();
        assert!((coarse - fine).abs() < 2e-4 * fine, "{coarse} vs {fine}");
    }
}
