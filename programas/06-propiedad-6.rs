fn encuaderna(mut libro: String) -> String {
    libro.push_str(" (en piel)");
    libro
}

fn main() {
    let mio = String::from("El Quijote");
    let nuevo = encuaderna(mio);
    println!("{nuevo}");
}
