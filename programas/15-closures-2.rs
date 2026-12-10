fn main() {
    let corte = 5;
    let aprueba = |n| n >= corte;
    let a = aprueba(7);
    let b = aprueba(3);
    println!("{a} {b}");
}
