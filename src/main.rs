mod euler;
mod ex1_17;
mod utils;

use ex1_17::ex1_17;
use utils::print_heading;

fn main() {
    print_heading(String::from(
        "Numerical Solutions and plots for exercises from \"Introduction to Classical Mechanics\" - David Morin",
    ));

    ex1_17();
}
