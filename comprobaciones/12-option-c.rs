fn raiz(x: f64) -> Option<f64> {
    if x < 0.0 {
        None
    } else {
        Some(x.sqrt())
    }
}

fn main() {
    println!("{:?} {:?}", raiz(9.0), raiz(-1.0));
}
