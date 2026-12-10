// La caché: la misma suma de un millón de números, guardados de tres maneras.
use std::collections::LinkedList;
use std::hint::black_box;
use std::time::Instant;

fn mide(serie: &str, f: impl Fn() -> u64) {
    for _ in 0..101 {
        let t = Instant::now();
        black_box(f());
        println!("{serie}\t{}", t.elapsed().as_nanos());
    }
}

fn main() {
    let n = 1_000_000;
    let lista: Vec<u64> = (0..n).collect();
    let enlazada: LinkedList<u64> = (0..n).collect();
    // las posiciones 0, 1, 2… barajadas, siempre igual
    let mut orden: Vec<usize> = (0..n as usize).collect();
    let mut x = 12345u64;
    for i in (1..orden.len()).rev() {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        orden.swap(i, (x >> 33) as usize % (i + 1));
    }
    mide("Vec, en orden", || black_box(&lista).iter().sum());
    mide("Lista enlazada", || black_box(&enlazada).iter().sum());
    mide("Vec, a saltos", || orden.iter().map(|&i| black_box(&lista)[i]).sum());
}
