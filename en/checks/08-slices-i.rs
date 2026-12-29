fn main() {
    let mut s = String::new();
    for i in 1..=6 {
        s.push_str("Rust ");
        println!("{i}: {} of {}", s.len(), s.capacity());
    }
    let mut t = String::new();
    let mut times = 0;
    for _ in 1..=1000 {
        let before = t.capacity();
        t.push('x');
        if t.capacity() != before {
            times += 1;
        }
    }
    println!("{times}");
    let mut u = String::new();
    times = 0;
    for _ in 1..=1000 {
        let before = u.capacity();
        u.push_str("Rust ");
        if u.capacity() != before {
            times += 1;
        }
    }
    println!("{times}");
}
