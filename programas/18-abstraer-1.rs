fn doble(n: i32) -> i32 {
    n * 2
}

fn main() {
    let x = doble(doble(5)) + 1;
    println!("{x}");
}
