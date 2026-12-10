// Ejercicio 6 y apartado 10: los que no lo tienen.
use std::cell::RefCell;
use std::rc::Rc;

fn send<T: Send>() {}

fn sync<T: Sync>() {}

fn main() {
    send::<Rc<String>>();
    send::<Vec<Rc<i32>>>();
    sync::<RefCell<i32>>();
}
