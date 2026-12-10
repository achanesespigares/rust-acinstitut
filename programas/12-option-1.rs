fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    let uno = divide(12, 4);
    let otro = divide(12, 0);
    println!("{uno:?} {otro:?}");
}
