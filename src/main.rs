mod euler;
mod ex1_17;
mod ex1_18;
mod p1_7;
mod utils;

fn main() {
    utils::print_heading(
        "Numerical Solutions and plots for exercises from \"Introduction to Classical Mechanics\" - David Morin",
    );

    p1_7::p1_7();
    ex1_17::ex1_17();
    ex1_18::ex1_18();
}
