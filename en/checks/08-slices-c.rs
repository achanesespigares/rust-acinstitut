fn main() {
    for p in ["tree", "façade", "soufflé", "elephant", "jalapeño", "€", "é", "e\u{301}", "👍", "👨‍👩‍👧"] {
        println!("{p} {} {}", p.len(), p.chars().count());
    }
}
