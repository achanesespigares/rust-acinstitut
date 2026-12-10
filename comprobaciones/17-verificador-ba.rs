fn main() {
    let mut x = 1;
    let r = &x;
    let n = *r;
    x = 2;
    println!("{n} {x}");
}
