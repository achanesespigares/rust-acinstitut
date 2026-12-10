fn main() {
    let texto = String::from("¡Él, SEÑOR!");
    for p in texto.split(|c: char| !c.is_alphabetic()) {
        let m = p.to_lowercase();
        println!("[{p}] → [{m}]");
    }
}
