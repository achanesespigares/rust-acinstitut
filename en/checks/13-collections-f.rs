use std::collections::HashMap;

fn main() {
    let mut count = HashMap::new();
    for letter in "banana".chars() {
        let n = count.entry(letter).or_insert(0);
        *n += 1;
    }
    println!("{:?}", count.get(&'a'));
}
