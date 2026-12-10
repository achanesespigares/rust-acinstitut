use std::rc::Rc;

fn main() {
    let ana = Rc::new(100);
    let luis = Rc::clone(&ana);
    *luis -= 30;
    println!("{ana} {luis}");
}
