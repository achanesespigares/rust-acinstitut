use std::collections::HashMap;

fn busca(m: &mut HashMap<i32, String>) -> &mut String {
    m.entry(1).or_insert_with(|| String::from("nuevo"))
}

fn main() {
    let mut m = HashMap::new();
    println!("{}", busca(&mut m));
}
