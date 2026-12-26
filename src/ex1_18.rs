use super::euler::euler_2d_ivp;
use super::utils::print_heading;

fn distance_travelled<F, P>(
    d2xs: [F; 1],
    x1s: [f64; 1],
    xs: [f64; 1],
    cond: P,
    err: f64,
) -> (f64, f64)
where
    F: Fn([f64; 1], [f64; 1], f64) -> f64 + Copy,
    P: Fn([f64; 1], [f64; 1], f64) -> bool + Copy,
{
    let mut t1; // first approximation to t
    let mut t2: f64 = 0.0; // second approximation to t
    let mut eps = 0.1; // small time interval
    let mut x; // distance travelled (m)

    loop {
        t1 = t2;
        let res = euler_2d_ivp(d2xs, x1s, xs, cond, eps);
        x = res.0[0];
        t2 = res.1;
        eps *= 0.1;
        if (t2 - t1).abs() / t2.abs() <= err {
            break;
        }
    }

    (x, eps)
}

fn print_distance_travelled<F, P>(
    t_target: f64,
    d2xs: [F; 1],
    x1s: [f64; 1],
    xs: [f64; 1],
    cond: P,
    err: f64,
) where
    F: Fn([f64; 1], [f64; 1], f64) -> f64 + Copy,
    P: Fn([f64; 1], [f64; 1], f64) -> bool + Copy,
{
    let (x, eps) = distance_travelled(d2xs, x1s, xs, cond, err);

    print!(
        "Distance travelled by mass in {} s: {} m, epsilon = {} s\n",
        t_target, x, eps
    );
}

pub fn ex1_18() {
    let a = 1.0; // s^-1
    let err = 0.001;

    let mut t_target = 1.0; // target time (s)
    let d2xs = [|x1s: [f64; 1], _xs: [f64; 1], _t: f64| -> f64 { -a * x1s[0] }];
    let x1s = [2.0];
    let xs = [0.0];
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };

    print_heading(String::from("Exercise 1.18"));

    print!("d^2x/dt^2 = -{}dx/dt:\n", a);
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);

    t_target = 10.0;
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);

    t_target = 100.0;
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);

    print!("d^2x/dt^2 = -{}(dx/dt)^2:\n", a);
    let d2xs = [|x1s: [f64; 1], _xs: [f64; 1], _t: f64| -> f64 { -a * x1s[0] * x1s[0] }];
    t_target = 1.0;
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);

    t_target = 10.0;
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);

    t_target = 100.0;
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);

    t_target = 1_000.0;
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);

    t_target = 10_000.0;
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);

    t_target = 100_000.0;
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);

    t_target = 1_000_000.0;
    let cond = |_x1s: [f64; 1], _xs: [f64; 1], t: f64| -> bool { t < t_target };
    print_distance_travelled(t_target, d2xs, x1s, xs, cond, err);
}
