use std::fs;

fn main() {
    let texto = fs::read_to_string("mancha.txt").unwrap();
    println!("{} bytes: {texto}", texto.len());
}
