fn main() {
    let mut notas = Vec::new();
    notas.push(7);
    notas.push(9);
    notas.push(5);
    let ultima = notas.pop();
    println!("{notas:?} {ultima:?}");
}
