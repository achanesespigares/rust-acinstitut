use std::cell::RefCell;

fn main() {
    let bote = RefCell::new(100);
    *bote.borrow_mut() -= 30;
    let mira = bote.borrow();
    println!("{mira}");
}
