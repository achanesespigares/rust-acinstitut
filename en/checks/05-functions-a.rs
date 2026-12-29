fn mystery(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

fn main() {
    println!("{}", mystery(3, 8));
    println!("{}", mystery(mystery(4, 1), 2));
}
