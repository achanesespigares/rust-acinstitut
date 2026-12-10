use std::thread;

fn main() {
    let mut sal = 0;
    thread::scope(|s| {
        s.spawn(|| {
            sal += 1;
        });
        s.spawn(|| {
            sal += 1;
        });
    });
    println!("{sal}");
}
