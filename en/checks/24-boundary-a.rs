// the library for sections 1, 2, 5, 6, 7 and 11, compiled as a cdylib, and Python with ctypes
use std::ffi::{CStr, c_char};

#[unsafe(no_mangle)]
pub extern "C" fn twice(n: i32) -> i32 {
    n * 2
}

pub extern "C" fn triple(n: i32) -> i32 {
    n * 3
}

#[unsafe(no_mangle)]
pub extern "C" fn average(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}

#[unsafe(no_mangle)]
pub extern "C" fn divide(a: i32, b: i32) -> i32 {
    a / b
}

/// # Safety
/// There are n numbers at p.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sum(p: *const i32, n: usize) -> i32 {
    // SAFETY: the caller promises that there are n numbers at p.
    let grades = unsafe { std::slice::from_raw_parts(p, n) };
    let mut total = 0;
    for grade in grades {
        total += grade;
    }
    total
}

pub struct PiggyBank {
    coins: u32,
}

#[unsafe(no_mangle)]
pub extern "C" fn new() -> *mut PiggyBank {
    Box::into_raw(Box::new(PiggyBank { coins: 0 }))
}

/// # Safety
/// p comes from new.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insert(p: *mut PiggyBank, n: u32) {
    unsafe {
        (*p).coins += n;
    }
}

/// # Safety
/// p comes from new.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn count(p: *const PiggyBank) -> u32 {
    unsafe { (*p).coins }
}

/// # Safety
/// p comes from new, and hasn't been discarded before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn discard(p: *mut PiggyBank) {
    unsafe { drop(Box::from_raw(p)) }
}

/// # Safety
/// out is a good address.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn divide_safely(a: i32, b: i32, out: *mut i32) -> i32 {
    if b == 0 {
        return 1;
    }
    unsafe { *out = a / b };
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn apply(f: extern "C" fn(i32) -> i32, n: i32) -> i32 {
    f(f(n))
}

/// # Safety
/// p is a string that ends in zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vowels(p: *const c_char) -> usize {
    // SAFETY: the caller promises that p is a string that ends in zero.
    let text = unsafe { CStr::from_ptr(p) };
    text.to_bytes().iter().filter(|b| b"aeiou".contains(*b)).count()
}

fn main() {
    println!("{}", triple(2) + twice(1));
}
