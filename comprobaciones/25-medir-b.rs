// Capítulo 25: las cuentas de los ejercicios y de las conexiones, y dos medidas de los ejercicios.
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;

fn mediana(v: &[f64]) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn media(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn main() {
    // Ejercicio 2
    let medidas = [12.0, 11.0, 13.0, 12.0, 250.0, 12.0, 11.0, 13.0, 12.0];
    println!("ejercicio 2: suma {}, media {:.1}, mediana {}", medidas.iter().sum::<f64>(), media(&medidas), mediana(&medidas));
    // Conexiones: el bar
    let mut bar = vec![2000.0; 10];
    bar.push(2_000_000.0);
    println!("el bar: media {:.0}, mediana {}", media(&bar), mediana(&bar));
    // Ejercicio 5: 10 s, ordena 92 %, lee 2 %
    let (total, ordena, lee) = (10.0f64, 9.2, 0.2);
    println!("ejercicio 5: lee 10 veces más rápida, {:.2} s; ordena, {:.2} s", total - lee + lee / 10.0, total - ordena + ordena / 10.0);
    if cfg!(debug_assertions) {
        return;
    }
    // Ejercicio 4: filas o columnas
    let lado = 2000;
    let m: Vec<f64> = (0..lado * lado).map(|n| n as f64).collect();
    let reloj = Instant::now();
    let mut s = 0.0;
    for f in 0..lado {
        for c in 0..lado {
            s += black_box(&m)[f * lado + c];
        }
    }
    let filas = reloj.elapsed();
    let reloj = Instant::now();
    let mut s2 = 0.0;
    for c in 0..lado {
        for f in 0..lado {
            s2 += black_box(&m)[f * lado + c];
        }
    }
    let columnas = reloj.elapsed();
    println!("~ ejercicio 4: filas {:?}, columnas {:?}", filas, columnas);
    println!("ejercicio 4: suman lo mismo: {}", s == s2);
    // Ejercicio 7: buscar entre diez nombres
    let nombres = ["ana", "luis", "eva", "pau", "noa", "leo", "ivan", "sara", "teo", "mar"];
    let v: Vec<(&str, u32)> = nombres.iter().enumerate().map(|(i, n)| (*n, i as u32)).collect();
    let h: HashMap<&str, u32> = v.iter().cloned().collect();
    let reloj = Instant::now();
    let mut s = 0;
    for _ in 0..1_000_000 {
        for n in nombres {
            s += black_box(&v).iter().find(|(k, _)| *k == n).unwrap().1;
        }
    }
    let en_vec = reloj.elapsed();
    let reloj = Instant::now();
    let mut s2 = 0;
    for _ in 0..1_000_000 {
        for n in nombres {
            s2 += black_box(&h)[n];
        }
    }
    let en_hash = reloj.elapsed();
    println!("~ ejercicio 7: Vec {:.1} ns, HashMap {:.1} ns por búsqueda", en_vec.as_nanos() as f64 / 1e7, en_hash.as_nanos() as f64 / 1e7);
    println!("ejercicio 7: encuentran lo mismo: {}; el Vec va más deprisa: {}", s == s2, en_vec < en_hash);
}
