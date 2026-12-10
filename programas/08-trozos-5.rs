fn main() {
    let mut libro = String::from("El Quijote");
    let trozo = &libro[3..];
    libro.push_str(", de Miguel de Cervantes");
    println!("{trozo}");
}
