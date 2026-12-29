fn dedicate(book: &mut String) {
    book.push_str(", for Ana");
}

fn main() {
    let mine = String::from("Dracula");
    dedicate(&mut mine);
    println!("{mine}");
}
