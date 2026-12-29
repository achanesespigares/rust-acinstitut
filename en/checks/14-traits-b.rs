fn smaller<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

fn main() {
    println!("{} {} {}", smaller(7, 3), smaller(2.5, 8.0), smaller('a', 'z'));
}
