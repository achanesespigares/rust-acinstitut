use std::collections::HashMap;

fn main() {
    let mut cuenta = HashMap::new();
    for palabra in ["sol", "mar", "sol"] {
        let n = cuenta.entry(palabra).or_insert(0);
        *n += 1;
    }
    println!("{:?}", cuenta.get("sol"));
}
