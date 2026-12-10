fn grita(texto: &mut String) {
    texto.push_str("!");
}

fn main() {
    let mut t = String::from("Hola");
    grita(&mut t);
    grita(&mut t);
    grita(&mut t);
    println!("{t}");
}
