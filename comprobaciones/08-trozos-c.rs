fn main() {
    for p in ["casa", "mañana", "canción", "Zaragoza", "pingüino", "€", "é", "e\u{301}", "👍", "👨‍👩‍👧"] {
        println!("{p} {} {}", p.len(), p.chars().count());
    }
}
