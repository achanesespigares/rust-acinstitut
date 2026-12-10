use std::collections::HashMap;

fn del_reves(agenda: HashMap<String, u32>) -> HashMap<u32, String> {
    let mut otra = HashMap::new();
    for (nombre, tel) in agenda {
        otra.insert(tel, nombre);
    }
    otra
}

fn main() {
    let mut agenda = HashMap::new();
    agenda.insert(String::from("Ana"), 600);
    agenda.insert(String::from("Luis"), 700);
    println!("{:?}", del_reves(agenda).get(&700));
}
