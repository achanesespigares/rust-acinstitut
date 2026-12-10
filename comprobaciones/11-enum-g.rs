enum Operacion {
    Suma(f64, f64),
    Resta(f64, f64),
    Mitad(f64),
    Doble(f64),
}

impl Operacion {
    fn calcula(&self) -> f64 {
        match self {
            Operacion::Suma(a, b) => a + b,
            Operacion::Resta(a, b) => a - b,
            Operacion::Mitad(a) => a / 2.0,
            Operacion::Doble(a) => a * 2.0,
        }
    }
}

fn main() {
    let lista = [
        Operacion::Suma(3.0, 2.0),
        Operacion::Resta(3.0, 2.0),
        Operacion::Mitad(8.0),
        Operacion::Doble(5.0),
    ];
    for op in &lista {
        println!("{}", op.calcula());
    }
}
