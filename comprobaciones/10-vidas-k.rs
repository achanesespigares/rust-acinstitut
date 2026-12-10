struct S {
    n: String,
}

impl S {
    fn f(&self, x: &str) -> &str {
        println!("{x}");
        &self.n
    }
}

fn main() {
    let s = S { n: String::from("sol") };
    println!("{}", s.f("luna"));
}
