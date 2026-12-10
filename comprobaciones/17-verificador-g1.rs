use std::collections::HashMap;

fn busca(m: &mut HashMap<i32, String>) -> &mut String {
    if let Some(s) = m.get_mut(&1) {
        return s;
    }
    m.insert(1, String::from("nuevo"));
    m.get_mut(&1).unwrap()
}

fn main() {
    let mut m = HashMap::new();
    println!("{}", busca(&mut m));
}
