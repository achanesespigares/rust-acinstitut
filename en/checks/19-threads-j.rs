// Exercise 6 and section 10: the ones without it.
use std::cell::RefCell;
use std::rc::Rc;

fn send<T: Send>() {}

fn sync<T: Sync>() {}

fn main() {
    send::<Rc<String>>();
    send::<Vec<Rc<i32>>>();
    sync::<RefCell<i32>>();
}
