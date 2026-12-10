enum Figura {
    Circulo(f64),
    Rectangulo(f64, f64),
}

impl Figura {
    fn area(&self) -> f64 {
        match self {
            Figura::Circulo(r) => 3.14 * r * r,
            Figura::Rectangulo(a, b) => a * b,
        }
    }
}

fn main() {
    let rueda = Figura::Circulo(1.0);
    let campo = Figura::Rectangulo(3.0, 4.0);
    let uno = rueda.area();
    let otro = campo.area();
    println!("{uno} y {otro}");
}
