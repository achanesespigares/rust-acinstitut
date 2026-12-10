fn main() {
    let notas = [7, 9, 5];
    for i in [1, 8] {
        if let Some(n) = notas.get(i) {
            println!("{n}");
        }
    }
    let n = notas.get(8).expect("el curso tiene nueve notas");
    println!("{n}");
}
