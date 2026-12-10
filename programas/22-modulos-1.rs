mod panaderia {
    pub fn pide(barras: i32) -> i32 {
        barras * precio()
    }

    fn precio() -> i32 {
        2
    }
}

fn main() {
    println!("{}", panaderia::pide(3));
    println!("{}", panaderia::precio());
}
