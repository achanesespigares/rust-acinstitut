use std::mem::size_of_val;
fn main() {
    let a: u8 = 1;
    let b: i32 = 2;
    let c: f64 = 3.0;
    let d: char = 'x';
    let e: bool = true;
    println!("{}", size_of_val(&a) + size_of_val(&b) + size_of_val(&c) + size_of_val(&d) + size_of_val(&e));
    println!("{}", size_of::<f32>());
}
