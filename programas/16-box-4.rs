use std::rc::Rc;

fn main() {
    let ana = Rc::new(100);
    let luis = Rc::clone(&ana);
    println!("{}", Rc::strong_count(&ana));
    drop(ana);
    println!("{}", Rc::strong_count(&luis));
    println!("{luis}");
}
