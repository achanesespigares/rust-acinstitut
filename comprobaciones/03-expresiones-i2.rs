fn main() {
    let suma: f64 = 0.1 + 0.2;
    let tres = 0.3;
    let cerca = (suma - tres).abs() < 0.000001;
    println!("{cerca}");
}
