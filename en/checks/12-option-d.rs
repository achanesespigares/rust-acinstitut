fn half(text: &str) -> i32 {
    let n: i32 = text.parse()?;
    n / 2
}

fn main() {
    println!("{}", half("8"));
}
