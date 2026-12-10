enum Buzon { Vacio, Carta(String) }

fn main() {
    let buzon = Buzon::Carta(String::from("Hola"));
    if let Buzon::Carta(texto) = &buzon {
        println!("{texto}");
    }
    if let Buzon::Vacio = buzon {
        println!("No hay nada");
    }
}
