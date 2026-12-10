fn aprobadas(notas: &[i32]) -> Vec<i32> {
    let mut buenas = Vec::new();
    for n in notas {
        if *n >= 5 {
            buenas.push(*n);
        }
    }
    buenas
}

fn main() {
    println!("{:?}", aprobadas(&[7, 3, 5]));
}
