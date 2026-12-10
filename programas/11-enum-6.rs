enum Buzon {
    Vacio,
    Carta(String),
}

fn main() {
    let mut buzon = Buzon::Carta(String::from("Hola"));
    if let Buzon::Carta(texto) = buzon {
        let letras = texto.len();
        println!("He leído «{texto}»: {letras} letras");
    }
    buzon = Buzon::Vacio;
    match buzon {
        Buzon::Vacio => println!("No queda nada"),
        Buzon::Carta(_) => println!("Hay otra carta"),
    }
}
