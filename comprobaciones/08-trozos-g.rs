fn primera(texto: &str) -> &str {
    for (i, c) in texto.char_indices() {
        if c == ' ' {
            return &texto[..i];
        }
    }
    texto
}

fn main() {
    println!("{} {}", primera("Añil y verde"), primera("sola"));
}
