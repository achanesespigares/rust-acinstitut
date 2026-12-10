// ejercicio 5: dos cocineros y la sal, sin cucharón
use std::thread;

static mut SAL: i32 = 0;

fn echa() {
    unsafe {
        SAL += 1;
    }
}

fn main() {
    let a = thread::spawn(echa);
    let b = thread::spawn(echa);
    a.join().unwrap();
    b.join().unwrap();
    let sal = unsafe { SAL };
    println!("{sal}");
}
