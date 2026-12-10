fn divide(a: i32, b: i32) -> i32 {
    a / b
}

fn main() {
    let cero: i32 = "0".parse().unwrap();
    println!("{}", divide(12, cero));
}
