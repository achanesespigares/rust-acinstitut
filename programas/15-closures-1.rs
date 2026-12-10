fn filtra(notas: &[i32], vale: fn(i32) -> bool) -> Vec<i32> {
    let mut buenas = Vec::new();
    for n in notas {
        if vale(*n) {
            buenas.push(*n);
        }
    }
    buenas
}

fn aprueba(n: i32) -> bool {
    n >= 5
}

fn main() {
    let notas = [7, 3];
    let buenas = filtra(&notas, aprueba);
    println!("{buenas:?}");
}
