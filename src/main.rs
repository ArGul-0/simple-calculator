use std::io;

fn main() {
    println!("Welcome to the calculator!");

    const OWNER_NAME: &str = "ArGul";
    const REPO_URL: &str = "https://github.com/ArGul-0/simple-calculator";
    println!("Made by {}. GitHub: {}", OWNER_NAME, REPO_URL);

    let mut first_value = String::new();
    let mut second_value = String::new();
    let mut operation = String::new();

    println!("First value: ");
    io::stdin()
        .read_line(&mut first_value)
        .expect("Failed to read input.");

    println!("Second value: ");
    io::stdin()
        .read_line(&mut second_value)
        .expect("Failed to read input.");

    let first_value: f64 = first_value.trim().parse().unwrap();
    let second_value: f64 = second_value.trim().parse().unwrap();

    println!("Operation: ");
    io::stdin()
        .read_line(&mut operation)
        .expect("Failed to read input.");

    let operation = operation.trim();

    let result = match operation {
        "+" => add(first_value, second_value),
        "-" => subtract(first_value, second_value),
        "*" => multiply(first_value, second_value),
        "/" => divide(first_value, second_value),
        _ => 0.0,
    };

    println!("Result: {}", result);
}

fn add(a: f64, b: f64) -> f64 {
    a + b
}

fn subtract(a: f64, b: f64) -> f64 {
    a - b
}

fn multiply(a: f64, b: f64) -> f64 {
    a * b
}

fn divide(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        return 0.0;
    }

    a / b
}
