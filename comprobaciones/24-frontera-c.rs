// apartado 10 y ejercicio 1: lo que el compilador no deja cruzar
struct Mezcla {
    a: u8,
    b: u32,
    c: u8,
}

pub extern "C" fn mezcla(m: Mezcla) -> u32 {
    m.b + (m.a + m.c) as u32
}

pub extern "C" fn saluda(nombre: String, v: Vec<i32>, ok: bool, p: *const u8) -> f64 {
    (nombre.len() + v.len() + ok as usize + p as usize) as f64
}

fn main() {
    println!("{}", mezcla(Mezcla { a: 1, b: 2, c: 3 }));
    println!("{}", saluda(String::new(), vec![], true, std::ptr::null()));
}
