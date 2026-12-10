use std::num::ParseIntError;

fn total(textos: &[&str]) -> Result<i32, ParseIntError> {
    let mut suma = 0;
    for t in textos {
        let n: i32 = t.parse()?;
        suma += n;
    }
    Ok(suma)
}

fn main() {
    println!("{:?}", total(&["3", "4", "5"]));
    println!("{:?}", total(&["3", "x", "5"]));
}
