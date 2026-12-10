struct Metros(f64);

fn main() {
    let m = Metros(2.0);
    println!("{} {} {}", m.0, size_of::<Metros>(), size_of::<f64>());
}
