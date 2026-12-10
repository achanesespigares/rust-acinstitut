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

        pub fn cuenta(&self) -> u32 {
            self.monedas
        }
    }
}

use hucha::Hucha;

fn main() {
    let mut h = Hucha::nueva();
    h.mete(3);
    h.mete(2);
    println!("{}", h.cuenta());
}
