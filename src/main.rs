fn main() {
    let result = calculate_total(19.5, 3);
    println!("result: {result:.2}");
}

fn calculate_total(price: f64, quantity: u32) -> f64 {
    price * f64::from(quantity)
}
