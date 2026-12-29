struct Fraction {
    num: i32,
    den: i32,
}

impl Fraction {
    fn add(&self, other: &Fraction) -> Fraction {
        Fraction {
            num: self.num * other.den + other.num * self.den,
            den: self.den * other.den,
        }
    }
}

fn main() {
    let a = Fraction { num: 1, den: 2 };
    let b = Fraction { num: 1, den: 3 };
    let s = a.add(&b);
    println!("{}/{}", s.num, s.den);
}
