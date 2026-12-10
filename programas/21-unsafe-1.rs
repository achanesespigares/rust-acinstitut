fn main() {
    let mut lista = vec![7, 8];
    let primero = &lista[0];
    unsafe {
        lista.push(9);
    }
    println!("{primero}");
}
