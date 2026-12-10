fn main() {
    let notas = [7, 2, 4];
    let fila = notas.iter();
    let subidas = fila.map(|n| n + 1);
    let buenas = subidas.filter(|n| *n >= 5);
    println!("Todavía nada");
    let lista: Vec<i32> = buenas.collect();
    println!("{lista:?}");
}
