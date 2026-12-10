fn cuenta() -> i32 {
    let mut x = 5;
    let y = &x;
    let z = *y;
    x = z + 1;
    x
}

fn main() {
    println!("{}", cuenta());
}
