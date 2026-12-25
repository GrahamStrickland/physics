pub fn print_heading(heading: String) {
    let border = "=".repeat(heading.len() + 1);
    println!("{}\n{}:\n{}", border, heading, border);
}
