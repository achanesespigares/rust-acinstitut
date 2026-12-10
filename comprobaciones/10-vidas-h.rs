fn quita<'a>(texto: &'a str, prefijo: &str) -> &'a str {
    if texto.starts_with(prefijo) {
        &texto[prefijo.len()..]
    } else {
        texto
    }
}

fn main() {
    println!("{} {}", quita("Sr. Ruiz", "Sr. "), quita("Ana", "Sr. "));
}
