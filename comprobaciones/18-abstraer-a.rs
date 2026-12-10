// Apartado 3: un for sale igual que la cadena. Apartado 10: la suma, de ocho en ocho.
// Ejercicios 1 (f), 2, 4 y 5: sus hojas.
#[unsafe(no_mangle)]
pub fn con_for(v: &[i32]) -> i32 {
    let mut total = 0;
    for n in v {
        if *n < 0 {
            break;
        }
        total += n;
    }
    total
}

#[unsafe(no_mangle)]
pub fn bonita(v: &[i32]) -> i32 {
    v.iter().copied().take_while(|n| *n >= 0).sum()
}

#[unsafe(no_mangle)]
pub fn suma(v: &[i32]) -> i32 {
    v.iter().sum()
}

#[unsafe(no_mangle)]
pub fn suma_a_mano(v: &[i32]) -> i32 {
    let mut total = 0;
    let mut i = 0;
    while i < v.len() {
        total += v[i];
        i += 1;
    }
    total
}

pub trait Figura {
    fn area(&self) -> f64;
}

pub struct Cuadrado(pub f64);

impl Figura for Cuadrado {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

#[unsafe(no_mangle)]
pub fn a_la_vista(lado: f64) -> f64 {
    let c = Cuadrado(lado);
    let f: &dyn Figura = &c;
    f.area()
}

#[unsafe(no_mangle)]
pub fn f() -> i32 {
    let v = [1, 2, 3];
    v.iter().map(|n| n * n).sum()
}

#[unsafe(no_mangle)]
pub fn pares_for(v: &[i32]) -> usize {
    let mut cuantos = 0;
    for n in v {
        if n % 2 == 0 {
            cuantos += 1;
        }
    }
    cuantos
}

#[unsafe(no_mangle)]
pub fn pares(v: &[i32]) -> usize {
    v.iter().filter(|n| *n % 2 == 0).count()
}

#[unsafe(no_mangle)]
pub fn total_collect(v: &[i32]) -> i32 {
    let dobles: Vec<i32> = v.iter().map(|n| n * 2).collect();
    dobles.iter().sum()
}

#[unsafe(no_mangle)]
pub fn total(v: &[i32]) -> i32 {
    v.iter().map(|n| n * 2).sum()
}

#[allow(dead_code)]
fn main() {
    let v = [3, 4, -1, 8];
    println!("{} {}", con_for(&v), bonita(&v));
    println!("{} {}", suma(&v), suma_a_mano(&v));
    println!("{} {} {} {}", f(), pares_for(&v), pares(&v), a_la_vista(3.0));
    println!("{} {}", total_collect(&v), total(&v));
}
