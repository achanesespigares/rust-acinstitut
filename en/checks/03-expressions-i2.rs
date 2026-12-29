fn main() {
    let sum: f64 = 0.1 + 0.2;
    let three = 0.3;
    let close = (sum - three).abs() < 0.000001;
    println!("{close}");
}
