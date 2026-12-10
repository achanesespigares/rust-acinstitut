fn main() {
    let mut nombres = vec![String::from("Ana"), String::from("Luis")];
    let primero = nombres.remove(0);
    let nuevo = String::from("Eva");
    nombres.push(nuevo);
    println!("{primero} y {nombres:?}");
}
