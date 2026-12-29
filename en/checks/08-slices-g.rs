fn first(text: &str) -> &str {
    for (i, c) in text.char_indices() {
        if c == ' ' {
            return &text[..i];
        }
    }
    text
}

fn main() {
    println!("{} {}", first("Café au lait"), first("alone"));
}
