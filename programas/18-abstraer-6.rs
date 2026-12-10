pub trait Figura {
    fn area(&self) -> f64;
}

pub struct Cuadrado(f64);

impl Figura for Cuadrado {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

pub fn conocida(f: &Cuadrado) -> f64 {
    f.area()
}

pub fn cualquiera(f: &dyn Figura) -> f64 {
    f.area()
}
