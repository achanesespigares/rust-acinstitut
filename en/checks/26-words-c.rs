// Chapter 26, section 8: the whole book, without copies and with two threads.
use std::collections::HashMap;
use std::{fs, thread};

fn count(text: &str) -> HashMap<&str, u32> {
    let mut c = HashMap::new();
    for p in text.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *c.entry(p).or_insert(0) += 1;
    }
    c
}

fn cut_point(text: &str) -> usize {
    let mut i = text.len() / 2;
    while !text.is_char_boundary(i) || text[i..].starts_with(char::is_alphabetic) {
        i += 1;
    }
    i
}

fn main() {
    let text = fs::read_to_string("quijote.txt").expect("can't read quijote.txt");
    let (a, b) = text.split_at(cut_point(&text));
    let (a, b) = thread::scope(|s| {
        let other = s.spawn(|| a.to_lowercase());
        let b = b.to_lowercase();
        (other.join().unwrap(), b)
    });
    let total = thread::scope(|s| {
        let other = s.spawn(|| count(&a));
        let mut mine = count(&b);
        for (p, n) in other.join().unwrap() {
            *mine.entry(p).or_insert(0) += n;
        }
        mine
    });
    let words: u32 = total.values().sum();
    let mut all: Vec<(&&str, &u32)> = total.iter().collect();
    all.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{words} words, {} different", total.len());
    for (p, n) in all.iter().take(10) {
        println!("{n:7} {p}");
    }
    println!("cut at byte {} (the middle is {})", cut_point(&text), text.len() / 2);
}
