fn main() {
    let mut a = 1;
    let mut b = 2;
    let saved = a;
    a = b;
    b = saved;
    println!("{a} {b}");
}
