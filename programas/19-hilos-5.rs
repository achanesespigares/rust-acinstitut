use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        tx.send(String::from("sopa")).unwrap();
        tx.send(String::from("pan")).unwrap();
    });
    for plato in rx {
        println!("{plato}");
    }
}
