fn f(x: &str, n: usize) -> &str {
    &x[n..]
}

fn main() {
    println!("{}", f("sol", 1));
}
