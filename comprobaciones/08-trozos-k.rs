fn main() {
    let notas = [7, 9, 4, 6];
    let desde = "3".parse().unwrap();
    let trozo = &notas[desde..9];
    println!("{trozo:?}");
}
