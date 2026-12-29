// Chapter 26, section 5: the whole book, with one copy per word.
use std::collections::HashMap;
use std::fs;

fn main() {
    let text = fs::read_to_string("quijote.txt").expect("can't read quijote.txt");
    let mut count: HashMap<String, u32> = HashMap::new();
    let mut total = 0;
    for p in text.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *count.entry(p.to_lowercase()).or_insert(0) += 1;
        total += 1;
    }
    let mut all: Vec<(&String, &u32)> = count.iter().collect();
    all.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{total} words, {} different", count.len());
    for (p, n) in all.iter().take(10) {
        println!("{n:7} {p}");
    }
}
