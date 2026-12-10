use std::cell::RefCell;

fn main() {
    let bote = RefCell::new(100);
    let ana = bote.borrow();
    let mut luis = bote.borrow_mut();
    *luis -= 30;
    println!("{ana}");
}
