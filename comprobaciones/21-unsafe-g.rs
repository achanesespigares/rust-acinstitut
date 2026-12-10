// ejercicio 5, arreglado
use std::sync::Mutex;
use std::thread;

static SAL: Mutex<i32> = Mutex::new(0);

fn echa() {
    *SAL.lock().unwrap() += 1;
}

fn main() {
    let a = thread::spawn(echa);
    let b = thread::spawn(echa);
    a.join().unwrap();
    b.join().unwrap();
    println!("{}", SAL.lock().unwrap());
}
