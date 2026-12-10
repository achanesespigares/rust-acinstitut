trait Figura {
    fn area(&self) -> f64;
}

struct Linea {
    largo: f64,
}

fn botes<T: Figura>(f: &T) -> f64 {
    f.area() / 8.0
}

fn main() {
    let raya = Linea { largo: 3.0 };
    println!("{}", botes(&raya));
    println!("{}", raya.largo);
}
