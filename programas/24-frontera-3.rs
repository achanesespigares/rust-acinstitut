use std::ffi::c_char;

unsafe extern "C" {
    unsafe fn strlen(p: *const c_char) -> usize;
}

fn main() {
    let texto = b"hola\0que tal\0";
    let p = texto.as_ptr() as *const c_char;
    let n = unsafe { strlen(p) };
    println!("{n}");
}
