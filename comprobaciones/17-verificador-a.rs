fn main() {
    let mut s = String::from("sol");
    let a = &s;
    let b = &s;
    println!("{a}");
    println!("{b}");
    s.push('!');
    println!("{s}");
}
