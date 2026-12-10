// Capítulo 26: contar el Quijote de tres maneras, 101 veces cada una.
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;
use std::{fs, thread};

fn con_copias(texto: &str) -> HashMap<String, u32> {
    let mut c = HashMap::new();
    for p in texto.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *c.entry(p.to_lowercase()).or_insert(0) += 1;
    }
    c
}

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
    let texto = fs::read_to_string("quijote.txt").unwrap();
    for _ in 0..101 {
        let reloj = Instant::now();
        let c = con_copias(black_box(&texto));
        println!("Una copia por palabra\t{}", reloj.elapsed().as_nanos());
        black_box(c);
    }
    for _ in 0..101 {
        let reloj = Instant::now();
        let minusculas = black_box(&texto).to_lowercase();
        let c = cuenta(&minusculas);
        println!("Sin copias\t{}", reloj.elapsed().as_nanos());
        black_box(c);
    }
    for _ in 0..101 {
        let reloj = Instant::now();
        let texto = black_box(&texto);
        let (a, b) = texto.split_at(corte(texto));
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
        println!("Sin copias, dos hilos\t{}", reloj.elapsed().as_nanos());
        black_box(total);
    }
}
