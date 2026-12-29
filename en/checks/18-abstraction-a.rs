// Section 3: a for comes out the same as the chain. Section 10: the sum, eight at a time.
// Exercises 1 (f), 2, 4 and 5: their sheets.
#[unsafe(no_mangle)]
pub fn with_for(v: &[i32]) -> i32 {
    let mut total = 0;
    for n in v {
        if *n < 0 {
            break;
        }
        total += n;
    }
    total
}

#[unsafe(no_mangle)]
pub fn pretty(v: &[i32]) -> i32 {
    v.iter().copied().take_while(|n| *n >= 0).sum()
}

#[unsafe(no_mangle)]
pub fn sum(v: &[i32]) -> i32 {
    v.iter().sum()
}

#[unsafe(no_mangle)]
pub fn sum_by_hand(v: &[i32]) -> i32 {
    let mut total = 0;
    let mut i = 0;
    while i < v.len() {
        total += v[i];
        i += 1;
    }
    total
}

pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Square(pub f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

#[unsafe(no_mangle)]
pub fn in_sight(side: f64) -> f64 {
    let c = Square(side);
    let f: &dyn Shape = &c;
    f.area()
}

#[unsafe(no_mangle)]
pub fn f() -> i32 {
    let v = [1, 2, 3];
    v.iter().map(|n| n * n).sum()
}

#[unsafe(no_mangle)]
pub fn even_for(v: &[i32]) -> usize {
    let mut how_many = 0;
    for n in v {
        if n % 2 == 0 {
            how_many += 1;
        }
    }
    how_many
}

#[unsafe(no_mangle)]
pub fn even(v: &[i32]) -> usize {
    v.iter().filter(|n| *n % 2 == 0).count()
}

#[unsafe(no_mangle)]
pub fn total_collect(v: &[i32]) -> i32 {
    let doubles: Vec<i32> = v.iter().map(|n| n * 2).collect();
    doubles.iter().sum()
}

#[unsafe(no_mangle)]
pub fn total(v: &[i32]) -> i32 {
    v.iter().map(|n| n * 2).sum()
}

#[allow(dead_code)]
fn main() {
    let v = [3, 4, -1, 8];
    println!("{} {}", with_for(&v), pretty(&v));
    println!("{} {}", sum(&v), sum_by_hand(&v));
    println!("{} {} {} {}", f(), even_for(&v), even(&v), in_sight(3.0));
    println!("{} {}", total_collect(&v), total(&v));
}
