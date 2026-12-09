fn main() {
    let mut a = 1;
    let mut b = 2;
    let guardado = a;
    a = b;
    b = guardado;
    println!("{a} {b}");
}
