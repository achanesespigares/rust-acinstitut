fn main() {
    let mut s = String::from("a");
    let x = &mut s;
    x.push_str("b");
    println!("{s}");
}
