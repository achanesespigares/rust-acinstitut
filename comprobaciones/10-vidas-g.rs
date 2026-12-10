fn mas_largo<'a>(a: &'a str, b: &str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    println!("{}", mas_largo("sol", "luna"));
}
