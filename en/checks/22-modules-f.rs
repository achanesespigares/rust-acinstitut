// exercises 7 and 8
mod piggy_bank {
    pub struct PiggyBank {
        coins: u32,
    }

    impl PiggyBank {
        pub fn new() -> PiggyBank {
            PiggyBank { coins: 0 }
        }

        pub fn insert(&mut self, n: u32) {
            self.coins += n;
        }

        pub fn smash(self) -> u32 {
            self.coins
        }
    }
}

mod fraction {
    pub struct Fraction {
        num: u32,
        den: u32,
    }

    impl Fraction {
        pub fn new(num: u32, den: u32) -> Option<Fraction> {
            if den == 0 {
                return None;
            }
            let d = gcd(num, den);
            Some(Fraction { num: num / d, den: den / d })
        }

        pub fn parts(&self) -> (u32, u32) {
            (self.num, self.den)
        }
    }

    fn gcd(a: u32, b: u32) -> u32 {
        if b == 0 { a } else { gcd(b, a % b) }
    }
}

use fraction::Fraction;
use piggy_bank::PiggyBank;

fn main() {
    let mut p = PiggyBank::new();
    p.insert(5);
    println!("{}", p.smash());
    println!("{:?}", Fraction::new(6, 8).map(|f| f.parts()));
    println!("{:?}", Fraction::new(1, 0).map(|f| f.parts()));
}
