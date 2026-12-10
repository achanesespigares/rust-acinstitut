use std::collections::HashMap;

fn main() {
    let mut cuenta: HashMap<&str, u32> = HashMap::new();
    for p in "el sol y el mar y el cielo".split(' ') {
        *cuenta.entry(p).or_insert(0) += 1;
    }
    let mut todas: Vec<(&&str, &u32)> = cuenta.iter().collect();
    drop(cuenta);
    todas.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (p, n) in &todas {
        println!("{n:7} {p}");
    }
}
