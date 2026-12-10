// apartado 4: cuánto tarda Miri
fn main() {
    let reloj = std::time::Instant::now();
    let mut s = 0u64;
    for i in 0..100_000u64 {
        s = s.wrapping_add(i * i);
    }
    println!("{s}");
    println!("~ {:?}", reloj.elapsed());
}
