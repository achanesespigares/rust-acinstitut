fn main() {
    let texto = String::from("año");
    let mitad = texto.len() / 2;
    let (a, b) = texto.split_at(mitad);
    println!("[{a}] [{b}]");
}
