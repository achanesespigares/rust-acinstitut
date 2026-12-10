use std::hint::black_box;

fn suma(hasta: u64) -> u64 {
    let mut t = 0;
    for n in 0..hasta {
        t += n * n % 7;
    }
    t
}

pub fn tirado() {
    suma(10_000_000);
}

pub fn mirado() {
    let n = black_box(10_000_000);
    black_box(suma(n));
}
