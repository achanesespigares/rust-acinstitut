use std::rc::Rc;

fn main() {
    let x = Rc::new(5);
    let y = x;
    println!("{x} {y}");
}
