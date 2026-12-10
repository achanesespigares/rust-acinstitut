// ejercicio 1: (a) y (b)
mod hucha {
    pub struct Hucha {
        monedas: u32,
    }

    impl Hucha {
        pub fn nueva() -> Hucha {
            Hucha { monedas: 0 }
        }

        pub fn cuenta(&self) -> u32 {
            self.monedas
        }
    }
}

use hucha::Hucha;

fn main() {
    let mut h = Hucha::nueva();
    h.monedas += 1;
    let g = Hucha { monedas: 100 };
    println!("{} {}", h.cuenta(), g.cuenta());
}
