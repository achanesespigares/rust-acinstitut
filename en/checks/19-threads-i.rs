// Exercise 6 and section 10: the ones with the license.
use std::cell::RefCell;
use std::sync::{Arc, Mutex, RwLock};

fn send<T: Send>(name: &str) {
    println!("{name} has Send");
}

fn sync<T: Sync>(name: &str) {
    println!("{name} has Sync");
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
