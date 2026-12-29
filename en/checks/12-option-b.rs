fn main() {
    let a: Option<i32> = Some(5);
    let b: Option<i32> = None;
    println!("{}", a.unwrap_or(1));
    println!("{}", b.unwrap_or(1));
    println!("{:?} {}", a, b.is_some());
    println!("{}", b.unwrap());
}
