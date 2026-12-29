struct Meters(f64);

fn main() {
    let m = Meters(2.0);
    println!("{} {} {}", m.0, size_of::<Meters>(), size_of::<f64>());
}
