mod euler;
mod ex1_17;
mod ex1_18;
mod p1_7;
mod utils;

use ex1_17::ex1_17;
use ex1_18::ex1_18;
use p1_7::p1_7;
use utils::print_heading;

fn main() {
    print_heading(String::from(
        "Numerical Solutions and plots for exercises from \"Introduction to Classical Mechanics\" - David Morin",
    ));

    p1_7();
    ex1_17();
    ex1_18();
}
