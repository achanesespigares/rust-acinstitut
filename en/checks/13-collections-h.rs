use std::collections::HashMap;

fn invert(contacts: HashMap<String, u32>) -> HashMap<u32, String> {
    let mut other = HashMap::new();
    for (name, phone) in contacts {
        other.insert(phone, name);
    }
    other
}

fn main() {
    let mut contacts = HashMap::new();
    contacts.insert(String::from("Ana"), 600);
    contacts.insert(String::from("Luis"), 700);
    println!("{:?}", invert(contacts).get(&700));
}
