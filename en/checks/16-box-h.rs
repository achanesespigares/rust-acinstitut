use std::rc::Rc;

fn main() {
    println!("{} {}", size_of::<Box<i32>>(), size_of::<Box<[i32; 1000]>>());
    println!("{} {}", size_of::<Box<dyn Fn(i32) -> bool>>(), size_of::<Rc<String>>());
    let a = Rc::new(5);
    let w = Rc::downgrade(&a);
    println!("{} {:?}", Rc::strong_count(&a), w.upgrade());
    drop(a);
    println!("{:?}", w.upgrade());
}
