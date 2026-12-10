fn filtra(notas: &[i32], vale: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut buenas = Vec::new();
    for n in notas {
        if vale(*n) {
            buenas.push(*n);
        }
    }
    buenas
}

fn main() {
    let notas = [7, 3];
    let corte = 5;
    let buenas = filtra(&notas, |n| n >= corte);
    println!("{buenas:?}");
}
