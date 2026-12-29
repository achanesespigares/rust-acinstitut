// Exercise 7 and section 10: the deadlock fixed, and a counter without a ladle. And the deadlock.
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, Ordering};
use std::thread;
use std::time::Duration;

fn main() {
    let pot = Mutex::new(0);
    let pan = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| {
            let _a = pot.lock().unwrap();
            thread::sleep(Duration::from_millis(100));
            let _b = pan.lock().unwrap();
        });
        s.spawn(|| {
            let _a = pot.lock().unwrap();
            thread::sleep(Duration::from_millis(100));
            let _b = pan.lock().unwrap();
        });
    });
    println!("end");
    let salt = AtomicI32::new(0);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                for _ in 0..1_000_000 {
                    salt.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("{}", salt.load(Ordering::Relaxed));
}
