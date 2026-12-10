// apartado 6: la errata de las fracciones, que compila y miente; y apartado 9
struct Fraccion {
    num: u32,
    den: u32,
}

fn iguales(a: &Fraccion, b: &Fraccion) -> bool {
    a.num * b.den == a.num * b.den
}

fn main() {
    let medio = Fraccion { num: 1, den: 2 };
    let tercio = Fraccion { num: 1, den: 3 };
    println!("{}", iguales(&medio, &tercio));
}
