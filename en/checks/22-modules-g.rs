// section 9: pub(crate), super and pub use
mod store {
    pub mod bakery {
        pub fn order(loaves: i32) -> i32 {
            super::jot_down(loaves);
            loaves * 2
        }

        pub(crate) fn ovens() -> i32 {
            3
        }
    }

    fn jot_down(loaves: i32) {
        println!("{loaves} coming up");
    }

    pub use bakery::order;
}

fn main() {
    println!("{}", store::order(3));
    println!("{}", store::bakery::ovens());
}
