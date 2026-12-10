// Capítulo 26, apartado 7: el libro entero, sin copias.
use std::collections::HashMap;
use std::fs;

fn cuenta(texto: &str) -> HashMap<&str, u32> {
    let mut c = HashMap::new();
    for p in texto.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *c.entry(p).or_insert(0) += 1;
    }
    c
}

fn main() {
    let texto = fs::read_to_string("quijote.txt").expect("no se puede leer quijote.txt");
    let minusculas = texto.to_lowercase();
    let c = cuenta(&minusculas);
    let total: u32 = c.values().sum();
    let mut todas: Vec<(&&str, &u32)> = c.iter().collect();
    todas.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{total} palabras, {} distintas", c.len());
    for (p, n) in todas.iter().take(10) {
        println!("{n:7} {p}");
    }
}
