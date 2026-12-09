fn grita(mut texto: String) -> String {
    texto.push_str("!");
    texto
}

fn main() {
    let t = grita(grita(String::from("Hola")));
    println!("{t}");
}
