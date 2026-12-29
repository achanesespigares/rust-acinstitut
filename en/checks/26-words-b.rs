// Chapter 26, section 7: the whole book, without copies.
use std::collections::HashMap;
use std::fs;

fn count(text: &str) -> HashMap<&str, u32> {
    let mut c = HashMap::new();
    for p in text.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *c.entry(p).or_insert(0) += 1;
    }
    c
}

fn main() {
    let text = fs::read_to_string("quijote.txt").expect("can't read quijote.txt");
    let lowercase = text.to_lowercase();
    let c = count(&lowercase);
    let total: u32 = c.values().sum();
    let mut all: Vec<(&&str, &u32)> = c.iter().collect();
    all.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{total} words, {} different", c.len());
    for (p, n) in all.iter().take(10) {
        println!("{n:7} {p}");
    }
}
