use std::cell::RefCell;

fn main() {
    let kitty = RefCell::new(100);
    let ana = kitty.borrow();
    println!("{ana}");
    drop(ana);
    *kitty.borrow_mut() -= 30;
    println!("{}", kitty.borrow());
}
