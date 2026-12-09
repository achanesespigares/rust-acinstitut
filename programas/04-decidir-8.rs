fn main() {
    let dia = 6;
    println!("Día {dia}");
    let tipo = match dia {
        1..=5 => "laborable",
        6 | 7 => "fin de semana",
        _ => "no existe",
    };
    println!("{tipo}");
}
