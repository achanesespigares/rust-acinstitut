fn main() {
    let mut x = 5;
    let y = 8;
    let mut r = &x;
    println!("{r}");
    r = &y;
    x += 1;
    println!("{r} {x}");
}
