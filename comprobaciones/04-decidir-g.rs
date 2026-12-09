fn main() {
    let mut n = 1;
    let primero = loop {
        if n * n > 500 {
            break n;
        }
        n += 1;
    };
    println!("{primero}");
}
