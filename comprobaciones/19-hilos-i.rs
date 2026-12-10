// Ejercicio 6 y apartado 10: los que tienen carné.
use std::cell::RefCell;
use std::sync::{Arc, Mutex, RwLock};

fn send<T: Send>(nombre: &str) {
    println!("{nombre} tiene Send");
}

fn sync<T: Sync>(nombre: &str) {
    println!("{nombre} tiene Sync");
}

fn main() {
    send::<i32>("i32");
    send::<String>("String");
    send::<Arc<String>>("Arc<String>");
    send::<Mutex<i32>>("Mutex<i32>");
    send::<RefCell<i32>>("RefCell<i32>");
    sync::<Mutex<i32>>("Mutex<i32>");
    sync::<RwLock<i32>>("RwLock<i32>");
}
