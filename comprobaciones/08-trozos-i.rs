fn main() {
    let mut s = String::new();
    for i in 1..=6 {
        s.push_str("Rust ");
        println!("{i}: {} de {}", s.len(), s.capacity());
    }
    let mut t = String::new();
    let mut veces = 0;
    for _ in 1..=1000 {
        let antes = t.capacity();
        t.push('x');
        if t.capacity() != antes {
            veces += 1;
        }
    }
    println!("{veces}");
    let mut u = String::new();
    veces = 0;
    for _ in 1..=1000 {
        let antes = u.capacity();
        u.push_str("Rust ");
        if u.capacity() != antes {
            veces += 1;
        }
    }
    println!("{veces}");
}
