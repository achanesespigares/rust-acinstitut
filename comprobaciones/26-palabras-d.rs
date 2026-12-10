// Capítulo 26: los ejercicios, la ley de Zipf, el hash de C y los hilos.
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::hint::black_box;
use std::time::Instant;
use std::{fs, thread};

#[derive(Default)]
struct Djb2(u64);

impl Hasher for Djb2 {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.wrapping_mul(33).wrapping_add(b as u64);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

type Djb2Rapido = BuildHasherDefault<Djb2>;

fn cuenta(texto: &str) -> HashMap<&str, u32> {
    let mut c = HashMap::new();
    for p in texto.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *c.entry(p).or_insert(0) += 1;
    }
    c
}

fn cuenta_djb2(texto: &str) -> HashMap<&str, u32, Djb2Rapido> {
    let mut c = HashMap::default();
    for p in texto.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *c.entry(p).or_insert(0) += 1;
    }
    c
}

fn partes(texto: &str, n: usize) -> Vec<&str> {
    let mut v = Vec::new();
    let mut resto = texto;
    for k in (1..=n).rev() {
        let mut i = resto.len() / k;
        while !resto.is_char_boundary(i) || resto[i..].starts_with(char::is_alphabetic) {
            i += 1;
        }
        v.push(&resto[..i]);
        resto = &resto[i..];
    }
    v
}

fn con_hilos(texto: &str, n: usize) -> HashMap<&str, u32> {
    let mapas: Vec<HashMap<&str, u32>> = thread::scope(|s| {
        let h: Vec<_> = partes(texto, n).into_iter().map(|p| s.spawn(move || cuenta(p))).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut it = mapas.into_iter();
    let mut total = it.next().unwrap();
    for m in it {
        for (p, n) in m {
            *total.entry(p).or_insert(0) += n;
        }
    }
    total
}

fn ordenadas<'a>(c: &HashMap<&'a str, u32>) -> Vec<(&'a str, u32)> {
    let mut v: Vec<(&str, u32)> = c.iter().map(|(p, n)| (*p, *n)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v
}

fn mediana_ms<F: FnMut()>(mut f: F) -> f64 {
    let mut t: Vec<f64> = (0..21)
        .map(|_| {
            let r = Instant::now();
            f();
            r.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    t.sort_by(|a, b| a.partial_cmp(b).unwrap());
    t[10]
}

fn main() {
    let texto = fs::read_to_string("quijote.txt").unwrap();
    let m = texto.to_lowercase();
    let c = cuenta(&m);
    let v = ordenadas(&c);
    // Ejercicio 1
    let veinte: Vec<String> = v[10..20].iter().map(|(p, n)| format!("{p} {n}")).collect();
    println!("de la 11 a la 20: {}", veinte.join(", "));
    // Ejercicio 2
    for p in ["quijote", "sancho", "dulcinea", "rocinante", "rust"] {
        println!("{p}: {:?}", c.get(p));
    }
    // Ejercicio 3
    println!("una sola vez: {}", c.values().filter(|&&n| n == 1).count());
    // Ejercicio 4
    let mut largas: Vec<(usize, usize, &str)> = c.keys().filter(|p| p.chars().count() >= 18).map(|p| (p.chars().count(), p.len(), *p)).collect();
    largas.sort();
    println!("las más largas (letras, bytes): {largas:?}");
    // Ejercicio 5
    let mut sin_filtro: HashMap<&str, u32> = HashMap::new();
    for p in m.split(|c: char| !c.is_alphabetic()) {
        *sin_filtro.entry(p).or_insert(0) += 1;
    }
    let total: u32 = sin_filtro.values().sum();
    let vs = ordenadas(&sin_filtro);
    println!("sin filtro: {total} trozos, {} distintos; el primero {:?}", sin_filtro.len(), vs[0]);
    // Ejercicio 7: cortar sin mirar
    let mitad = texto.len() / 2;
    println!("la mitad, {mitad}, ¿entre dos letras? {}", texto.is_char_boundary(mitad));
    let (a, b) = texto.split_at(mitad);
    println!("alrededor del corte: «{}|{}»", &a[a.len() - 8..], &b[..6]);
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let mut sin_mirar = cuenta(&a);
    for (p, n) in cuenta(&b) {
        *sin_mirar.entry(p).or_insert(0) += n;
    }
    let total: u32 = sin_mirar.values().sum();
    let vm = ordenadas(&sin_mirar);
    println!("sin mirar: {total} palabras, {} distintas; las diez primeras iguales: {}", sin_mirar.len(), vm[..10] == v[..10]);
    // Ejercicio 8
    let estambul = "İstanbul";
    println!("«İ» en minúsculas: {:?}", "İ".to_lowercase().chars().collect::<Vec<_>>());
    let antes: Vec<String> = estambul.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).map(|p| p.to_lowercase()).collect();
    let min = estambul.to_lowercase();
    let despues: Vec<&str> = min.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).collect();
    println!("partiendo primero: {antes:?}; pasando antes a minúsculas: {despues:?}");
    // La ley de Zipf
    for r in [1, 2, 10, 20, 100, 1000, 10000] {
        let (p, n) = v[r - 1];
        println!("Zipf: puesto {r}, «{p}», {n} veces, {r} × {n} = {}", r as u32 * n);
    }
    let maximo = (2..=1000).map(|r| r as u32 * v[r - 1].1).max().unwrap();
    let minimo = (2..=1000).map(|r| r as u32 * v[r - 1].1).min().unwrap();
    println!("Zipf, del puesto 2 al 1000: de {minimo} a {maximo}");
    if cfg!(debug_assertions) {
        return;
    }
    // A fondo 10: el hash de C
    let d = cuenta_djb2(&m);
    println!("con djb2, lo mismo: {}", d.len() == c.len() && d.iter().all(|(p, n)| c[p] == *n));
    println!("~ SipHash {:.1} ms, djb2 {:.1} ms", mediana_ms(|| { black_box(cuenta(black_box(&m))); }), mediana_ms(|| { black_box(cuenta_djb2(black_box(&m))); }));
    // Ejercicio 6
    for n in 1..=4 {
        let h = con_hilos(&m, n);
        println!("{n} hilos, lo mismo: {}", h == c);
    }
    let t: Vec<String> = (1..=4).map(|n| format!("{n} hilos {:.1} ms", mediana_ms(|| { black_box(con_hilos(black_box(&m), n)); }))).collect();
    println!("~ {}", t.join(", "));
}
