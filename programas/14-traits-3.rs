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

fn botes<T: Figura>(f: &T) -> f64 {
    f.area() / 8.0
}

fn main() {
    let suelo = Cuadrado { lado: 4.0 };
    let mesa = Circulo { radio: 2.0 };
    let a = botes(&suelo);
    let b = botes(&mesa);
    println!("{a} y {b} botes de pintura");
}
