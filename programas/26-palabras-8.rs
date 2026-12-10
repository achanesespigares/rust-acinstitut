use std::collections::HashMap;

fn cuenta(texto: &str) -> HashMap<&str, u32> {
    let mut veces = HashMap::new();
    for p in texto
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| !p.is_empty())
    {
        *veces.entry(p).or_insert(0) += 1;
    }
    veces
}

fn main() {
    let veces;
    {
        let minusculas = "Sí y SÍ".to_lowercase();
        veces = cuenta(&minusculas);
    }
    println!("{} distintas", veces.len());
}
