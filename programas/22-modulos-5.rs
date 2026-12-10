mod tienda {
    pub mod panaderia {
        pub fn pide(barras: i32) -> i32 {
            super::apunta(barras);
            barras * 2
        }
    }

    fn apunta(barras: i32) {
        println!("van {barras}");
    }

    pub use panaderia::pide;
}

fn main() {
    println!("{}", tienda::pide(3));
}
