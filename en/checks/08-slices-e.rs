fn main() {
    let mut s = String::from("here and there");
    let start = &s[..4];
    s.clear();
    println!("{start}");
}
