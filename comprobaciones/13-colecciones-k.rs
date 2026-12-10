use std::collections::HashMap;

fn main() {
    let mut agenda = HashMap::new();
    let nombre = String::from("Ana");
    agenda.insert(nombre, 600);
    println!("{nombre}");
}
