fn create() -> &String {
    let s = String::from("hello");
    &s
}

fn main() {
    println!("{}", create());
}
