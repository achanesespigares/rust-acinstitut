fn invierte(texto: &str) -> String {
    let mut s = String::new();
    for c in texto.chars().rev() {
        s.push(c);
    }
    s
}

fn main() {
    println!("{} {}", invierte("roma"), invierte("año"));
}
