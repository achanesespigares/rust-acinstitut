fn f(x: &str, y: &str) -> &str {
    if x.len() > 1 { x } else { y }
}

fn main() {
    println!("{}", f("sol", "luna"));
}
