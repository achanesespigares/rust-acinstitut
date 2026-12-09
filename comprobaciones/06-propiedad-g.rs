fn main() {
    let a = String::from("Ana");
    let b = a;
    drop(a);
    println!("{b}");
}
