fn main() {
    let mut notas = vec![7, 9, 5];
    for n in &notas {
        if *n == 5 {
            notas.push(10);
        }
    }
}
