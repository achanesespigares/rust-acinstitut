fn main() {
    let mio = String::from("El Quijote");
    let visita = &mio;
    println!("Miro {visita}");
    let regalo = mio;
    println!("Regalo {regalo}");
}
