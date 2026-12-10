fn main() {
    let mut corte = 5;
    let aprueba = |n| n >= corte;
    corte = 6;
    println!("{corte}");
    println!("{}", aprueba(5));
}
