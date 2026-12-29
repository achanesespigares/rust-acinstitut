// Exercise 5: it compiles, and with bad luck you get 1. With a pause in the middle, you get 1 for certain.
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

fn main() {
    let salt = Mutex::new(0);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                let n = *salt.lock().unwrap();
                thread::sleep(Duration::from_millis(300));
                *salt.lock().unwrap() = n + 1;
            });
        }
    });
    println!("{}", salt.lock().unwrap());
}
