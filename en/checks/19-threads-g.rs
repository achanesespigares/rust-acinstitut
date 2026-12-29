// Exercise 4: the restaurant that never closes, fixed. And not fixed.
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for name in ["Ana", "Luis"] {
        let theirs = tx.clone();
        thread::spawn(move || theirs.send(name).unwrap());
    }
    drop(tx);
    let mut dishes: Vec<&str> = rx.into_iter().collect();
    dishes.sort();
    println!("{dishes:?}");
}
