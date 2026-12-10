// apartado 2: la Caja del capítulo 21, con llave
mod caja {
    pub struct Caja {
        p: *mut i32,
    }

    impl Caja {
        pub fn nueva(n: i32) -> Caja {
            Caja { p: Box::into_raw(Box::new(n)) }
        }

        pub fn mira(&self) -> &i32 {
            // SAFETY: p es nuestro, y vive hasta el drop.
            unsafe { &*self.p }
        }
    }

    impl Drop for Caja {
        fn drop(&mut self) {
            // SAFETY: viene de nueva, y nadie más puede tocarlo.
            unsafe { drop(Box::from_raw(self.p)) }
        }
    }
}

use caja::Caja;

fn main() {
    let mut otra = 8;
    let mut c = Caja::nueva(7);
    println!("{}", c.mira());
    c.p = &raw mut otra;
}
