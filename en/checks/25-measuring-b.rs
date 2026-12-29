// Chapter 25: the calculations in the exercises and the connections, and two measurements from the exercises.
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;

fn median(v: &[f64]) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn average(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn main() {
    // Exercise 2
    let measurements = [12.0, 11.0, 13.0, 12.0, 250.0, 12.0, 11.0, 13.0, 12.0];
    println!("exercise 2: sum {}, mean {:.1}, median {}", measurements.iter().sum::<f64>(), average(&measurements), median(&measurements));
    // Connections: the bar
    let mut bar = vec![2000.0; 10];
    bar.push(2_000_000.0);
    println!("the bar: mean {:.0}, median {}", average(&bar), median(&bar));
    // Exercise 5: 10 s, sort 92%, read 2%
    let (total, sort, read) = (10.0f64, 9.2, 0.2);
    println!("exercise 5: read 10 times faster, {:.2} s; sort, {:.2} s", total - read + read / 10.0, total - sort + sort / 10.0);
    if cfg!(debug_assertions) {
        return;
    }
    // Exercise 4: rows or columns
    let side = 2000;
    let m: Vec<f64> = (0..side * side).map(|n| n as f64).collect();
    let clock = Instant::now();
    let mut s = 0.0;
    for f in 0..side {
        for c in 0..side {
            s += black_box(&m)[f * side + c];
        }
    }
    let rows = clock.elapsed();
    let clock = Instant::now();
    let mut s2 = 0.0;
    for c in 0..side {
        for f in 0..side {
            s2 += black_box(&m)[f * side + c];
        }
    }
    let columns = clock.elapsed();
    println!("~ exercise 4: rows {:?}, columns {:?}", rows, columns);
    println!("exercise 4: they add up to the same: {}", s == s2);
    // Exercise 7: looking up a name among ten
    let names = ["ana", "luis", "eva", "pau", "noa", "leo", "ivan", "sara", "teo", "sea"];
    let v: Vec<(&str, u32)> = names.iter().enumerate().map(|(i, n)| (*n, i as u32)).collect();
    let h: HashMap<&str, u32> = v.iter().cloned().collect();
    let clock = Instant::now();
    let mut s = 0;
    for _ in 0..1_000_000 {
        for n in names {
            s += black_box(&v).iter().find(|(k, _)| *k == n).unwrap().1;
        }
    }
    let in_vec = clock.elapsed();
    let clock = Instant::now();
    let mut s2 = 0;
    for _ in 0..1_000_000 {
        for n in names {
            s2 += black_box(&h)[n];
        }
    }
    let in_hash = clock.elapsed();
    println!("~ exercise 7: Vec {:.1} ns, HashMap {:.1} ns per lookup", in_vec.as_nanos() as f64 / 1e7, in_hash.as_nanos() as f64 / 1e7);
    println!("exercise 7: they find the same: {}; the Vec is faster: {}", s == s2, in_vec < in_hash);
}
