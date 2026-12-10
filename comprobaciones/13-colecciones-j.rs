use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut agenda = BTreeMap::new();
    agenda.insert("Luis", 700);
    agenda.insert("Ana", 600);
    for (nombre, tel) in &agenda {
        println!("{nombre}: {tel}");
    }
    let mut m = HashMap::new();
    for i in 0..9 {
        m.insert(i, i);
        println!("{} parejas, sitio para {}", m.len(), m.capacity());
    }
    let mut v = Vec::new();
    v.push(7);
    println!("{} de {}", v.len(), v.capacity());
    println!("{}", v[8]);
}
