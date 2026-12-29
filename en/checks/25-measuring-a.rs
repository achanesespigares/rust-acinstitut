// Chapter 25, sections 1 and 2: the stopwatch, with and without -O, and the result thrown away.
use std::hint::black_box;
use std::time::Instant;

fn sum(up_to: u64) -> u64 {
    let mut t = 0;
    for n in 0..up_to {
        t += n * n % 7;
    }
    t
}

fn main() {
    let clock = Instant::now();
    let r = sum(10_000_000);
    let with = clock.elapsed();
    println!("{r}");
    if cfg!(debug_assertions) {
        println!("~ without -O: {:?}", with);
        return;
    }
    println!("~ with -O: {:?}", with);
    let clock = Instant::now();
    sum(10_000_000);
    let ignored = clock.elapsed();
    println!("~ result ignored: {:?}", ignored);
    println!("the ignored one takes less than a microsecond: {}", ignored.as_nanos() < 1000);
    let clock = Instant::now();
    black_box(sum(black_box(10_000_000)));
    let watched = clock.elapsed();
    println!("~ with black_box: {:?}", watched);
    println!("with black_box it takes more than a millisecond: {}", watched.as_micros() > 1000);
}
