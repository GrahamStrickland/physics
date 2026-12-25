use num_traits::Zero;

/// Euler's method for solution of second order IVPs with templated
/// dimension `D` and value type `T`.
///
/// # Arguments
///
/// * `d2xs` - Array of functions f(dx/dt, x, t) for d^2x / dt^2 in each
/// dimension, passed `x1s`, `xs`, and `t` as arguments.
/// * `x1s` - Array of initial velocities dx / dt in each dimension.
/// * `xs` - Array  of initial positions x in each dimension.
/// * `cond` - Stopping condition, passed `x1s`, `xs`, and `t` as arguments.
/// * `eps` - Small time interval to be used in approximation.
///
/// # Returns
///
/// `std::pair` containing an array of approximations to x in the
/// first position and the final time in the second.
pub fn euler_2d_ivp<F, const D: usize, P, T>(
    d2xs: [F; D],
    mut x1s: [T; D],
    mut xs: [T; D],
    cond: P,
    eps: T,
) -> ([T; D], T)
where
    T: Zero + std::ops::AddAssign + std::ops::Mul<Output = T> + std::marker::Copy,
    F: Fn([T; D], [T; D], T) -> T,
    P: Fn([T; D], [T; D], T) -> bool,
{
    let mut x2s: [T; D] = [T::zero(); D];
    let mut t = T::zero();

    while cond(x1s, xs, t) {
        for i in 0..D {
            x2s[i] = d2xs[i](x1s, xs, t);
            xs[i] = xs[i] + eps * x1s[i];
            x1s[i] = x1s[i] + eps * x2s[i];
        }
        t += eps;
    }

    (xs, t)
}
