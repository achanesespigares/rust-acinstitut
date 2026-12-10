use std::cell::RefCell;

fn main() {
    let c = RefCell::new(5);
    let a = c.borrow();
    let b = c.borrow();
    println!("{a} {b}");
}
