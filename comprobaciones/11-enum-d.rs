enum Figura {
    Circulo(f64),
    Rectangulo(f64, f64),
}

impl Figura {
    fn perimetro(&self) -> f64 {
        match self {
            Figura::Circulo(r) => 2.0 * 3.14 * r,
            Figura::Rectangulo(a, b) => 2.0 * (a + b),
        }
    }
}

fn main() {
    println!("{}", Figura::Circulo(1.0).perimetro());
    println!("{}", Figura::Rectangulo(3.0, 4.0).perimetro());
    println!("{} bytes", size_of::<Figura>());
}
