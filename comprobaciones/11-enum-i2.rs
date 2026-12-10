enum Figura {
    Circulo(f64),
    Rectangulo(f64, f64),
}

fn main() {
    let figura = Figura::Rectangulo(2.0, 2.0);
    match figura {
        Figura::Rectangulo(a, b) if a == b => println!("Un cuadrado"),
        Figura::Circulo(_) => println!("Un círculo"),
    }
}
