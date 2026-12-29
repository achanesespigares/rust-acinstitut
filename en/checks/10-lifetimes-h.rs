fn strip<'a>(text: &'a str, prefix: &str) -> &'a str {
    if text.starts_with(prefix) {
        &text[prefix.len()..]
    } else {
        text
    }
}

fn main() {
    println!("{} {}", strip("Mr. Ruiz", "Mr. "), strip("Ana", "Mr. "));
}
