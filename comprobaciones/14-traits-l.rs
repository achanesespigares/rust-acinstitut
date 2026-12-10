trait Figura {
    fn area(&self) -> f64;
}

struct Cuadrado {
    lado: f64,
}

struct Circulo {
    radio: f64,
}

struct Nada;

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

fn botes(f: &impl Figura) -> f64 {
    f.area() / 8.0
}

fn main() {
    let a = botes(&Cuadrado { lado: 4.0 });
    let b = botes(&Circulo { radio: 2.0 });
    println!("{a} {b} {} {}", size_of::<&dyn Figura>(), size_of::<Nada>());
}
