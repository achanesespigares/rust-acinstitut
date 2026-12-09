fn media(a: f64, b: f64, c: f64) -> f64 {
    (a + b + c) / 3.0
}

fn main() {
    let m = media(7.0, 8.5, 7.0);
    println!("La media es {m}");
}
