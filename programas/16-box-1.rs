fn main() {
    let n = Box::new(7);
    let m = *n + 1;
    println!("{n} {m}");
}
