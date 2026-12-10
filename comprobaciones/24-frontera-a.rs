// la biblioteca de los apartados 1, 2, 5, 6, 7 y 11, compilada como cdylib, y Python con ctypes
use std::ffi::{CStr, c_char};

#[unsafe(no_mangle)]
pub extern "C" fn doble(n: i32) -> i32 {
    n * 2
}

pub extern "C" fn triple(n: i32) -> i32 {
    n * 3
}

#[unsafe(no_mangle)]
pub extern "C" fn media(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}

#[unsafe(no_mangle)]
pub extern "C" fn divide(a: i32, b: i32) -> i32 {
    a / b
}

/// # Safety
/// En p hay n números.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn suma(p: *const i32, n: usize) -> i32 {
    // SAFETY: quien llama promete que en p hay n números.
    let notas = unsafe { std::slice::from_raw_parts(p, n) };
    let mut total = 0;
    for nota in notas {
        total += nota;
    }
    total
}

pub struct Hucha {
    monedas: u32,
}

#[unsafe(no_mangle)]
pub extern "C" fn nueva() -> *mut Hucha {
    Box::into_raw(Box::new(Hucha { monedas: 0 }))
}

/// # Safety
/// h viene de nueva.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mete(h: *mut Hucha, n: u32) {
    unsafe {
        (*h).monedas += n;
    }
}

/// # Safety
/// h viene de nueva.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuenta(h: *const Hucha) -> u32 {
    unsafe { (*h).monedas }
}

/// # Safety
/// h viene de nueva, y no se ha tirado antes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tira(h: *mut Hucha) {
    unsafe { drop(Box::from_raw(h)) }
}

/// # Safety
/// sale es una dirección buena.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn divide_bien(a: i32, b: i32, sale: *mut i32) -> i32 {
    if b == 0 {
        return 1;
    }
    unsafe { *sale = a / b };
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn aplica(f: extern "C" fn(i32) -> i32, n: i32) -> i32 {
    f(f(n))
}

/// # Safety
/// p es un texto que acaba en cero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vocales(p: *const c_char) -> usize {
    // SAFETY: quien llama promete que p es un texto que acaba en cero.
    let texto = unsafe { CStr::from_ptr(p) };
    texto.to_bytes().iter().filter(|b| b"aeiou".contains(*b)).count()
}

fn main() {
    println!("{}", triple(2) + doble(1));
}
