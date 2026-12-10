// Ejercicio 4: el restaurante que no cierra, arreglado. Y sin arreglar.
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for nombre in ["Ana", "Luis"] {
        let suyo = tx.clone();
        thread::spawn(move || suyo.send(nombre).unwrap());
    }
    drop(tx);
    let mut platos: Vec<&str> = rx.into_iter().collect();
    platos.sort();
    println!("{platos:?}");
}
