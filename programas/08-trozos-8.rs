fn suma(notas: &[i32]) -> i32 {
    let mut total = 0;
    for n in notas {
        total += n;
    }
    total
}

fn main() {
    let notas = [7, 9, 4, 6];
    let t = suma(&notas[1..3]);
    println!("{t}");
}
