use crate::euler::{State, converge, euler_to_time};
use crate::utils::print_heading;

const A: f64 = 1.0; // drag coefficient (s^-1 for linear drag, m^-1 for quadratic)
const V0: f64 = 2.0; // initial speed (m/s)

/// Distance (m) travelled in `t_end` seconds under `drag(v)`, and the step used.
fn distance_travelled(drag: impl Fn(f64) -> f64, t_end: f64, rel_tol: f64) -> Option<(f64, f64)> {
    let start = State {
        t: 0.0,
        x: [0.0],
        v: [V0],
    };
    converge(0.1, rel_tol, |eps| {
        Some(euler_to_time(|_, &[v]: &[f64; 1], _| [drag(v)], start, t_end, eps).x[0])
    })
}

fn print_distances(drag: impl Fn(f64) -> f64, times: &[f64]) {
    for &t in times {
        match distance_travelled(&drag, t, 1e-3) {
            Some((x, eps)) => {
                println!("Distance travelled by mass in {t} s: {x:.6} m, epsilon = {eps} s")
            }
            None => println!("Distance travelled by mass in {t} s: did not converge"),
        }
    }
}

pub fn ex1_18() {
    print_heading("Exercise 1.18");

    println!("d^2x/dt^2 = -{A}dx/dt:");
    print_distances(|v| -A * v, &[1.0, 10.0, 100.0]);

    println!("d^2x/dt^2 = -{A}(dx/dt)^2:");
    print_distances(|v| -A * v * v, &[1.0, 10.0, 1e2, 1e3, 1e4, 1e5, 1e6]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_drag_matches_closed_form() {
        for t in [1.0, 10.0, 100.0] {
            let exact = V0 / A * (1.0 - (-A * t).exp());
            let (x, _) = distance_travelled(|v| -A * v, t, 1e-5).unwrap();
            assert!((x - exact).abs() < 2e-5 * exact, "t = {t}: {x} vs {exact}");
        }
    }

    #[test]
    fn quadratic_drag_matches_closed_form() {
        for t in [1.0, 10.0, 100.0, 1e3] {
            let exact = (1.0 + A * V0 * t).ln() / A;
            let (x, _) = distance_travelled(|v| -A * v * v, t, 1e-5).unwrap();
            assert!((x - exact).abs() < 2e-5 * exact, "t = {t}: {x} vs {exact}");
        }
    }
}
