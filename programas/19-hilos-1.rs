use std::thread;

fn main() {
    let ayudante = thread::spawn(|| {
        println!("pelo patatas");
    });
    println!("corto cebolla");
    ayudante.join().unwrap();
    println!("a la mesa");
}
