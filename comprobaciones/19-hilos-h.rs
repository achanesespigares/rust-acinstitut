// Ejercicio 5: compila, y con mala suerte sale 1. Con una pausa en medio, sale 1 seguro.
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

fn main() {
    let sal = Mutex::new(0);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                let n = *sal.lock().unwrap();
                thread::sleep(Duration::from_millis(300));
                *sal.lock().unwrap() = n + 1;
            });
        }
    });
    println!("{}", sal.lock().unwrap());
}
