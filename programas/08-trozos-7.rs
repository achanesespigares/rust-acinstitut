fn main() {
    let palabra = String::from("año");
    println!("Voy a cortar {palabra}");
    let trozo = &palabra[0..2];
    println!("{trozo}");
}
