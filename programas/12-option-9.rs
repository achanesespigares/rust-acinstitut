use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let edad: u8 = "treinta".parse()?;
    println!("El año que viene, {}", edad + 1);
    Ok(())
}
