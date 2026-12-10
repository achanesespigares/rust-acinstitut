use std::collections::HashMap;

fn main() {
    let mut letras = HashMap::new();
    for dia in ["lunes", "martes", "jueves", "viernes"] {
        letras.insert(dia, dia.len());
    }
    println!("{:?}", letras.get("martes"));
}
