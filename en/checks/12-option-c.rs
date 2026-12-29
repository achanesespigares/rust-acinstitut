fn root(x: f64) -> Option<f64> {
    if x < 0.0 {
        None
    } else {
        Some(x.sqrt())
    }
}

fn main() {
    println!("{:?} {:?}", root(9.0), root(-1.0));
}
