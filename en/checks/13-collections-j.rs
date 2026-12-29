use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut contacts = BTreeMap::new();
    contacts.insert("Luis", 700);
    contacts.insert("Ana", 600);
    for (name, phone) in &contacts {
        println!("{name}: {phone}");
    }
    let mut m = HashMap::new();
    for i in 0..9 {
        m.insert(i, i);
        println!("{} pairs, room for {}", m.len(), m.capacity());
    }
    let mut v = Vec::new();
    v.push(7);
    println!("{} of {}", v.len(), v.capacity());
    println!("{}", v[8]);
}
