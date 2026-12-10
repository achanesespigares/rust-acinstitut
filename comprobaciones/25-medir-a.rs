// Capítulo 25, apartados 1 y 2: el cronómetro, con y sin -O, y el resultado tirado.
use std::hint::black_box;
use std::time::Instant;

fn suma(hasta: u64) -> u64 {
    let mut t = 0;
    for n in 0..hasta {
        t += n * n % 7;
    }
    t
}

fn main() {
    let reloj = Instant::now();
    let r = suma(10_000_000);
    let con = reloj.elapsed();
    println!("{r}");
    if cfg!(debug_assertions) {
        println!("~ sin -O: {:?}", con);
        return;
    }
    println!("~ con -O: {:?}", con);
    let reloj = Instant::now();
    suma(10_000_000);
    let tirado = reloj.elapsed();
    println!("~ resultado tirado: {:?}", tirado);
    println!("el tirado tarda menos de un microsegundo: {}", tirado.as_nanos() < 1000);
    let reloj = Instant::now();
    black_box(suma(black_box(10_000_000)));
    let mirado = reloj.elapsed();
    println!("~ con black_box: {:?}", mirado);
    println!("con black_box tarda más de un milisegundo: {}", mirado.as_micros() > 1000);
}
