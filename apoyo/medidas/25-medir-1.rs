// El ruido: la misma suma, mil veces. Escribe «serie<tab>nanosegundos».
use std::hint::black_box;
use std::time::Instant;

fn suma(v: &[u64]) -> u64 {
    v.iter().sum()
}

fn main() {
    let v: Vec<u64> = (0..100_000).collect();
    for _ in 0..1000 {
        let t = Instant::now();
        black_box(suma(black_box(&v)));
        println!("suma\t{}", t.elapsed().as_nanos());
    }
}
