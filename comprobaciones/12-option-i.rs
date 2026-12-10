use std::num::ParseIntError;

#[derive(Debug)]
#[allow(dead_code)]
enum Fallo {
    NoEsNumero,
    Negativo(i32),
}

impl From<ParseIntError> for Fallo {
    fn from(_: ParseIntError) -> Fallo {
        Fallo::NoEsNumero
    }
}

fn precio(texto: &str) -> Result<i32, Fallo> {
    let n: i32 = texto.parse()?;
    if n < 0 {
        return Err(Fallo::Negativo(n));
    }
    Ok(n)
}

fn main() {
    println!("{:?} {:?} {:?}", precio("25"), precio("-3"), precio("gratis"));
}
