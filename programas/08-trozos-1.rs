fn main() {
    let libro = String::from("El Quijote");
    let trozo = &libro[3..10];
    println!("{trozo}");
}
