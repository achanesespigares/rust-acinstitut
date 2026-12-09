fn misterio(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

fn main() {
    println!("{}", misterio(3, 8));
    println!("{}", misterio(misterio(4, 1), 2));
}
