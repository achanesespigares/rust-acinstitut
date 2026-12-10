fn main() {
    let notas = [7, 3];
    let mut fila = notas.iter();
    let a = fila.next();
    let b = fila.next();
    let c = fila.next();
    println!("{a:?} {b:?} {c:?}");
}
