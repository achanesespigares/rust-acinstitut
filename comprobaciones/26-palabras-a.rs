// Capítulo 26, apartado 5: el libro entero, con una copia por palabra.
use std::collections::HashMap;
use std::fs;

fn main() {
    let texto = fs::read_to_string("quijote.txt").expect("no se puede leer quijote.txt");
    let mut cuenta: HashMap<String, u32> = HashMap::new();
    let mut total = 0;
    for p in texto.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *cuenta.entry(p.to_lowercase()).or_insert(0) += 1;
        total += 1;
    }
    let mut todas: Vec<(&String, &u32)> = cuenta.iter().collect();
    todas.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{total} palabras, {} distintas", cuenta.len());
    for (p, n) in todas.iter().take(10) {
        println!("{n:7} {p}");
    }
}
