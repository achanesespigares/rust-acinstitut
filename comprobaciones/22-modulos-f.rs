// ejercicio 7 y 8
mod hucha {
    pub struct Hucha {
        monedas: u32,
    }

    impl Hucha {
        pub fn nueva() -> Hucha {
            Hucha { monedas: 0 }
        }

        pub fn mete(&mut self, n: u32) {
            self.monedas += n;
        }

        pub fn rompe(self) -> u32 {
            self.monedas
        }
    }
}

mod fraccion {
    pub struct Fraccion {
        num: u32,
        den: u32,
    }

    impl Fraccion {
        pub fn nueva(num: u32, den: u32) -> Option<Fraccion> {
            if den == 0 {
                return None;
            }
            let d = mcd(num, den);
            Some(Fraccion { num: num / d, den: den / d })
        }

        pub fn partes(&self) -> (u32, u32) {
            (self.num, self.den)
        }
    }

    fn mcd(a: u32, b: u32) -> u32 {
        if b == 0 { a } else { mcd(b, a % b) }
    }
}

use fraccion::Fraccion;
use hucha::Hucha;

fn main() {
    let mut h = Hucha::nueva();
    h.mete(5);
    println!("{}", h.rompe());
    println!("{:?}", Fraccion::nueva(6, 8).map(|f| f.partes()));
    println!("{:?}", Fraccion::nueva(1, 0).map(|f| f.partes()));
}
