use std::collections::HashMap;

fn main() {
    let mut cuenta = HashMap::new();
    for letra in "banana".chars() {
        let n = cuenta.entry(letra).or_insert(0);
        *n += 1;
    }
    println!("{:?}", cuenta.get(&'a'));
}
