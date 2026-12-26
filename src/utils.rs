pub fn print_heading(heading: &str) {
    let border = "=".repeat(heading.len() + 1);
    println!("{border}\n{heading}:\n{border}");
}
