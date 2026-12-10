trait Figura {
    fn area(&self) -> f64;
}

struct Cuadrado {
    lado: f64,
}

struct Circulo {
    radio: f64,
}

impl Figura for Cuadrado {
    fn area(&self) -> f64 {
        self.lado * self.lado
    }
}

impl Figura for Circulo {
    fn area(&self) -> f64 {
        3.14 * self.radio * self.radio
    }
}

fn main() {
    let suelo = Cuadrado { lado: 4.0 };
    let mesa = Circulo { radio: 2.0 };
    let lista: [&dyn Figura; 2] = [&suelo, &mesa];
    for f in lista {
        println!("{}", f.area());
    }
}
