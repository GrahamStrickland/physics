/// State of a second-order system with `D` degrees of freedom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State<const D: usize> {
    pub t: f64,
    pub x: [f64; D],
    pub v: [f64; D],
}

impl<const D: usize> State<D> {
    /// Advances x'' = accel(x, v, t) by one step of Euler's method. Every
    /// derivative is evaluated at the start of the step.
    fn euler_step<F>(&self, accel: &F, eps: f64) -> Self
    where
        F: Fn(&[f64; D], &[f64; D], f64) -> [f64; D],
    {
        let a = accel(&self.x, &self.v, self.t);
        Self {
            t: self.t + eps,
            x: std::array::from_fn(|i| self.x[i] + eps * self.v[i]),
            v: std::array::from_fn(|i| self.v[i] + eps * a[i]),
        }
    }
}

/// Integrates from `start` to `t_end` in equal steps no larger than `eps`.
pub fn euler_to_time<const D: usize, F>(accel: F, start: State<D>, t_end: f64, eps: f64) -> State<D>
where
    F: Fn(&[f64; D], &[f64; D], f64) -> [f64; D],
{
    let span = t_end - start.t;
    let steps = (span / eps).ceil() as u64;
    let eps = span / steps as f64;

    let mut s = start;
    for n in 1..=steps {
        s = s.euler_step(&accel, eps);
        s.t = start.t + n as f64 * eps; // avoids accumulating rounding error
    }
    s
}

/// Integrates until `event` falls to zero and returns the time of the crossing,
/// or `None` if there is none before `t_max`. The crossing is interpolated
/// linearly within the last step, which is exact for Euler's method when
/// `event` is linear in `x`.
pub fn euler_until<const D: usize, F, E>(
    accel: F,
    start: State<D>,
    event: E,
    t_max: f64,
    eps: f64,
) -> Option<f64>
where
    F: Fn(&[f64; D], &[f64; D], f64) -> [f64; D],
    E: Fn(&State<D>) -> f64,
{
    let mut s = start;
    let mut before = event(&s);
    while s.t < t_max {
        let next = s.euler_step(&accel, eps);
        let after = event(&next);
        if after <= 0.0 {
            return Some(s.t + eps * before / (before - after));
        }
        (s, before) = (next, after);
    }
    None
}

/// Halves the step, starting from `eps`, until two successive results of `solve`
/// agree to within `rel_tol`. Returns the result and the step that produced it.
///
/// Euler's method is first order, so halving the step halves the error and the
/// last change is itself an estimate of the remaining error.
pub fn converge(
    mut eps: f64,
    rel_tol: f64,
    mut solve: impl FnMut(f64) -> Option<f64>,
) -> Option<(f64, f64)> {
    const MAX_HALVINGS: u32 = 25;

    let mut prev = solve(eps)?;
    for _ in 0..MAX_HALVINGS {
        eps *= 0.5;
        let next = solve(eps)?;
        if (next - prev).abs() <= rel_tol * next.abs() {
            return Some((next, eps));
        }
        prev = next;
    }
    None
}
