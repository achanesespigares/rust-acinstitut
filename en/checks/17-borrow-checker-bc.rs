fn main() {
    let mut s = String::from("a");
    let t = s.as_str();
    s.push('b');
    println!("{t}");
}
