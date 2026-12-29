fn half(text: &str) -> Result<i32, std::num::ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n / 2)
}

fn main() {
    println!("{:?}", half("8"));
    half("9");
}
