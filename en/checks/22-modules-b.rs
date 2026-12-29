// exercise 1: (a) and (b)
mod piggy_bank {
    pub struct PiggyBank {
        coins: u32,
    }

    impl PiggyBank {
        pub fn new() -> PiggyBank {
            PiggyBank { coins: 0 }
        }

        pub fn count(&self) -> u32 {
            self.coins
        }
    }
}

use piggy_bank::PiggyBank;

fn main() {
    let mut p = PiggyBank::new();
    p.coins += 1;
    let q = PiggyBank { coins: 100 };
    println!("{} {}", p.count(), q.count());
}
