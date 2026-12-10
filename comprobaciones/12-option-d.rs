fn mitad(texto: &str) -> i32 {
    let n: i32 = texto.parse()?;
    n / 2
}

fn main() {
    println!("{}", mitad("8"));
}
