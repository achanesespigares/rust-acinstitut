fn main() {
    let mut s = String::from("sun");
    let a = &s;
    let b = &s;
    println!("{a}");
    println!("{b}");
    s.push('!');
    println!("{s}");
}
