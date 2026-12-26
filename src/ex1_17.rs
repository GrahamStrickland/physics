use super::euler::euler_2d_ivp;
use super::utils::print_heading;

pub fn ex1_17() {
    let g = 9.8; // Earth's gravitational constant (m/s^2)
    let l = 1.0; // length of pendulum (m)
    let theta_target = 0.0; // target angle (radians)
    let err = 0.001; // acceptable relative error

    let mut eps = 0.1; // small time interval
    let mut t1: f64; // first approximation to t
    let mut t2: f64 = 0.0; // second approximation to t
    let d2thetas =
        [|_theta1s: [f64; 1], thetas: [f64; 1], _t: f64| -> f64 { -g * thetas[0].sin() / l }];
    let theta1s = [0.0];
    let thetas = [std::f64::consts::PI / 2.0];
    let cond = |_theta1s: [f64; 1], thetas: [f64; 1], _t: f64| -> bool { thetas[0] > theta_target };

    print_heading(String::from("Exercise 1.17"));

    loop {
        eps *= 0.5;
        t1 = t2;
        let res = euler_2d_ivp(d2thetas, theta1s, thetas, cond, eps);
        t2 = res.1;

        if (t2 - t1).abs() / (t2).abs() <= err {
            break;
        }
    }

    println!(
        "Time taken for pendulum to reach vertical at {} radians: {} s, epsilon = {} s",
        theta_target, t2, eps
    );
}
