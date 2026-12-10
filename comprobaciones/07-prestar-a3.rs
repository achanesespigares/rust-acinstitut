fn main() {
    let mut s = String::from("a");
    let x = &mut s;
    println!("{s}");
    x.push_str("b");
}
