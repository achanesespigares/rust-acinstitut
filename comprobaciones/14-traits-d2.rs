fn mayor<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

fn main() {
    println!("{}", mayor(String::from("sol"), String::from("mar")));
    println!("{}", mayor('a', 'z'));
}
