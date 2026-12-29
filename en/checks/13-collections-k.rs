use std::collections::HashMap;

fn main() {
    let mut contacts = HashMap::new();
    let name = String::from("Ana");
    contacts.insert(name, 600);
    println!("{name}");
}
