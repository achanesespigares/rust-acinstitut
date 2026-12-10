fn main() {
    let mut notas = vec![7, 9];
    for n in &notas {
        println!("{n}");
    }
    for n in &mut notas {
        *n += 1;
    }
    for n in notas {
        println!("{n}");
    }
}
