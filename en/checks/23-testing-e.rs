// section 6: the typo in the fractions, which compiles and lies; and section 9
struct Fraction {
    num: u32,
    den: u32,
}

fn equal(a: &Fraction, b: &Fraction) -> bool {
    a.num * b.den == a.num * b.den
}

fn main() {
    let half = Fraction { num: 1, den: 2 };
    let third = Fraction { num: 1, den: 3 };
    println!("{}", equal(&half, &third));
}
