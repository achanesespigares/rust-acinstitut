// Chapter 25, section 6: the program with the grades, which 25-measuring-c.py profiles with callgrind.
use std::hint::black_box;

#[inline(never)]
fn read(text: &str) -> Vec<u32> {
    text.split(' ').map(|t| t.parse().unwrap()).collect()
}

#[inline(never)]
fn sort(v: &mut [u32]) {
    for i in 0..v.len() {
        for j in 0..v.len() - 1 - i {
            if v[j] > v[j + 1] {
                v.swap(j, j + 1);
            }
        }
    }
}

#[inline(never)]
fn median(v: &[u32]) -> u32 {
    v[v.len() / 2]
}

fn main() {
    let text: Vec<String> = (0..2000u32).map(|n| (n * 7919 % 2000).to_string()).collect();
    let text = text.join(" ");
    let mut grades = read(black_box(&text));
    sort(&mut grades);
    println!("{}", median(&grades));
}
