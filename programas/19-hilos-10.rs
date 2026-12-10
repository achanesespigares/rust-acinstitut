use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let sal = Arc::new(Mutex::new(0));
    let suya = Arc::clone(&sal);
    let ayudante = thread::spawn(move || {
        *suya.lock().unwrap() += 1;
    });
    ayudante.join().unwrap();
    println!("{}", sal.lock().unwrap());
}
