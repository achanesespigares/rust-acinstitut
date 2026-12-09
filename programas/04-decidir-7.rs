fn main() {
    let mut n = 1;
    let pasa = loop {
        n *= 2;
        if n > 20 {
            break n;
        }
    };
    println!("La primera que pasa de 20 es {pasa}");
}
