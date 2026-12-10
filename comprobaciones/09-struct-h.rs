struct Fraccion {
    num: i32,
    den: i32,
}

impl Fraccion {
    fn suma(&self, otra: &Fraccion) -> Fraccion {
        Fraccion {
            num: self.num * otra.den + otra.num * self.den,
            den: self.den * otra.den,
        }
    }
}

fn main() {
    let a = Fraccion { num: 1, den: 2 };
    let b = Fraccion { num: 1, den: 3 };
    let s = a.suma(&b);
    println!("{}/{}", s.num, s.den);
}
