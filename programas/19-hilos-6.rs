use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let plato = String::from("sopa");
        tx.send(plato).unwrap();
        println!("{plato}");
    });
    println!("{:?}", rx.recv());
}
