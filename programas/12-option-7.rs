fn precio(texto: &str) -> Result<i32, String> {
    let n: i32 = match texto.parse() {
        Ok(n) => n,
        Err(_) => return Err(String::from("no es un número")),
    };
    if n < 0 {
        return Err(String::from("es negativo"));
    }
    Ok(n)
}

fn main() {
    for t in ["25", "-3", "gratis"] {
        match precio(t) {
            Ok(n) => println!("{t}: {n} euros"),
            Err(motivo) => {
                println!("{t}: {motivo}");
            }
        }
    }
}
