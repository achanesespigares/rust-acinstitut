// Apartado 1: el mismo programa, muchas veces (./programa x). Y sin esperar al ayudante.
use std::thread;

fn main() {
    if std::env::args().count() == 1 {
        return;
    }
    let ayudante = thread::spawn(|| {
        println!("pelo patatas");
    });
    println!("corto cebolla");
    ayudante.join().unwrap();
    println!("a la mesa");
}
