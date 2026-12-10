use std::num::ParseIntError;

fn suma(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    let uno = suma("3", "4");
    let otro = suma("3", "hola");
    println!("{uno:?}");
    println!("{otro:?}");
}
