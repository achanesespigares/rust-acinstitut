// Capítulo 26, apartado 8: el libro entero, sin copias y con dos hilos.
use std::collections::HashMap;
use std::{fs, thread};

fn cuenta(texto: &str) -> HashMap<&str, u32> {
    let mut c = HashMap::new();
    for p in texto.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *c.entry(p).or_insert(0) += 1;
    }
    c
}

fn corte(texto: &str) -> usize {
    let mut i = texto.len() / 2;
    while !texto.is_char_boundary(i) || texto[i..].starts_with(char::is_alphabetic) {
        i += 1;
    }
    i
}

fn main() {
    let texto = fs::read_to_string("quijote.txt").expect("no se puede leer quijote.txt");
    let (a, b) = texto.split_at(corte(&texto));
    let (a, b) = thread::scope(|s| {
        let otro = s.spawn(|| a.to_lowercase());
        let b = b.to_lowercase();
        (otro.join().unwrap(), b)
    });
    let total = thread::scope(|s| {
        let otro = s.spawn(|| cuenta(&a));
        let mut mia = cuenta(&b);
        for (p, n) in otro.join().unwrap() {
            *mia.entry(p).or_insert(0) += n;
        }
        mia
    });
    let palabras: u32 = total.values().sum();
    let mut todas: Vec<(&&str, &u32)> = total.iter().collect();
    todas.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{palabras} palabras, {} distintas", total.len());
    for (p, n) in todas.iter().take(10) {
        println!("{n:7} {p}");
    }
    println!("corte en el byte {} (la mitad es {})", corte(&texto), texto.len() / 2);
}
