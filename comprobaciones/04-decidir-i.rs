fn main() {
    let dia = 6;
    let tipo = match dia {
        1..=5 => "laborable",
        6 | 7 => "fin de semana",
    };
    println!("{tipo}");
}
