// section 4: how long Miri takes
fn main() {
    let clock = std::time::Instant::now();
    let mut s = 0u64;
    for i in 0..100_000u64 {
        s = s.wrapping_add(i * i);
    }
    println!("{s}");
    println!("~ {:?}", clock.elapsed());
}
