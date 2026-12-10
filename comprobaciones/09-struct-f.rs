struct Rectangulo {
    ancho: f64,
    alto: f64,
}

impl Rectangulo {
    fn cuadrado(lado: f64) -> Rectangulo {
        Rectangulo { ancho: lado, alto: lado }
    }


    fn area(&self) -> f64 {
        self.ancho * self.alto
    }
}

fn main() {
    let r = Rectangulo::cuadrado(5.0);
    println!("{}", r.area());
}
