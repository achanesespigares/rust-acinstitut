struct Quote<'a> {
    text: &'a str,
    author: &'a str,
}

fn show(q: &Quote) {
    println!("“{}”, {}", q.text, q.author);
}

fn main() {
    let q = Quote { text: "I know that I know nothing", author: "Socrates" };
    show(&q);
}
