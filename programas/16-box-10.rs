use std::cell::RefCell;
use std::rc::Rc;

struct Socia {
    otra: RefCell<Option<Rc<Socia>>>,
}

impl Drop for Socia {
    fn drop(&mut self) {
        println!("Adiós");
    }
}

fn main() {
    let ana = Rc::new(Socia { otra: RefCell::new(None) });
    let eva = Rc::new(Socia { otra: RefCell::new(None) });
    *ana.otra.borrow_mut() = Some(Rc::clone(&eva));
    *eva.otra.borrow_mut() = Some(Rc::clone(&ana));
    println!("{}", Rc::strong_count(&ana));
}
