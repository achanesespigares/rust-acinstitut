// Capítulo 25, apartado 6: el programa de las notas, que perfila 25-medir-c.py con callgrind.
use std::hint::black_box;

#[inline(never)]
fn lee(texto: &str) -> Vec<u32> {
    texto.split(' ').map(|t| t.parse().unwrap()).collect()
}

#[inline(never)]
fn ordena(v: &mut [u32]) {
    for i in 0..v.len() {
        for j in 0..v.len() - 1 - i {
            if v[j] > v[j + 1] {
                v.swap(j, j + 1);
            }
        }
    }
}

#[inline(never)]
fn mediana(v: &[u32]) -> u32 {
    v[v.len() / 2]
}

fn main() {
    let texto: Vec<String> = (0..2000u32).map(|n| (n * 7919 % 2000).to_string()).collect();
    let texto = texto.join(" ");
    let mut notas = lee(black_box(&texto));
    ordena(&mut notas);
    println!("{}", mediana(&notas));
}
