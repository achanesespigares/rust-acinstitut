fn main() {
    let mut lista = vec![7, 3];
    let primero = &lista[0];
    println!("{primero}");
    lista.push(5);
    println!("{lista:?}");
}
