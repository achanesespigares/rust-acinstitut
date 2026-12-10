fn menor<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

fn main() {
    println!("{} {} {}", menor(7, 3), menor(2.5, 8.0), menor('a', 'z'));
}
