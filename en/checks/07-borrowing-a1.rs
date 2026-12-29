fn main() {
    let mut s = String::from("a");
    let x = &s;
    let y = &s;
    println!("{x} {y} {s}");
}
