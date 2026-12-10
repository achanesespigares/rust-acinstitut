fn main() {
    let notas = [7, 9, 5];
    for i in [1, 8] {
        match notas.get(i) {
            Some(n) => println!("En la {i} hay un {n}"),
            None => println!("La {i} no existe"),
        }
    }
}
