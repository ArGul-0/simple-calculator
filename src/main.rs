fn main() 
{
    println!("Welcome to the calculator!");
    let owner_name = "ArGul";
    println!("Made by {}", owner_name);
}

fn add(a: f64, b:f64) -> f64
{
    a + b
}

fn subtract(a: f64, b:f64) -> f64
{
    a - b
}

fn multiply(a: f64, b:f64) -> f64
{
    a * b
}

fn divide(a: f64, b:f64) -> f64
{
    if (b == 0.0)
    {
        return 0.0;
    }

    a / b
}