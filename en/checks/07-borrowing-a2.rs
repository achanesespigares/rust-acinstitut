fn main() {
    let mut s = String::from("a");
    let x = &s;
    s.push_str("b");
    println!("{s}");
}
