fn main() {
    let notas = [7, 9, 5];
    let novena = notas.get(8);
    let n = novena.unwrap();
    println!("{n}");
}
