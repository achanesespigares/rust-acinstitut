fn mayor<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

fn main() {
    let uno = mayor(7, 9);
    let otro = mayor("sol", "mar");
    println!("{uno} {otro}");
}
