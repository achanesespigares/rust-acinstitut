fn grita(texto: &str) {
    println!("¡{texto}!");
}

fn main() {
    let libro = String::from("El Quijote");
    grita("Hola");
    grita(&libro);
    grita(&libro[3..]);
}
