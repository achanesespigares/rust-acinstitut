fn mitad(texto: &str) -> Result<i32, std::num::ParseIntError> {
    let n: i32 = texto.parse()?;
    Ok(n / 2)
}

fn main() {
    println!("{:?}", mitad("8"));
    mitad("9");
}
