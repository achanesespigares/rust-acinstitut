fn reverse(text: &str) -> String {
    let mut s = String::new();
    for c in text.chars().rev() {
        s.push(c);
    }
    s
}

fn main() {
    println!("{} {}", reverse("star"), reverse("née"));
}
