// Ejercicios 7 y 8.
#[inline(never)]
fn doble(n: i32) -> i32 {
    n * 2
}

#[unsafe(no_mangle)]
pub fn bonita(n: i32) -> i32 {
    doble(doble(n)) + 1
}

#[unsafe(no_mangle)]
pub fn hasta(n: u32) -> u32 {
    (0..n).sum()
}

#[allow(dead_code)]
fn main() {
    println!("{} {} {}", bonita(5), hasta(5), hasta(101));
}
