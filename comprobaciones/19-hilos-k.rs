// Ejercicio 7 y apartado 10: el abrazo mortal arreglado, y un contador sin cucharón. Y el abrazo.
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, Ordering};
use std::thread;
use std::time::Duration;

fn main() {
    let olla = Mutex::new(0);
    let sarten = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| {
            let _a = olla.lock().unwrap();
            thread::sleep(Duration::from_millis(100));
            let _b = sarten.lock().unwrap();
        });
        s.spawn(|| {
            let _a = olla.lock().unwrap();
            thread::sleep(Duration::from_millis(100));
            let _b = sarten.lock().unwrap();
        });
    });
    println!("fin");
    let sal = AtomicI32::new(0);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                for _ in 0..1_000_000 {
                    sal.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("{}", sal.load(Ordering::Relaxed));
}
