fn larger<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

fn main() {
    println!("{}", larger(String::from("sun"), String::from("sea")));
    println!("{}", larger('a', 'z'));
}
