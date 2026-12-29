// Exercise 2: (b) and (d) do compile.
use std::thread;

fn main() {
    let mut v = vec![1, 2, 3];
    thread::scope(|s| {
        s.spawn(|| println!("{v:?}"));
        println!("{v:?}");
    });
    thread::scope(|s| {
        s.spawn(|| v.push(4));
    });
    println!("{v:?}");
}
