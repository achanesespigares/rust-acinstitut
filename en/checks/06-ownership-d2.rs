fn read(book: String) {
    println!("Reading {book}");
}

fn main() {
    let mine = String::from("Dr Faustus");
    for _ in 1..=2 {
        read(mine.clone());
    }
}
