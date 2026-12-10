use std::rc::Rc;
use std::thread;

fn main() {
    let bote = Rc::new(5);
    let otro = Rc::clone(&bote);
    thread::spawn(move || {
        println!("{otro}");
    });
    println!("{bote}");
}
