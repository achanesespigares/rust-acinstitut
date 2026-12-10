struct Metros(f64);
struct Pies(f64);

fn salta(altura: Metros) {
    println!("Salto {} metros", altura.0);
}

fn main() {
    let liston = Pies(6.0);
    salta(liston);
}
