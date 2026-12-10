// apartado 9: pub(crate), super y pub use
mod tienda {
    pub mod panaderia {
        pub fn pide(barras: i32) -> i32 {
            super::apunta(barras);
            barras * 2
        }

        pub(crate) fn hornos() -> i32 {
            3
        }
    }

    fn apunta(barras: i32) {
        println!("van {barras}");
    }

    pub use panaderia::pide;
}

fn main() {
    println!("{}", tienda::pide(3));
    println!("{}", tienda::panaderia::hornos());
}
