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

fn main() {
    let lista = [7, 8, 9];
    let total = unsafe { suma(lista.as_ptr(), 3) };
    println!("{total}");
}
