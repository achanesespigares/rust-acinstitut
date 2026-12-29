fn greet(name: &str) -> String {
    let mut s = String::from("Hello, ");
    s.push_str(name);
    s
}

fn main() {
    println!("{}", greet("Ana"));
}
