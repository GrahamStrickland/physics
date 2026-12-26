use crate::euler::euler_2d_ivp;
use crate::utils::print_heading;

pub fn p1_7() {
    let g = 9.8; // Earth's gravitational constant (m/s^2)
    let r_target = 2.0; // target radius (m)
    let err = 0.0001; // acceptable relative error

    let mut eps = 0.1; // small time interval
    let mut t1; // first approximation to t
    let mut t2: f64 = 0.0; // second approximation to t
    let d2xs: [&dyn Fn([f64; 2], [f64; 2], f64) -> f64; 2] = [
        &|x1s, xs, _t| (xs[0] * x1s[1] * x1s[1] - g * (1.0 - xs[1].cos())) / 2.0, // dr^2 / dt^2
        &|x1s, xs, _t| (-2.0 * x1s[0] * x1s[1] - g * xs[1].sin()) / xs[0],        // dtheta^2 / dt^2
    ];
    let x1s = [0.0, 0.0]; // initial velocitires -- r (m/s) and dtheta / dt (radians/s)
    let xs = [1.0, std::f64::consts::PI / 18.0]; // initial radius r (m) and angle theta (radians)
    let cond = |_x1s: [f64; 2], xs: [f64; 2], _t: f64| -> bool { xs[0] < r_target };

    print_heading(String::from("Problem 1.7"));

    loop {
        t1 = t2;
        let res = euler_2d_ivp(d2xs, x1s, xs, cond, eps);
        t2 = res.1;
        eps *= 0.1;
        if (t2 - t1).abs() / t2.abs() <= err {
            break;
        }
    }

    println!(
        "Time taken to reach a length of {} m: {} s, epsilon = {} s",
        r_target, t2, eps
    );
}
