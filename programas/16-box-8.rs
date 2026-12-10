use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let ana = Rc::new(RefCell::new(100));
    let luis = Rc::clone(&ana);
    *luis.borrow_mut() -= 30;
    println!("{}", ana.borrow());
}
