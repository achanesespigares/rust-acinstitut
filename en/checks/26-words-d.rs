// Chapter 26: the exercises, Zipf's law, C's hash and the threads.
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::hint::black_box;
use std::time::Instant;
use std::{fs, thread};

#[derive(Default)]
struct Djb2(u64);

impl Hasher for Djb2 {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.wrapping_mul(33).wrapping_add(b as u64);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

type FastDjb2 = BuildHasherDefault<Djb2>;

fn count(text: &str) -> HashMap<&str, u32> {
    let mut c = HashMap::new();
    for p in text.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *c.entry(p).or_insert(0) += 1;
    }
    c
}

fn count_djb2(text: &str) -> HashMap<&str, u32, FastDjb2> {
    let mut c = HashMap::default();
    for p in text.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *c.entry(p).or_insert(0) += 1;
    }
    c
}

fn pieces(text: &str, n: usize) -> Vec<&str> {
    let mut v = Vec::new();
    let mut remainder = text;
    for k in (1..=n).rev() {
        let mut i = remainder.len() / k;
        while !remainder.is_char_boundary(i) || remainder[i..].starts_with(char::is_alphabetic) {
            i += 1;
        }
        v.push(&remainder[..i]);
        remainder = &remainder[i..];
    }
    v
}

fn with_threads(text: &str, n: usize) -> HashMap<&str, u32> {
    let maps: Vec<HashMap<&str, u32>> = thread::scope(|s| {
        let h: Vec<_> = pieces(text, n).into_iter().map(|p| s.spawn(move || count(p))).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut it = maps.into_iter();
    let mut total = it.next().unwrap();
    for m in it {
        for (p, n) in m {
            *total.entry(p).or_insert(0) += n;
        }
    }
    total
}

fn sorted<'a>(c: &HashMap<&'a str, u32>) -> Vec<(&'a str, u32)> {
    let mut v: Vec<(&str, u32)> = c.iter().map(|(p, n)| (*p, *n)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v
}

fn median_ms<F: FnMut()>(mut f: F) -> f64 {
    let mut t: Vec<f64> = (0..21)
        .map(|_| {
            let r = Instant::now();
            f();
            r.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    t.sort_by(|a, b| a.partial_cmp(b).unwrap());
    t[10]
}

fn main() {
    let text = fs::read_to_string("quijote.txt").unwrap();
    let m = text.to_lowercase();
    let c = count(&m);
    let v = sorted(&c);
    // Exercise 1
    let twenty: Vec<String> = v[10..20].iter().map(|(p, n)| format!("{p} {n}")).collect();
    println!("from 11 to 20: {}", twenty.join(", "));
    // Exercise 2
    for p in ["quijote", "sancho", "dulcinea", "rocinante", "rust"] {
        println!("{p}: {:?}", c.get(p));
    }
    // Exercise 3
    println!("only once: {}", c.values().filter(|&&n| n == 1).count());
    // Exercise 4
    let mut long_ones: Vec<(usize, usize, &str)> = c.keys().filter(|p| p.chars().count() >= 18).map(|p| (p.chars().count(), p.len(), *p)).collect();
    long_ones.sort();
    println!("the longest ones (letters, bytes): {long_ones:?}");
    // Exercise 5
    let mut no_filter: HashMap<&str, u32> = HashMap::new();
    for p in m.split(|c: char| !c.is_alphabetic()) {
        *no_filter.entry(p).or_insert(0) += 1;
    }
    let total: u32 = no_filter.values().sum();
    let vs = sorted(&no_filter);
    println!("without the filter: {total} pieces, {} different; the first one {:?}", no_filter.len(), vs[0]);
    // Exercise 7: cutting without looking
    let middle = text.len() / 2;
    println!("the middle, {middle}, between two letters? {}", text.is_char_boundary(middle));
    let (a, b) = text.split_at(middle);
    println!("around the cut: “{}|{}”", &a[a.len() - 8..], &b[..6]);
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let mut without_looking = count(&a);
    for (p, n) in count(&b) {
        *without_looking.entry(p).or_insert(0) += n;
    }
    let total: u32 = without_looking.values().sum();
    let vm = sorted(&without_looking);
    println!("without looking: {total} words, {} different; the same top ten: {}", without_looking.len(), vm[..10] == v[..10]);
    // Exercise 8
    let istanbul = "İstanbul";
    println!("“İ” in lowercase: {:?}", "İ".to_lowercase().chars().collect::<Vec<_>>());
    let before: Vec<String> = istanbul.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).map(|p| p.to_lowercase()).collect();
    let min = istanbul.to_lowercase();
    let after: Vec<&str> = min.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).collect();
    println!("splitting first: {before:?}; turning it into lowercase first: {after:?}");
    // Zipf's law
    for r in [1, 2, 10, 20, 100, 1000, 10000] {
        let (p, n) = v[r - 1];
        println!("Zipf: rank {r}, “{p}”, {n} times, {r} × {n} = {}", r as u32 * n);
    }
    let maximum = (2..=1000).map(|r| r as u32 * v[r - 1].1).max().unwrap();
    let minimum = (2..=1000).map(|r| r as u32 * v[r - 1].1).min().unwrap();
    println!("Zipf, from rank 2 to 1000: from {minimum} to {maximum}");
    if cfg!(debug_assertions) {
        return;
    }
    // In depth 10: C's hash
    let d = count_djb2(&m);
    println!("with djb2, the same: {}", d.len() == c.len() && d.iter().all(|(p, n)| c[p] == *n));
    println!("~ SipHash {:.1} ms, djb2 {:.1} ms", median_ms(|| { black_box(count(black_box(&m))); }), median_ms(|| { black_box(count_djb2(black_box(&m))); }));
    // Exercise 6
    for n in 1..=4 {
        let h = with_threads(&m, n);
        println!("{n} threads, the same: {}", h == c);
    }
    let t: Vec<String> = (1..=4).map(|n| format!("{n} threads {:.1} ms", median_ms(|| { black_box(with_threads(black_box(&m), n)); }))).collect();
    println!("~ {}", t.join(", "));
}
