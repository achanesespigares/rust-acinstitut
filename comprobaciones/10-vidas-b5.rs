fn f(x: &str, y: &str) -> String {
    String::from(if x.len() > 1 { x } else { y })
}

fn main() {
    println!("{}", f("sol", "luna"));
}
