fn edad(texto: &str) -> Result<u32, String> {
    let n: u32 = match texto.parse() {
        Ok(n) => n,
        Err(_) => return Err(String::from("no es un número")),
    };
    if n > 120 {
        return Err(String::from("nadie tiene tantos años"));
    }
    Ok(n)
}

fn main() {
    println!("{:?} {:?} {:?}", edad("30"), edad("300"), edad("treinta"));
    println!("{:?}", "300".parse::<u8>());
}
