// Ejercicio 3: cuatro cocineros.
use std::thread;

fn main() {
    let v: Vec<i32> = (1..=100).collect();
    let total: i32 = thread::scope(|s| {
        let recibos: Vec<_> = v.chunks(25).map(|t| s.spawn(move || t.iter().sum::<i32>())).collect();
        println!("{} recibos", recibos.len());
        recibos.into_iter().map(|r| r.join().unwrap()).sum()
    });
    println!("{total}");
}
