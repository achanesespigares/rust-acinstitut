// Exercises 7 and 8.
#[inline(never)]
fn double(n: i32) -> i32 {
    n * 2
}

#[unsafe(no_mangle)]
pub fn pretty(n: i32) -> i32 {
    double(double(n)) + 1
}

#[unsafe(no_mangle)]
pub fn up_to(n: u32) -> u32 {
    (0..n).sum()
}

#[allow(dead_code)]
fn main() {
    println!("{} {} {}", pretty(5), up_to(5), up_to(101));
}
