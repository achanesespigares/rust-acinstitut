use std::cell::RefCell;

fn main() {
    let bote = RefCell::new(100);
    let ana = bote.borrow();
    println!("{ana}");
    drop(ana);
    *bote.borrow_mut() -= 30;
    println!("{}", bote.borrow());
}
