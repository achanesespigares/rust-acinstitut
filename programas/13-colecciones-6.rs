use std::collections::HashMap;

fn main() {
    let mut agenda = HashMap::new();
    agenda.insert("Ana", 600);
    agenda.insert("Luis", 700);
    agenda.insert("Ana", 611);
    let ana = agenda.get("Ana");
    let eva = agenda.get("Eva");
    println!("{ana:?} {eva:?}");
}
