fn main() {
    let a = String::from("x");
    let b = a.clone();
    let c = b;
    println!("{a} {c}");
    println!("{}", size_of::<String>());
}
